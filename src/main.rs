#![windows_subsystem = "windows"]

mod ab_bench;
mod builder;
mod config;
mod diagnostics;
mod gateshield;
mod guardian;
mod hud;
mod launcher;
mod first_party;
mod monitor;
mod pad_bridge;
mod portwatch;
mod preflight;
mod presets;
mod profiles;
mod render;
mod runners;
mod saves;
mod shader_heal;
mod telemetry;
mod ui;
mod update_check;
mod viper;
mod vram_guard;
mod win32;

fn main() {
    ui::run();
}


#[cfg(test)]
mod mojibake_lock {
    /// Bug #1 (v16.5.1): no double-encoded UTF-8 mojibake anywhere in src/*.rs.
    /// Files are strict UTF-8 (no BOM); symbols use clean Unicode / \u{...} escapes.
    #[test]
    fn no_utf8_mojibake_in_src_rs_files() {
        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        // Mojibake needles constructed from escapes so THIS test file stays clean.
        let needles: [&str; 8] = [
            "\u{00C2}\u{00B7}", // middle-dot mojibake
            "\u{00E2}\u{0153}", // checkmark mojibake
            "\u{00E2}\u{2013}", // left-arrow / box mojibake
            "\u{00E2}\u{20AC}", // emdash / quote mojibake
            "\u{00E2}\u{02DC}", // star mojibake
            "\u{00C3}\u{2014}", // multiplication-sign mojibake
            "\u{00E2}\u{2014}\u{2039}", // hollow-circle mojibake
            "\u{00E2}\u{2014}", // filled-circle mojibake
        ];
        let mut offenders = Vec::new();
        for entry in std::fs::read_dir(&src_dir).expect("read src dir").flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let bytes = std::fs::read(&path).expect("read rs file");
            // Strict UTF-8, no BOM.
            assert!(
                !bytes.starts_with(&[0xEF, 0xBB, 0xBF]),
                "BOM present in {}",
                path.display()
            );
            let text = std::str::from_utf8(&bytes)
                .unwrap_or_else(|_| panic!("not valid UTF-8: {}", path.display()));
            for needle in needles {
                if text.contains(needle) {
                    offenders.push(format!("{} contains mojibake {:?}", path.display(), needle));
                }
            }
        }
        assert!(offenders.is_empty(), "UTF-8 mojibake found:\n{}", offenders.join("\n"));
    }

    #[test]
    fn no_stale_hardcoded_app_version_in_src_rs_files() {
        // Built from parts so this lock itself never contains the stale literal.
        let stale = concat!("16", ".8", ".2");
        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut offenders = Vec::new();
        for entry in std::fs::read_dir(&src_dir).expect("read src dir").flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("read rs file");
            if text.contains(stale) {
                offenders.push(format!("{} contains stale version {}", path.display(), stale));
            }
        }
        assert!(offenders.is_empty(), "use env!(CARGO_PKG_VERSION):\n{}", offenders.join("\n"));
    }
}
