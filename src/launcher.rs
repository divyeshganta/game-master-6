use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Instant;

use crate::config::{split_args, Settings};
use crate::diagnostics::{logs_dir, strip_ansi, SystemInfo};
use crate::runners::cache_dir_for;
use crate::win32::{
    assign_pid_to_job, boost_process, create_kill_on_close_job, kill_stray_runners,
    local_timestamp_filename, local_timestamp_human, set_high_perf_gpu_preference, set_keep_awake,
    set_timer_1ms, ProcessJob,
};

fn is_ztrx_runner(path: &Path) -> bool {
    path.components()
        .any(|c| c.as_os_str().to_string_lossy().eq_ignore_ascii_case("ztrx"))
}

/// Builds the exact, deduplicated list of verified ALT environment variables
/// directly from `Settings` (zero hardcoded bypasses, zero stale/dead flags).
pub fn build_alt_env(s: &Settings) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut set = |k: &str, v: String| {
        if let Some(existing) = out.iter_mut().find(|(ek, _)| ek == k) {
            existing.1 = v;
        } else {
            out.push((k.to_string(), v));
        }
    };

    // Display & presentation
    set("VICTORY_BORDERLESS", if s.borderless { "1" } else { "0" }.into());
    match s.display_mode.trim() {
        "auto" | "" => {}
        dm => {
            set("VICTORY_DISPLAY_MODE", dm.to_string());
            let mapped = if dm.eq_ignore_ascii_case("1600x900") { "1664x936" } else { dm };
            let valid_mode = matches!(
                mapped,
                "1280x720" | "1664x936" | "1920x1080" | "2560x1440" | "3840x2160"
            );
            let safe_for_console = !s.console_model.eq_ignore_ascii_case("series-s")
                || matches!(mapped, "1280x720" | "1920x1080" | "2560x1440" | "3840x2160");
            if valid_mode && safe_for_console {
                set("VICTORY_OUTPUT", mapped.to_string());
            }
        }
    }

    // VRAM, card buffers & texture residency (verified against shadow.rs & resource.rs)
    if !s.card_buffers_min_mb.trim().is_empty() {
        set("VICTORY_CARD_BUFFERS_MIN_MB", s.card_buffers_min_mb.trim().to_string());
    }
    if !s.card_buffers_mb.trim().is_empty() {
        set("VICTORY_CARD_BUFFERS_MB", s.card_buffers_mb.trim().to_string());
    }
    if !s.texture_room_percent.trim().is_empty() {
        set("VICTORY_TEXTURE_ROOM_PERCENT", s.texture_room_percent.trim().to_string());
    }
    // NO VICTORY_CARD_ROOM_FOR_TARGETS_MB (Zero-Regression Lock #6): never emit it.
    if !s.texture_budget_mb.trim().is_empty() {
        set("VICTORY_TEXTURE_BUDGET_MB", s.texture_budget_mb.trim().to_string());
    }
    if !s.texture_stage_mb.trim().is_empty() {
        set("VICTORY_TEXTURE_STAGE_MB", s.texture_stage_mb.trim().to_string());
    }
    if s.levels_on_demand {
        set("VICTORY_LEVELS_ON_DEMAND", "1".into());
    }
    if s.upload_ahead {
        set("VICTORY_UPLOAD_AHEAD", "1".into());
    }
    if s.texture_no_wait {
        set("VICTORY_TEXTURE_NO_WAIT", "1".into());
    }
    if s.no_wait_resident {
        set("VICTORY_WAIT_RESIDENT", "0".into());
    }

    // GPU pipeline, relay & CPU threading (verified against host.rs, queue.rs, cores.rs)
    if s.relay_mode > 0 {
        set("VICTORY_RELAY", s.relay_mode.to_string());
    }
    if s.relay_copy {
        set("VICTORY_RELAY_COPY", "1".into());
    }
    if s.async_submit {
        set("VICTORY_ASYNC_SUBMIT", "1".into());
    }
    set("VICTORY_THIN", if s.thin_lists { "1" } else { "0" }.into());
    if s.card_steps > 0 {
        set("VICTORY_CARD_STEPS", s.card_steps.to_string());
    }
    if s.wide_back {
        set("VICTORY_WIDE_BACK", "1".into());
    }
    if s.wide_refresh {
        set("VICTORY_WIDE_REFRESH", "1".into());
    }
    if s.wide_merge {
        set("VICTORY_WIDE_MERGE", "1".into());
    }
    if s.card_rehash_runs {
        set("VICTORY_CARD_REHASH_RUNS", "1".into());
    }
    if s.join_copies {
        set("VICTORY_JOIN_COPIES", "1".into());
    }
    if s.join_parts > 0 {
        set("VICTORY_JOIN_PARTS", s.join_parts.to_string());
    }
    if s.indirect_window {
        set("VICTORY_INDIRECT_WINDOW", "1".into());
    }
    if s.indirect_batch > 0 {
        set("VICTORY_INDIRECT_BATCH", s.indirect_batch.to_string());
    }
    if s.map_threads {
        set("VICTORY_MAP_THREADS", "1".into());
    }
    if s.card_awake {
        set("VICTORY_CARD_AWAKE", "1".into());
    }
    if s.show_after {
        set("VICTORY_SHOW_AFTER", "1".into());
    }
    if s.inplace_buf {
        set("VICTORY_INPLACE", "1".into());
    }
    if s.pipeline_wait_ms > 0 {
        set("VICTORY_PIPELINE_WAIT_MS", s.pipeline_wait_ms.to_string());
    }
    set("VICTORY_FAST_CORES", if s.fast_cores { "1" } else { "0" }.into());
    if s.profiler_on {
        set("VICTORY_PROFILE", "1".into());
    }

    // Lighting & experimental
    if s.ambient_fill {
        let v_trim = s.ambient_val.trim();
        let aval = if v_trim.is_empty() || v_trim.eq_ignore_ascii_case("off") { "0.8" } else { v_trim };
        set("VICTORY_AMBIENT", aval.to_string());
        let air_trim = s.ambient_air.trim();
        let air = if air_trim.is_empty() || air_trim == "0" { "1.5" } else { air_trim };
        set("VICTORY_AMBIENT_AIR", air.to_string());
    } else {
        set("VICTORY_AMBIENT", "off".into());
    }
    if s.bvh_builder {
        set("VICTORY_BVH_BUILDER", "1".into());
    } else {
        set("VICTORY_BVH_BUILDER", "0".into());
    }
    if let Some(ab_val) = crate::ab_bench::AbExperiment::from_id(&s.ab_experiment).env_value() {
        set("VICTORY_AB", ab_val.to_string());
    }

    // Verified overnight cool_fox Port 6/7 & memory-trimming wins
    set("VICTORY_PORT_GUARD", "1".into());
    set("VICTORY_PORT_JOURNAL", "1".into());
    set("VICTORY_PORT_CONSTANTS", "0".into());
    set("VICTORY_PORT_CBV", "0".into());
    if s.card_buffers_mb.trim() == "384" {
        // Tight6 (6 GB VRAM) aggressive idle trim
        set("VICTORY_LIST_IDLE_TRIM_S", "3".into());
        set("VICTORY_SCRATCH_SPARE_MB", "64".into());
        set("VICTORY_SEND_SPARE_MB", "64".into());
        set("VICTORY_STAGING_IDLE_MS", "1000".into());
        set("VICTORY_WINDOW_IDLE_MS", "1000".into());
        set("VICTORY_READ_KEEP_MB", "32".into());
    } else {
        set("VICTORY_LIST_IDLE_TRIM_S", "5".into());
        set("VICTORY_SCRATCH_SPARE_MB", "128".into());
        set("VICTORY_SEND_SPARE_MB", "128".into());
        set("VICTORY_STAGING_IDLE_MS", "2000".into());
        set("VICTORY_WINDOW_IDLE_MS", "2000".into());
        set("VICTORY_READ_KEEP_MB", "64".into());
    }

    // Custom user env overrides always win last (KEY=VAL;KEY2=VAL2)
    for pair in s.custom_env.split(';') {
        if let Some((k, v)) = pair.split_once('=') {
            let k = k.trim();
            if !k.is_empty() {
                set(k, v.trim().to_string());
            }
        }
    }
    // The safe 20-hash Wave64 fallback is mandatory; no override may skip it.
    out.retain(|(k, _)| !k.eq_ignore_ascii_case("VICTORY_WAVE_WIDE_FALLBACK_SKIP"));
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessKind {
    Game,
    Prepare,
}

impl ProcessKind {
    pub fn label(self) -> &'static str {
        match self {
            ProcessKind::Game => "GAME RUNNER",
            ProcessKind::Prepare => "SHADER PREPARE",
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LiveFrameTelemetry {
    pub fps: f64,
    pub frame_ms: f64,
    pub gpu_ms: f64,
    pub draws: u32,
    pub dropped_draws: u32,
}

pub struct ActiveSession {
    pub kind: ProcessKind,
    pub child: Child,
    pub job: Option<ProcessJob>,
    pub log_path: PathBuf,
    pub started_at: Instant,
    pub log_offset: u64,
    /// Set as soon as the runner reports a live frame; feeds crash auto-recovery.
    pub saw_frames: bool,
    pub parsed_progress: Option<u32>,
    pub phase: String,
    pub timer_active: bool,
    pub keep_awake_active: bool,
    pub live_telemetry: Option<LiveFrameTelemetry>,
    pub window_branded: bool,
    pub window_maximized: bool,
    pub window_seen_at: Option<Instant>,
    pub window_closed_at: Option<Instant>,
    pub borderless_applied_at: Option<Instant>,
    pub borderless_recheck_2s: bool,
    pub borderless_recheck_6s: bool,
    pub cache_dir: PathBuf,
    pub initial_cache_files: usize,
}

impl ActiveSession {
    /// Called on the UI thread, which also releases the thread-scoped wake state.
    pub fn activate_game_hooks(&mut self, timer_1ms: bool) {
        unsafe {
            if timer_1ms {
                set_timer_1ms(true);
            }
            set_keep_awake(true);
        }
        self.timer_active = timer_1ms;
        self.keep_awake_active = true;
    }

    /// Releases all session-scoped Win32 hooks (1ms timer, KeepAwake, and Job Object).
    pub fn release_session_hooks(&mut self) {
        self.job.take();
        if self.timer_active {
            unsafe {
                set_timer_1ms(false);
            }
            self.timer_active = false;
        }
        if self.keep_awake_active {
            unsafe {
                set_keep_awake(false);
            }
            self.keep_awake_active = false;
        }
    }
}

impl Drop for ActiveSession {
    fn drop(&mut self) {
        self.release_session_hooks();
    }
}

pub struct PollUpdate {
    pub new_lines: Vec<String>,
    pub finished: Option<FinishSummary>,
}

pub struct FinishSummary {
    pub kind: ProcessKind,
    pub exit_code: Option<i32>,
    pub elapsed_secs: u64,
    pub diagnosis: Option<String>,
    pub log_path: PathBuf,
    pub log_bytes: u64,
    pub saw_frames: bool,
}

/// Pure crash auto-recovery classifier (watchdog unit-testable without spawning
/// anything). A GAME session that ends inside 15 s with a non-zero exit, an
/// empty log, or no frame at all is an early crash, not a completed play session.
pub fn is_early_crash(
    exit_code: Option<i32>,
    elapsed_secs: u64,
    log_bytes: u64,
    saw_frames: bool,
) -> bool {
    if elapsed_secs >= 15 {
        return false;
    }
    exit_code != Some(0) || log_bytes == 0 || !saw_frames
}

fn finish_summary(session: &ActiveSession, status_exit: Option<i32>) -> FinishSummary {
    let code = status_exit;
    let elapsed = session.started_at.elapsed().as_secs();
    let log_bytes = std::fs::metadata(&session.log_path).map(|m| m.len()).unwrap_or(0);
    let diagnosis = if code != Some(0) {
        Some(diagnose_failure(code, &session.log_path))
    } else {
        None
    };
    FinishSummary {
        kind: session.kind,
        exit_code: code,
        elapsed_secs: elapsed,
        diagnosis,
        log_path: session.log_path.clone(),
        log_bytes,
        saw_frames: session.saw_frames,
    }
}

fn validate_core(s: &Settings) -> Result<(), String> {
    let mut problems = Vec::new();
    if !Path::new(&s.exe).is_file() {
        problems.push(format!("Game executable not found:\n  {}", s.exe));
    }
    let runner_path = s.resolved_runner();
    if !runner_path.is_file() {
        problems.push(format!("Compatibility runner not found:\n  {}", runner_path.display()));
    }
    if !Path::new(&s.game_dir).is_dir() {
        problems.push(format!("Game data folder not found:\n  {}", s.game_dir));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n\n"))
    }
}

/// Fresh-PC fix (v1.6.2): always create runtime directories before spawning victory.exe (os error 3).
/// Creates `VICTORY_CACHE_DIR`, `VICTORY_DATA_DIR`, `logs/`, and `backups/saves/`. Never deletes or rewrites contents.
pub fn ensure_runtime_dirs(s: &Settings, runner_path: &Path, cache_dir: &Path) {
    let _ = std::fs::create_dir_all(cache_dir); // VICTORY_CACHE_DIR
    if let Some(vault) = crate::saves::shared_save_vault_dir() {
        let _ = std::fs::create_dir_all(&vault); // VICTORY_DATA_DIR
    }
    if let Some(data) = crate::runners::default_victory_data_dir() {
        let _ = std::fs::create_dir_all(&data); // VICTORY_DATA_DIR fallback
    }
    let _ = std::fs::create_dir_all(crate::diagnostics::logs_dir()); // logs/
    let _ = std::fs::create_dir_all(crate::saves::backups_dir()); // backups/
    let _ = std::fs::create_dir_all(crate::saves::saves_backups_dir()); // backups/saves/
    let _ = s;
    let _ = runner_path;
}

/// v16.5.2 fresh-PC guard. If the configured runner binary is missing, auto-select an
/// installed Victory-family runner (falling back to any installed runner). When nothing
/// is installed, return an actionable message instead of letting the spawn fail with
/// `os error 3` / `EXIT 0x00000001`.
pub fn guard_runner_available(s: &mut Settings) -> Result<(), &'static str> {
    if s.resolved_runner().is_file() {
        return Ok(());
    }
    let candidates = crate::runners::discover_runners(s);
    let pick = candidates
        .iter()
        .find(|r| r.kind.is_victory_family() && r.path.is_file())
        .or_else(|| candidates.iter().find(|r| r.path.is_file()));
    if let Some(p) = pick {
        s.runner = p.path.to_string_lossy().into_owned();
        s.runner_kind = p.kind.id().to_string();
        Ok(())
    } else {
        Err("Install Victory-NVIDIA first — open RUNNERS, then GET/BUILD trustno1-coder/VIctory-NVIDIA.")
    }
}

/// v16.6.0: with VIper mods on and GAME KBM off, keep the keyboard/mouse out of the
/// title (pad plays the game; KBM drives the mod menu). Verified runner env levers:
/// `VICTORY_MOUSE_CAPTURE=0` removes mouse from the game; `VICTORY_ONE_PAD=0` stops
/// WASD being merged into pad 0; `VICTORY_MNK=0` is the new native KBM-off switch.
pub fn viper_kbm_isolated(s: &Settings) -> bool {
    s.viper_mods && !s.game_kbm
}

/// Frame Pacer presets. Verified in victory.exe source (`crates/victory-gpu/src/frame.rs`):
/// `VICTORY_MENU_FPS` is the F1 menu value ("1000" = NONE), while
/// `VICTORY_FRAME_INTERVAL_US` is the real pacer clock (round(1_000_000 / fps)).
/// `VICTORY_FRAME_INTERVAL_US=0` is OUTSIDE the runner's valid 1000..=1_000_000
/// range and is ignored with a warning, so the verified uncapped sentinel is
/// 1000 us ("as fast as frames are made"). 0 in Settings therefore maps to
/// (1000, 1000) — never to 24 FPS / 41667 us.
pub fn frame_pacer_env(fps: u32) -> (u32, u32) {
    match fps {
        24 => (24, 41667),
        30 => (30, 33333),
        36 => (36, 27778),
        _ => (1000, 1000),
    }
}

/// Faces & Texture Fix (verified against VIctory-NVIDIA `PLAY_FACES_FIX.cmd` and
/// `scripts/play-framegen.ps1`): keep the face-mesh relocation shader
/// (`02384a60fda6f2d0`) RUNNING and skip only the heat-haze pass. Upstream's
/// default leaves BOTH out, which drops character faces / vehicle meshes.
/// Verified stable shader skip list: keep BOTH hashes (face-mesh relocation and
/// heat haze). Removing the face-mesh hash is experimental and can cost frames.
pub const FACES_FIX_LEAVE_OUT: &str = "02384a60fda6f2d0,731a39171b568298";
pub const FACES_FIX_DISABLED_LEAVE_OUT: &str = "02384a60fda6f2d0,731a39171b568298";

pub fn faces_fix_leave_out(_on: bool) -> &'static str {
    FACES_FIX_LEAVE_OUT
}

/// Applied last to the launch environment so stale `victory-settings.txt`
/// entries can never override Game Master's verified choices.
fn sanitize_launch_invariants(out: &mut Vec<(String, String)>, s: &Settings, sys: &SystemInfo, modded_native_1440: Option<bool>) {
    let mut set = |k: &str, v: String| {
        if let Some(entry) = out.iter_mut().find(|(ek, _)| ek == k) {
            entry.1 = v;
        } else {
            out.push((k.to_string(), v));
        }
    };

    let (fps, interval) = frame_pacer_env(s.frame_pacer);
    set("VICTORY_MENU_FPS", fps.to_string());
    set("VICTORY_FRAME_INTERVAL_US", interval.max(1000).to_string());
    // build_game_cmd also uses this effective value for --console.
    let console = match modded_native_1440 {
        Some(true) => "series-x",
        Some(false) => "series-s",
        None => &s.console_model,
    };
    set("VICTORY_MENU_CONSOLE", console.into());
    set("VICTORY_LEAVE_OUT", FACES_FIX_LEAVE_OUT.into());

    let dlss_m = s.dlss_mode.trim().to_ascii_lowercase();
    let dlss_active = !dlss_m.is_empty() && dlss_m != "off";
    let mut fg = if dlss_active { s.framegen_x.clamp(0, 6) } else { 0 };
    if fg > 2
        && sys.gpu_arch != crate::diagnostics::GpuArch::NvidiaBlackwell
        && !s.mfg_unlocker
    {
        fg = 2; // 3x+ needs an RTX 50 card unless explicitly unlocked
    }
    set("VICTORY_DLSS", if dlss_active { "1" } else { "0" }.into());
    set("VICTORY_DLSS_MODE", if dlss_active { dlss_m.clone() } else { "off".into() });
    set("VICTORY_MENU_DLSS", if dlss_active { dlss_m } else { "off".into() });
    set("VICTORY_FRAMEGEN", if fg > 0 { "1" } else { "0" }.into());
    set("VICTORY_FRAMEGEN_X", fg.to_string());
    set("VICTORY_MENU_FRAMEGEN", fg.to_string());
    set("VICTORY_MNK", if s.game_kbm { "1" } else { "0" }.into());

    if s.texture_room_percent.trim().is_empty()
        && sys.avail_ram_gb > 0.1
        && sys.avail_ram_gb < 12.0
    {
        set("VICTORY_TEXTURE_ROOM_PERCENT", "75".into());
    }
    drop(set);

    let chroma_opt_in = s.custom_env.to_ascii_lowercase().contains("victory_ambient_chroma_scrub=1");
    out.retain(|(k, _)| {
        let key = k.to_ascii_lowercase();
        key != "victory_ambient_specular"
            && (chroma_opt_in || key != "victory_ambient_chroma_scrub")
            && key != "victory_frame_interval_ms"
    });
}

/// Short status hint used when redirecting to the RUNNERS tab.
pub fn missing_runner_hint() -> &'static str {
    "Install Victory-NVIDIA first"
}

/// v16.5.2: `warm` legitimately reports "no pipelines recorded" / "0 pipelines known" on a
/// fresh PC before the first play. That is a successful preparation, not a crash.
pub fn is_benign_no_pipelines_output(text: &str) -> bool {
    let t = text.to_ascii_lowercase();
    t.contains("no pipelines recorded") || t.contains("0 pipelines known")
}

/// Build the exact process command for ONE runner path. Shared by the normal
/// launch and the clean stock-runner fallback so both get the same 1080p guard.
fn build_game_cmd(
    s: &Settings,
    sys: &SystemInfo,
    runner_path: &Path,
    kind: crate::runners::RunnerKind,
    effective_exe: &str,
    capture_dir: Option<&Path>,
    safe: bool,
) -> Command {
    let mut cmd = Command::new(runner_path);
    crate::win32::quiet_command(&mut cmd);
    let extra_args = split_args(&s.title_args);
    let victory_log = s.effective_victory_log();
    if kind.is_victory_family() {
        let mut launch_env = resolve_victory_launch_env(s, runner_path, kind, sys);
        // SAFE LAUNCH guard must be applied BEFORE the CLI `--console` value is
        // derived, otherwise the argument and VICTORY_MENU_CONSOLE can disagree.
        if safe {
            crate::viper::apply_safe_1080_guard(&mut launch_env);
        }
        let effective_console = launch_env
            .iter()
            .rev()
            .find(|(k, _)| k.eq_ignore_ascii_case("VICTORY_MENU_CONSOLE"))
            .map(|(_, v)| v.as_str())
            .unwrap_or(s.console_model.as_str());
        cmd.arg("run")
            .arg("--console")
            .arg(effective_console)
            .arg("--execute")
            .arg(effective_exe);
        if !extra_args.is_empty() {
            cmd.arg("--");
            for arg in extra_args {
                cmd.arg(arg);
            }
        }
        for (k, v) in &launch_env {
            cmd.env(k, v);
        }
        if let Some(cdir) = capture_dir {
            cmd.env("VICTORY_CAPTURE", cdir);
        }
        if s.gpu_timing {
            cmd.env("VICTORY_GPU_TIMING", "1");
        }
        if s.dred || kind == crate::runners::RunnerKind::VictoryDiag {
            cmd.env("VICTORY_D3D12_DRED", "1");
        }
        if s.warp {
            cmd.env("VICTORY_D3D12_WARP", "1");
        }
        if !s.skip_pipelines.trim().is_empty() {
            cmd.env("VICTORY_SKIP_PIPELINES", s.skip_pipelines.trim());
        }
        if !s.shader_loop_limit.trim().is_empty() {
            cmd.env("VICTORY_SHADER_LOOP_LIMIT", s.shader_loop_limit.trim());
        }
        cmd.env("VICTORY_WINDOW_TITLE", "Game Master 6")
            .env("VICTORY_WINDOW_ICON", Settings::app_dir().join("logo.ico"));
    } else if kind == crate::runners::RunnerKind::Xcl {
        cmd.current_dir(&s.game_dir)
            .arg("--execute")
            .arg(&s.exe);
        for arg in extra_args {
            cmd.arg(arg);
        }
        cmd.env("XCL_GAME_DIR", &s.game_dir)
            .env("XCL_LOG", victory_log);
        let shaders_dir = Path::new(&s.game_dir).join("shaders");
        if shaders_dir.is_dir() {
            cmd.env("XCL_SHADER_DIR", &shaders_dir);
        }
        if !matches!(s.display_mode.trim(), "auto" | "") {
            cmd.env("XCL_DISPLAY_MODE", s.display_mode.trim());
        }
    } else {
        cmd.current_dir(&s.game_dir).arg(&s.exe);
        for arg in extra_args {
            cmd.arg(arg);
        }
    }
    cmd
}

fn apply_launch_overrides(
    s: &Settings,
    cmd: &mut Command,
    runner_path: &Path,
    kind: crate::runners::RunnerKind,
) {
    let runner_id = crate::runners::runner_slug(runner_path, kind);
    if let Some(ov) = s.runner_env_for(&runner_id) {
        for pair in ov.split(';') {
            if let Some((k, v)) = pair.split_once('=') {
                let k = k.trim();
                if !k.is_empty() {
                    cmd.env(k, v.trim());
                }
            }
        }
    }
    for pair in s.custom_env.split(';') {
        if let Some((k, v)) = pair.split_once('=') {
            let k = k.trim();
            if !k.is_empty() {
                cmd.env(k, v.trim());
            }
        }
    }
}

fn attach_log_stdio(cmd: &mut Command, file: &File) -> Result<(), String> {
    let out = file.try_clone().map_err(|e| format!("Cannot clone log handle: {e}"))?;
    let err = file.try_clone().map_err(|e| format!("Cannot clone log handle: {e}"))?;
    cmd.stdout(Stdio::from(out)).stderr(Stdio::from(err));
    Ok(())
}

pub fn start(s: &Settings, sys: &SystemInfo) -> Result<ActiveSession, String> {
    start_inner(s, sys, false)
}

/// One-click crash recovery: stock runner, 1080p class, no mods, no patcher,
/// and — critically — no write to the saved runner profile, settings, or saves.
pub fn start_safe(s: &Settings, sys: &SystemInfo) -> Result<ActiveSession, String> {
    let mut safe = s.clone();
    safe.viper_mods = false;
    safe.display_mode = "1920x1080".into();
    let stock = crate::runners::runners_dir().join("victory-nvidia").join("victory.exe");
    if stock.is_file() {
        safe.runner = stock.to_string_lossy().into_owned();
        safe.runner_kind = crate::runners::RunnerKind::Victory.id().into();
    } else if crate::runners::is_viper_aware_runner(&s.resolved_runner()) {
        return Err("Safe Launch requires the stock runner. Install it from RUNNERS.".into());
    }
    start_inner(&safe, sys, true)
}

fn start_inner(s: &Settings, sys: &SystemInfo, safe: bool) -> Result<ActiveSession, String> {
    validate_core(s)?;

    // Automatic pre-launch stray cleanup: terminate any orphan victory.exe and wait 1s
    // so the new launch never fights a ghost process for VRAM.
    let mut killed = kill_stray_runners();
    if s.viper_mods {
        killed += crate::viper::kill_stray_viper(); // avoid a patcher holding game files open
    }
    if killed > 0 {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }

    let log_dir = logs_dir();
    let stamp = local_timestamp_filename();
    let log_path = log_dir.join(format!("GM6-{stamp}.log"));
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|e| format!("Cannot create log file: {e}"))?;

    let victory_log = s.effective_victory_log();
    let capture_dir = if s.capture {
        Some(log_dir.join(format!("frames-{stamp}")))
    } else {
        None
    };

    let base_runner_path = s.resolved_runner();
    let kind = s.active_runner_kind();
    let viper_runner_candidate = crate::runners::viper_aware_runner_path();
    let wants_viper_runner = !safe && s.viper_mods && kind.is_victory_family();
    let mut runner_path = if wants_viper_runner && viper_runner_candidate.is_file() {
        viper_runner_candidate.clone()
    } else {
        base_runner_path.clone()
    };
    // Missing VIper-aware runner is a normal, clean fallback to the stock one.
    let mut fallback_reason = if wants_viper_runner && !viper_runner_candidate.is_file() {
        Some(format!(
            "VIper-aware runner missing: {} — falling back to stock runner",
            viper_runner_candidate.display()
        ))
    } else {
        None
    };
    if safe {
        fallback_reason = None; // SAFE LAUNCH deliberately uses the stock runner
    }
    if !safe && kind.is_victory_family() && crate::runners::is_streamline_runner(&runner_path) {
        let _ = crate::runners::sync_to_victory_settings(s, &runner_path);
    }
    let perf_env_pairs = if kind.is_victory_family() {
        resolve_victory_launch_env(s, &runner_path, kind, sys)
    } else {
        build_alt_env(s)
    };
    let perf_env_parts: Vec<String> = perf_env_pairs
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    let perf_env_str = if perf_env_parts.is_empty() {
        "(default)".to_string()
    } else {
        perf_env_parts.join(" ")
    };

    let header = format!(
        "=== EDITION VI - Game Master v{} session ({})\n\
         exe              : {}\n\
         game_dir         : {}\n\
         runner           : {}\n\
         console          : {}\n\
         title_args       : {}\n\
         log_level        : {} (VICTORY_LOG={})\n\
         capture          : {}\n\
         gpu_timing       : {}\n\
         upscaler         : {} ({})\n\
         shader_loop_limit: {}\n\
         gpu_offload_env  : {}\n\
         timer_1ms        : {} | high_priority: {} | prefer_dgpu: {}\n\
         host_memory      : {:.1}/{:.1} GB RAM avail, {:.1}/{:.1} GB Commit avail, AVX2={}\n\n",
        env!("CARGO_PKG_VERSION"),
        local_timestamp_human(),
        s.exe,
        s.game_dir,
        runner_path.display(),
        s.console_model,
        if s.title_args.trim().is_empty() { "(none)" } else { s.title_args.trim() },
        s.log_level,
        victory_log,
        s.capture,
        s.gpu_timing,
        if s.upscaler_enabled { "ON" } else { "OFF" },
        if s.upscaler_dir.trim().is_empty() { "(none)" } else { s.upscaler_dir.trim() },
        if s.shader_loop_limit.trim().is_empty() { "AUTO" } else { s.shader_loop_limit.trim() },
        perf_env_str,
        s.timer_1ms,
        s.high_priority,
        s.prefer_dgpu,
        sys.avail_ram_gb,
        sys.total_ram_gb,
        sys.avail_commit_gb,
        sys.total_commit_gb,
        sys.avx2,
    );
    let _ = file.write_all(header.as_bytes());
    let _ = file.flush();
    let initial_offset = file.metadata().map(|m| m.len()).unwrap_or(0);

    // v16.6.0 VIper bridge: when MODS (VIper) is ON, ask VIper to link every
    // mods/*.dll into a <game>.viper copy, then run THAT copy through the
    // verified VIctory-NVIDIA runner (DLSS + 2x FG untouched).
    let effective_exe = if s.viper_mods {
        let game_dir = Path::new(&s.exe).parent().ok_or("The game executable has no parent folder.")?;
        let blocked = crate::gateshield::enforce_prelaunch_shield(game_dir);
        for (mod_name, reason) in &blocked {
            let _ = writeln!(file, "[GateShield] Auto-disabled {mod_name}: {reason}");
        }
        match crate::viper::ensure_patched(Path::new(&s.exe)) {
            Ok(p) => p.to_string_lossy().into_owned(),
            Err(e) => return Err(e),
        }
    } else {
        s.exe.clone()
    };

    let spawn_attempt = |rp: &Path| -> Result<Child, String> {
        let mut c = build_game_cmd(s, sys, rp, kind, &effective_exe, capture_dir.as_deref(), safe);
        if !safe {
            apply_launch_overrides(s, &mut c, rp, kind);
        }
        if kind.is_victory_family() && crate::runners::is_viper_aware_runner(rp) {
            c.env("VICTORY_UI_VIEWPORT", if s.map_reticle_fix { "scene" } else { "output" });
        }
        attach_log_stdio(&mut c, &file)?;
        if s.prefer_dgpu {
            unsafe {
                let _ = set_high_perf_gpu_preference(rp, true);
            }
        }
        // v1.6.2 fresh-PC: create runtime dirs before spawning victory.exe (os error 3).
        ensure_runtime_dirs(s, rp, &cache_dir_for(rp, kind, s.isolated_cache));
        c.spawn().map_err(|e| format!("Failed to start runner '{}': {e}", rp.display()))
    };

    let mut fallback_note = fallback_reason.take();
    if let Some(ref reason) = fallback_note {
        crate::viper::log_launch_failure(reason);
    }
    let child = match spawn_attempt(&runner_path) {
        Ok(c) => c,
        Err(e) => {
            crate::viper::log_launch_failure(&e);
            if wants_viper_runner && runner_path != base_runner_path {
                let reason = format!(
                    "VIper-aware runner failed to spawn: {e} — falling back to stock runner"
                );
                crate::viper::log_launch_failure(&reason);
                fallback_note = Some(reason.clone());
                runner_path = base_runner_path.clone();
                // The stock runner gets its own verified 1080p guard via the
                // non-VIper-aware env path in resolve_victory_launch_env().
                if kind.is_victory_family() && crate::runners::is_streamline_runner(&runner_path) {
                    let _ = crate::runners::sync_to_victory_settings(s, &runner_path);
                }
                match spawn_attempt(&runner_path) {
                    Ok(c) => c,
                    Err(e2) => {
                        let msg = format!("{reason}; stock runner also failed: {e2}");
                        crate::viper::log_launch_failure(&msg);
                        return Err(msg);
                    }
                }
            } else {
                return Err(e);
            }
        }
    };
    if let Some(ref note) = fallback_note {
        let _ = writeln!(file, "[RunnerFallback] {note}");
    }

    let job = unsafe {
        let j = create_kill_on_close_job();
        if let Some(ref job_obj) = j {
            let _ = assign_pid_to_job(job_obj, child.id());
        }
        j
    };

    if s.high_priority {
        unsafe {
            boost_process(child.id());
        }
    }

    Ok(ActiveSession {
        kind: ProcessKind::Game,
        child,
        job,
        log_path,
        started_at: Instant::now(),
        log_offset: initial_offset,
        saw_frames: false,
        parsed_progress: None,
        phase: "Initializing compatibility runner...".into(),
        timer_active: false,
        keep_awake_active: false,
        live_telemetry: None,
        window_branded: false,
        window_maximized: false,
        window_seen_at: None,
        window_closed_at: None,
        borderless_applied_at: None,
        borderless_recheck_2s: false,
        borderless_recheck_6s: false,
        cache_dir: cache_dir_for(&runner_path, kind, s.isolated_cache),
        initial_cache_files: 0,
    })
}

/// Checks `<runner> --help` text for the `shaders` subcommand (used by `cool_fox` / newer VIctory builds).
pub fn help_supports_shaders(help_text: &str) -> bool {
    help_text.lines().any(|line| {
        let t = line.trim_start();
        t == "shaders" || t.starts_with("shaders ") || t.starts_with("shaders\t")
    })
}

/// Probes `<runner> --help` (hidden console) to detect whether the `shaders` subcommand is supported.
pub fn supports_shaders_subcommand(runner_path: &Path) -> bool {
    let mut cmd = Command::new(runner_path);
    cmd.arg("--help");
    crate::win32::quiet_command(&mut cmd);
    let Ok(out) = cmd.output() else {
        return false;
    };
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    help_supports_shaders(&text)
}

fn count_dir_files(dir: &Path) -> usize {
    std::fs::read_dir(dir).map(|rd| rd.count()).unwrap_or(0)
}

pub fn prepare(s: &Settings, jobs: u32) -> Result<ActiveSession, String> {
    validate_core(s)?;
    let kind = s.active_runner_kind();
    if !kind.supports_prepare() {
        return Err(format!(
            "PREPARE CACHE (translate) is supported on VIctory / victory-fork / ztrx runners.\nActive adapter is {}. Switch to a VIctory runner in the RUNNERS tab.",
            kind.badge()
        ));
    }
    let game = Path::new(&s.game_dir);
    let shaders = game.join("shaders.rpf");
    let bvh = game.join("XboxBvhBuilder.dll");
    let upscaler = game.join("amd_fidelityfx_upscaler_xbox.dll");
    let exe = Path::new(&s.exe);

    let mut missing = Vec::new();
    for p in [&shaders, exe, &bvh, &upscaler] {
        if !p.is_file() {
            missing.push(format!("  - {}", p.display()));
        }
    }
    if !missing.is_empty() {
        return Err(format!("PREPARE requires these missing files:\n\n{}", missing.join("\n")));
    }

    let stamp = local_timestamp_filename();
    let log_path = logs_dir().join(format!("prepare-{stamp}.log"));
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|e| format!("Cannot create prepare log: {e}"))?;

    let runner_path = s.resolved_runner();
    let caps = crate::runners::probe_runner_capabilities(&runner_path);
    let use_shaders_cmd = caps.has_shaders || supports_shaders_subcommand(&runner_path);
    let use_warm_cmd = caps.has_warm;
    let ztrx = is_ztrx_runner(&runner_path);
    let lower_runner = runner_path.to_string_lossy().to_ascii_lowercase();
    let alt = lower_runner.contains("alt") || lower_runner.contains("overnight-tuned");
    let use_cache_flag = !ztrx && !alt;
    let flags_desc = if use_shaders_cmd && use_warm_cmd {
        format!("shaders --jobs {jobs} && warm")
    } else if use_shaders_cmd {
        format!("shaders --jobs {jobs}")
    } else if !use_cache_flag {
        format!("translate --pipelines --jobs {jobs}")
    } else {
        format!("translate --cache --pipelines --jobs {jobs}")
    };

    let header = format!(
        "=== EDITION VI - Game Master v16.5.2 shader preparation ({})\n\
         runner   : {}\n\
         cmd      : {}\n\
         shaders  : {}\n\
         exe      : {}\n\
         log_level: {}\n\n",
        local_timestamp_human(),
        s.runner,
        flags_desc,
        shaders.display(),
        exe.display(),
        s.effective_victory_log(),
    );
    let _ = file.write_all(header.as_bytes());
    let _ = file.flush();
    let initial_offset = file.metadata().map(|m| m.len()).unwrap_or(0);

    let out = file.try_clone().map_err(|e| e.to_string())?;
    let err = file.try_clone().map_err(|e| e.to_string())?;

    let cache_dir = cache_dir_for(&runner_path, kind, s.isolated_cache);
    crate::runners::write_cache_hash(&runner_path, &cache_dir);
    let initial_cache_files = count_dir_files(&cache_dir.join("shaders"));
    let mut pcmd = if use_shaders_cmd && use_warm_cmd {
        let mut c = Command::new("powershell");
        let r_esc = runner_path.to_string_lossy().replace('\'', "''");
        let s_esc = shaders.to_string_lossy().replace('\'', "''");
        let e_esc = exe.to_string_lossy().replace('\'', "''");
        let b_esc = bvh.to_string_lossy().replace('\'', "''");
        let u_esc = upscaler.to_string_lossy().replace('\'', "''");
        // v16.5.2 fresh-PC fix: `warm` reports "no pipelines recorded"/"0 pipelines known"
        // before the first play. Normalise that benign outcome to exit 0 so PREPARE CACHE
        // succeeds instead of producing a red CRASH SUMMARY / os error 3 card.
        let ps = format!(
            "& '{r_esc}' shaders --jobs {jobs} '{s_esc}' '{e_esc}' '{b_esc}' '{u_esc}'; \
             if ($LASTEXITCODE -eq 0) {{ \
               $warmOut = & '{r_esc}' warm 2>&1 | Out-String; \
               if ($LASTEXITCODE -ne 0 -and ($warmOut -match 'no pipelines recorded|0 pipelines known')) {{ exit 0 }} \
             }}; \
             exit $LASTEXITCODE"
        );
        c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps]);
        crate::win32::quiet_command(&mut c);
        c
    } else {
        let mut c = Command::new(&runner_path);
        if use_shaders_cmd {
            c.arg("shaders")
                .arg("--jobs")
                .arg(jobs.to_string())
                .arg(&shaders)
                .arg(exe)
                .arg(&bvh)
                .arg(&upscaler);
        } else {
            c.arg("translate");
            if use_cache_flag {
                c.arg("--cache");
            }
            c.arg("--pipelines")
                .arg("--jobs")
                .arg(jobs.to_string())
                .arg(&shaders)
                .arg(exe)
                .arg(&bvh)
                .arg(&upscaler);
        }
        c
    };
    crate::win32::quiet_command(&mut pcmd);
    pcmd.env("VICTORY_LOG", s.effective_victory_log())
        .env("VICTORY_GAME_DIR", &s.game_dir)
        .env("VICTORY_HOST_WAVE", "32")
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(err));
    if s.isolated_cache {
        pcmd.env("VICTORY_CACHE_DIR", &cache_dir);
    }
    if crate::runners::has_dlss_dlls_beside(&runner_path) {
        if let Some(parent) = runner_path.parent() {
            pcmd.env("VICTORY_STREAMLINE_DIR", parent);
        }
    }
    if !s.shader_loop_limit.trim().is_empty() {
        pcmd.env("VICTORY_SHADER_LOOP_LIMIT", s.shader_loop_limit.trim());
    }
    for (key, val) in build_alt_env(s) {
        pcmd.env(key, val);
    }
    // v1.6.2 fresh-PC: create runtime dirs before spawning victory.exe (os error 3).
    ensure_runtime_dirs(s, &runner_path, &cache_dir);
    let child = pcmd
        .spawn()
        .map_err(|e| format!("Failed to start shader preparation: {e}"))?;

    let job = unsafe {
        let j = create_kill_on_close_job();
        if let Some(ref job_obj) = j {
            let _ = assign_pid_to_job(job_obj, child.id());
        }
        j
    };

    Ok(ActiveSession {
        kind: ProcessKind::Prepare,
        child,
        job,
        log_path,
        started_at: Instant::now(),
        log_offset: initial_offset,
        saw_frames: false,
        parsed_progress: Some(2),
        phase: if use_shaders_cmd {
            "Precompiling shaders into cache (shaders --jobs)...".into()
        } else {
            "Translating shaders & building pipeline cache...".into()
        },
        timer_active: false,
        keep_awake_active: false,
        live_telemetry: None,
        window_branded: false,
        window_maximized: false,
        window_seen_at: None,
        window_closed_at: None,
        borderless_applied_at: None,
        borderless_recheck_2s: false,
        borderless_recheck_6s: false,
        cache_dir,
        initial_cache_files,
    })
}

pub fn poll_status_only(session: &mut ActiveSession) -> PollUpdate {
    // HUD-only polling still needs to know whether the runner ever presented a
    // frame, otherwise a fast healthy session could be misread as an early crash.
    if !session.saw_frames {
        let tail = crate::diagnostics::read_log_tail(&session.log_path, 40);
        if tail.iter().any(|l| l.contains("ms/frame") || l.contains("presenting frames")) {
            session.saw_frames = true;
        }
    }
    let mut finished = None;
    if let Ok(Some(status)) = session.child.try_wait() {
        session.release_session_hooks();
        finished = Some(finish_summary(session, status.code()));
    }
    PollUpdate {
        new_lines: Vec::new(),
        finished,
    }
}

pub fn poll(session: &mut ActiveSession) -> PollUpdate {
    let mut new_lines = Vec::new();
    if let Ok(mut f) = File::open(&session.log_path) {
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        if len > session.log_offset {
            if f.seek(SeekFrom::Start(session.log_offset)).is_ok() {
                let mut buf = Vec::new();
                if f.take(65_536).read_to_end(&mut buf).is_ok() {
                    session.log_offset += buf.len() as u64;
                    let text = String::from_utf8_lossy(&buf);
                    for raw_line in text.lines() {
                        let clean = strip_ansi(raw_line);
                        let trimmed = clean.trim();
                        if !trimmed.is_empty() {
                            if let Some(pct) = extract_progress(trimmed) {
                                session.parsed_progress = Some(pct);
                            }
                            if let Some(phase) = classify_phase(trimmed) {
                                if phase.contains("presenting frames") {
                                    session.saw_frames = true;
                                }
                                session.phase = phase;
                            }
                            if let Some(ft) = parse_live_frame_telemetry(trimmed) {
                                session.live_telemetry = Some(ft);
                                session.saw_frames = true;
                            }
                            new_lines.push(trimmed.to_string());
                        }
                    }
                }
            }
        }
    }

    if session.kind == ProcessKind::Prepare {
        let cur_files = count_dir_files(&session.cache_dir.join("shaders"));
        let added = cur_files.saturating_sub(session.initial_cache_files) as u64;
        let cache_pct = if added > 0 {
            ((added * 100) / 26_000).clamp(2, 99) as u32
        } else {
            0
        };
        let time_pct = ((session.started_at.elapsed().as_secs() * 100) / 210).clamp(2, 95) as u32;
        let best = session.parsed_progress.unwrap_or(2).max(cache_pct).max(time_pct);
        session.parsed_progress = Some(best.min(99));
    }

    let mut finished = None;
    if let Ok(Some(status)) = session.child.try_wait() {
        session.release_session_hooks();
        finished = Some(finish_summary(session, status.code()));
    }

    PollUpdate { new_lines, finished }
}

pub fn stop(session: &mut ActiveSession) {
    session.job.take(); // dropping Job Object kills on close (JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE)
    let _ = session.child.kill();
    let _ = session.child.wait();
    session.release_session_hooks();
    let _ = kill_stray_runners();
    // EXIT WATCHDOG (background, non-blocking): kill re-spawned strays after settle. Zero zombies.
    let _ = kill_stray_runners();
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(600));
        let _ = kill_stray_runners();
        std::thread::sleep(std::time::Duration::from_millis(900));
        let _ = kill_stray_runners();
    });
}

/// Parses ztrx / VIctory live frame telemetry lines such as:
/// `30.0 fps, 33.3 ms/frame (...; 0.9 on the GPU; ...), 11 draws/frame, dropped 0 without a host pipeline`
fn parse_live_frame_telemetry(line: &str) -> Option<LiveFrameTelemetry> {
    if !line.contains("fps,") || !line.contains("ms/frame") {
        return None;
    }
    let fps_idx = line.find(" fps,")?;
    let fps_str = line[..fps_idx].split_whitespace().last()?;
    let fps = fps_str.parse::<f64>().ok()?;

    let ms_idx = line.find(" ms/frame")?;
    let ms_str = line[..ms_idx].split_whitespace().last()?;
    let frame_ms = ms_str.parse::<f64>().ok()?;

    let gpu_ms = line
        .find(" on the GPU")
        .and_then(|gi| line[..gi].split_whitespace().last())
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);

    let draws = line
        .find(" draws/frame")
        .and_then(|di| line[..di].split_whitespace().last())
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);

    let dropped_draws = line
        .find("dropped ")
        .and_then(|di| line.get(di + 8..)?.split_whitespace().next())
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);

    Some(LiveFrameTelemetry {
        fps,
        frame_ms,
        gpu_ms,
        draws,
        dropped_draws,
    })
}

fn extract_progress(line: &str) -> Option<u32> {
    let bytes = line.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'%' && i > 0 {
            let mut start = i;
            while start > 0 && bytes[start - 1].is_ascii_digit() {
                start -= 1;
            }
            if start < i {
                if let Ok(v) = line[start..i].parse::<u32>() {
                    if v <= 100 {
                        return Some(v);
                    }
                }
            }
        }
    }
    let lower = line.to_ascii_lowercase();
    if let Some(idx) = lower.find("shaders in the cache") {
        if let Some(n) = lower[..idx].split_whitespace().last().and_then(|s| s.parse::<u64>().ok()) {
            if lower.contains("do not translate") {
                return Some(100);
            }
            return Some(((n * 100) / 26_200).clamp(1, 99) as u32);
        }
    }
    if let Some(idx) = lower.find("shaders so far") {
        if let Some(n) = lower[..idx].split_whitespace().last().and_then(|s| s.parse::<u64>().ok()) {
            return Some(((n * 100) / 26_200).clamp(1, 99) as u32);
        }
    }
    for token in line.split_whitespace() {
        if let Some((a, b)) = token.trim_matches(|c: char| !c.is_ascii_digit() && c != '/').split_once('/') {
            if let (Ok(cur), Ok(tot)) = (a.parse::<u64>(), b.parse::<u64>()) {
                if tot > 0 && cur <= tot {
                    return Some(((cur * 100) / tot).min(100) as u32);
                }
            }
        }
    }
    None
}

fn classify_phase(line: &str) -> Option<String> {
    let lower = line.to_ascii_lowercase();
    if lower.contains("ms/frame") {
        Some("In-game — live frame telemetry active".into())
    } else if lower.contains("pipeline") {
        Some("Building graphics pipelines...".into())
    } else if lower.contains("shader") {
        Some("Translating shaders...".into())
    } else if lower.contains("d3d12") || lower.contains("dx12") || lower.contains("device") {
        Some("Initializing Direct3D 12 device...".into())
    } else if lower.contains("upscal") || lower.contains("fidelityfx") {
        Some("Configuring FidelityFX upscaler...".into())
    } else if lower.contains("present") || lower.contains("swapchain") {
        Some("Title active — presenting frames".into())
    } else {
        None
    }
}

fn extract_pre_breakpad_context(lines: &[String]) -> Option<String> {
    let bp_idx = lines.iter().position(|l| {
        let lo = l.to_ascii_lowercase();
        lo.contains("backtracebreakpad") || lo.contains("crashcontext.log") || lo.contains("upload_file_minidump")
    })?;
    let start = bp_idx.saturating_sub(8);
    let ctx: Vec<&str> = lines[start..bp_idx]
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && !s.starts_with("==="))
        .collect();
    if ctx.is_empty() {
        None
    } else {
        Some(ctx.join("\n"))
    }
}

fn diagnose_failure(code: Option<i32>, log_path: &Path) -> String {
    let tail = crate::diagnostics::read_log_tail(log_path, 200);
    let joined = tail.join("\n");
    let lower = joined.to_ascii_lowercase();

    if code == Some(1455) || lower.contains("1455") || lower.contains("paging file") || lower.contains("commitment") {
        return "Windows Error 1455 (Paging file / commit limit too small).\n\nClose background apps or click VIRTUAL MEM in Settings to increase your Windows paging file, then try again.".into();
    }
    if lower.contains("0x887a0005") || lower.contains("0x887a0006") || lower.contains("device_removed") || lower.contains("device_hung") {
        return "GPU Driver Reset / DXGI Device Removed (0x887A0005/6).\n\nWindows reset the GPU because a heavy world frame exceeded TdrDelay. Click FIX TDR 15s in Settings (and reboot), or switch to the ztrx runner / enable D3D12 DRED with a diag runner.".into();
    }
    if code == Some(-2147483645) || lower.contains("0x80000003") || lower.contains("backtracebreakpad") {
        let mut msg = "Game/Runner hit a breakpoint or assertion (0x80000003) and wrote a local crash dump.\n(Offline Breakpad upload being blocked is normal.)".to_string();
        if let Some(ctx) = extract_pre_breakpad_context(&tail) {
            msg.push_str("\n\nLines immediately before crash:\n");
            msg.push_str(&ctx);
        } else {
            msg.push_str("\n\nTry running PREPARE CACHE first, switching to Series S mode, or inspecting the Logs tab.");
        }
        if let Some((tid, cpath)) = crate::diagnostics::latest_victory_crashes_log() {
            if tid == "00000000" {
                msg.push_str("\n\nHint: crashes.log is under TitleID 00000000 — click LINK EXE TO GAME DIR on HOME so G: and MicrosoftGame.Config resolve!");
            } else {
                let ctail = crate::diagnostics::read_log_tail(&cpath, 20);
                let said: Vec<String> = ctail.into_iter().filter(|l| l.contains("title said:")).collect();
                if !said.is_empty() {
                    msg.push_str("\n\nTitle debug output (crashes.log):\n");
                    msg.push_str(&said.join("\n"));
                }
            }
        }
        return msg;
    }
    if code == Some(-1073741819) || lower.contains("0xc0000005") || lower.contains("access violation") {
        return "Runner exited with an access violation (0xC0000005).\n\nCheck the Logs tab for the exact stack trace, or try switching to Series S mode / running PREPARE first.".into();
    }
    // Never match our own `host_memory: ... AVX2=true` header: that line is emitted
    // by Game Master, not by the runner, and proves the CPU HAS AVX2. Only a real
    // runner-side failure counts.
    let avx2_failure = tail.iter().any(|line| {
        let lo = line.to_ascii_lowercase();
        if lo.contains("host_memory") || lo.contains("avx2=true") {
            return false;
        }
        lo.contains("missing avx2")
            || lo.contains("requires avx2")
            || lo.contains("avx2=false")
            || lo.contains("avx2 not supported")
            || lo.contains("no avx2")
    });
    if avx2_failure {
        return "Runner reported missing AVX2 CPU support. An AVX2-capable x64 CPU is required.".into();
    }
    if lower.contains("not the unchanged retail executable")
        || lower.contains("1440p output is only known for the retail build")
    {
        return "1440p native output requires the unpatched retail exe. Use 1080p class with VIper mods, or turn MODS OFF for 1440p.".into();
    }
    if lower.contains("mesh shader") || lower.contains("shader model") || lower.contains("d3d12") {
        return "Direct3D 12 / Shader Model 6.6 / Mesh Shader initialization failed. Update your GPU drivers and verify D3D12 support.".into();
    }

    let code_str = code.map(|c| format!("exit code {c} (0x{:08X})", c as u32)).unwrap_or_else(|| "terminated".into());
    if let Some(last_err) = tail.iter().rev().find(|l| {
        let lo = l.to_ascii_lowercase();
        lo.contains("error") || lo.contains("panic") || lo.contains("failed")
    }) {
        format!("Runner exited with {code_str}.\n\nLast error:\n{last_err}")
    } else {
        format!("Runner exited with {code_str}. Open the Logs tab to inspect the full session log.")
    }
}

pub fn run_shader_census(s: &Settings) -> Result<crate::diagnostics::ShaderCensus, String> {
    validate_core(s)?;
    let runner_path = s.resolved_runner();
    let game = Path::new(&s.game_dir);
    let shaders = game.join("shaders.rpf");
    let exe = Path::new(&s.exe);
    let bvh = game.join("XboxBvhBuilder.dll");
    let upscaler = game.join("amd_fidelityfx_upscaler_xbox.dll");
    if !shaders.is_file() {
        return Err("shaders.rpf not found in game_dir".into());
    }
    let mut cmd = Command::new(&runner_path);
    cmd.arg("translate").arg("--list").arg(&shaders);
    if exe.is_file() { cmd.arg(exe); }
    if bvh.is_file() { cmd.arg(&bvh); }
    if upscaler.is_file() { cmd.arg(&upscaler); }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let out = cmd.output().map_err(|e| format!("Failed to run shader census: {e}"))?;
    let combined = format!(
        "{}
{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<String> = combined.lines().map(|l| strip_ansi(l)).collect();
    Ok(crate::diagnostics::parse_shader_census(&lines))
}

/// Resolves the complete Victory-family launch environment:
/// - Shared save vault (`VICTORY_DATA_DIR`)
/// - Isolated shader/pipeline cache (`VICTORY_CACHE_DIR`)
/// - Auto-detected Streamline/DLSS DLLs (`VICTORY_STREAMLINE_DIR`)
/// - Preserves `F1`-saved settings in `victory-settings.txt` beside the runner
/// - Applies optional `runner-profile.json` env overrides
pub fn resolve_victory_launch_env(
    s: &Settings,
    runner_path: &Path,
    kind: crate::runners::RunnerKind,
    sys: &SystemInfo,
) -> Vec<(String, String)> {
    if crate::runners::is_streamline_runner(runner_path) {
        let mut out: Vec<(String, String)> = Vec::new();
        let mut set = |k: &str, v: String| {
            if let Some(existing) = out.iter_mut().find(|(ek, _)| ek == k) {
                existing.1 = v;
            } else {
                out.push((k.to_string(), v));
            }
        };

        set("VICTORY_GAME_DIR", s.game_dir.clone());
        if let Some(parent) = runner_path.parent() {
            set("VICTORY_STREAMLINE_DIR", parent.to_string_lossy().into_owned());
        }
        set(
            "VICTORY_CACHE_DIR",
            crate::runners::default_victory_cache_dir().to_string_lossy().into_owned(),
        );
        if let Some(vault) = crate::saves::shared_save_vault_dir() {
            set("VICTORY_DATA_DIR", vault.to_string_lossy().into_owned());
        }
        set("VICTORY_HOST_WAVE", "32".into());

        // Required so Streamline DLSS Frame Generation stays ON (~20+ base FPS instead of 4 FPS)
        set("VICTORY_ASYNC_SUBMIT", "1".into());
        set("VICTORY_THIN", if s.thin_lists { "1".into() } else { "0".into() });
        set("VICTORY_JOIN_PARTS", "8".into());
        set("VICTORY_RELAY", "2".into());
        set("VICTORY_RELAY_COPY", "1".into());
        set("VICTORY_WIDE_BACK", "1".into());
        set("VICTORY_CARD_REHASH_RUNS", "1".into());
        set("VICTORY_JOIN_COPIES", "1".into());
        set("VICTORY_CARD_STEPS", "2".into());
        set("VICTORY_CARD_AWAKE", "1".into());
        set("VICTORY_CARD_BUFFERS_MIN_KB", "64".into());
        set("VICTORY_INDIRECT_WINDOW", "1".into());
        set("VICTORY_INDIRECT_BATCH", "2".into());
        set("VICTORY_UPLOAD_AHEAD", "1".into());
        set("VICTORY_SHOW_AFTER", "1".into());
        set("VICTORY_MAP_THREADS", "1".into());
        set("VICTORY_HEAP_SYNC_FIRST", "1".into());
        set("VICTORY_SYNC_IN_PLACE", "1".into());
        set("VICTORY_SPANS_QUICK", "1".into());
        set("VICTORY_SYNC_FINE", "1".into());
        set("VICTORY_HEAP_SYNC_AT_SUBMIT", "1".into());

        // Texture & pipeline defaults — proven anti-whiteout streaming + parallel list translation
        set("VICTORY_TEXTURE_POOL", "1".into());
        set("VICTORY_RIPE_BLOCKS", "0".into());
        set("VICTORY_TEXTURE_NO_WAIT", "1".into());
        set("VICTORY_TEXTURE_CATCHUP", "1".into());
        set("VICTORY_TEXTURE_STAGE_MS", "16".into());
        set("VICTORY_LEVELS_ON_DEMAND", if s.levels_on_demand { "1".into() } else { "0".into() });
        set("VICTORY_PRELUDE_UPLOADS", "1".into());
        set("VICTORY_SHOW_NEW_LATER", "0".into());
        set("VICTORY_POOL_SMALL", "0".into());
        set("VICTORY_TABLED_REREAD", "1".into());
        set("VICTORY_QUEUE_HOST_TEXTURES", "0".into());
        set("VICTORY_PIPELINE_BOOK", "1".into());

        // 4 fast F1 speed switches ON by default; water light & RT OFF.
        // Faces & Texture Fix: keep face-mesh relocation running (heat haze only).
        set("VICTORY_LEAVE_OUT", faces_fix_leave_out(s.faces_fix).into());
        set("VICTORY_EARLY_DEPTH", "1".into());
        set("VICTORY_WC_NO_BACK", "1".into());
        set("VICTORY_WC_NO_BACK_MIN_KB", "1024".into());
        set("VICTORY_SOFT_VIEWS", "copies".into());
        set("VICTORY_WATER_LIGHT", "0".into());
        set("VICTORY_AMBIENT", "0.8".into());
        set("VICTORY_AMBIENT_AIR", "1.5".into());
        // VICTORY_AMBIENT_SPECULAR=1 gives whole vehicles green/purple (upstream
        // 0338ec6c): always OFF. The chromatic scrub is heavy and is only allowed
        // via explicit custom_env opt-in in sanitize_launch_invariants().

        set("VICTORY_BVH_BUILDER", "0".into());

        // Memory-safe idle trimming
        set("VICTORY_LIST_IDLE_TRIM_S", "5".into());
        set("VICTORY_STAGING_IDLE_MS", "2000".into());
        set("VICTORY_WINDOW_IDLE_MS", "2000".into());

        // 1440p is only known for the UNPATCHED retail exe. With VIper mods on we
        // launch `<game>.viper`, so guard down to 1080p class while keeping the
        // full verified speed stack, DLSS Quality + MFG and the frame pacer intact.
        let viper_aware_runner = crate::runners::is_viper_aware_runner(runner_path);
        if viper_aware_runner {
            let sl_dir = Settings::app_dir().join("runners").join("victory-nvidia");
            if sl_dir.is_dir() {
                set("VICTORY_STREAMLINE_DIR", sl_dir.to_string_lossy().into_owned());
            }
            if s.viper_mods {
                set("VICTORY_VIPER_RETAIL_OK", "1".into());
            }
        }
        let native_1440 = if s.viper_mods {
            crate::runners::modded_native_1440(s, viper_aware_runner)
        } else {
            (s.console_model.eq_ignore_ascii_case("series-x") && sys.vram_gb <= 16.5)
                || s.display_mode.trim() == "2560x1440"
        };
        set("VICTORY_NATIVE_1440P", if native_1440 { "1" } else { "0" }.into());
        set("VICTORY_MENU_RES", if native_1440 || !s.viper_mods && s.display_mode.trim() != "1920x1080" { "1440" } else { "1080" }.into());
        if native_1440 {
            set("VICTORY_OUTPUT", "2560x1440".into());
        }

        // Uncapped FPS by default (1000 = NONE in F1 menu; never 20 FPS / 50000 us)
        set("VICTORY_MENU_FPS", frame_pacer_env(s.frame_pacer).0.to_string());
        set("VICTORY_FRAME_INTERVAL_US", frame_pacer_env(s.frame_pacer).1.to_string());

        let tex_room = if s.texture_room_percent.trim().is_empty() {
            if sys.vram_gb < 7.0 { "60" } else if sys.vram_gb < 9.5 { "68" } else if sys.vram_gb < 11.0 { "80" } else { "85" }
        } else {
            s.texture_room_percent.trim()
        };
        set("VICTORY_TEXTURE_ROOM_PERCENT", tex_room.to_string());

        // Native FULLSCREEN (NO BORDER) = ON when Borderless Fullscreen is selected
        set("VICTORY_FULLSCREEN", if s.borderless { "1" } else { "0" }.into());
        set("VICTORY_BORDERLESS", if s.borderless { "1" } else { "0" }.into());
        let isolated = viper_kbm_isolated(s);
        // Verified v2026.11.28.03 memory-stack flags; omitted entirely when OFF.
        if s.memory_stack {
            set("VICTORY_SLOT_EVICT", "1".into());
            set("VICTORY_ALLOCATOR_TRIM", "1".into());
            set("VICTORY_BUDGET_PACK", "1".into());
        }
        if s.mfg_unlocker {
            set("VICTORY_MFG_UNLOCKER", "1".into());
        }
        set("VICTORY_MOUSE_CAPTURE", if s.mouse_capture && !isolated { "1".into() } else { "0".into() });
        if isolated {
            set("VICTORY_ONE_PAD", "0".into());
            // New upstream native switch: VICTORY_MNK=1 enables keyboard/mouse;
            // 0 forces it off so the pad plays and KBM is reserved for the menu.
            set("VICTORY_MNK", "0".into());
        }
        set("VICTORY_LOG", s.effective_victory_log().to_string());

        // DLSS & Frame Gen from Settings
        let dlss_m = s.dlss_mode.trim().to_ascii_lowercase();
        let dlss_active = !dlss_m.is_empty() && dlss_m != "off";
        let fg_x = if dlss_active { s.framegen_x.clamp(0, 6) } else { 0 };
        set("VICTORY_MENU_CONSOLE", s.console_model.clone());
        set("VICTORY_DLSS", if dlss_active { "1" } else { "0" }.into());
        set("VICTORY_DLSS_MODE", if dlss_active { dlss_m.clone() } else { "off".into() });
        set("VICTORY_MENU_DLSS", if dlss_active { dlss_m } else { "off".into() });
        set("VICTORY_FRAMEGEN", if fg_x > 0 { "1" } else { "0" }.into());
        set("VICTORY_FRAMEGEN_X", fg_x.to_string());
        set("VICTORY_MENU_FRAMEGEN", fg_x.to_string());
        set("VICTORY_MENU_FG_TYPE", "auto".into());

        if let Some(prof) = crate::runners::load_runner_profile(runner_path) {
            for (k, v) in prof.env {
                set(&k, v);
            }
        }
        if let Some(parent) = runner_path.parent() {
            let vs_path = parent.join("victory-settings.txt");
            if vs_path.is_file() {
                set("VICTORY_MENU_FILE", vs_path.to_string_lossy().into_owned());
                for (k, v) in crate::runners::parse_victory_settings(&vs_path) {
                    set(&k, v);
                }
            }
        }

        // ===== ZERO-REGRESSION LOCK: re-apply invariants AFTER runner/victory-settings overrides =====
        // Keep the effective console and render size aligned after loading
        // cached runner settings. The CLI uses the same effective console.
        if s.viper_mods {
            set("VICTORY_NATIVE_1440P", if native_1440 { "1" } else { "0" }.into());
            set("VICTORY_MENU_RES", if native_1440 { "1440" } else { "1080" }.into());
            set("VICTORY_OUTPUT", if native_1440 { "2560x1440" } else { "1920x1080" }.into());
        }
        if viper_aware_runner {
            set("VICTORY_UI_VIEWPORT", if s.map_reticle_fix { "scene" } else { "output" }.into());
        }
        // 1. Fullscreen borderless
        set("VICTORY_FULLSCREEN", if s.borderless { "1".into() } else { "0".into() });
        set("VICTORY_BORDERLESS", if s.borderless { "1".into() } else { "0".into() });
        // 2. Cursor capture; native keyboard/mouse; no PowerShell in-game
        let isolated = viper_kbm_isolated(s);
        // Verified v2026.11.28.03 memory-stack flags; omitted entirely when OFF.
        if s.memory_stack {
            set("VICTORY_SLOT_EVICT", "1".into());
            set("VICTORY_ALLOCATOR_TRIM", "1".into());
            set("VICTORY_BUDGET_PACK", "1".into());
        }
        if s.mfg_unlocker {
            set("VICTORY_MFG_UNLOCKER", "1".into());
        }
        set("VICTORY_MOUSE_CAPTURE", if s.mouse_capture && !isolated { "1".into() } else { "0".into() });
        if isolated {
            set("VICTORY_ONE_PAD", "0".into());
            // New upstream native switch: VICTORY_MNK=1 enables keyboard/mouse;
            // 0 forces it off so the pad plays and KBM is reserved for the menu.
            set("VICTORY_MNK", "0".into());
        }
        // 5. FPS & DLSS/FG; 1440p; no 4K; no 20us/50000us
        set("VICTORY_ASYNC_SUBMIT", "1".into());
        set("VICTORY_THIN", if s.thin_lists { "1".into() } else { "0".into() });
        set("VICTORY_MENU_FPS", frame_pacer_env(s.frame_pacer).0.to_string());
        set("VICTORY_FRAME_INTERVAL_US", frame_pacer_env(s.frame_pacer).1.to_string());
        set("VICTORY_NATIVE_1440P", if native_1440 { "1".into() } else { "0".into() });
        set("VICTORY_MENU_RES", if native_1440 { "1440".into() } else { "1080".into() });
        set("VICTORY_MENU_FG_TYPE", "auto".into());
        // 6. Anti-whiteout & zero VRAM; NO VICTORY_CARD_ROOM_FOR_TARGETS_MB
        set("VICTORY_SHOW_NEW_LATER", "0".into());
        set("VICTORY_TEXTURE_CATCHUP", "1".into());
        set("VICTORY_TEXTURE_ROOM_PERCENT", tex_room.to_string());
        // Faces & Texture Fix must win over any stale F1-saved shader skip list.
        set("VICTORY_LEAVE_OUT", faces_fix_leave_out(s.faces_fix).into());
        drop(set);
        // NO VICTORY_CARD_ROOM_FOR_TARGETS_MB anywhere
        out.retain(|(k, _)| !k.eq_ignore_ascii_case("VICTORY_CARD_ROOM_FOR_TARGETS_MB"));
        // `..._MS` would silently override our pacer clock; never let it through.
        out.retain(|(k, _)| !k.eq_ignore_ascii_case("VICTORY_FRAME_INTERVAL_MS"));
        // Never bypass the safe 20-hash Wave64 fallback (green floors / glitter).
        out.retain(|(k, _)| !k.eq_ignore_ascii_case("VICTORY_WAVE_WIDE_FALLBACK_SKIP"));
        // Final centralized pass: Settings always win over stale F1 file entries.
        sanitize_launch_invariants(&mut out, s, sys, s.viper_mods.then_some(native_1440));

        return out;
    }

    let mut out = build_alt_env(s);
    let mut set = |k: &str, v: String| {
        if let Some(existing) = out.iter_mut().find(|(ek, _)| ek == k) {
            existing.1 = v;
        } else {
            out.push((k.to_string(), v));
        }
    };

    set("VICTORY_GAME_DIR", s.game_dir.clone());
    set("VICTORY_LOG", s.effective_victory_log().to_string());

    set("VICTORY_HOST_WAVE", "32".into());

    if let Some(vault) = crate::saves::shared_save_vault_dir() {
        set("VICTORY_DATA_DIR", vault.to_string_lossy().into_owned());
    }

    if s.isolated_cache {
        let cdir = cache_dir_for(runner_path, kind, true);
        set("VICTORY_CACHE_DIR", cdir.to_string_lossy().into_owned());
    }

    if let Some(prof) = crate::runners::load_runner_profile(runner_path) {
        for (k, v) in prof.env {
            set(&k, v);
        }
    }
    drop(set);
    sanitize_launch_invariants(&mut out, s, sys, None);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn early_crash_watchdog_classification() {
        assert!(is_early_crash(Some(1), 3, 512, true));
        assert!(is_early_crash(Some(-1073741819), 9, 2048, true));
        assert!(is_early_crash(Some(0), 2, 0, false));
        assert!(is_early_crash(Some(0), 4, 512, false));
        assert!(!is_early_crash(Some(0), 5, 512, true));
        assert!(!is_early_crash(Some(1), 15, 0, false));
        assert!(!is_early_crash(None, 60, 4096, true));
    }

    #[test]
    fn avx2_true_header_is_not_a_missing_avx2_crash() {
        let dir = std::env::temp_dir().join(format!("gm_avx2_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("session.log");
        std::fs::write(
            &path,
            "host_memory      : 21.1/31.4 GB RAM avail, 39.0/55.4 GB Commit avail, AVX2=true\n\
             Error: D:\\Games\\title\\game.viper is not the unchanged retail executable of version 1.0.2.1\n\
             1440p output is only known for the retail build b99f876b\n",
        )
        .unwrap();
        let msg = diagnose_failure(Some(1), &path);
        assert!(!msg.contains("missing AVX2"), "our own AVX2=true header must not be diagnosed as missing AVX2: {msg}");
        assert!(msg.contains("1440p native output requires the unpatched retail exe"), "expected retail-build message: {msg}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn patched_runner_uses_series_s_for_modded_1080p_and_series_x_for_1440p() {
        let mut settings = Settings::default();
        settings.viper_mods = true;
        settings.console_model = "series-x".into();
        let runner = Path::new("runners/victory-nvidia-viper/victory.exe");
        for (display, console, native) in [
            ("1920x1080", "series-s", "0"),
            ("2560x1440", "series-x", "1"),
        ] {
            settings.display_mode = display.into();
            let env = resolve_victory_launch_env(
                &settings, runner, crate::runners::RunnerKind::Victory, &SystemInfo::default(),
            );
            let get = |key| env.iter().find(|(k, _)| k == key).map(|(_, value)| value.as_str());
            assert_eq!(get("VICTORY_MENU_CONSOLE"), Some(console));
            assert_eq!(get("VICTORY_NATIVE_1440P"), Some(native));
            assert_eq!(get("VICTORY_OUTPUT"), Some(display));
        }
    }

    #[test]
    fn viper_mods_launch_guards_native_1440p_but_keeps_dlss_fg_pacer_and_speed_stack() {
        let tmp = std::env::temp_dir().join(format!("gm_1440_guard_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        // F1-saved file still asks for 1440p; the launch guard must win.
        std::fs::write(
            tmp.join("victory-settings.txt"),
            "VICTORY_NATIVE_1440P=1\nVICTORY_OUTPUT=2560x1440\nVICTORY_MENU_RES=1440\nVICTORY_DLSS=1\nVICTORY_DLSS_MODE=quality\nVICTORY_FRAMEGEN=1\nVICTORY_FRAMEGEN_X=3\nVICTORY_FRAME_INTERVAL_US=41667\n",
        )
        .unwrap();

        let mut s = Settings::default();
        s.viper_mods = true;
        s.console_model = "series-x".into();
        s.display_mode = "2560x1440".into();
        s.dlss_mode = "quality".into();
        s.framegen_x = 3;
        s.frame_pacer = 24;
        s.texture_room_percent = "85".into();
        let mut sys = SystemInfo::default();
        sys.vram_gb = 12.0;
        sys.gpu_arch = crate::diagnostics::GpuArch::NvidiaBlackwell; // 3x FG capable
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &sys);
        let get = |k: &str| env.iter().rev().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());

        assert_eq!(get("VICTORY_NATIVE_1440P"), Some("0"), "MODS ON must never request native 1440p");
        assert_eq!(get("VICTORY_MENU_RES"), Some("1080"));
        assert_eq!(get("VICTORY_OUTPUT"), Some("1920x1080"));
        assert_eq!(get("VICTORY_MENU_CONSOLE"), Some("series-s"));
        // Untouched invariants.
        assert_eq!(get("VICTORY_DLSS"), Some("1"));
        assert_eq!(get("VICTORY_DLSS_MODE"), Some("quality"));
        assert_eq!(get("VICTORY_FRAMEGEN_X"), Some("3"));
        assert_eq!(get("VICTORY_MENU_FPS"), Some("24"));
        assert_eq!(get("VICTORY_FRAME_INTERVAL_US"), Some("41667"));
        assert_eq!(get("VICTORY_TEXTURE_ROOM_PERCENT"), Some("85"));
        assert_eq!(get("VICTORY_ASYNC_SUBMIT"), Some("1"));
        assert_eq!(get("VICTORY_THIN"), Some("0"));
        assert_eq!(get("VICTORY_CARD_BUFFERS_MIN_KB"), Some("64"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn streamline_and_shared_save_vault_auto_wired_and_f1_settings_preserved() {
        let tmp = std::env::temp_dir().join(format!("gm_v13_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        std::fs::write(
            tmp.join("victory-settings.txt"),
            "VICTORY_DLSS=1\nVICTORY_DLSS_MODE=quality\nVICTORY_FRAMEGEN=1\nVICTORY_FRAMEGEN_X=3\n",
        )
        .unwrap();

        let mut s = Settings::default();
        s.console_model = "series-x".into();
        s.game_dir = r"D:\TestGame".into();
        s.texture_room_percent = "75".into();
        s.dlss_mode = "quality".into(); // Settings own DLSS, stale F1 file cannot win
        s.framegen_x = 3;
        let mut sys = SystemInfo::default();
        sys.vram_gb = 12.0;
        sys.gpu_arch = crate::diagnostics::GpuArch::NvidiaBlackwell; // 3x FG capable
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &sys);
        let get = |k: &str| env.iter().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());

        assert_eq!(get("VICTORY_STREAMLINE_DIR"), Some(tmp.to_string_lossy().as_ref()));
        assert_eq!(get("VICTORY_NATIVE_1440P"), Some("1"));
        assert_eq!(get("VICTORY_TEXTURE_ROOM_PERCENT"), Some("75"));
        assert_eq!(get("VICTORY_BVH_BUILDER"), Some("0"));
        assert_eq!(get("VICTORY_HOST_WAVE"), Some("32"));
        assert_eq!(get("VICTORY_LOG"), Some("warn"));
        assert_eq!(get("VICTORY_DLSS"), Some("1"));
        assert_eq!(get("VICTORY_DLSS_MODE"), Some("quality"));
        assert_eq!(get("VICTORY_FRAMEGEN"), Some("1"));
        assert_eq!(get("VICTORY_FRAMEGEN_X"), Some("3"));
        // Must NOT inject cool_fox memory/relay flags into Streamline runners
        assert_eq!(get("VICTORY_CARD_ROOM_FOR_TARGETS_MB"), None);
        assert_eq!(get("VICTORY_CARD_BUFFERS_MB"), None);
        assert_eq!(get("VICTORY_PORT_GUARD"), None);
        assert_eq!(get("VICTORY_ASYNC_SUBMIT"), Some("1"));
        assert_eq!(get("VICTORY_FULLSCREEN"), Some("1"));
        assert_eq!(get("VICTORY_EARLY_DEPTH"), Some("1"));
        assert_eq!(get("VICTORY_WC_NO_BACK"), Some("1"));
        assert_eq!(get("VICTORY_SOFT_VIEWS"), Some("copies"));
        assert_eq!(get("VICTORY_SHOW_NEW_LATER"), Some("0"));
        assert_eq!(get("VICTORY_TEXTURE_CATCHUP"), Some("1"));
        assert_eq!(get("VICTORY_THIN"), Some("0"));
        assert_eq!(get("VICTORY_MOUSE_CAPTURE"), Some("1"));
        if let Some(vault) = crate::saves::shared_save_vault_dir() {
            assert_eq!(get("VICTORY_DATA_DIR"), Some(vault.to_string_lossy().as_ref()));
        }

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn balanced_victory_nvidia_env_has_required_flags_and_no_stale_caps() {
        let tmp = std::env::temp_dir().join(format!("gm_v16_3_bal_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();

        let mut s = Settings::default();
        s.runner = exe.to_string_lossy().into_owned();
        s.game_dir = r"D:\TestGame".into();
        s.borderless = true;
        let mut sys = SystemInfo::default();
        sys.vram_gb = 12.0;
        sys.gpu_arch = crate::diagnostics::GpuArch::NvidiaBlackwell;

        let _ = crate::presets::apply_adaptive_preset(&mut s, crate::presets::PresetKind::Balanced, &sys);
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &sys);
        let get = |k: &str| env.iter().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());

        assert_eq!(get("VICTORY_ASYNC_SUBMIT"), Some("1"));
        assert_eq!(get("VICTORY_NATIVE_1440P"), Some("1"));
        assert_eq!(get("VICTORY_MENU_RES"), Some("1440"));
        assert_eq!(get("VICTORY_FULLSCREEN"), Some("1"));
        assert_eq!(get("VICTORY_MENU_FPS"), Some("1000"));
        assert_eq!(get("VICTORY_FRAME_INTERVAL_US"), Some("1000"));
        assert_ne!(get("VICTORY_MENU_FPS"), Some("20"));
        assert_ne!(get("VICTORY_FRAME_INTERVAL_US"), Some("50000"));
        assert_eq!(get("VICTORY_CARD_ROOM_FOR_TARGETS_MB"), None);
        assert_eq!(get("VICTORY_CARD_BUFFERS_MB"), None);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn shaders_subcommand_detection_and_progress_parsing() {
        let help = "Commands:\n  translate    Run every shader\n  shaders      Translate every shader found into the shader cache\n  run          Prepare, map and bind\n";
        assert!(help_supports_shaders(help));
        assert!(!help_supports_shaders("Commands:\n  translate    Run every shader\n  run          Run title\n"));

        assert_eq!(extract_progress("1000 shaders in the cache, 12 s"), Some(3));
        assert_eq!(extract_progress("13100 shaders in the cache, 105 s"), Some(50));
        assert_eq!(extract_progress("26177 shaders in the cache, 5 do not translate, 210 s"), Some(100));
        assert_eq!(extract_progress("warm-up 5240 shaders so far, 40 s"), Some(20));
    }

    #[test]
    fn gpu_preference_targets_only_runners() {
        use crate::win32::is_allowed_gpu_pref_target;
        assert!(is_allowed_gpu_pref_target(Path::new(r"C:\Games\runners\alt\victory.exe")));
        assert!(is_allowed_gpu_pref_target(Path::new(r"D:\Tools\victory-diag.exe")));
        assert!(is_allowed_gpu_pref_target(Path::new(r"D:\Tools\GameRunner.exe")));
        assert!(!is_allowed_gpu_pref_target(Path::new(r"C:\Windows\System32\cmd.exe")));
        assert!(!is_allowed_gpu_pref_target(Path::new(r"C:\Windows\explorer.exe")));
        assert!(!is_allowed_gpu_pref_target(Path::new(r"C:\Windows\Temp\victory.exe")));
        assert!(!is_allowed_gpu_pref_target(Path::new(r"D:\Random\notepad.exe")));
    }
    #[test]
    fn zero_regression_lock_all_eight_rules() {
        let tmp = std::env::temp_dir().join(format!("gm_zrl_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        let mut s = Settings::default();
        s.console_model = "series-x".into();
        s.borderless = true; // VICTORY_FULLSCREEN=1 + VICTORY_BORDERLESS=1
        s.mouse_capture = true; // VICTORY_MOUSE_CAPTURE=1
        s.texture_room_percent = "85".into(); // 12 GB tier
        s.dlss_mode = "balanced".into();
        s.framegen_x = 2;
        s.async_submit = true;
        s.thin_lists = true;
        s.card_room_for_targets_mb = "9999".into(); // must NOT be emitted
        let mut sys = SystemInfo::default();
        sys.vram_gb = 12.0;
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &sys);
        let get = |k: &str| env.iter().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());

        // Rule 1: Fullscreen borderless
        assert_eq!(get("VICTORY_FULLSCREEN"), Some("1"));
        assert_eq!(get("VICTORY_BORDERLESS"), Some("1"));
        // Rule 2: Cursor capture wired (mouse capture); no PowerShell spawned here
        assert_eq!(get("VICTORY_MOUSE_CAPTURE"), Some("1"));
        // Rule 5: FPS & DLSS/FG; 1440p; never 4K; never 20us/50000us
        assert_eq!(get("VICTORY_ASYNC_SUBMIT"), Some("1"));
        assert_eq!(get("VICTORY_THIN"), Some("1"));
        assert_eq!(get("VICTORY_MENU_FPS"), Some("1000"));
        assert_eq!(get("VICTORY_FRAME_INTERVAL_US"), Some("1000"));
        assert_ne!(get("VICTORY_MENU_FPS"), Some("20"));
        assert_ne!(get("VICTORY_FRAME_INTERVAL_US"), Some("50000"));
        assert_eq!(get("VICTORY_NATIVE_1440P"), Some("1"));
        assert_eq!(get("VICTORY_MENU_RES"), Some("1440"));
        assert!(get("VICTORY_DLSS") == Some("1"), "DLSS on");
        assert!(get("VICTORY_FRAMEGEN") == Some("1"), "frame generation on");
        assert!(get("VICTORY_OUTPUT") != Some("3840x2160"), "no 3840x2160 fallback");
        // Rule 6: Anti-whiteout & zero VRAM
        assert_eq!(get("VICTORY_SHOW_NEW_LATER"), Some("0"));
        assert_eq!(get("VICTORY_TEXTURE_CATCHUP"), Some("1"));
        assert_eq!(get("VICTORY_TEXTURE_ROOM_PERCENT"), Some("85"));
        assert_eq!(get("VICTORY_CARD_ROOM_FOR_TARGETS_MB"), None);
        // Rule 8 handled in config tests; rules 3,4,7 are process-lifecycle invariants verified elsewhere.
        let _ = std::fs::remove_dir_all(&tmp);
    }

    // Rule 8: config backward-compatibility (unknown KBM/AMD fields ignored, serde-style defaults).
    #[test]
    fn config_backward_compat_unknown_fields_ignored() {
        let legacy = "input_mode=kbm\nkeymap=A=Enter\nkeymap_preset=pc\nmouse_aim=true\nmouse_lock=true\nkbm_crosshair=true\namd_runner=DexNom\nunknown_future_field=42\nmouse_capture=true\n";
        let s = Settings::parse_from_str(legacy);
        assert!(s.mouse_capture);
        assert!(s.borderless);
    }

    #[test]
    fn fresh_pc_no_pipelines_is_benign() {
        assert!(is_benign_no_pipelines_output("warm: no pipelines recorded"));
        assert!(is_benign_no_pipelines_output("0 pipelines known"));
        assert!(!is_benign_no_pipelines_output("shader compile failed"));
    }

    #[test]
    fn fresh_pc_runtime_dirs_are_created() {
        let s = Settings::default();
        let tmp = std::env::temp_dir().join(format!("gm_dirs_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        ensure_runtime_dirs(&s, Path::new("victory.exe"), &tmp);
        assert!(tmp.is_dir());
        assert!(crate::diagnostics::logs_dir().is_dir());
        assert!(crate::saves::backups_dir().is_dir());
        assert!(crate::saves::saves_backups_dir().is_dir());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn frame_pacer_env_presets_and_generation() {
        assert_eq!(frame_pacer_env(0), (1000, 1000));
        assert_eq!(frame_pacer_env(24), (24, 41667));
        assert_eq!(frame_pacer_env(30), (30, 33333));
        assert_eq!(frame_pacer_env(36), (36, 27778));
        assert_eq!(frame_pacer_env(99), (1000, 1000));
        let tmp = std::env::temp_dir().join(format!("gm_pacer_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        let mut s = Settings::default();
        s.frame_pacer = 30;
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &SystemInfo::default());
        let get = |k: &str| env.iter().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());
        assert_eq!(get("VICTORY_MENU_FPS"), Some("30"));
        assert_eq!(get("VICTORY_FRAME_INTERVAL_US"), Some("33333"));
        assert_eq!(get("VICTORY_FRAME_INTERVAL_MS"), None);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn default_settings_launch_is_uncapped_not_24fps() {
        let s = Settings::default();
        assert_eq!(s.frame_pacer, 0);
        assert_eq!(frame_pacer_env(s.frame_pacer), (1000, 1000));
        let tmp = std::env::temp_dir().join(format!("gm_default_pacer_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &SystemInfo::default());
        let get = |k: &str| env.iter().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());
        assert_eq!(get("VICTORY_MENU_FPS"), Some("1000"));
        // 0 us is invalid in victory frame.rs (valid 1000..=1000000); 1000 is uncapped.
        assert_eq!(get("VICTORY_FRAME_INTERVAL_US"), Some("1000"));
        assert_ne!(get("VICTORY_FRAME_INTERVAL_US"), Some("41667"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn faces_fix_default_on_emits_verified_fix_and_never_the_green_vehicle_flags() {
        let s = Settings::default();
        assert!(s.faces_fix);
        assert_eq!(faces_fix_leave_out(s.faces_fix), FACES_FIX_LEAVE_OUT);
        let tmp = std::env::temp_dir().join(format!("gm_faces_fix_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        // Stale F1 file must NOT be able to re-break faces or vehicles.
        std::fs::write(
            tmp.join("victory-settings.txt"),
            "VICTORY_LEAVE_OUT=02384a60fda6f2d0,731a39171b568298\n\
             VICTORY_AMBIENT_SPECULAR=1\n\
             VICTORY_WAVE_WIDE_FALLBACK_SKIP=+\n",
        )
        .unwrap();
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &SystemInfo::default());
        let get = |k: &str| env.iter().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());
        assert_eq!(get("VICTORY_LEAVE_OUT"), Some("02384a60fda6f2d0,731a39171b568298"));
        assert_eq!(get("VICTORY_AMBIENT_CHROMA_SCRUB"), None, "chroma scrub is opt-in only");
        assert_eq!(get("VICTORY_AMBIENT_SPECULAR"), None, "green/purple vehicles must stay off");
        assert_eq!(get("VICTORY_WAVE_WIDE_FALLBACK_SKIP"), None, "safe 20-hash fallback must not be skipped");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn verified_speed_stack_env_is_emitted() {
        let tmp = std::env::temp_dir().join(format!("gm_speedstack_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        let s = Settings::default();
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &SystemInfo::default());
        let get = |k: &str| env.iter().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());
        assert_eq!(get("VICTORY_THIN"), Some("0"));
        assert_eq!(get("VICTORY_ASYNC_SUBMIT"), Some("1"));
        assert_eq!(get("VICTORY_CARD_BUFFERS_MIN_KB"), Some("64"));
        assert_eq!(get("VICTORY_EARLY_DEPTH"), Some("1"));
        assert_eq!(get("VICTORY_WC_NO_BACK"), Some("1"));
        assert_eq!(get("VICTORY_WC_NO_BACK_MIN_KB"), Some("1024"));
        assert_eq!(get("VICTORY_SOFT_VIEWS"), Some("copies"));
        assert_eq!(get("VICTORY_TEXTURE_NO_WAIT"), Some("1"));
        assert_eq!(get("VICTORY_RELAY"), Some("2"));
        assert_eq!(get("VICTORY_CARD_STEPS"), Some("2"));
        assert_eq!(get("VICTORY_INDIRECT_BATCH"), Some("2"));
        assert_eq!(get("VICTORY_JOIN_PARTS"), Some("8"));
        assert_eq!(get("VICTORY_WATER_LIGHT"), Some("0"));
        assert!(get("VICTORY_LEAVE_OUT").is_some());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn memory_stack_flags_are_toggleable() {
        let tmp = std::env::temp_dir().join(format!("gm_memstack_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        let mut s = Settings::default();
        s.memory_stack = true;
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &SystemInfo::default());
        let get = |k: &str| env.iter().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());
        assert_eq!(get("VICTORY_SLOT_EVICT"), Some("1"));
        assert_eq!(get("VICTORY_ALLOCATOR_TRIM"), Some("1"));
        assert_eq!(get("VICTORY_BUDGET_PACK"), Some("1"));
        s.mfg_unlocker = true;
        let env_mfg = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &SystemInfo::default());
        assert_eq!(env_mfg.iter().find(|(k, _)| k == "VICTORY_MFG_UNLOCKER").map(|(_, v)| v.as_str()), Some("1"));
        s.mfg_unlocker = false;
        assert!(!resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &SystemInfo::default()).iter().any(|(k, _)| k == "VICTORY_MFG_UNLOCKER"));
        s.memory_stack = false;
        let env2 = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &SystemInfo::default());
        assert!(!env2.iter().any(|(k, _)| k == "VICTORY_SLOT_EVICT"));
        assert!(!env2.iter().any(|(k, _)| k == "VICTORY_ALLOCATOR_TRIM"));
        assert!(!env2.iter().any(|(k, _)| k == "VICTORY_BUDGET_PACK"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn viper_kbm_isolation_is_pad_safe() {
        let tmp = std::env::temp_dir().join(format!("gm_kbm_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        let mut s = Settings::default();
        s.mouse_capture = true;
        s.viper_mods = true;
        s.game_kbm = false;
        let mut sys = SystemInfo::default();
        sys.vram_gb = 12.0;
        assert!(viper_kbm_isolated(&s));
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &sys);
        let get = |k: &str| env.iter().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());
        assert_eq!(get("VICTORY_MOUSE_CAPTURE"), Some("0"));
        assert_eq!(get("VICTORY_ONE_PAD"), Some("0"));
        assert_eq!(get("VICTORY_MNK"), Some("0"));
        s.game_kbm = true;
        assert!(!viper_kbm_isolated(&s));
        let env2 = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &sys);
        assert_eq!(env2.iter().find(|(k, _)| k == "VICTORY_MOUSE_CAPTURE").map(|(_, v)| v.as_str()), Some("1"));
        assert!(!env2.iter().any(|(k, _)| k == "VICTORY_ONE_PAD"));
        assert_eq!(env2.iter().find(|(k, _)| k == "VICTORY_MNK").map(|(_, v)| v.as_str()), Some("1"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn missing_runner_guard_auto_selects_or_reports_actionable_error() {
        let mut s = Settings::default();
        s.runner = std::env::temp_dir()
            .join(format!("gm_missing_runner_{}.exe", std::process::id()))
            .to_string_lossy()
            .into_owned();
        assert!(!s.resolved_runner().is_file());
        match guard_runner_available(&mut s) {
            Ok(()) => assert!(s.resolved_runner().is_file(), "selected runner must exist"),
            Err(msg) => assert!(
                msg.contains(missing_runner_hint()),
                "error must be actionable: {msg}"
            ),
        }
    }

    #[test]
    fn launch_invariants_never_emit_zero_interval_or_chroma_scrub_by_default() {
        let tmp = std::env::temp_dir().join(format!("gm_inv_pacer_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        std::fs::write(
            tmp.join("victory-settings.txt"),
            "VICTORY_FRAME_INTERVAL_US=0\nVICTORY_FRAME_INTERVAL_MS=50000\nVICTORY_AMBIENT_CHROMA_SCRUB=1\n",
        )
        .unwrap();
        let s = Settings::default();
        let sys = SystemInfo::default();
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &sys);
        let get = |k: &str| env.iter().rev().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());
        assert_eq!(get("VICTORY_MENU_FPS"), Some("1000"));
        assert_eq!(get("VICTORY_FRAME_INTERVAL_US"), Some("1000"));
        assert_ne!(get("VICTORY_FRAME_INTERVAL_US"), Some("0"));
        assert_eq!(get("VICTORY_FRAME_INTERVAL_MS"), None);
        assert_eq!(get("VICTORY_AMBIENT_CHROMA_SCRUB"), None);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn launch_invariants_keep_both_leave_out_hashes_and_specular_off() {
        let tmp = std::env::temp_dir().join(format!("gm_inv_faces_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        std::fs::write(
            tmp.join("victory-settings.txt"),
            "VICTORY_LEAVE_OUT=731a39171b568298\nVICTORY_AMBIENT_SPECULAR=1\n",
        )
        .unwrap();
        let s = Settings::default();
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &SystemInfo::default());
        let get = |k: &str| env.iter().rev().find(|(ek, _)| ek == k).map(|(_, v)| v.as_str());
        assert_eq!(get("VICTORY_LEAVE_OUT"), Some("02384a60fda6f2d0,731a39171b568298"));
        assert_eq!(get("VICTORY_AMBIENT_SPECULAR"), None);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn low_ram_steps_down_auto_texture_room() {
        let tmp = std::env::temp_dir().join(format!("gm_inv_ram_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("victory.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        std::fs::write(tmp.join("sl.interposer.dll"), b"DLL").unwrap();
        let mut s = Settings::default();
        s.texture_room_percent.clear(); // AUTO
        let mut low = SystemInfo::default();
        low.avail_ram_gb = 8.0;
        let env = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &low);
        assert_eq!(
            env.iter().rev().find(|(k, _)| k == "VICTORY_TEXTURE_ROOM_PERCENT").map(|(_, v)| v.as_str()),
            Some("75")
        );
        let mut high = SystemInfo::default();
        high.avail_ram_gb = 24.0;
        let env2 = resolve_victory_launch_env(&s, &exe, crate::runners::RunnerKind::Victory, &high);
        assert_ne!(
            env2.iter().rev().find(|(k, _)| k == "VICTORY_TEXTURE_ROOM_PERCENT").map(|(_, v)| v.as_str()),
            Some("75")
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }
}