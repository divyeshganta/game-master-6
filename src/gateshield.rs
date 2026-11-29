//! GateShield — Pure-Rust PE32+ Security & VIper ABI Scanner for `.dll` mods.
//!
//! Genuine `#![no_std]` VIper mods export `VIPER_LINK` and have zero external
//! Win32 DLL imports. GateShield parses PE headers safely (bounds-checked,
//! zero `unsafe`) to block broken ABI DLLs and flag/quarantine suspicious
//! Win32 network, shell, registry, or injection imports before VIper links them.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShieldVerdict {
    VerifiedSafe,
    Caution,
    BlockedSecurity,
    BrokenAbi,
}

#[derive(Clone, Debug)]
pub struct ShieldReport {
    pub verdict: ShieldVerdict,
    pub badge: &'static str,
    pub summary: String,
    pub has_viper_link: bool,
    pub exports: Vec<String>,
    pub imports: Vec<String>,
    pub suspicious_imports: Vec<String>,
}

/// Win32 DLLs that a genuine `#![no_std]` VIper game mod has no reason to import.
const SUSPICIOUS_DLLS: &[&str] = &[
    "wininet.dll",
    "winhttp.dll",
    "ws2_32.dll",
    "wsock32.dll",
    "urlmon.dll",
    "shell32.dll",
    "advapi32.dll",
    "crypt32.dll",
    "ntdll.dll",
    "psapi.dll",
    "dbghelp.dll",
    "dnsapi.dll",
    "iphlpapi.dll",
    "secur32.dll",
    "netapi32.dll",
    "wintrust.dll",
];

#[derive(Clone, Copy)]
struct SectionHeader {
    virtual_address: u32,
    virtual_size: u32,
    raw_size: u32,
    raw_ptr: u32,
}

fn read_u16(bytes: &[u8], off: usize) -> Option<u16> {
    let slice = bytes.get(off..off + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], off: usize) -> Option<u32> {
    let slice = bytes.get(off..off + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_cstr(bytes: &[u8], off: usize, max_len: usize) -> Option<String> {
    if off >= bytes.len() {
        return None;
    }
    let end = (off + max_len).min(bytes.len());
    let slice = &bytes[off..end];
    let nul = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    if nul == 0 {
        return None;
    }
    Some(String::from_utf8_lossy(&slice[..nul]).into_owned())
}

fn rva_to_offset(rva: u32, sections: &[SectionHeader]) -> Option<usize> {
    for s in sections {
        let span = s.virtual_size.max(s.raw_size);
        if span == 0 {
            continue;
        }
        if rva >= s.virtual_address && rva < s.virtual_address.saturating_add(span) {
            let delta = rva - s.virtual_address;
            if delta < s.raw_size {
                return Some((s.raw_ptr as usize).checked_add(delta as usize)?);
            }
        }
    }
    None
}

fn broken(msg: impl Into<String>) -> ShieldReport {
    ShieldReport {
        verdict: ShieldVerdict::BrokenAbi,
        badge: "BROKEN",
        summary: msg.into(),
        has_viper_link: false,
        exports: Vec::new(),
        imports: Vec::new(),
        suspicious_imports: Vec::new(),
    }
}

/// Inspect raw PE32+ DLL bytes for VIper ABI compliance and Win32 import safety.
pub fn scan_pe_bytes(bytes: &[u8]) -> ShieldReport {
    if bytes.len() < 0x40 || &bytes[0..2] != b"MZ" {
        return broken("Not a valid Windows DLL (missing MZ header)");
    }
    let pe_off = match read_u32(bytes, 0x3C) {
        Some(v) => v as usize,
        None => return broken("Truncated DOS header"),
    };
    if bytes.get(pe_off..pe_off + 4) != Some(b"PE\0\0") {
        return broken("Missing PE signature");
    }

    let coff_off = pe_off + 4;
    let machine = match read_u16(bytes, coff_off) {
        Some(m) => m,
        None => return broken("Truncated COFF header"),
    };
    // 0x8664 = AMD64 (x86_64)
    if machine != 0x8664 {
        return broken(format!("Wrong architecture (0x{machine:04X}; expected x64)"));
    }
    let num_sections = read_u16(bytes, coff_off + 2).unwrap_or(0) as usize;
    let opt_size = read_u16(bytes, coff_off + 16).unwrap_or(0) as usize;
    let opt_off = coff_off + 20;

    if opt_size < 112 || opt_off + opt_size > bytes.len() {
        return broken("Truncated PE32+ Optional Header");
    }
    let magic = read_u16(bytes, opt_off).unwrap_or(0);
    if magic != 0x020B {
        return broken(format!("Not a 64-bit PE32+ DLL (magic 0x{magic:04X})"));
    }

    let num_rva = read_u32(bytes, opt_off + 108).unwrap_or(0) as usize;
    let dd_off = opt_off + 112;
    let export_rva = if num_rva > 0 { read_u32(bytes, dd_off).unwrap_or(0) } else { 0 };
    let import_rva = if num_rva > 1 { read_u32(bytes, dd_off + 8).unwrap_or(0) } else { 0 };

    let sec_table_off = opt_off + opt_size;
    let mut sections = Vec::with_capacity(num_sections.min(64));
    for i in 0..num_sections.min(64) {
        let so = sec_table_off + i * 40;
        if so + 40 > bytes.len() {
            break;
        }
        sections.push(SectionHeader {
            virtual_size: read_u32(bytes, so + 8).unwrap_or(0),
            virtual_address: read_u32(bytes, so + 12).unwrap_or(0),
            raw_size: read_u32(bytes, so + 16).unwrap_or(0),
            raw_ptr: read_u32(bytes, so + 20).unwrap_or(0),
        });
    }

    // Parse Export Directory
    let mut exports = Vec::new();
    if export_rva != 0 {
        if let Some(eo) = rva_to_offset(export_rva, &sections) {
            let num_names = read_u32(bytes, eo + 24).unwrap_or(0).min(4096) as usize;
            let names_rva = read_u32(bytes, eo + 32).unwrap_or(0);
            if let Some(names_off) = rva_to_offset(names_rva, &sections) {
                for i in 0..num_names {
                    if let Some(name_rva) = read_u32(bytes, names_off + i * 4) {
                        if let Some(name_off) = rva_to_offset(name_rva, &sections) {
                            if let Some(s) = read_cstr(bytes, name_off, 128) {
                                exports.push(s);
                            }
                        }
                    }
                }
            }
        }
    }

    // Parse Import Directory (20-byte IMAGE_IMPORT_DESCRIPTOR entries)
    let mut imports = Vec::new();
    if import_rva != 0 {
        if let Some(io) = rva_to_offset(import_rva, &sections) {
            for i in 0..256 {
                let entry = io + i * 20;
                if entry + 20 > bytes.len() {
                    break;
                }
                let orig_thunk = read_u32(bytes, entry).unwrap_or(0);
                let name_rva = read_u32(bytes, entry + 12).unwrap_or(0);
                let first_thunk = read_u32(bytes, entry + 16).unwrap_or(0);
                if orig_thunk == 0 && name_rva == 0 && first_thunk == 0 {
                    break;
                }
                if let Some(name_off) = rva_to_offset(name_rva, &sections) {
                    if let Some(dll) = read_cstr(bytes, name_off, 128) {
                        if !imports.iter().any(|x: &String| x.eq_ignore_ascii_case(&dll)) {
                            imports.push(dll);
                        }
                    }
                }
            }
        }
    }

    let has_viper_link = exports.iter().any(|e| e == "VIPER_LINK");
    let suspicious_imports: Vec<String> = imports
        .iter()
        .filter(|dll| {
            let low = dll.to_ascii_lowercase();
            SUSPICIOUS_DLLS.iter().any(|s| low == *s)
        })
        .cloned()
        .collect();

    if !suspicious_imports.is_empty() {
        return ShieldReport {
            verdict: ShieldVerdict::BlockedSecurity,
            badge: "BLOCKED",
            summary: format!(
                "Blocked by GateShield: suspicious Win32 imports ({})",
                suspicious_imports.join(", ")
            ),
            has_viper_link,
            exports,
            imports,
            suspicious_imports,
        };
    }

    if !has_viper_link {
        return ShieldReport {
            verdict: ShieldVerdict::BrokenAbi,
            badge: "BROKEN",
            summary: "Missing VIPER_LINK export — incompatible or corrupted mod DLL".into(),
            has_viper_link: false,
            exports,
            imports,
            suspicious_imports,
        };
    }

    if imports.is_empty() {
        ShieldReport {
            verdict: ShieldVerdict::VerifiedSafe,
            badge: "SAFE",
            summary: "Verified safe · VIPER_LINK OK · 0 external Win32 imports".into(),
            has_viper_link: true,
            exports,
            imports,
            suspicious_imports,
        }
    } else {
        ShieldReport {
            verdict: ShieldVerdict::Caution,
            badge: "CAUTION",
            summary: format!("VIPER_LINK OK · imports: {}", imports.join(", ")),
            has_viper_link: true,
            exports,
            imports,
            suspicious_imports,
        }
    }
}

pub fn scan_mod_file(path: &Path) -> ShieldReport {
    match fs::read(path) {
        Ok(bytes) => scan_pe_bytes(&bytes),
        Err(e) => broken(format!("Cannot read mod file: {e}")),
    }
}

/// Quarantine or remove a broken/blocked mod by moving it to `mods/_quarantine/`.
pub fn quarantine_mod(path: &Path) -> Result<PathBuf, String> {
    let parent = path.parent().ok_or_else(|| "Invalid mod path".to_string())?;
    let qdir = parent.join("_quarantine");
    fs::create_dir_all(&qdir).map_err(|e| format!("Cannot create quarantine folder: {e}"))?;
    let fname = path
        .file_name()
        .ok_or_else(|| "Invalid mod filename".to_string())?
        .to_string_lossy();
    let base = fname.strip_suffix(".disabled").unwrap_or(&fname);
    let dest = qdir.join(format!("{base}.quarantined"));
    fs::rename(path, &dest).map_err(|e| format!("Cannot quarantine mod: {e}"))?;
    Ok(dest)
}

/// Pre-launch GateShield guard: scans every ACTIVE `.dll` in `mods/` and automatically
/// disables any `BlockedSecurity` or `BrokenAbi` DLL before VIper links it.
/// Returns a list of `(mod_name, reason)` for every blocked/disabled mod.
pub fn enforce_prelaunch_shield(game_dir: &Path) -> Vec<(String, String)> {
    let mut disabled = Vec::new();
    let mods = crate::viper::scan_mods(game_dir);
    for m in mods {
        if !m.enabled {
            continue;
        }
        let report = scan_mod_file(&m.path);
        if matches!(
            report.verdict,
            ShieldVerdict::BlockedSecurity | ShieldVerdict::BrokenAbi
        ) {
            let _ = crate::viper::toggle_mod(&m);
            disabled.push((m.name, report.summary));
        }
    }
    disabled
}

/// Compact MODS-tab summary: one line, no raw PE details.
pub fn summary_line(reports: &[ShieldReport]) -> String {
    if reports.is_empty() {
        return "GateShield: no mods scanned yet".into();
    }
    let safe = reports.iter().filter(|r| r.verdict == ShieldVerdict::VerifiedSafe).count();
    let caution = reports.iter().filter(|r| r.verdict == ShieldVerdict::Caution).count();
    let blocked = reports
        .iter()
        .filter(|r| matches!(r.verdict, ShieldVerdict::BlockedSecurity | ShieldVerdict::BrokenAbi))
        .count();
    format!("GateShield: {safe} safe · {caution} caution · {blocked} blocked")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a minimal valid PE32+ x64 buffer with optional exports and imports.
    fn build_synthetic_pe(exports: &[&str], imports: &[&str]) -> Vec<u8> {
        let mut buf = vec![0u8; 0x1000];
        // DOS header
        buf[0..2].copy_from_slice(b"MZ");
        buf[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        // PE signature + COFF header at 0x80
        let pe = 0x80usize;
        buf[pe..pe + 4].copy_from_slice(b"PE\0\0");
        buf[pe + 4..pe + 6].copy_from_slice(&0x8664u16.to_le_bytes()); // AMD64
        buf[pe + 6..pe + 8].copy_from_slice(&1u16.to_le_bytes()); // 1 section
        let opt_size: u16 = 0xF0;
        buf[pe + 20..pe + 22].copy_from_slice(&opt_size.to_le_bytes());

        // Optional header PE32+ at pe + 24 (0x98)
        let opt = pe + 24;
        buf[opt..opt + 2].copy_from_slice(&0x020Bu16.to_le_bytes()); // PE32+
        buf[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes()); // NumberOfRvaAndSizes

        // Section 0 (.rdata): VA=0x1000, RawPtr=0x400, Size=0xC00
        let sec = opt + opt_size as usize;
        buf[sec..sec + 6].copy_from_slice(b".rdata");
        buf[sec + 8..sec + 12].copy_from_slice(&0x0C00u32.to_le_bytes()); // VirtualSize
        buf[sec + 12..sec + 16].copy_from_slice(&0x1000u32.to_le_bytes()); // VirtualAddress
        buf[sec + 16..sec + 20].copy_from_slice(&0x0C00u32.to_le_bytes()); // RawSize
        buf[sec + 20..sec + 24].copy_from_slice(&0x0400u32.to_le_bytes()); // RawPtr

        let dd = opt + 112;
        let mut cursor_raw = 0x500usize;
        let raw_to_rva = |raw: usize| -> u32 { (0x1000 + (raw - 0x400)) as u32 };

        if !exports.is_empty() {
            let exp_raw = 0x400usize;
            buf[dd..dd + 4].copy_from_slice(&raw_to_rva(exp_raw).to_le_bytes());
            buf[dd + 4..dd + 8].copy_from_slice(&0x40u32.to_le_bytes());
            let names_tbl_raw = cursor_raw;
            cursor_raw += exports.len() * 4;
            buf[exp_raw + 24..exp_raw + 28].copy_from_slice(&(exports.len() as u32).to_le_bytes());
            buf[exp_raw + 32..exp_raw + 36].copy_from_slice(&raw_to_rva(names_tbl_raw).to_le_bytes());
            for (i, name) in exports.iter().enumerate() {
                let str_raw = cursor_raw;
                let nb = name.as_bytes();
                buf[str_raw..str_raw + nb.len()].copy_from_slice(nb);
                buf[str_raw + nb.len()] = 0;
                cursor_raw += nb.len() + 1;
                buf[names_tbl_raw + i * 4..names_tbl_raw + (i + 1) * 4]
                    .copy_from_slice(&raw_to_rva(str_raw).to_le_bytes());
            }
        }

        if !imports.is_empty() {
            let imp_raw = 0x700usize;
            buf[dd + 8..dd + 12].copy_from_slice(&raw_to_rva(imp_raw).to_le_bytes());
            buf[dd + 12..dd + 16].copy_from_slice(&0x80u32.to_le_bytes());
            let mut str_cursor = 0x900usize;
            for (i, dll) in imports.iter().enumerate() {
                let entry = imp_raw + i * 20;
                let nb = dll.as_bytes();
                buf[str_cursor..str_cursor + nb.len()].copy_from_slice(nb);
                buf[str_cursor + nb.len()] = 0;
                buf[entry + 12..entry + 16].copy_from_slice(&raw_to_rva(str_cursor).to_le_bytes());
                str_cursor += nb.len() + 1;
            }
        }

        buf
    }

    #[test]
    fn pro_menu_import_installs_disabled_and_preserves_existing_file() {
        let root = std::env::temp_dir().join(format!("gm_pro_import_{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let source = root.join("gm_pro_menu.dll");
        let mods = root.join("mods");
        let pe = build_synthetic_pe(&["VIPER_LINK"], &[]);
        fs::write(&source, &pe).unwrap();
        crate::first_party::import_pro_menu(&source, &mods).unwrap();
        assert!(!mods.join("gm_pro_menu.dll").exists());
        let installed = mods.join("gm_pro_menu.dll.disabled");
        assert_eq!(fs::read(&installed).unwrap(), pe);
        assert!(crate::first_party::import_pro_menu(&source, &mods).is_err());
        assert_eq!(fs::read(installed).unwrap(), pe);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn clean_viper_mod_is_verified_safe() {
        let pe = build_synthetic_pe(&["VIPER_LINK", "viper_input_hook"], &[]);
        let r = scan_pe_bytes(&pe);
        assert_eq!(r.verdict, ShieldVerdict::VerifiedSafe);
        assert!(r.has_viper_link);
        assert!(r.imports.is_empty());
    }

    #[test]
    fn missing_viper_link_is_broken_abi() {
        let pe = build_synthetic_pe(&["DllMain"], &[]);
        let r = scan_pe_bytes(&pe);
        assert_eq!(r.verdict, ShieldVerdict::BrokenAbi);
        assert!(!r.has_viper_link);
    }

    #[test]
    fn network_import_is_blocked_by_gateshield() {
        let pe = build_synthetic_pe(&["VIPER_LINK"], &["KERNEL32.dll", "WS2_32.dll", "wininet.dll"]);
        let r = scan_pe_bytes(&pe);
        assert_eq!(r.verdict, ShieldVerdict::BlockedSecurity);
        assert_eq!(r.suspicious_imports.len(), 2);
    }

    #[test]
    fn benign_kernel_import_is_caution() {
        let pe = build_synthetic_pe(&["VIPER_LINK"], &["KERNEL32.dll"]);
        let r = scan_pe_bytes(&pe);
        assert_eq!(r.verdict, ShieldVerdict::Caution);
    }

    #[test]
    fn summary_line_counts_verdicts() {
        assert_eq!(summary_line(&[]), "GateShield: no mods scanned yet");
        let reports = vec![
            scan_pe_bytes(&build_synthetic_pe(&["VIPER_LINK"], &[])),
            scan_pe_bytes(&build_synthetic_pe(&["VIPER_LINK"], &["KERNEL32.dll"])),
            scan_pe_bytes(&build_synthetic_pe(&["VIPER_LINK"], &["wininet.dll"])),
        ];
        assert_eq!(summary_line(&reports), "GateShield: 1 safe · 1 caution · 1 blocked");
    }

    #[test]
    fn malformed_bytes_never_panic() {
        assert_eq!(scan_pe_bytes(b"").verdict, ShieldVerdict::BrokenAbi);
        assert_eq!(scan_pe_bytes(b"MZ\x00\x00").verdict, ShieldVerdict::BrokenAbi);
        assert_eq!(scan_pe_bytes(&[0xFF; 512]).verdict, ShieldVerdict::BrokenAbi);
    }

    #[test]
    fn prelaunch_guard_disables_blocked_dll_without_deleting_it() {
        let game = std::env::temp_dir().join(format!("gm_shield_{}", std::process::id()));
        let _ = fs::remove_dir_all(&game);
        let mods = game.join("mods");
        fs::create_dir_all(&mods).unwrap();
        fs::write(mods.join("safe.dll"), build_synthetic_pe(&["VIPER_LINK"], &[])).unwrap();
        fs::write(mods.join("bad.dll"), build_synthetic_pe(&["VIPER_LINK"], &["wininet.dll"])).unwrap();
        let disabled = enforce_prelaunch_shield(&game);
        assert_eq!(disabled.len(), 1, "only the blocked DLL is disabled");
        assert!(disabled[0].0.contains("bad.dll"));
        assert!(mods.join("bad.dll.disabled").is_file(), "blocked DLL renamed, never deleted");
        assert!(mods.join("safe.dll").is_file(), "verified DLL stays active");
        let _ = fs::remove_dir_all(&game);
    }
}
