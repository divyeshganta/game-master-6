<div align="center">

<img src="assets/banner.png" alt="Game Master 6 Banner" width="100%" />

# Game Master 6 — v1.9.2

**Native Windows launcher and NVIDIA RTX auto-tuner for Xbox Series compatibility runners.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-00e5ff?style=for-the-badge&logo=windows)](https://www.microsoft.com/windows)
[![GPU](https://img.shields.io/badge/GPU-NVIDIA%20RTX-76b900?style=for-the-badge)](https://www.nvidia.com/)
[![Built with](https://img.shields.io/badge/Built%20with-Rust%20%2B%20Win32%20GDI-ff2e93?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-GPL--3.0-22c55e?style=for-the-badge)](LICENSE)
[![Release](https://img.shields.io/badge/Release-v1.9.2-f59e0b?style=for-the-badge)](https://github.com/<owner>/game-master-6/releases)

</div>

![Game Master 6 PLAY tab](docs/screenshots/play.png)

![Game Master 6 MODS tab](docs/screenshots/mods.png)

Game Master 6 is a small, native Rust + Win32 GDI Windows launcher for Xbox Series compatibility runners. It detects your GPU, applies a safe NVIDIA RTX preset, prepares the shader cache, launches the game, and bridges an optional mod suite — all without touching your original game files. Release builds are self-contained and **contain no game files or third-party binaries**. Licensed under **GPL-3.0**.

> **v1.9.2:** The crash analyzer no longer mistakes the launcher's own `AVX2=true` hardware header for a missing-AVX2 failure; real runner errors are surfaced verbatim, with a clear explanation when native 1440p is requested from a modded executable. Launching with mods on now automatically guards to 1080p class so the runner's executable-integrity check is never tripped, while DLSS Quality, multi-frame generation, the frame pacer, the full speed stack and texture room stay intact. Mods off keeps native 1440p on the unpatched retail executable.

---

## Quick Start

1. **Download** the latest release ZIP from **Releases** and **extract** it to a clean folder.
2. **Run `GameMaster6.exe`** — no install and no extra dependencies.
3. Click **`AUTO`**, then **`PREPARE CACHE`** once, then **`LAUNCH`**.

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
- **MODS** — the Game Master mod suite: installed mods, controller chords and Controls & Quick Guide.
- **RUNNERS** — pick, add, build or update a runner, plus the VIper Mods panel.
- **SAVES** — one-click save snapshots and restore.
- **DIAG** — file checks, live logs and a shareable debug bundle.
- **SETTINGS** — display, visuals, HUD, Frame Pacer, Memory Stack and advanced environment options.

---

## MODS tab & controller bridge

Powered by VIper — `gitlab.com/viper-mods-group/viper`. The dedicated MODS tab lists installed mods with enable/disable toggles, plus per-group controller toggles (menu combo, driving shortcuts, quick presets). The bridge is **read-only**: it polls XInput on a background thread and sends keyboard events only while the runner is in the foreground. It never touches rumble or gamepad state.

| Action | Controller | 60% keyboard |
|---|---|---|
| Open / close menu | View + R3 (default; selectable LB + L3 / Keyboard Only) | Tab / F4 |
| Navigate / select / back | D-Pad / A / B | Arrows / Enter / Backspace |
| Nitro | L3 + B | Right Shift |
| Flip & repair | R3 + X | `,` |
| Favorite car / gun | R3 + D-Up / D-Right | `-` / `0` |
| Panic fix | R3 + D-Down | `9` |

A read-only HAGS pre-flight check reports hardware-accelerated GPU scheduling status in PLAY and DIAG (enabled = DLSS FG ready). Session benchmarks read real per-frame logs, filtering out loading noise so avg FPS reflects gameplay and Streamline/VRAM error counts are accurate. With mods enabled, a toggleable auto-backup snapshots the save vault to `backups\saves\auto-premod-*.zip` (keeping the latest 5) before launch. An `EDIT BINDINGS.INI` action opens the runner's `bindings.ini` from SETTINGS. `GAME KBM: OFF (Menu Only)` emits the runner's native `VICTORY_MNK=0` alongside mouse/pad isolation, so the controller plays while the keyboard drives the mod menu. The menu combo is selectable in the MODS tab: **View + R3** (default, no gameplay conflict), **LB + L3**, or **Keyboard Only (Tab / F4)**. VIper updates use the GitLab Releases API (with rollback and a guard against the broken v0.2.7 build).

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
git clone https://github.com/<owner>/game-master-6.git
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
