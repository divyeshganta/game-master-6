<div align="center">

<img src="assets/banner.png" alt="Game Master 6 Banner" width="100%" />

# Game Master 6 — v2.0.0

**Native Windows launcher and NVIDIA RTX auto-tuner for Xbox Series compatibility runners.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-00e5ff?style=for-the-badge&logo=windows)](https://www.microsoft.com/windows)
[![GPU](https://img.shields.io/badge/GPU-NVIDIA%20RTX-76b900?style=for-the-badge)](https://www.nvidia.com/)
[![Built with](https://img.shields.io/badge/Built%20with-Rust%20%2B%20Win32%20GDI-ff2e93?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-GPL--3.0-22c55e?style=for-the-badge)](LICENSE)
[![Release](https://img.shields.io/badge/Release-v2.0.0-f59e0b?style=for-the-badge)](https://github.com/divyeshganta/game-master-6/releases)

</div>

> **Final public release.** Version 2.0.0 is the last Game Master 6 release on GitHub. Public development on GitHub has ended. The source and downloads remain available, and future development continues locally.

![Game Master 6 PLAY tab](docs/screenshots/play.png)

![Game Master 6 MODS tab](docs/screenshots/mods.png)

Game Master 6 is a small, native Rust + Win32 GDI Windows launcher for Xbox Series compatibility runners. It detects your GPU, applies a safe NVIDIA RTX preset, prepares the shader cache, launches the game, and bridges an optional mod suite — all without touching your original game files. Release builds are self-contained and **contain no game files or third-party binaries**. Licensed under **GPL-3.0**.

> **v2.0.0:** GateShield scans every mod DLL before it is enabled, and the built-in First-Party Suite lists Game Master's own modules from a static, in-repo catalog with no downloads. Keyboard-first menu navigation (Tab / W / S / A / D / Enter / Backspace) replaces the retired controller bridge. A dedicated VIper-aware runner permits native 1440p with DLSS Quality and multi-frame generation on modded launches while the stock runner is left untouched. A one-time settings migration upgrades legacy 24 FPS caps to uncapped and retires the controller bridge without overwriting explicit v2 choices. Launch-time invariants keep the verified shader skip list, safe reflections, and Settings-owned frame pacing even when an older F1 file is stale. Low-RAM systems step down texture room automatically and multi-frame generation is clamped on hardware without native support. The PLAY and MODS tabs are decluttered, and an early-crash recovery offer lets you relaunch safely at 1080p on the stock runner without changing your saved profile.

---

## Quick Start

1. Download and extract the v2.0.0 Windows ZIP. Open `GameMaster6.exe`.
2. Select your game executable and set up a compatible runner in **RUNNERS**.
3. Select a preset, prepare the shader cache, and launch. For mods, set up VIper and use **MOD STUDIO → IMPORT DLL** to add a local Pro Menu module.

---

## `AUTO` VRAM tiers

| VRAM | Console | Res | DLSS | FG | Texture Room | Levels on Demand |
|---|---|---|---|---|---|---|
| 6 GB (<7.0) | Series-S | 1920x1080 | Performance | 2x | 60% | 1 |
| 8 GB (7.0-9.5) | Series-S | 1920x1080 | Performance | 2x | 68% | 1 |
| 10 GB (9.5-11.0) | Series-X | 2560x1440 | Performance | 2x | 80% | 0 |
| 12 GB+ (>=11.0) | Series-X | 2560x1440 | Balanced | 2x | 85% | 0 |

RTX 20 / 30 cards use the `VICTORY_MENU_FG_TYPE=auto` fallback; RTX 50 cards support selectable 3x Frame Generation. An optional `MFG UNLOCKER` switch in SETTINGS enables DLSS multi-frame generation on RTX 20 / 30 cards via the runner's verified `VICTORY_MFG_UNLOCKER` flag (off by default; uses a third-party unlocker). Settings are synchronized bidirectionally with the runner's BOM-safe settings file, so the PLAY cards, launch subtitle and SETTINGS page always agree.

---

## The six tabs

- **PLAY** — hardware summary, presets, mod strip, cache preparation and launch.
- **MODS** — the Game Master mod suite: installed mods, the First-Party Suite, keyboard controls and GateShield.
- **RUNNERS** — pick, add, build or update a runner, plus the VIper Mods panel.
- **SAVES** — one-click save snapshots and restore.
- **DIAG** — file checks, live logs and a shareable debug bundle.
- **SETTINGS** — display, visuals, HUD, Frame Pacer, Memory Stack and advanced environment options.

---

## Mods and keyboard controls

The MODS tab lists locally installed modules and the built-in First-Party Suite catalog. GateShield scans installed modules before enablement and again before launch. Install VIper separately. **IMPORT DLL** scans a user-supplied Pro Menu DLL and adds it disabled, ready for you to enable.

| Action | Keyboard |
|---|---|
| Open / close menu | Tab |
| Navigate / page | W / S and A / D |
| Select / back | Enter / Esc or Backspace |
| Star / unstar the selected favorite | F |
| Nitro | Shift |
| Flip / repair | `,` |
| Favorite car / weapon | `-` / `0` |
| Panic fix | `9` |

Click the current menu key in Mod Studio to cycle Tab, Home and End. The new key takes effect on the next modded launch.

**GAME KBM: OFF** leaves the keyboard available for the mod menu while you play with a controller. The auto-backup option takes a save snapshot before a modded launch.

The optional VIper-aware runner is installed separately. Place its `victory.exe` in `runners/victory-nvidia-viper/` beside the launcher. A supported build enables **MAP FIX** for the pause-map reticle and permits 1440p with the Series X profile on modded launches. With the stock runner, modded launches use the 1080p fallback. DLSS and Frame Generation require a compatible runner and GPU.

HAGS pre-flight reports an explicit Windows registry override when present. **LAST SESSION** shows the most recent recorded game run of at least five seconds. **VIEW LOGS** opens the detailed diagnostics.

---

## Frame Pacer & Memory Stack

**Frame Pacer** (SETTINGS) writes the verified pacer pair `VICTORY_MENU_FPS` + `VICTORY_FRAME_INTERVAL_US` and strips `VICTORY_FRAME_INTERVAL_MS`:

| Selector | Menu FPS | Interval (us) | Presented with 2x FG |
|---|---|---|---|
| OFF (Uncapped) | 1000 | 1000 | uncapped |
| 24 FPS (48 FG Smooth) | 24 | 41667 | ~48 |
| 30 FPS (60 FG Smooth) | 30 | 33333 | ~60 |
| 36 FPS (72 FG) | 36 | 27778 | ~72 |

**Memory Stack** (SETTINGS, on by default, toggleable) emits the verified `VICTORY_SLOT_EVICT=1`, `VICTORY_ALLOCATOR_TRIM=1` and `VICTORY_BUDGET_PACK=1` flags when on, and omits all three when off.

**Frame-Generation multiplier** cycles 2x / 3x / 4x on RTX 50 cards and 2x on RTX 20 / 30 / 40 cards. An optional MFG Unlocker switch is available for RTX 20 / 30 cards.

**Verified speed stack** (`v2026.11.28.03`) runs by default: `VICTORY_THIN=0` with `VICTORY_ASYNC_SUBMIT=1` (clean Frame Generation without missing character faces), plus `VICTORY_CARD_BUFFERS_MIN_KB=64`, `VICTORY_EARLY_DEPTH=1`, `VICTORY_WC_NO_BACK=1` / `VICTORY_WC_NO_BACK_MIN_KB=1024`, `VICTORY_SOFT_VIEWS=copies`, `VICTORY_TEXTURE_NO_WAIT=1`, `VICTORY_RELAY=2`, `VICTORY_CARD_STEPS=2`, `VICTORY_INDIRECT_BATCH=2`, `VICTORY_JOIN_PARTS=8`, `VICTORY_WATER_LIGHT=0` and `VICTORY_LEAVE_OUT` (heat haze and decal defragmentation left out). `THIN LISTS` remains available as an opt-in advanced toggle, off by default.

---

## Save Manager & updates

`EXPORT SAVES (.ZIP)` writes a timestamped snapshot to `backups\saves\` and never modifies originals. Non-blocking background checks watch for launcher, runner and VIper updates and pause while the game runs.

---

## Build from source

```powershell
git clone https://github.com/divyeshganta/game-master-6.git
cd game-master-6
cargo build --release
```

The binary is written to `target\release\GameMaster6.exe`.

---

## License

GPL-3.0 — see [LICENSE](LICENSE). This project contains no game files and does not bundle any compatibility runner or third-party binary.

<details>
<summary>Previous releases (v1.0-v1.7)</summary>

- **v1.7** — VIper bridge, Frame Pacer, launch caching and Game KBM toggle.
- **v1.6** — universal NVIDIA VRAM tiering, clean public runner feed and fresh-PC fixes.
- **v1.5** — one-click setup for runners, NVIDIA DLLs and shader cache.
- **v1.4** — multi-runner manager, VRAM-tier presets and save snapshots.
- **v1.0–v1.3** — initial releases: GDI launcher, runner profiles and GPU-tier tuning.

</details>
