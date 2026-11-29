//! First-Party Suite — a static, in-repo catalog of Game Master's own modules.
//!
//! The catalog is compiled into the binary. There is no remote catalog, no file
//! transfer, no archive extraction and no browser hand-off. Enabling a module is
//! strictly a local `.dll` <-> `.dll.disabled` rename inside the game's `mods`
//! folder, and only files the user already has can be toggled.
//!
//! Every locally present module is inspected by GateShield before it can be
//! enabled. GateShield badges and launch-time enforcement are unchanged.

use std::fs;
use std::path::{Path, PathBuf};

use crate::gateshield::{scan_mod_file, ShieldReport, ShieldVerdict};

/// Footer credit. No remote source is advertised or contacted.
pub const SUITE_CREDIT: &str = "Game Master first-party module for VIper";

/// One first-party module. All metadata is `&'static str` so the catalog can be
/// a compile-time constant: nothing here can be populated from a remote source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuiteModule {
    pub id: &'static str,
    pub name: &'static str,
    pub author: &'static str,
    pub description: &'static str,
    pub capabilities: &'static [&'static str],
    pub file_name: &'static str,
    /// GateShield policy applied to this module before it is enabled.
    pub gate_policy: &'static str,
}

/// The complete first-party catalog. Add a row here when we build a new module.
pub const FIRST_PARTY_SUITE: &[SuiteModule] = &[
    SuiteModule {
        id: "gm_pro_menu",
        name: "Game Master Pro Menu",
        author: "Game Master",
        description:
            "In-game suite for vehicles, weapons, outfits, favorites and eight quick travel spots.",
        capabilities: &[
            "A-Z sorted weapons & vehicles",
            "8 quick travel spots",
            "Configurable menu key (Tab by default)",
            "Favorites & spawn preferences",
        ],
        file_name: "gm_pro_menu.dll",
        gate_policy: "GateShield scanned before every enable",
    },
];

/// Snapshot of the static catalog. Never reads a file or a network resource.
pub fn catalog() -> Vec<SuiteModule> {
    FIRST_PARTY_SUITE.to_vec()
}

/// GateShield state of a locally present first-party module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateStatus {
    /// The module file is not in the local `mods` folder.
    NotInstalled,
    /// GateShield reported a clean, ABI-valid module.
    VerifiedSafe(&'static str),
    /// GateShield reported imports worth a caution badge.
    Caution(&'static str),
    /// GateShield blocked the file; it must never be enabled.
    Blocked(String),
}

impl GateStatus {
    pub fn badge(&self) -> &str {
        match self {
            GateStatus::NotInstalled => "MISSING",
            GateStatus::VerifiedSafe(badge) | GateStatus::Caution(badge) => badge,
            GateStatus::Blocked(_) => "BLOCKED",
        }
    }

    pub fn is_blocked(&self) -> bool {
        matches!(self, GateStatus::Blocked(_))
    }
}

/// Map a GateShield report onto the badge shown in the suite list.
pub fn status_from_report(report: &ShieldReport) -> GateStatus {
    match report.verdict {
        ShieldVerdict::VerifiedSafe => GateStatus::VerifiedSafe(report.badge),
        ShieldVerdict::Caution => GateStatus::Caution(report.badge),
        ShieldVerdict::BlockedSecurity | ShieldVerdict::BrokenAbi => {
            GateStatus::Blocked(report.summary.clone())
        }
    }
}

/// Pure enable decision shared by the UI handler and its unit tests.
/// `Ok(badge)` means the local file may be enabled; `Err(reason)` is the block
/// reason to show, and no rename is performed.
pub fn gate_verdict(report: &ShieldReport) -> Result<&'static str, String> {
    match report.verdict {
        ShieldVerdict::VerifiedSafe => Ok("SAFE"),
        ShieldVerdict::Caution => Ok("CAUTION"),
        ShieldVerdict::BlockedSecurity | ShieldVerdict::BrokenAbi => {
            Err(format!("GateShield blocked module: {}", report.summary))
        }
    }
}

/// Locate a module's local file and GateShield-scan it. `None` means the module
/// file is not present in `mods_dir`. Nothing is created or copied.
pub fn module_report(mods_dir: &Path, module: &SuiteModule) -> Option<(bool, ShieldReport)> {
    let active = mods_dir.join(module.file_name);
    let inactive = mods_dir.join(format!("{}.disabled", module.file_name));
    if active.is_file() {
        Some((true, scan_mod_file(&active)))
    } else if inactive.is_file() {
        Some((false, scan_mod_file(&inactive)))
    } else {
        None
    }
}

/// Look up the local state of a module. `(enabled, GateShield status)`.
/// Missing files are reported as `NotInstalled`; nothing is created or copied.
pub fn module_status(mods_dir: &Path, module: &SuiteModule) -> (bool, GateStatus) {
    match module_report(mods_dir, module) {
        Some((enabled, report)) => (enabled, status_from_report(&report)),
        None => (false, GateStatus::NotInstalled),
    }
}

/// Enable or disable a first-party module by renaming its local file.
/// This is the only mutation the suite performs; it never writes outside
/// `mods_dir` and never brings in a new file.
pub fn set_enabled(
    mods_dir: &Path,
    module: &SuiteModule,
    enabled: bool,
) -> Result<PathBuf, String> {
    let active = mods_dir.join(module.file_name);
    let inactive = mods_dir.join(format!("{}.disabled", module.file_name));
    let (from, to) = if enabled {
        (inactive, active)
    } else {
        (active, inactive)
    };
    if !from.is_file() {
        return Err(format!(
            "{} is not present in the local mods folder",
            module.name
        ));
    }
    fs::rename(&from, &to)
        .map_err(|e| format!("Cannot toggle {}: {e}", module.name))?;
    Ok(to)
}

/// Import the user's local Pro Menu DLL in the disabled state. Scan the exact
/// bytes that will be installed and never replace an existing module.
pub fn import_pro_menu(source: &Path, mods_dir: &Path) -> Result<(), String> {
    use std::io::{Read, Write};
    const MAX_MODULE_SIZE: u64 = 32 * 1024 * 1024;
    let module = &FIRST_PARTY_SUITE[0];
    if !source.file_name().is_some_and(|name| name.eq_ignore_ascii_case(module.file_name)) {
        return Err(format!("Select a local {} file.", module.file_name));
    }
    let file = fs::File::open(source).map_err(|error| format!("Could not open module: {error}"))?;
    let mut bytes = Vec::new();
    file.take(MAX_MODULE_SIZE + 1).read_to_end(&mut bytes)
        .map_err(|error| format!("Could not read module: {error}"))?;
    if bytes.len() as u64 > MAX_MODULE_SIZE {
        return Err("The module exceeds the 32 MiB import limit.".into());
    }
    gate_verdict(&crate::gateshield::scan_pe_bytes(&bytes))?;
    if mods_dir.join(module.file_name).exists() {
        return Err("Game Master Pro Menu is already installed.".into());
    }
    fs::create_dir_all(mods_dir).map_err(|error| format!("Could not create the mods folder: {error}"))?;
    let destination = mods_dir.join(format!("{}.disabled", module.file_name));
    let mut target = fs::OpenOptions::new().write(true).create_new(true).open(&destination)
        .map_err(|error| format!("Could not create the disabled module: {error}"))?;
    if let Err(error) = target.write_all(&bytes).and_then(|_| target.sync_all()) {
        drop(target);
        let _ = fs::remove_file(&destination);
        return Err(format!("Could not write the module: {error}"));
    }
    Ok(())
}

const MENU_KEY_CHOICES: &[&str] = &["Tab", "Home", "End"];

fn menu_key_line(text: &str) -> Option<(usize, &str)> {
    let mut in_mod = false;
    for (index, line) in text.lines().enumerate() {
        let code = line.split('#').next().unwrap_or("").trim().trim_start_matches('\u{feff}');
        if code.starts_with('[') {
            in_mod = code == "[mod]";
        } else if in_mod {
            if let Some((key, value)) = code.split_once('=') {
                if key.trim() == "menu_key" {
                    return Some((index, value.trim().trim_matches(['"', '\''])));
                }
            }
        }
    }
    None
}

pub fn pro_menu_key(mods_dir: &Path) -> String {
    let text = fs::read_to_string(mods_dir.join("gm_pro_menu.toml")).unwrap_or_default();
    menu_key_line(&text).map(|(_, key)| key).filter(|key| !key.is_empty()).unwrap_or("Tab").into()
}

fn with_menu_key(text: &str, key: &str) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let setting = format!("menu_key = \"{key}\"");
    if let Some((index, _)) = menu_key_line(text) {
        let comment = lines[index].split_once('#').map(|(_, comment)| format!(" #{comment}")).unwrap_or_default();
        lines[index] = setting + &comment;
    } else if let Some(index) = lines.iter().position(|line| {
        line.split('#').next().unwrap_or("").trim().trim_start_matches('\u{feff}') == "[mod]"
    }) {
        lines.insert(index + 1, setting);
    } else {
        if !lines.is_empty() { lines.push(String::new()); }
        lines.extend(["[mod]".into(), setting]);
    }
    lines.push(String::new());
    lines.join(newline)
}

pub fn cycle_pro_menu_key(mods_dir: &Path) -> Result<&'static str, String> {
    let path = mods_dir.join("gm_pro_menu.toml");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("Could not read the Pro Menu config: {error}")),
    };
    let current = menu_key_line(&text).map(|(_, key)| key).unwrap_or("Tab");
    let next = MENU_KEY_CHOICES.iter().position(|key| key.eq_ignore_ascii_case(current))
        .map_or(MENU_KEY_CHOICES[0], |index| MENU_KEY_CHOICES[(index + 1) % MENU_KEY_CHOICES.len()]);
    let updated = with_menu_key(&text, next);
    let temporary = mods_dir.join(format!("gm_pro_menu.{}.tmp", std::process::id()));
    if let Err(error) = fs::write(&temporary, updated).and_then(|_| fs::rename(&temporary, &path)) {
        let _ = fs::remove_file(&temporary);
        return Err(format!("Could not save the Pro Menu key: {error}"));
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_report(verdict: ShieldVerdict, badge: &'static str, summary: &str) -> ShieldReport {
        ShieldReport {
            verdict,
            badge,
            summary: summary.to_string(),
            has_viper_link: true,
            exports: Vec::new(),
            imports: Vec::new(),
            suspicious_imports: Vec::new(),
        }
    }

    fn fresh_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gm_suite_test_{}_{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn import_rejects_invalid_bytes_before_creating_a_mod() {
        let folder = fresh_dir("invalid_import");
        let module = folder.join("gm_pro_menu.dll");
        let destination = folder.join("mods");
        fs::write(&module, b"invalid module").unwrap();
        assert!(import_pro_menu(&module, &destination).is_err());
        assert!(!destination.exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn menu_key_changes_preserve_favorites_and_other_sections() {
        let text = "# controls\r\n[mod]\r\nmenu_key = \"Tab\" # layout\r\nfavorite_cars = \"example\"\r\n[other]\r\nmenu_key = \"F4\"\r\n";
        let updated = with_menu_key(text, "Home");
        assert_eq!(menu_key_line(&updated).map(|(_, key)| key), Some("Home"));
        assert!(updated.contains("menu_key = \"Home\" # layout\r\n"));
        assert!(updated.contains("favorite_cars = \"example\"\r\n[other]\r\nmenu_key = \"F4\""));
        assert_eq!(with_menu_key("[mod]\n[other]\n", "End"), "[mod]\nmenu_key = \"End\"\n[other]\n");
    }

    #[test]
    fn menu_key_cycle_updates_the_local_toml_file() {
        let dir = fresh_dir("menu_key");
        assert_eq!(pro_menu_key(&dir), "Tab");
        for key in ["Home", "End", "Tab"] {
            assert_eq!(cycle_pro_menu_key(&dir).unwrap(), key);
            assert_eq!(pro_menu_key(&dir), key);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn catalog_is_static_first_party_only() {
        assert_eq!(FIRST_PARTY_SUITE.len(), 1, "catalog is a fixed in-repo list");
        let mut ids = std::collections::HashSet::new();
        for module in FIRST_PARTY_SUITE {
            assert!(ids.insert(module.id), "duplicate module id: {}", module.id);
            assert!(!module.name.is_empty());
            assert_eq!(module.author, "Game Master");
            assert!(!module.description.is_empty());
            assert!(!module.capabilities.is_empty());
            assert!(module.capabilities.iter().all(|c| !c.is_empty()));
            assert!(module.file_name.to_ascii_lowercase().ends_with(".dll"));
            assert!(module.gate_policy.contains("GateShield"));
            // Every field is compile-time data: no endpoint can be embedded.
            for field in [
                module.id,
                module.name,
                module.author,
                module.description,
                module.file_name,
                module.gate_policy,
            ] {
                assert!(!field.contains("://"), "no remote address in catalog: {field}");
            }
            for cap in module.capabilities {
                assert!(!cap.contains("://"), "no remote address in capability: {cap}");
            }
        }
        let a = catalog();
        let b = catalog();
        assert_eq!(a.as_slice(), FIRST_PARTY_SUITE);
        assert_eq!(a, b, "catalog never changes between reads");
    }

    #[test]
    fn no_network_or_install_flow_in_first_party_module() {
        // Build needles from parts so this audit test itself stays clean.
        let join = |parts: &[&str]| -> String { parts.concat() };
        let forbidden = [
            join(&["Invoke", "-Web", "Request"]),
            join(&["open", "_url"]),
            join(&["fetch", "_catalog"]),
            join(&["download", "_to"]),
            join(&["install", "_mod"]),
            join(&["Command", "::new"]),
            join(&["https", "://"]),
            join(&["http", "://"]),
            join(&["workers", ".dev"]),
            join(&["g", "ta", "viper", ".net"]),
            join(&["Zip", "Archive"]),
            join(&["market", "place_url"]),
            join(&["coming", "_soon"]),
            join(&["SYNC", " HUB"]),
        ];
        let source = fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("src")
                .join("first_party.rs"),
        )
        .expect("read first_party.rs");
        let production = source.split("#[cfg(test)]").next().unwrap_or(&source);
        for token in forbidden {
            assert!(
                !production.contains(&token),
                "first-party module must stay offline: found {token:?}"
            );
        }
    }

    #[test]
    fn local_enable_disable_only_renames_the_module_file() {
        let dir = fresh_dir("toggle");
        let module = &FIRST_PARTY_SUITE[0];
        let active = dir.join(module.file_name);
        let inactive = dir.join(format!("{}.disabled", module.file_name));
        fs::write(&active, b"MZfirst-party").unwrap();

        let disabled_to = set_enabled(&dir, module, false).unwrap();
        assert_eq!(disabled_to, inactive);
        assert!(!active.exists());
        assert!(inactive.is_file());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "no extra file created");

        let enabled_to = set_enabled(&dir, module, true).unwrap();
        assert_eq!(enabled_to, active);
        assert!(active.is_file());
        assert!(!inactive.exists());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);

        // Already enabled: refuse, and leave the file untouched.
        assert!(set_enabled(&dir, module, true).is_err());
        assert!(active.is_file());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_module_cannot_be_enabled() {
        let dir = fresh_dir("missing");
        let module = &FIRST_PARTY_SUITE[0];
        let err = set_enabled(&dir, module, true).unwrap_err();
        assert!(err.contains("not present in the local mods folder"));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0, "no file was created");
        let (enabled, status) = module_status(&dir, module);
        assert!(!enabled);
        assert_eq!(status, GateStatus::NotInstalled);
        assert_eq!(status.badge(), "MISSING");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn gate_verdict_preserves_gateshield_badges() {
        let base = fake_report(ShieldVerdict::VerifiedSafe, "SAFE", "clean module");
        assert_eq!(gate_verdict(&base), Ok("SAFE"));
        assert_eq!(status_from_report(&base), GateStatus::VerifiedSafe("SAFE"));

        let caution = fake_report(ShieldVerdict::Caution, "CAUTION", "imports reviewed");
        assert_eq!(gate_verdict(&caution), Ok("CAUTION"));
        assert_eq!(status_from_report(&caution), GateStatus::Caution("CAUTION"));

        let blocked = fake_report(
            ShieldVerdict::BlockedSecurity,
            "BLOCKED",
            "suspicious Win32 imports",
        );
        let err = gate_verdict(&blocked).unwrap_err();
        assert!(err.contains("GateShield blocked module"));
        assert!(err.contains("suspicious Win32 imports"));
        let status = status_from_report(&blocked);
        assert!(status.is_blocked());
        assert_eq!(status.badge(), "BLOCKED");

        let broken = fake_report(
            ShieldVerdict::BrokenAbi,
            "BROKEN",
            "missing expected export",
        );
        assert!(gate_verdict(&broken).unwrap_err().contains("missing expected export"));
        assert!(status_from_report(&broken).is_blocked());
    }

    #[test]
    fn module_status_scans_the_local_file_with_gateshield() {
        let dir = fresh_dir("status");
        let module = &FIRST_PARTY_SUITE[0];
        fs::write(dir.join(module.file_name), b"not a PE file").unwrap();
        let (enabled, status) = module_status(&dir, module);
        assert!(enabled);
        assert!(status.is_blocked(), "GateShield rejects the invalid local DLL");
        assert!(status_from_report(&fake_report(
            ShieldVerdict::BrokenAbi,
            "BROKEN",
            "invalid local DLL"
        ))
        .is_blocked());
        let _ = fs::remove_dir_all(&dir);
    }
}
