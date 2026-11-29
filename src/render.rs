use std::ffi::{c_int, c_void};

use crate::config::{Settings, APP_VERSION};
use crate::diagnostics::{summarize_gpu_timings, AssetAudit, LogEntry, ShaderCensus, SlowShader, SystemInfo};
use crate::portwatch::PortWatchSnapshot;
use crate::runners::{runners_dir, DiscoveredRunner};
use crate::monitor::ProcessStats;
use crate::saves::ModItem;
use crate::telemetry::{best_session, LogComparison, RunnerBenchSummary, SessionRecord};
use crate::launcher::ActiveSession;
use crate::win32::*;

// Pro 90/8/2 Dark Palette (RGB -> Win32 BGR COLORREF)
pub const COL_BG_LEFT: DWORD = rgb(13, 15, 20);       // #0D0F14 canvas
pub const COL_BG_RIGHT: DWORD = rgb(13, 15, 20);      // #0D0F14 canvas
pub const COL_SIDEBAR: DWORD = rgb(16, 19, 26);       // #10131A sidebar
pub const COL_PANEL: DWORD = rgb(20, 24, 33);         // #141821 cards
pub const COL_PANEL_ALT: DWORD = rgb(24, 28, 39);     // #181C27 elevated rows
pub const COL_PANEL_HOVER: DWORD = rgb(28, 33, 46);   // #1C212E hover
pub const COL_BORDER: DWORD = rgb(35, 41, 56);        // #232938 subtle 1px border
pub const COL_BORDER_HI: DWORD = rgb(54, 63, 86);     // #363F56 active hover border

pub const COL_PINK: DWORD = rgb(244, 63, 122);        // Single brand accent (Launch CTA & active nav)
pub const COL_ORANGE: DWORD = rgb(234, 138, 52);
pub const COL_CYAN: DWORD = rgb(56, 189, 248);
pub const COL_CYAN_BG: DWORD = rgb(19, 36, 52);
pub const COL_EMERALD: DWORD = rgb(52, 211, 153);
pub const COL_EMERALD_BG: DWORD = rgb(18, 42, 36);
pub const COL_AMBER: DWORD = rgb(251, 191, 36);
pub const NON_NVIDIA_BANNER_H: c_int = 30;
const COL_AMBER_BG: DWORD = rgb(46, 37, 18);
pub const COL_CORAL: DWORD = rgb(248, 113, 113);
pub const COL_CORAL_BG: DWORD = rgb(50, 22, 26);

pub const COL_WHITE: DWORD = rgb(248, 250, 252);
pub const COL_TEXT: DWORD = rgb(226, 232, 240);
pub const COL_MUTED: DWORD = rgb(148, 163, 184);
pub const COL_DIM: DWORD = rgb(100, 116, 139);

pub const COL_HERO_L: DWORD = rgb(20, 24, 33);
pub const COL_HERO_R: DWORD = rgb(26, 30, 42);
pub const COL_DOCK: DWORD = rgb(16, 19, 26);

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    None,
    Nav(usize),
    Prepare,
    LaunchOrStop,
    Rescan,
    OpenGameDir,
    OpenAppDir,
    OpenLogsDir,
    OpenCurrentLog,
    ExportReport,
    OpenSettingsFile,
    ResetDefaults,
    ToggleUpscaler,
    ToggleGpuTiming,
    ToggleCapture,
    ToggleStartMaximized,
    ToggleZeroOverhead,
    TogglePreferDgpu,
    ToggleHighPriority,
    ToggleDred,
    ToggleIsolatedCache,
    ToggleWarp,
    ToggleOfflineMode,
    OpenVirtualMem,
    FixTdrDelay,
    LinkExeToGameDir,
    ViewLogsQuick,
    TuneQuick,
    RunnersQuick,
    SelectRunner(usize),
    CycleRunnerKind,
    RescanRunners,
    OpenRunnersDir,
    OpenCacheDir,
    ClearActiveCache,
    SyncPortWatch,
    OpenTrackersFile,
    OpenPortWatchRepo(usize),
    BuildPortWatchRepo(usize),
    BackupSaves,
    OpenBackupsDir,
    ApplyPreset(usize),
    ApplyPresetAuto,
    DiagSub(usize),
    SettingsSub(usize),
    ExportSaves,
    ImportSaves,
    SetConsole(bool),
    SetLogLevel(usize),
    SetShaderLimit(usize),
    BrowseExe,
    BrowseGameDir,
    BrowseRunner,
    BrowseUpscalerDir,
    ClearUpscalerDir,
    SelectLog(usize),
    RollbackRunner(usize),
    UpdateRunner(usize),
    FetchNvidiaSdks(usize),
    DeleteRunner(usize),
    ShowShortcuts,
    CloseShortcuts,
    CycleDlssMode,
    CycleFrameGen,
    CycleFrameGenQuick,
    TogglePlayResolution,
    ToggleMapReticleFix,
    ToggleSkipShader(usize),
    ClearSkipShaders,
    ExportAiBundle,
    OpenSessionsCsv,
    CycleTheme,
    CleanOldLogs,
    CycleCardBuffers,
    ToggleCardRehash,
    ToggleJoinCopies,
    ToggleTimer1ms,
    CleanJunkRunners,
    SeedIsolatedCache,
    KillStrayRunners,
    AutoEnhance,
    RumblePad(u32),
    SetLogFilter(usize),
    CopyTail,
    ToggleConsoleQuick,
    ToggleHudOverlay,
    CycleHudMode,
    CycleAbExperiment,
    SafeBootRollback,
    ToggleAutoBackup,
    ToggleAutoBackupBeforeUpdate,
    RestoreLatestSave,
    RestoreSnapshot(usize),
    OpenSnapshotFolder,
    OpenModsDir,
    CreateDesktopShortcut,
    CycleHudCorner,
    EditCustomEnv,
    EditTitleArgs,
    ExportCacheZip,
    ToggleMod(usize),
    CaptureScreenshot,
    CycleRelayMode,
    ToggleWideBack,
    CyclePipelineWait,
    CycleFramePacer,
    ToggleBvhBuilder,
    ToggleMouseCapture,
    RunShaderCensus,
    ToggleAsyncSubmit,
    ToggleQueue2,
    ToggleIndirectWindow,
    ToggleTextureNoWait,
    ToggleMergePasses,
    ResetV11Perf,
    ToggleDisplay1080p,
    ToggleWideRefresh,
    ToggleWideMerge,
    ToggleInplaceBuf,
    ToggleProfiler,
    ToggleAmbientFill,
    ToggleHoistClamps,
    ToggleFastCores,
    ToggleNoWaitResident,
    CycleHomeRunner,
    ImportRunner,
    CycleDisplayMode,
    ToggleBorderless,
    ToggleThinLists,
    CycleQueue2Landing,
    CycleTextureRoom,
    ToggleAdvSection(usize),
    PastePath(usize),
    BenchmarkRun,
    ToggleCompareLogs,
    DismissCrash,
    DismissWarning,
    PinBaseline,
    RollbackBaseline,
    PromoteBaseline,
    CycleAdvFilter,
    ApplyDoctorFix,
    CopyBenchmarkMd,
    KillRamHog(usize),
    BuildCustomRepo,
    ExportPresetJson,
    ImportPresetJson,
    OpenReleasesPage,
    OneClickAutoSetup,
    ToggleViper,
    ToggleGameKbm,
    ViperPanelOpen,
    ViperPanelBack,
    ViperCheckUpdate,
    ViperInstallUpdate,
    ViperRollback,
    ViperRepatch,
    ViperToggleMod(usize),
    ViperOpenModsDir,
    PadBridgeToggle,
    MenuComboToggle,
    DriveComboToggle,
    QuickComboToggle,
    MemoryStackToggle,
    MfgUnlockerToggle,
    CyclePadMenuCombo,
    ToggleAutoBackupMods,
    EditBindings,
    ModsSubTab(usize),
    CycleProMenuKey,
    GateShieldRescan,
    GateShieldRemoveMod(usize),
    SuiteToggle(usize),
    ImportProMenu,
    SuitePagePrev,
    SuitePageNext,
    /// Crash auto-recovery: one-click SAFE LAUNCH on the stock runner at 1080p.
    SafeLaunch,
    DismissRecovery,
}

pub const SHADER_PRESETS: [&str; 6] = ["AUTO", "64", "128", "256", "512", "1024"];
pub const LOG_LEVELS: [&str; 4] = ["info", "warn", "diagnostics", "trace"];
pub const TUNING_SCROLL_STEP: usize = 32;

/// Benchmark Leaderboard only: aborted / crashed-in-the-first-seconds sessions
/// (<10 s) are noise, not a benchmark. Shared by paint and the unit test.
pub fn leaderboard_sessions(sessions: &[SessionRecord]) -> Vec<SessionRecord> {
    sessions
        .iter()
        .filter(|s| s.duration_secs >= 10)
        .cloned()
        .collect()
}

pub fn tuning_max_scroll(client_h: c_int) -> usize {
    let r_bottom = client_h - 152;
    let view_h = (r_bottom - 166).max(300);
    // 5 sections (~1100px total when expanded); allow smooth scrolling across all sections
    1180i32.saturating_sub(view_h).max(0) as usize
}

/// Short badge for the active compatibility runner, used in status text.
pub fn runner_badge(settings: &Settings) -> &'static str {
    let r = settings.resolved_runner().to_string_lossy().to_ascii_lowercase();
    if r.contains("alt") {
        "ALT"
    } else if r.contains("ztrx") {
        "ZTRX"
    } else if r.contains("diag") {
        "DIAG"
    } else {
        "VICTORY"
    }
}

pub struct Fonts {
    pub hero: HGDIOBJ,
    pub title: HGDIOBJ,
    pub heading: HGDIOBJ,
    pub card: HGDIOBJ,
    pub body: HGDIOBJ,
    pub body_bold: HGDIOBJ,
    pub small: HGDIOBJ,
    pub small_bold: HGDIOBJ,
    pub mono: HGDIOBJ,
}

impl Fonts {
    pub unsafe fn load(dir: &std::path::Path) -> Self {
        let oswald_path = wide(&dir.join("Oswald.ttf").to_string_lossy());
        let inter_path = wide(&dir.join("Inter.ttf").to_string_lossy());
        AddFontResourceExW(oswald_path.as_ptr(), FR_PRIVATE, std::ptr::null_mut());
        AddFontResourceExW(inter_path.as_ptr(), FR_PRIVATE, std::ptr::null_mut());

        Self {
            hero: make_font("Oswald", 46, 700, true),
            title: make_font("Oswald", 32, 700, true),
            heading: make_font("Oswald", 24, 700, false),
            card: make_font("Oswald", 20, 700, false),
            body: make_font("Inter", 16, 400, false),
            body_bold: make_font("Inter", 16, 600, false),
            small: make_font("Inter", 13, 400, false),
            small_bold: make_font("Inter", 13, 700, false),
            mono: make_font("Consolas", 14, 400, false),
        }
    }

    pub unsafe fn destroy(&self) {
        DeleteObject(self.hero);
        DeleteObject(self.title);
        DeleteObject(self.heading);
        DeleteObject(self.card);
        DeleteObject(self.body);
        DeleteObject(self.body_bold);
        DeleteObject(self.small);
        DeleteObject(self.small_bold);
        DeleteObject(self.mono);
    }
}

unsafe fn make_font(face: &str, height: c_int, weight: c_int, italic: bool) -> HGDIOBJ {
    let w = wide(face);
    let qual = if height >= 30 { ANTIALIASED_QUALITY } else { CLEARTYPE_QUALITY };
    CreateFontW(
        -height,
        0,
        0,
        0,
        weight,
        if italic { 1 } else { 0 },
        0,
        0,
        DEFAULT_CHARSET,
        0,
        0,
        qual,
        0,
        w.as_ptr(),
    )
}

pub struct LogoSurface {
    pub dc: HDC,
    pub bmp: HBITMAP,
    pub old: HGDIOBJ,
    pub w: i32,
    pub h: i32,
    pub has_alpha: bool,
}

impl LogoSurface {
    pub unsafe fn load(hdc_ref: HDC, path: &std::path::Path) -> Option<Self> {
        const LOGO: &[u8] = include_bytes!("../assets/logo.bmp");
        let custom = std::fs::read(path).ok();
        let data = custom.as_deref().unwrap_or(LOGO);
        if data.len() < 54 || &data[0..2] != b"BM" {
            return None;
        }
        let offset = u32::from_le_bytes(data[10..14].try_into().ok()?) as usize;
        let w = i32::from_le_bytes(data[18..22].try_into().ok()?);
        let h_raw = i32::from_le_bytes(data[22..26].try_into().ok()?);
        let bpp = u16::from_le_bytes(data[28..30].try_into().ok()?);
        let h = h_raw.abs();
        if w <= 0 || h <= 0 || (bpp != 32 && bpp != 24) {
            return None;
        }

        let mut bmi = BITMAPINFO::default();
        bmi.bmi_header.bi_size = std::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
        bmi.bmi_header.bi_width = w;
        bmi.bmi_header.bi_height = h_raw;
        bmi.bmi_header.bi_planes = 1;
        bmi.bmi_header.bi_bit_count = 32;
        bmi.bmi_header.bi_compression = 0;

        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let dc = CreateCompatibleDC(hdc_ref);
        let bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, std::ptr::null_mut(), 0);
        if bmp.is_null() || bits_ptr.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bmp);
        let dst = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, (w * h * 4) as usize);

        let mut has_alpha = false;
        if bpp == 32 && offset + dst.len() <= data.len() {
            dst.copy_from_slice(&data[offset..offset + dst.len()]);
            // Check if alpha channel contains transparency
            for px in dst.chunks_exact(4) {
                if px[3] < 250 {
                    has_alpha = true;
                    break;
                }
            }
            if !has_alpha {
                // Force opaque alpha if 32-bit BMP had zeroed alpha bytes
                for px in dst.chunks_exact_mut(4) {
                    px[3] = 255;
                }
            }
        } else if bpp == 24 {
            let row_stride = ((w * 3 + 3) & !3) as usize;
            for y in 0..h as usize {
                let src_row = offset + y * row_stride;
                let dst_row = y * (w as usize) * 4;
                if src_row + (w as usize) * 3 <= data.len() {
                    for x in 0..w as usize {
                        dst[dst_row + x * 4] = data[src_row + x * 3];
                        dst[dst_row + x * 4 + 1] = data[src_row + x * 3 + 1];
                        dst[dst_row + x * 4 + 2] = data[src_row + x * 3 + 2];
                        dst[dst_row + x * 4 + 3] = 255;
                    }
                }
            }
        }

        Some(Self { dc, bmp, old, w, h, has_alpha })
    }

    pub unsafe fn draw(&self, hdc: HDC, r: RECT, opacity: u8) {
        SetStretchBltMode(hdc, HALFTONE);
        SetBrushOrgEx(hdc, 0, 0, std::ptr::null_mut());
        let bf = BLENDFUNCTION {
            blend_op: AC_SRC_OVER,
            blend_flags: 0,
            source_constant_alpha: opacity,
            alpha_format: if self.has_alpha { AC_SRC_ALPHA } else { 0 },
        };
        AlphaBlend(
            hdc,
            r.left,
            r.top,
            r.width(),
            r.height(),
            self.dc,
            0,
            0,
            self.w,
            self.h,
            bf,
        );
    }

    pub unsafe fn destroy(&self) {
        SelectObject(self.dc, self.old);
        DeleteObject(self.bmp);
        DeleteDC(self.dc);
    }
}

pub struct RenderContext<'a> {
    pub settings: &'a Settings,
    pub sys: &'a SystemInfo,
    pub audit: &'a AssetAudit,
    pub pending_launch: bool,
    pub session: Option<&'a ActiveSession>,
    pub view: usize,
    pub hover: Target,
    pub status_text: &'a str,
    pub status_kind: StatusKind,
    pub data_label: &'a str,
    pub file_count_label: &'a str,
    pub anim_tick: u32,
    pub toast: Option<&'a str>,
    pub recent_logs: &'a [LogEntry],
    pub selected_log: usize,
    pub log_lines: &'a [String],
    pub log_scroll: usize,
    pub fonts: &'a Fonts,
    pub logo: Option<&'a LogoSurface>,
    pub runners: &'a [DiscoveredRunner],
    pub portwatch: &'a PortWatchSnapshot,
    pub portwatch_syncing: bool,
    pub portwatch_scroll: usize,
    pub runner_scroll: usize,
    pub tuning_scroll: usize,
    pub log_filter: usize,
    pub playtime_label: &'a str,
    pub mod_count: usize,
    pub fps_history: &'a [u32],
    pub runner_benches: &'a [RunnerBenchSummary],
    pub mods: &'a [ModItem],
    pub backup_count: usize,
    pub save_snapshots: &'a [crate::saves::SaveSnapshot],
    pub slow_shaders: &'a [SlowShader],
    pub ram_history: &'a [u32],
    pub commit_history: &'a [u32],
    pub recent_sessions: &'a [SessionRecord],
    pub proc_stats: Option<ProcessStats>,
    pub shader_census: &'a ShaderCensus,
    pub census_running: bool,
    pub last_crash: Option<&'a (String, String, std::path::PathBuf)>,
    /// Non-intrusive crash auto-recovery reason; enables the SAFE LAUNCH banner.
    pub recovery: Option<&'a str>,
    /// Warning text the user has already dismissed (banner stays hidden until it changes).
    pub dismissed_warning: Option<&'a str>,
    pub adv_collapsed: [bool; 6],
    pub system_tip: &'a (bool, String),
    pub log_comparison: Option<&'a LogComparison>,
    pub show_log_compare: bool,
    pub free_ram_history: &'a [u32],
    pub avail_commit_history: &'a [u32],
    pub vram_headroom_history: &'a [u32],
    pub adv_filter: &'a str,
    pub auto_doctor: Option<&'a crate::telemetry::AutoDoctorReport>,
    pub cache_hash_mismatch: bool,
    pub beats_baseline: bool,
    pub show_shortcuts: bool,
    pub diag_sub: usize,
    pub settings_sub: usize,
    pub update_available: bool,
    pub viper_panel: bool,
    pub viper_status: &'a str,
    pub viper_update_ready: bool,
    pub mods_sub: usize,
    pub mod_shields: &'a [crate::gateshield::ShieldReport],
    pub pro_menu_key: &'a str,
    pub suite_mods: &'a [crate::first_party::SuiteModule],
    pub suite_status: &'a str,
    pub market_scroll: usize,
    pub repatch_needed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Ready,
    Running,
    Preparing,
    Warning,
    Error,
}

// --- Low-level GDI drawing helpers ---

unsafe fn fill_gradient(hdc: HDC, r: RECT, from: DWORD, to: DWORD, vertical: bool) {
    if r.width() <= 0 || r.height() <= 0 {
        return;
    }
    let ch = |c: DWORD| -> (u16, u16, u16) {
        (((c & 0xff) as u16) << 8, (((c >> 8) & 0xff) as u16) << 8, (((c >> 16) & 0xff) as u16) << 8)
    };
    let (r1, g1, b1) = ch(from);
    let (r2, g2, b2) = ch(to);
    let verts = [
        TRIVERTEX { x: r.left, y: r.top, red: r1, green: g1, blue: b1, alpha: 0xff00 },
        TRIVERTEX { x: r.right, y: r.bottom, red: r2, green: g2, blue: b2, alpha: 0xff00 },
    ];
    let gr = GRADIENT_RECT { upper: 0, lower: 1 };
    GradientFill(
        hdc,
        verts.as_ptr(),
        2,
        &gr,
        1,
        if vertical { GRADIENT_FILL_RECT_V } else { GRADIENT_FILL_RECT_H },
    );
}

unsafe fn fill_rect_solid(hdc: HDC, r: RECT, color: DWORD) {
    let br = CreateSolidBrush(color);
    FillRect(hdc, &r, br);
    DeleteObject(br);
}

unsafe fn rounded_rect(hdc: HDC, r: RECT, fill: DWORD, border: DWORD, radius: c_int) {
    let br = CreateSolidBrush(fill);
    let pen = CreatePen(PS_SOLID, 1, border);
    let old_b = SelectObject(hdc, br);
    let old_p = SelectObject(hdc, pen);
    RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(pen);
    DeleteObject(br);
}

unsafe fn draw_line(hdc: HDC, x1: c_int, y1: c_int, x2: c_int, y2: c_int, color: DWORD, width: c_int) {
    let pen = CreatePen(PS_SOLID, width, color);
    let old = SelectObject(hdc, pen);
    MoveToEx(hdc, x1, y1, std::ptr::null_mut());
    LineTo(hdc, x2, y2);
    SelectObject(hdc, old);
    DeleteObject(pen);
}

unsafe fn draw_circle(hdc: HDC, cx: c_int, cy: c_int, rad: c_int, fill: DWORD, border: DWORD) {
    let br = CreateSolidBrush(fill);
    let pen = CreatePen(PS_SOLID, 1, border);
    let old_b = SelectObject(hdc, br);
    let old_p = SelectObject(hdc, pen);
    Ellipse(hdc, cx - rad, cy - rad, cx + rad, cy + rad);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(pen);
    DeleteObject(br);
}

unsafe fn draw_text(hdc: HDC, text: &str, mut r: RECT, font: HGDIOBJ, color: DWORD, flags: DWORD) {
    let old = SelectObject(hdc, font);
    SetTextColor(hdc, color);
    SetBkMode(hdc, TRANSPARENT);
    let w = wide(text);
    DrawTextW(hdc, w.as_ptr(), -1, &mut r, flags | DT_NOPREFIX);
    SelectObject(hdc, old);
}

unsafe fn draw_pill(hdc: HDC, r: RECT, label: &str, font: HGDIOBJ, bg: DWORD, fg: DWORD, border: DWORD) {
    rounded_rect(hdc, r, bg, border, 12);
    draw_text(hdc, label, RECT::new(r.left + 3, r.top, r.right - 3, r.bottom), font, fg, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
}

unsafe fn draw_button(
    hdc: HDC,
    r: RECT,
    label: &str,
    font: HGDIOBJ,
    hovered: bool,
    accent: DWORD,
    target: Target,
    hits: &mut Vec<(RECT, Target)>,
) {
    let bg = if hovered { COL_PANEL_HOVER } else { COL_PANEL_ALT };
    let bd = if hovered { accent } else { COL_BORDER };
    rounded_rect(hdc, r, bg, bd, 10);
    draw_text(hdc, label, r, font, if hovered { COL_WHITE } else { accent }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    hits.push((r, target));
}

unsafe fn draw_sparkline(hdc: HDC, r: RECT, samples: &[u32], col: DWORD) {
    if samples.len() < 2 || r.width() < 20 || r.height() < 8 {
        return;
    }
    let pen = CreatePen(PS_SOLID, 2, col);
    let old = SelectObject(hdc, pen);
    let n = samples.len();
    let step_x = r.width() as f32 / (n - 1) as f32;
    for (i, &val) in samples.iter().enumerate() {
        let px = r.left + (i as f32 * step_x) as i32;
        let py = r.bottom - ((val.min(100) as i32 * r.height()) / 100);
        if i == 0 {
            MoveToEx(hdc, px, py, std::ptr::null_mut());
        } else {
            LineTo(hdc, px, py);
        }
    }
    SelectObject(hdc, old);
    DeleteObject(pen);
}

unsafe fn draw_progress_bar(hdc: HDC, r: RECT, pct: u32, fill_col: DWORD) {
    rounded_rect(hdc, r, rgb(32, 26, 52), COL_BORDER, 6);
    let inner_w = (r.width() - 2).max(0);
    let fill_w = (inner_w as u64 * pct.min(100) as u64 / 100) as i32;
    if fill_w > 2 {
        let fr = RECT::new(r.left + 1, r.top + 1, r.left + 1 + fill_w, r.bottom - 1);
        rounded_rect(hdc, fr, fill_col, fill_col, 4);
    }
}

unsafe fn draw_nav_icon(hdc: HDC, idx: usize, cx: c_int, cy: c_int, col: DWORD) {
    match idx {
        // 0: HOME
        0 => {
            draw_line(hdc, cx - 10, cy, cx, cy - 9, col, 2);
            draw_line(hdc, cx, cy - 9, cx + 10, cy, col, 2);
            draw_line(hdc, cx - 7, cy - 1, cx - 7, cy + 9, col, 2);
            draw_line(hdc, cx + 7, cy - 1, cx + 7, cy + 9, col, 2);
            draw_line(hdc, cx - 7, cy + 9, cx + 7, cy + 9, col, 2);
            draw_line(hdc, cx - 2, cy + 9, cx - 2, cy + 3, col, 2);
            draw_line(hdc, cx + 2, cy + 9, cx + 2, cy + 3, col, 2);
            draw_line(hdc, cx - 2, cy + 3, cx + 2, cy + 3, col, 2);
        }
        // 1: RUNNERS (fork / engine branch icon)
        1 => {
            draw_circle(hdc, cx - 6, cy - 6, 3, col, col);
            draw_circle(hdc, cx + 6, cy - 6, 3, col, col);
            draw_circle(hdc, cx, cy + 7, 3, col, col);
            draw_line(hdc, cx - 6, cy - 3, cx - 6, cy + 1, col, 2);
            draw_line(hdc, cx + 6, cy - 3, cx + 6, cy + 1, col, 2);
            draw_line(hdc, cx - 6, cy + 1, cx + 6, cy + 1, col, 2);
            draw_line(hdc, cx, cy + 1, cx, cy + 5, col, 2);
        }
        // 2: LIBRARY
        2 => {
            for dx in [-8, -2, 4] {
                let r = RECT::new(cx + dx, cy - 9, cx + dx + 5, cy + 9);
                let br = CreateSolidBrush(col);
                FrameRect(hdc, &r, br);
                DeleteObject(br);
            }
            draw_line(hdc, cx - 9, cy + 10, cx + 10, cy + 10, col, 2);
        }
        // 3: DIAG (terminal / wrench icon)
        3 => {
            let r = RECT::new(cx - 10, cy - 8, cx + 10, cy + 8);
            let br = CreateSolidBrush(col);
            FrameRect(hdc, &r, br);
            DeleteObject(br);
            // terminal prompt ">" + cursor "_"
            draw_line(hdc, cx - 6, cy - 4, cx - 2, cy, col, 2);
            draw_line(hdc, cx - 2, cy, cx - 6, cy + 4, col, 2);
            draw_line(hdc, cx, cy + 4, cx + 6, cy + 4, col, 2);
            // wrench accent
            draw_line(hdc, cx + 4, cy - 6, cx + 8, cy - 2, col, 2);
            draw_line(hdc, cx + 8, cy - 2, cx + 5, cy + 1, col, 2);
        }
        // 5: BENCH & INPUT (gamepad / trophy icon)
        5 => {
            rounded_rect(hdc, RECT::new(cx - 10, cy - 6, cx + 10, cy + 6), COL_SIDEBAR, col, 6);
            draw_line(hdc, cx - 6, cy, cx - 2, cy, col, 2);
            draw_line(hdc, cx - 4, cy - 2, cx - 4, cy + 2, col, 2);
            draw_circle(hdc, cx + 4, cy - 2, 1, col, col);
            draw_circle(hdc, cx + 6, cy + 1, 1, col, col);
        }
        // 6: SETTINGS
        _ => {
            let pen = CreatePen(PS_SOLID, 2, col);
            let old_p = SelectObject(hdc, pen);
            let old_b = SelectObject(hdc, GetStockObject(NULL_BRUSH));
            Ellipse(hdc, cx - 6, cy - 6, cx + 6, cy + 6);
            SelectObject(hdc, old_b);
            SelectObject(hdc, old_p);
            DeleteObject(pen);
            let teeth = [
                (0, -10, 0, -6),
                (0, 6, 0, 10),
                (-10, 0, -6, 0),
                (6, 0, 10, 0),
                (-7, -7, -4, -4),
                (4, 4, 7, 7),
                (7, -7, 4, -4),
                (-4, 4, -7, 7),
            ];
            for (x1, y1, x2, y2) in teeth {
                draw_line(hdc, cx + x1, cy + y1, cx + x2, cy + y2, col, 2);
            }
        }
    }
}


struct ThemePalette {
    bg_l: DWORD,
    bg_r: DWORD,
    sidebar: DWORD,
    panel: DWORD,
    border: DWORD,
    accent: DWORD,
    hero_l: DWORD,
    hero_r: DWORD,
}

fn theme_palette(name: &str) -> ThemePalette {
    match name {
        "sunset" => ThemePalette {
            bg_l: rgb(24, 10, 18),
            bg_r: rgb(38, 18, 12),
            sidebar: rgb(26, 12, 20),
            panel: rgb(36, 18, 28),
            border: rgb(78, 42, 54),
            accent: COL_ORANGE,
            hero_l: rgb(92, 24, 42),
            hero_r: rgb(104, 56, 16),
        },
        "carbon" => ThemePalette {
            bg_l: rgb(11, 14, 20),
            bg_r: rgb(18, 22, 30),
            sidebar: rgb(14, 18, 26),
            panel: rgb(21, 26, 36),
            border: rgb(48, 58, 76),
            accent: COL_CYAN,
            hero_l: rgb(18, 36, 56),
            hero_r: rgb(22, 48, 52),
        },
        "midnight" => ThemePalette {
            bg_l: rgb(8, 16, 28),
            bg_r: rgb(14, 30, 44),
            sidebar: rgb(10, 20, 34),
            panel: rgb(16, 30, 48),
            border: rgb(36, 72, 98),
            accent: COL_EMERALD,
            hero_l: rgb(10, 44, 68),
            hero_r: rgb(16, 74, 86),
        },
        _ => ThemePalette {
            bg_l: COL_BG_LEFT,
            bg_r: COL_BG_RIGHT,
            sidebar: COL_SIDEBAR,
            panel: COL_PANEL,
            border: COL_BORDER,
            accent: COL_CYAN,
            hero_l: COL_HERO_L,
            hero_r: COL_HERO_R,
        },
    }
}

pub unsafe fn paint(hdc: HDC, w: c_int, h: c_int, ctx: &RenderContext) -> Vec<(RECT, Target)> {
    let mut hits = Vec::with_capacity(64);
    let pal = theme_palette(&ctx.settings.theme);

    // 1. Theme-aware Background gradient
    fill_gradient(hdc, RECT::new(0, 0, w, h), pal.bg_l, pal.bg_r, false);

    // 2. Sidebar (left rail)
    let sb_w = 96;
    let sb_rect = RECT::new(14, 14, 14 + sb_w, h - 14);
    rounded_rect(hdc, sb_rect, pal.sidebar, pal.border, 18);

    if let Some(logo) = ctx.logo {
        logo.draw(hdc, RECT::new(28, 22, 96, 90), 255);
    }

    let nav_labels = ["PLAY", "MODS", "RUNNERS", "SAVES", "DIAG", "SETTINGS"];
    let nav_icons = [0usize, 5, 1, 2, 3, 6];
    for (i, label) in nav_labels.iter().enumerate() {
        let top = 98 + i as c_int * 58;
        let r = RECT::new(24, top, 100, top + 52);
        let active = ctx.view == i;
        let hovered = ctx.hover == Target::Nav(i);
        let fill = if active {
            COL_CYAN_BG
        } else if hovered {
            COL_PANEL_HOVER
        } else {
            pal.panel
        };
        let border = if active {
            pal.accent
        } else if hovered {
            COL_BORDER_HI
        } else {
            pal.border
        };
        rounded_rect(hdc, r, fill, border, 12);
        if active {
            rounded_rect(hdc, RECT::new(15, top + 10, 20, top + 42), pal.accent, pal.accent, 3);
        }
        draw_nav_icon(hdc, nav_icons[i], 62, top + 19, if active { pal.accent } else if hovered { COL_WHITE } else { COL_MUTED });
        draw_text(
            hdc,
            label,
            RECT::new(24, top + 33, 100, top + 49),
            ctx.fonts.small_bold,
            if active { COL_WHITE } else { COL_MUTED },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        hits.push((r, Target::Nav(i)));
    }

    // Sidebar footer: Live Hardware Tier pill + Version badge
    let sb_tier = crate::presets::HardwareTier::from_vram_gb(ctx.sys.vram_gb);
    draw_pill(
        hdc,
        RECT::new(22, h - 68, 102, h - 46),
        sb_tier.label(),
        ctx.fonts.small_bold,
        COL_PANEL_ALT,
        pal.accent,
        COL_BORDER,
    );
    draw_text(
        hdc,
        APP_VERSION,
        RECT::new(20, h - 40, 104, h - 20),
        ctx.fonts.small_bold,
        COL_DIM,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );

    // 3. Main layout bounds
    let main_l = 126;
    let main_r = w - 16;
    let header_b = 76;
    let dock_h = if ctx.view == 0 { 0 } else { 38 };
    let dock_t = h - dock_h - 14;
    let content_rect = RECT::new(main_l, header_b + 8, main_r, dock_t - 12);

    // 4. Top Header Bar
    draw_text(
        hdc,
        "GAME MASTER",
        RECT::new(main_l, 16, main_l + 260, 50),
        ctx.fonts.title,
        COL_WHITE,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    let sub_max_r = if main_r - main_l > 820 { main_r - 556 } else { main_r - 336 };
    let dlss_active_runner = crate::runners::has_dlss_dlls_beside(&ctx.settings.resolved_runner());
    let active_runner_tag = if dlss_active_runner {
        "DLSS + FG READY".to_string()
    } else {
        runner_badge(ctx.settings).to_string()
    };
    let phase_txt = if ctx.audit.shader_cache_ready {
        format!("CACHE READY · {active_runner_tag}")
    } else if ctx.shader_census.total > 0 {
        format!("{}/{} SHADER TRANSLATED", ctx.shader_census.translated, ctx.shader_census.total)
    } else {
        "CACHE NOT PREPARED".into()
    };
    let header_sub = format!("v{APP_VERSION} · {phase_txt}");
    draw_text(
        hdc,
        &header_sub,
        RECT::new(main_l, 50, sub_max_r.max(main_l + 200), 70),
        ctx.fonts.small_bold,
        COL_CYAN,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    // Right side of header: Status Pill + Prepare Button + Commit Pill
    let stat_r = RECT::new(main_r - 148, 22, main_r, 60);
    let (s_bg, s_fg, s_bd) = match ctx.status_kind {
        StatusKind::Ready => (COL_EMERALD_BG, COL_EMERALD, COL_EMERALD),
        StatusKind::Running => (COL_CYAN_BG, COL_CYAN, COL_CYAN),
        StatusKind::Preparing => (COL_AMBER_BG, COL_AMBER, COL_AMBER),
        StatusKind::Warning => (COL_AMBER_BG, COL_AMBER, COL_AMBER),
        StatusKind::Error => (COL_CORAL_BG, COL_CORAL, COL_CORAL),
    };
    if ctx.view == 0 {
        let pf = crate::preflight::evaluate(ctx.settings, ctx.sys, ctx.audit);
        let (pf_bg, pf_fg, pf_bd) = match pf.grade {
            "S" | "A" => (COL_EMERALD_BG, COL_EMERALD, COL_EMERALD),
            "B" => (COL_CYAN_BG, COL_CYAN, COL_CYAN),
            _ => (COL_AMBER_BG, COL_AMBER, COL_AMBER),
        };
        let help_r = RECT::new(main_r - 36, 22, main_r, 58);
        draw_button(hdc, help_r, "?", ctx.fonts.body_bold, ctx.hover == Target::ShowShortcuts, COL_CYAN, Target::ShowShortcuts, &mut hits);
        let pf_r = RECT::new(help_r.left - 200, 22, help_r.left - 8, 58);
        draw_pill(hdc, pf_r, &pf.summary, ctx.fonts.small_bold, pf_bg, pf_fg, pf_bd);
    }
    if ctx.view != 0 {
        draw_pill(hdc, stat_r, ctx.status_text, ctx.fonts.small_bold, s_bg, s_fg, s_bd);

    let prep_r = RECT::new(stat_r.left - 168, 22, stat_r.left - 12, 60);
    let cache_ready = ctx.audit.shader_cache_ready;
    if cache_ready {
        let hov = ctx.hover == Target::Prepare;
        rounded_rect(
            hdc,
            prep_r,
            if hov { rgb(18, 72, 54) } else { COL_EMERALD_BG },
            COL_EMERALD,
            10,
        );
        draw_text(
            hdc,
            "✓ CACHE PREPARED",
            prep_r,
            ctx.fonts.small_bold,
            if hov { COL_WHITE } else { COL_EMERALD },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        hits.push((prep_r, Target::Prepare));
    } else {
        draw_button(
            hdc,
            prep_r,
            "PREPARE CACHE",
            ctx.fonts.small_bold,
            ctx.hover == Target::Prepare,
            COL_CYAN,
            Target::Prepare,
            &mut hits,
        );
    }

    if ctx.view != 0 && main_r - main_l > 820 {
        let mem_r = RECT::new(prep_r.left - 210, 22, prep_r.left - 12, 60);
        let commit_ok = ctx.sys.commit_healthy();
        let mem_lbl = format!(
            "COMMIT {:.1} GB  ·  {}C",
            ctx.sys.avail_commit_gb, ctx.sys.cpu_cores
        );
        draw_pill(
            hdc,
            mem_r,
            &mem_lbl,
            ctx.fonts.small,
            COL_PANEL,
            if commit_ok { COL_TEXT } else { COL_AMBER },
            if commit_ok { COL_BORDER } else { COL_AMBER },
        );
    }
    }

    // 5. Active View Stage
    match ctx.view {
        0 => draw_home(hdc, content_rect, ctx, &mut hits),
        1 => draw_mods_page(hdc, content_rect, ctx, &mut hits),
        2 => draw_runners(hdc, content_rect, ctx, &mut hits),
        3 => draw_bench_input(hdc, content_rect, ctx, &mut hits),
        4 => draw_diagnostics(hdc, content_rect, ctx, &mut hits),
        _ => draw_settings_page(hdc, content_rect, ctx, &mut hits),
    }

    // 6. Bottom Dock (Left: Live Console/Telemetry Strip | Right: Launch Command Deck)
    if ctx.view != 0 {
        let dock_rect = RECT::new(main_l, dock_t, main_r, h - 22);
        draw_dock(hdc, dock_rect, ctx, &mut hits);
    }

    // Live Hover Hint Bar (1-line plain-English explanation of hovered control)
    if let Some(hint) = hover_hint_text(ctx.hover) {
        let hint_r = RECT::new(main_l, h - 20, main_r, h - 2);
        draw_text(hdc, hint, hint_r, ctx.fonts.small, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    }

    // '?' Shortcuts & Controls Overlay
    if ctx.show_shortcuts {
        draw_shortcuts_overlay(hdc, w, h, ctx, &mut hits);
    }

    hits
}

fn hover_hint_text(target: Target) -> Option<&'static str> {
    match target {
        Target::None => None,
        Target::Prepare => Some("PREPARE CACHE: Pre-translates shaders (--jobs) and pre-warms GPU pipelines so gameplay has zero compile stutter."),
        Target::LaunchOrStop => Some("LAUNCH: Starts the active runner with synced settings, shared save vault, and automatic DLSS/Streamline wiring."),
        Target::SafeLaunch => Some("SAFE LAUNCH: Starts the stock runner at 1080p with mods off. Never rewrites your saved profile, settings, or saves."),
        Target::DismissRecovery => Some("Dismiss the recovery suggestion without changing anything."),
        Target::ApplyPreset(2) => Some("LOW PRESET: 1280x720, DLSS Balanced, lowest VRAM footprint (78% tex room on 6 GB) for maximum headroom."),
        Target::ApplyPreset(1) => Some("BALANCED PRESET: Recommended sweet spot (1080p, DLSS Quality, 3x FG / 20 FPS base cap on 12 GB for smooth 60 FPS)."),
        Target::ApplyPreset(0) => Some("HIGH PRESET: Native 2560x1440 Series X fidelity with DLSS Quality + Frame Generation."),
        Target::CycleDlssMode => Some("Set DLSS & Frame Gen here before launching — toggling FG mid-game in F1 can spike VRAM."),
        Target::CycleFrameGen => Some("Set DLSS & Frame Gen here before launching — toggling FG mid-game in F1 can spike VRAM."),
        Target::CycleDisplayMode => Some("DISPLAY: Cycles output resolution (1280x720 / 1920x1080 / 2560x1440 / 4K) and syncs victory-settings.txt."),
        Target::ToggleBorderless => Some("BORDERLESS: Toggles borderless fullscreen vs windowed mode."),
        Target::ToggleMouseCapture => Some("MOUSE CAPTURE: Hides & captures the Windows cursor in-game (VICTORY_MOUSE_CAPTURE=1)."),
        Target::ToggleConsoleQuick => Some("CONSOLE PROFILE: Switches Series S (720p internal, faster) vs Series X (1440p internal, sharper)."),
        Target::CycleHomeRunner => Some("PRIMARY RUNNER: Cycles your active #1 runner. Manage/update/build runners in the Runners tab."),
        Target::PinBaseline => Some("PIN BASELINE: Locks your current runner & settings as a safe reference point for ROLLBACK."),
        Target::RollbackBaseline => Some("ROLLBACK: Restores your pinned baseline runner & settings."),
        Target::ExportSaves => Some("EXPORT SAVES (.ZIP): timestamped snapshot of your save data to backups\\saves."),
        Target::CycleHudMode => Some("HUD: Cycles the F9 click-through Game Master overlay density (Compact / Standard / Minimal)."),
        Target::ToggleZeroOverhead => Some("MIN ON PLAY: Minimizes Game Master while the game runs to free CPU & VRAM."),
        Target::ShowShortcuts => Some("SHORTCUTS (?): View F1 DLSS/FG menu, F3 live stats, F9 HUD, Alt+Enter fullscreen, Win+P & controls."),
        Target::UpdateRunner(_) => Some("UPDATE: Backs up victory.exe, pulls latest git commits, rebuilds release, and updates shader/pipeline cache."),
        Target::RollbackRunner(_) => Some("ROLLBACK: Restores the previous victory.exe.bak binary for this runner."),
        Target::FetchNvidiaSdks(_) => Some("GET DLSS: Explicitly downloads official signed NVIDIA Streamline & DLSS DLLs from github.com/NVIDIA-RTX/Streamline."),
        _ => None,
    }
}

/// Pure, testable geometry for the MODS dashboard. Paint and the shared `hits`
/// list both consume these exact RECTs, so clicks match pixels.
#[derive(Clone)]
pub struct ModsLayout {
    pub header: RECT,
    pub repatch_btn: RECT,
    pub folder_btn: RECT,
    pub check_btn: RECT,
    pub rollback_btn: RECT,
    pub strip: RECT,
    pub mods_pill: RECT,
    pub kbm_pill: RECT,
    pub patched_pill: RECT,
    pub grid_rect: RECT,
    pub left_col: RECT,
    pub right_col: RECT,
    pub guide_card: RECT,
    pub guide_rows: [RECT; 11],
    pub guide_keys: [RECT; 11],
    pub backup_row: RECT,
    pub backup_pill: RECT,
    pub shield_row: RECT,
    pub shield_pill: RECT,
    pub shield_rescan: RECT,
    pub footer_tip: RECT,
    pub subtab_installed: RECT,
    pub subtab_market: RECT,
    pub page_prev: RECT,
    pub page_next: RECT,
    pub page_label: RECT,
    pub mod_rows: Vec<RECT>,
    pub mod_pills: Vec<RECT>,
    pub mod_shield_pills: Vec<RECT>,
    pub mod_remove_pills: Vec<RECT>,
}

/// Paging is bounded: never return a start index that would show an empty page
/// while items remain, and never run past the end of the list.
pub fn clamp_market_scroll(scroll: usize, item_count: usize, page_size: usize) -> usize {
    let page = page_size.max(1);
    let max_start = item_count.saturating_sub(page);
    scroll.min(max_start)
}

pub fn compute_mods_layout(r: RECT, mod_count: usize) -> ModsLayout {
    let pad = 16;
    let gap = 16;
    let header = RECT::new(r.left + pad, r.top + pad, r.right - pad, r.top + pad + 52);
    let bw = 104;
    let bh = 30;
    let by = header.top + 11;
    let rollback_btn = RECT::new(header.right - 10 - bw, by, header.right - 10, by + bh);
    let check_btn = RECT::new(rollback_btn.left - gap - bw, by, rollback_btn.left - gap, by + bh);
    let folder_btn = RECT::new(check_btn.left - gap - bw, by, check_btn.left - gap, by + bh);
    let repatch_btn = RECT::new(folder_btn.left - gap - bw, by, folder_btn.left - gap, by + bh);

    let strip = RECT::new(r.left + pad, header.bottom + gap, r.right - pad, header.bottom + gap + 44);
    let py = strip.top + 7;
    let ph = 30;
    let mods_pill = RECT::new(strip.left + 10, py, strip.left + 138, py + ph);
    let kbm_pill = RECT::new(mods_pill.right + gap, py, mods_pill.right + gap + 220, py + ph);
    let patched_pill = RECT::new(strip.right - 170, py, strip.right - 10, py + ph);

    let grid_rect = RECT::new(r.left + pad, strip.bottom + gap, r.right - pad, r.bottom - 16);
    let cw = grid_rect.width();
    let left_w = (cw - gap) * 54 / 100;
    let left_col = RECT::new(grid_rect.left, grid_rect.top, grid_rect.left + left_w, grid_rect.bottom);
    let right_col = RECT::new(left_col.right + gap, grid_rect.top, grid_rect.right, grid_rect.bottom);

    // One clean right-hand card: keyboard guide + safety toggles + GateShield.
    let guide_card = right_col;
    let rgap = 4;
    let guide_count = 11;
    let rh = ((guide_card.height() - 174) / guide_count as i32 - rgap).clamp(16, 28);
    let gy = guide_card.top + 46;
    let mut guide_rows = [RECT::new(0, 0, 0, 0); 11];
    let mut guide_keys = [RECT::new(0, 0, 0, 0); 11];
    for (i, row) in guide_rows.iter_mut().enumerate() {
        let y = gy + (i as i32) * (rh + rgap);
        *row = RECT::new(guide_card.left + 10, y, guide_card.right - 10, y + rh);
        guide_keys[i] = RECT::new(row.right - 126, y + 1, row.right - 8, y + rh - 1);
    }
    let rows_bottom = gy + guide_count as i32 * (rh + rgap);
    let backup_row = RECT::new(guide_card.left + 10, rows_bottom + 6, guide_card.right - 10, rows_bottom + 44);
    let backup_pill = RECT::new(backup_row.right - 84, backup_row.top + 7, backup_row.right - 10, backup_row.top + 31);
    let shield_row = RECT::new(guide_card.left + 10, backup_row.bottom + 8, guide_card.right - 10, backup_row.bottom + 46);
    let shield_pill = RECT::new(shield_row.right - 150, shield_row.top + 7, shield_row.right - 10, shield_row.top + 31);
    let shield_rescan = RECT::new(shield_row.left + 8, shield_row.top + 7, shield_row.left + 102, shield_row.top + 31);
    let footer_tip = RECT::new(guide_card.left + 12, guide_card.bottom - 26, guide_card.right - 12, guide_card.bottom - 8);

    let sty = left_col.top + 10;
    let subtab_installed = RECT::new(left_col.left + 12, sty, left_col.left + 132, sty + 28);
    let subtab_market = RECT::new(subtab_installed.right + 8, sty, subtab_installed.right + 158, sty + 28);
    let pgy = sty + 34;
    let page_prev = RECT::new(left_col.left + 12, pgy, left_col.left + 70, pgy + 26);
    let page_next = RECT::new(page_prev.right + 6, pgy, page_prev.right + 64, pgy + 26);
    let page_label = RECT::new(page_next.right + 8, pgy, left_col.right - 12, pgy + 26);

    let mut mod_rows = Vec::new();
    let mut mod_pills = Vec::new();
    let mut mod_shield_pills = Vec::new();
    let mut mod_remove_pills = Vec::new();
    let max_fit = (((left_col.bottom - (left_col.top + 80)) / 72).max(1) as usize).min(8);
    for i in 0..mod_count.min(max_fit) {
        let y = left_col.top + 80 + (i as i32) * 72;
        let row = RECT::new(left_col.left + 12, y, left_col.right - 12, y + 62);
        let pill = RECT::new(row.right - 92, y + 16, row.right - 10, y + 46);
        let shield = RECT::new(pill.left - 78, y + 18, pill.left - 8, y + 44);
        let rem = RECT::new(shield.left - 50, y + 18, shield.left - 6, y + 44);
        mod_pills.push(pill);
        mod_shield_pills.push(shield);
        mod_remove_pills.push(rem);
        mod_rows.push(row);
    }
    ModsLayout {
        header,
        repatch_btn,
        folder_btn,
        check_btn,
        rollback_btn,
        strip,
        mods_pill,
        kbm_pill,
        patched_pill,
        grid_rect,
        left_col,
        right_col,
        guide_card,
        guide_rows,
        guide_keys,
        backup_row,
        backup_pill,
        shield_row,
        shield_pill,
        shield_rescan,
        footer_tip,
        subtab_installed,
        subtab_market,
        page_prev,
        page_next,
        page_label,
        mod_rows,
        mod_pills,
        mod_shield_pills,
        mod_remove_pills,
    }
}

unsafe fn draw_mods_page(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    let list_len = if ctx.mods_sub == 0 { ctx.mods.len() } else { ctx.suite_mods.len() };
    let l = compute_mods_layout(r, list_len);
    let page_size = l.mod_rows.len().max(1);
    let start = clamp_market_scroll(ctx.market_scroll, list_len, page_size);
    let pages = ((list_len + page_size - 1) / page_size).max(1);
    rounded_rect(hdc, r, COL_PANEL, COL_BORDER, 14);

    // Header: branding left, four compact actions right (inside the header row).
    draw_text(hdc, "MOD STUDIO", RECT::new(l.header.left + 8, l.header.top, l.header.left + 205, l.header.bottom), ctx.fonts.heading, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    draw_text(hdc, crate::viper::VIPER_CREDIT, RECT::new(l.header.left + 210, l.header.top + 6, l.repatch_btn.left - 10, l.header.bottom), ctx.fonts.small, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_button(hdc, l.repatch_btn, "RE-PATCH", ctx.fonts.small_bold, ctx.hover == Target::ViperRepatch, COL_CYAN, Target::ViperRepatch, hits);
    let game_configured = ctx.settings.viper_game_dir().is_some();
    draw_button(hdc, l.folder_btn, if game_configured { "MODS FOLDER" } else { "SELECT GAME" }, ctx.fonts.small_bold, ctx.hover == Target::ViperOpenModsDir, COL_CYAN, Target::ViperOpenModsDir, hits);
    draw_button(hdc, l.check_btn, "CHECK VIPER", ctx.fonts.small_bold, ctx.hover == Target::ViperCheckUpdate, COL_EMERALD, Target::ViperCheckUpdate, hits);
    draw_button(hdc, l.rollback_btn, "ROLLBACK", ctx.fonts.small_bold, ctx.hover == Target::ViperRollback, COL_AMBER, Target::ViperRollback, hits);

    // Master strip: MODS / GAME KBM / patch state. PAD BRIDGE was removed.
    rounded_rect(hdc, l.strip, COL_SIDEBAR, COL_BORDER, 10);
    let mods_lbl = if ctx.settings.viper_mods { "MODS: ON" } else { "MODS: OFF" };
    let kbm_lbl = if ctx.settings.game_kbm { "GAME KBM: ON" } else { "GAME KBM: OFF" };
    draw_pill(hdc, l.mods_pill, mods_lbl, ctx.fonts.small_bold, if ctx.settings.viper_mods { COL_EMERALD_BG } else { COL_PANEL }, if ctx.settings.viper_mods { COL_EMERALD } else { COL_MUTED }, if ctx.settings.viper_mods { COL_EMERALD } else { COL_BORDER });
    draw_pill(hdc, l.kbm_pill, kbm_lbl, ctx.fonts.small_bold, if ctx.settings.game_kbm { COL_PANEL } else { COL_EMERALD_BG }, if ctx.settings.game_kbm { COL_MUTED } else { COL_EMERALD }, if ctx.settings.game_kbm { COL_BORDER } else { COL_EMERALD });
    hits.push((l.mods_pill, Target::ToggleViper));
    hits.push((l.kbm_pill, Target::ToggleGameKbm));
    let ready = !ctx.repatch_needed;
    draw_pill(hdc, l.patched_pill, if !game_configured { "SELECT GAME" } else if ready { "✓ PATCHED & READY" } else { "PATCH ON LAUNCH" }, ctx.fonts.small_bold, if ready { COL_EMERALD_BG } else { COL_AMBER_BG }, if ready { COL_EMERALD } else { COL_AMBER }, if ready { COL_EMERALD } else { COL_AMBER });

    // LEFT COLUMN — INSTALLED / FIRST-PARTY SUITE with bounded paging.
    rounded_rect(hdc, l.left_col, COL_SIDEBAR, COL_BORDER, 12);
    let active_cnt = ctx.mods.iter().filter(|m| m.enabled).count();
    let inst_lbl = format!("INSTALLED ({active_cnt}/{})", ctx.mods.len());
    let mkt_lbl = "FIRST-PARTY";
    draw_pill(hdc, l.subtab_installed, &inst_lbl, ctx.fonts.small_bold, if ctx.mods_sub == 0 { COL_CYAN_BG } else { COL_PANEL }, if ctx.mods_sub == 0 { COL_CYAN } else { COL_MUTED }, if ctx.mods_sub == 0 { COL_CYAN } else { COL_BORDER });
    draw_pill(hdc, l.subtab_market, mkt_lbl, ctx.fonts.small_bold, if ctx.mods_sub == 1 { COL_CYAN_BG } else { COL_PANEL }, if ctx.mods_sub == 1 { COL_CYAN } else { COL_MUTED }, if ctx.mods_sub == 1 { COL_CYAN } else { COL_BORDER });
    hits.push((l.subtab_installed, Target::ModsSubTab(0)));
    hits.push((l.subtab_market, Target::ModsSubTab(1)));
    if pages > 1 {
        draw_button(hdc, l.page_prev, "◀", ctx.fonts.small_bold, ctx.hover == Target::SuitePagePrev, COL_CYAN, Target::SuitePagePrev, hits);
        draw_button(hdc, l.page_next, "▶", ctx.fonts.small_bold, ctx.hover == Target::SuitePageNext, COL_CYAN, Target::SuitePageNext, hits);
        draw_text(hdc, &format!("PAGE {} / {}  ·  WHEEL TO SCROLL", start / page_size + 1, pages), l.page_label, ctx.fonts.small, COL_DIM, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    if ctx.mods_sub == 0 {
        if ctx.mods.is_empty() {
            draw_text(hdc, if game_configured { "No installed modules. Open the mods folder to add one." } else { "Select your game executable to find its installed mods." }, RECT::new(l.left_col.left + 14, l.left_col.top + 80, l.left_col.right - 14, l.left_col.top + 118), ctx.fonts.small, COL_DIM, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        }
        for (page_i, item) in ctx.mods.iter().skip(start).take(page_size).enumerate() {
            let i = start + page_i;
            let row = l.mod_rows[page_i];
            let pill = l.mod_pills[page_i];
            let shield_r = l.mod_shield_pills[page_i];
            let rem_r = l.mod_remove_pills[page_i];
            let shield = ctx.mod_shields.get(i);
            let is_bad = shield.is_some_and(|s| matches!(s.verdict, crate::gateshield::ShieldVerdict::BlockedSecurity | crate::gateshield::ShieldVerdict::BrokenAbi));
            rounded_rect(hdc, row, COL_PANEL, if is_bad { COL_CORAL } else { COL_BORDER }, 10);
            let (title, fallback_sub) = if item.name.to_ascii_lowercase().contains("gm_pro_menu") {
                ("Game Master Pro Menu", "Vehicles, outfits, favorites and quick travel")
            } else if item.name.to_ascii_lowercase().contains("viper_trainer") {
                ("VIper Stock Trainer", "Upstream default trainer — keep OFF while Pro Menu is active")
            } else {
                (item.name.as_str(), "VIper .dll mod · scanned by GateShield")
            };
            let sub_text = if is_bad { shield.map(|s| s.summary.as_str()).unwrap_or(fallback_sub) } else { fallback_sub };
            let text_right = if is_bad { rem_r.left - 8 } else { shield_r.left - 8 };
            draw_text(hdc, title, RECT::new(row.left + 12, row.top + 8, text_right, row.top + 30), ctx.fonts.body_bold, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            draw_text(hdc, sub_text, RECT::new(row.left + 12, row.top + 31, text_right, row.bottom - 8), ctx.fonts.small, if is_bad { COL_CORAL } else { COL_MUTED }, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            if let Some(sh) = shield {
                let (sbg, sfg) = match sh.verdict {
                    crate::gateshield::ShieldVerdict::VerifiedSafe => (COL_EMERALD_BG, COL_EMERALD),
                    crate::gateshield::ShieldVerdict::Caution => (COL_AMBER_BG, COL_AMBER),
                    crate::gateshield::ShieldVerdict::BlockedSecurity | crate::gateshield::ShieldVerdict::BrokenAbi => (COL_CORAL_BG, COL_CORAL),
                };
                draw_pill(hdc, shield_r, sh.badge, ctx.fonts.small_bold, sbg, sfg, sfg);
                if is_bad {
                    draw_pill(hdc, rem_r, "DEL", ctx.fonts.small_bold, COL_CORAL_BG, COL_CORAL, COL_CORAL);
                    hits.push((rem_r, Target::GateShieldRemoveMod(i)));
                }
            }
            draw_pill(hdc, pill, if item.enabled { "ACTIVE" } else { "OFF" }, ctx.fonts.small_bold, if item.enabled { COL_EMERALD_BG } else { COL_PANEL }, if item.enabled { COL_EMERALD } else { COL_MUTED }, if item.enabled { COL_EMERALD } else { COL_BORDER });
            hits.push((pill, Target::ViperToggleMod(i)));
        }
    } else {

        for (page_i, module) in ctx.suite_mods.iter().skip(start).take(page_size).enumerate() {
            let i = start + page_i;
            let row = l.mod_rows[page_i];
            let (enabled, status) = ctx.mods.iter().zip(ctx.mod_shields)
                .filter(|(item, _)| item.name.eq_ignore_ascii_case(module.file_name))
                .max_by_key(|(item, _)| item.enabled)
                .map(|(item, report)| (item.enabled, crate::first_party::status_from_report(report)))
                .unwrap_or((false, crate::first_party::GateStatus::NotInstalled));
            let blocked = status.is_blocked();
            let missing = matches!(status, crate::first_party::GateStatus::NotInstalled);
            let subtitle = if !game_configured {
                "Select your game to detect this menu."
            } else if missing {
                "Import a local Pro Menu DLL to add it to this game."
            } else {
                "Vehicles, outfits, favorites and quick travel."
            };
            let spotlight = ctx.suite_mods.len() == 1 && l.left_col.bottom - row.top >= 200;
            let (pill, shield_r) = if spotlight {
                let card = RECT::new(row.left, row.top, row.right, row.top + 168);
                rounded_rect(hdc, card, COL_PANEL, if blocked { COL_CORAL } else { COL_PINK }, 12);
                let interior = RECT::new(card.left + 4, card.top + 4, card.right - 4, card.bottom - 4);
                fill_gradient(hdc, interior, rgb(28, 19, 44), COL_PANEL, false);
                fill_gradient(hdc, RECT::new(card.left + 16, card.top + 10, card.left + 100, card.top + 13), COL_PINK, COL_CYAN, false);
                let shield = RECT::new(card.right - 124, card.top + 22, card.right - 16, card.top + 48);
                draw_text(hdc, module.name, RECT::new(card.left + 16, card.top + 21, shield.left - 10, card.top + 57), ctx.fonts.heading, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                draw_text(hdc, subtitle, RECT::new(card.left + 16, card.top + 63, card.right - 16, card.top + 89), ctx.fonts.body, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                if !missing && !blocked {
                    let state = if enabled { "Installed · Enabled" } else { "Installed · Disabled" };
                    draw_text(hdc, state, RECT::new(card.left + 16, card.top + 117, card.right - 160, card.top + 145), ctx.fonts.small_bold, if enabled { COL_EMERALD } else { COL_MUTED }, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                }
                (RECT::new(card.right - 146, card.top + 112, card.right - 16, card.top + 149), shield)
            } else {
                let shield = l.mod_shield_pills[page_i];
                rounded_rect(hdc, row, COL_PANEL, if blocked { COL_CORAL } else { COL_BORDER }, 10);
                draw_text(hdc, module.name, RECT::new(row.left + 12, row.top + 8, shield.left - 8, row.top + 30), ctx.fonts.body_bold, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                draw_text(hdc, subtitle, RECT::new(row.left + 12, row.top + 31, shield.left - 8, row.bottom - 8), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                (l.mod_pills[page_i], shield)
            };
            let (sbg, sfg) = match &status {
                crate::first_party::GateStatus::NotInstalled => (COL_PANEL, COL_DIM),
                crate::first_party::GateStatus::VerifiedSafe(_) => (COL_EMERALD_BG, COL_EMERALD),
                crate::first_party::GateStatus::Caution(_) => (COL_AMBER_BG, COL_AMBER),
                crate::first_party::GateStatus::Blocked(_) => (COL_CORAL_BG, COL_CORAL),
            };
            draw_pill(hdc, shield_r, status.badge(), ctx.fonts.small_bold, sbg, sfg, sfg);
            let (lbl, bg, fg) = if blocked {
                ("BLOCKED", COL_CORAL_BG, COL_CORAL)
            } else if missing {
                (if game_configured { "IMPORT DLL" } else { "SELECT GAME" }, COL_CYAN_BG, COL_CYAN)
            } else if enabled {
                ("DISABLE", COL_EMERALD_BG, COL_EMERALD)
            } else {
                ("ENABLE", COL_CYAN_BG, COL_CYAN)
            };
            draw_pill(hdc, pill, lbl, ctx.fonts.small_bold, bg, fg, fg);
            if !blocked {
                hits.push((pill, if !missing { Target::SuiteToggle(i) }
                    else if game_configured { Target::ImportProMenu }
                    else { Target::ViperOpenModsDir }));
            }
        }
        let credit_y = l.left_col.bottom - 26;
        let credit_lbl = if ctx.suite_status.is_empty() { crate::first_party::SUITE_CREDIT } else { ctx.suite_status };
        draw_text(hdc, credit_lbl, RECT::new(l.left_col.left + 14, credit_y, l.left_col.right - 14, l.left_col.bottom - 6), ctx.fonts.small, COL_DIM, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    // RIGHT COLUMN — one clean card: 60% keyboard controls + safety + GateShield.
    rounded_rect(hdc, l.guide_card, COL_SIDEBAR, COL_BORDER, 12);
    draw_text(hdc, "60% KEYBOARD CONTROLS & SAFETY", RECT::new(l.guide_card.left + 12, l.guide_card.top + 8, l.guide_card.right - 12, l.guide_card.top + 36), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let keys = [
        (ctx.pro_menu_key, "Open / Close"),
        ("W / S", "Up / Down"),
        ("A / D", "Page"),
        ("Enter", "Select"),
        ("Esc / Backspace", "Back"),
        ("F", "Star / Unstar Favorite"),
        ("Shift", "Nitro"),
        (",", "Flip / Repair"),
        ("-", "Fav Car"),
        ("0", "Fav Gun"),
        ("9", "Panic Fix"),
    ];
    for (i, (key, action)) in keys.iter().enumerate() {
        let row = l.guide_rows[i];
        if i % 2 == 0 {
            rounded_rect(hdc, row, COL_PANEL, COL_PANEL, 4);
        }
        draw_text(hdc, action, RECT::new(row.left + 8, row.top, l.guide_keys[i].left - 8, row.bottom), ctx.fonts.small, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        let can_change_key = i == 0 && !ctx.pending_launch && ctx.session.is_none()
            && ctx.mods.iter().any(|item| item.name.eq_ignore_ascii_case("gm_pro_menu.dll"));
        if can_change_key {
            draw_button(hdc, l.guide_keys[i], &format!("{key}  ›"), ctx.fonts.small_bold,
                ctx.hover == Target::CycleProMenuKey, COL_PINK, Target::CycleProMenuKey, hits);
        } else {
            draw_text(hdc, key, l.guide_keys[i], ctx.fonts.small_bold, COL_PINK, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
    }
    rounded_rect(hdc, l.backup_row, COL_PANEL, COL_BORDER, 8);
    draw_text(hdc, "Auto-Backup Saves Before Mods", RECT::new(l.backup_row.left + 10, l.backup_row.top, l.backup_pill.left - 8, l.backup_row.bottom), ctx.fonts.small, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    let backup_on = ctx.settings.auto_backup_before_mods;
    draw_pill(hdc, l.backup_pill, if backup_on { "ON" } else { "OFF" }, ctx.fonts.small_bold, if backup_on { COL_EMERALD_BG } else { COL_PANEL }, if backup_on { COL_EMERALD } else { COL_MUTED }, if backup_on { COL_EMERALD } else { COL_BORDER });
    hits.push((l.backup_row, Target::ToggleAutoBackupMods));
    rounded_rect(hdc, l.shield_row, COL_PANEL, COL_BORDER, 8);
    let blocked = ctx.mod_shields.iter().any(|s| matches!(s.verdict, crate::gateshield::ShieldVerdict::BlockedSecurity | crate::gateshield::ShieldVerdict::BrokenAbi));
    draw_button(hdc, l.shield_rescan, "RESCAN", ctx.fonts.small_bold, ctx.hover == Target::GateShieldRescan, COL_CYAN, Target::GateShieldRescan, hits);
    let summary = crate::gateshield::summary_line(ctx.mod_shields);
    draw_text(hdc, &summary, RECT::new(l.shield_rescan.right + 8, l.shield_row.top, l.shield_pill.left - 8, l.shield_row.bottom), ctx.fonts.small, if blocked { COL_CORAL } else { COL_TEXT }, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_pill(hdc, l.shield_pill, if blocked { "REVIEW" } else { "PROTECTED" }, ctx.fonts.small_bold, if blocked { COL_CORAL_BG } else { COL_EMERALD_BG }, if blocked { COL_CORAL } else { COL_EMERALD }, if blocked { COL_CORAL } else { COL_EMERALD });
    draw_text(hdc, "Click the menu key to cycle Tab, Home and End.", l.footer_tip, ctx.fonts.small, COL_DIM, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
}

unsafe fn draw_shortcuts_overlay(hdc: HDC, w: c_int, h: c_int, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    let ow = 560.min(w - 80);
    let oh = 360.min(h - 80);
    let ox = (w - ow) / 2;
    let oy = (h - oh) / 2;
    let card = RECT::new(ox, oy, ox + ow, oy + oh);
    rounded_rect(hdc, card, COL_SIDEBAR, COL_CYAN, 16);
    draw_text(hdc, "SHORTCUTS & IN-GAME CONTROLS", RECT::new(card.left + 20, card.top + 14, card.right - 100, card.top + 38), ctx.fonts.body_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let close_r = RECT::new(card.right - 92, card.top + 12, card.right - 16, card.top + 38);
    draw_button(hdc, close_r, "CLOSE", ctx.fonts.small_bold, ctx.hover == Target::CloseShortcuts, COL_CORAL, Target::CloseShortcuts, hits);

    let rows = [
        ("F1 (In-Game)", "Open DLSS / 2x-6x Frame Gen / FPS Cap menu (Arrow keys + Enter)"),
        ("F3 (In-Game)", "Toggle live FPS, Frame Gen output, draw calls, RAM & VRAM overlay"),
        ("F9 (Global)", "Toggle Game Master click-through HUD overlay"),
        ("Alt + Enter", "Toggle fullscreen / windowed"),
        ("Win + P", "Switch to PC Screen Only (frees multi-monitor VRAM overhead)"),
        ("Keyboard -> Pad", "WASD: Move | Enter: A | Esc: B | Shift: Sprint | Space: Jump"),
    ];
    let mut y = card.top + 56;
    for (k, desc) in rows {
        let rr = RECT::new(card.left + 20, y, card.right - 20, y + 40);
        rounded_rect(hdc, rr, COL_PANEL, COL_BORDER, 8);
        draw_text(hdc, k, RECT::new(rr.left + 12, rr.top, rr.left + 150, rr.bottom), ctx.fonts.small_bold, COL_EMERALD, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        draw_text(hdc, desc, RECT::new(rr.left + 156, rr.top, rr.right - 10, rr.bottom), ctx.fonts.small, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        y += 46;
    }
}

/// The PLAY-tab quick controls. Paint and hit testing both iterate
/// `PlayLayout::controls`, so the click rects are literally the painted rects.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayControl {
    Runner,
    Dlss,
    FrameGen,
    Resolution,
    FpsCap,
    Mods,
    GameKbm,
    MapReticleFix,
}

impl PlayControl {
    pub fn target(self) -> Target {
        match self {
            PlayControl::Runner => Target::CycleHomeRunner,
            PlayControl::Dlss => Target::CycleDlssMode,
            PlayControl::FrameGen => Target::CycleFrameGenQuick,
            PlayControl::Resolution => Target::TogglePlayResolution,
            PlayControl::FpsCap => Target::CycleFramePacer,
            PlayControl::Mods => Target::ToggleViper,
            PlayControl::GameKbm => Target::ToggleGameKbm,
            PlayControl::MapReticleFix => Target::ToggleMapReticleFix,
        }
    }
}

/// Slim non-modal recovery strip height; painted and hit-tested from the SAME rects.
pub const RECOVERY_BAND_H: c_int = 46;

#[derive(Clone, Copy)]
pub struct RecoveryLayout {
    pub banner: RECT,
    pub button: RECT,
    pub dismiss: RECT,
}

/// Shared hit rects for the crash auto-recovery banner. Paint pushes these
/// exact rects into `hits`, so a click always matches the painted button.
pub fn compute_recovery_layout(band: RECT) -> RecoveryLayout {
    let bh = band.height();
    let dismiss = RECT::new(band.right - 38, band.top + (bh - 26) / 2, band.right - 10, band.top + (bh - 26) / 2 + 26);
    let button = RECT::new(dismiss.left - 292, band.top + (bh - 30) / 2, dismiss.left - 10, band.top + (bh - 30) / 2 + 30);
    RecoveryLayout { banner: band, button, dismiss }
}

#[derive(Clone)]
pub struct PlayLayout {
    pub hero: RECT,
    pub banner: RECT,
    pub recovery_band: RECT,
    pub strip: RECT,
    pub strip_label: RECT,
    pub controls: [(RECT, PlayControl); 8],
    pub hint: RECT,
    pub actions: RECT,
    pub launch: RECT,
    pub cache: RECT,
    pub alert: RECT,
    pub left_card: RECT,
    pub right_card: RECT,
}

/// Pure geometry for the decluttered PLAY tab. `alert_h` is 0 when there is no
/// crash / onboarding / auto-doctor card; the two bottom cards always follow.
pub fn compute_play_layout(r: RECT, non_nvidia: bool, alert_h: i32, recovery: bool) -> PlayLayout {
    let hero = RECT::new(r.left, r.top + 10, r.right, r.top + 188);
    let banner_shift = if non_nvidia { NON_NVIDIA_BANNER_H + 8 } else { 0 };
    let banner = RECT::new(r.left, hero.bottom + 8, r.right, hero.bottom + 8 + NON_NVIDIA_BANNER_H);

    let strip = RECT::new(r.left, hero.bottom + 14 + banner_shift, r.right, hero.bottom + 144 + banner_shift);
    let strip_label = RECT::new(strip.left + 12, strip.top + 4, strip.right - 12, strip.top + 24);
    let gap = 8;
    let top_w = (strip.width() - 24 - gap * 3) / 4;
    let bot_w = top_w;
    let y1 = strip.top + 26;
    let y2 = strip.top + 70;
    let x = |i: i32, w: i32| strip.left + 12 + i * (w + gap);
    let controls = [
        (RECT::new(x(0, top_w), y1, x(0, top_w) + top_w, y1 + 38), PlayControl::Runner),
        (RECT::new(x(1, top_w), y1, x(1, top_w) + top_w, y1 + 38), PlayControl::Dlss),
        (RECT::new(x(2, top_w), y1, x(2, top_w) + top_w, y1 + 38), PlayControl::FrameGen),
        (RECT::new(x(3, top_w), y1, x(3, top_w) + top_w, y1 + 38), PlayControl::Resolution),
        (RECT::new(x(0, bot_w), y2, x(0, bot_w) + bot_w, y2 + 34), PlayControl::FpsCap),
        (RECT::new(x(1, bot_w), y2, x(1, bot_w) + bot_w, y2 + 34), PlayControl::Mods),
        (RECT::new(x(2, bot_w), y2, x(2, bot_w) + bot_w, y2 + 34), PlayControl::GameKbm),
        (RECT::new(x(3, bot_w), y2, x(3, bot_w) + bot_w, y2 + 34), PlayControl::MapReticleFix),
    ];
    let hint = RECT::new(strip.left + 12, strip.top + 106, strip.right - 12, strip.top + 128);

    let actions = RECT::new(r.left, strip.bottom + 14, r.right, strip.bottom + 92);
    let cache_w = 212;
    let cache = RECT::new(actions.right - cache_w, actions.top, actions.right, actions.bottom);
    let launch = RECT::new(actions.left, actions.top, cache.left - gap, actions.bottom);

    let recovery_band = if recovery {
        RECT::new(r.left, actions.bottom + 10, r.right, actions.bottom + 10 + RECOVERY_BAND_H)
    } else {
        RECT::new(r.left, actions.bottom, r.left, actions.bottom)
    };
    let recovery_shift = if recovery { RECOVERY_BAND_H + 10 } else { 0 };
    // Keep at least 140px for the two bottom cards, even in a small window.
    let room = (r.bottom - actions.bottom - 152 - recovery_shift).max(0);
    let ah = if alert_h > 0 { alert_h.min(room) } else { 0 };
    let alert = if ah > 0 {
        RECT::new(r.left, actions.bottom + 12 + recovery_shift, r.right, actions.bottom + 12 + recovery_shift + ah)
    } else {
        RECT::new(r.left, actions.bottom, r.left, actions.bottom)
    };
    let cards_top = if ah > 0 { alert.bottom + 12 } else { actions.bottom + 14 + recovery_shift };
    let card_w = (r.width() - gap) / 2;
    let left_card = RECT::new(r.left, cards_top, r.left + card_w, r.bottom - 2);
    let right_card = RECT::new(left_card.right + gap, cards_top, r.right, r.bottom - 2);

    PlayLayout { hero, banner, recovery_band, strip, strip_label, controls, hint, actions, launch, cache, alert, left_card, right_card }
}

unsafe fn draw_home(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    let non_nvidia = !ctx.sys.gpu_arch.is_nvidia()
        && !matches!(ctx.sys.gpu_arch, crate::diagnostics::GpuArch::Unknown);
    let needs_refresh = ctx.settings.cache_needs_refresh(ctx.audit.shader_cache_ready);
    let setup_needed = ctx.settings.exe.trim().is_empty()
        || !std::path::Path::new(&ctx.settings.exe).is_file()
        || !ctx.settings.resolved_runner().is_file()
        || (ctx.sys.gpu_arch.is_nvidia()
            && !crate::runners::has_dlss_dlls_beside(&ctx.settings.resolved_runner()))
        || !ctx.audit.shader_cache_ready;
    let doctor = ctx.auto_doctor.filter(|d| d.recommended_fix.is_some());
    let has_alert = ctx.last_crash.is_some() || setup_needed || doctor.is_some();
    let recovery = ctx.recovery.filter(|_| ctx.session.is_none());
    let l = compute_play_layout(r, non_nvidia, if has_alert { 96 } else { 0 }, recovery.is_some());

    // ── Hero (EDITION VI neon palette / logo / wordmark are untouched) ───────────
    let hero_r = l.hero;
    rounded_rect(hdc, hero_r, COL_PANEL, COL_BORDER, 18);
    let inner = RECT::new(hero_r.left + 2, hero_r.top + 2, hero_r.right - 2, hero_r.bottom - 2);
    let pal = theme_palette(&ctx.settings.theme);
    fill_gradient(hdc, inner, pal.hero_l, pal.hero_r, false);
    fill_gradient(hdc, RECT::new(inner.left + 14, inner.top, inner.right - 14, inner.top + 3), COL_PINK, COL_CYAN, false);

    if let Some(logo) = ctx.logo {
        let side = (hero_r.height() - 24).clamp(108, 148);
        let lx = hero_r.right - side - 28;
        let ly = hero_r.top + (hero_r.height() - side) / 2;
        logo.draw(hdc, RECT::new(lx, ly, lx + side, ly + side), 245);
    }

    let tx = hero_r.left + 28;
    let tw = (hero_r.width() - 260).max(280);
    let active_tag = if crate::runners::has_dlss_dlls_beside(&ctx.settings.resolved_runner()) {
        "DLSS + FG READY"
    } else {
        ctx.settings.active_runner_kind().badge()
    };
    let gpu_eyebrow = if ctx.sys.gpu_name.is_empty() {
        format!("DETECTING GPU  ·  {}  ·  v{APP_VERSION}", active_tag)
    } else if ctx.sys.vram_gb > 0.5 {
        format!(
            "{}  ·  {:.0} GB VRAM  ·  {}",
            ctx.sys.gpu_name.to_ascii_uppercase(),
            ctx.sys.vram_gb,
            active_tag
        )
    } else {
        format!("{}  ·  {}", ctx.sys.gpu_name.to_ascii_uppercase(), active_tag)
    };
    draw_text(hdc, &gpu_eyebrow, RECT::new(tx, hero_r.top + 12, tx + tw, hero_r.top + 34), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    // Generous rects (70px) give Oswald's descenders room so neither line clips.
    draw_text(hdc, "GAME MASTER 6", RECT::new(tx + 2, hero_r.top + 38, tx + tw + 4, hero_r.top + 108), ctx.fonts.hero, rgb(16, 6, 28), DT_LEFT | DT_SINGLELINE);
    draw_text(hdc, "GAME MASTER 6", RECT::new(tx - 1, hero_r.top + 36, tx + tw, hero_r.top + 106), ctx.fonts.hero, COL_WHITE, DT_LEFT | DT_SINGLELINE);
    draw_text(hdc, "EDITION VI", RECT::new(tx + 2, hero_r.top + 98, tx + tw + 4, hero_r.top + 168), ctx.fonts.hero, rgb(16, 6, 28), DT_LEFT | DT_SINGLELINE);
    draw_text(hdc, "EDITION VI", RECT::new(tx - 1, hero_r.top + 96, tx + tw, hero_r.top + 166), ctx.fonts.hero, COL_PINK, DT_LEFT | DT_SINGLELINE);

    if non_nvidia {
        rounded_rect(hdc, l.banner, COL_AMBER_BG, COL_AMBER, 10);
        draw_text(hdc, crate::presets::NvidiaGen::non_nvidia_warning(), RECT::new(l.banner.left + 14, l.banner.top, l.banner.right - 14, l.banner.bottom), ctx.fonts.small_bold, COL_AMBER, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    // ── One Quick Config Strip (the only controls on PLAY) ───────────────────
    rounded_rect(hdc, l.strip, COL_PANEL, COL_BORDER, 14);
    let quick_title = format!(
        "QUICK CONFIG · {}",
        crate::presets::detect_active_preset(ctx.settings, ctx.sys).label()
    );
    draw_text(hdc, &quick_title, l.strip_label, ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    let selected_runner = ctx.settings.resolved_runner();
    let patched_runner = crate::runners::viper_aware_runner_path();
    let auto_patch_runner = ctx.settings.viper_mods && ctx.settings.active_runner_kind().is_victory_family()
        && patched_runner.is_file();
    let effective_runner = if auto_patch_runner { &patched_runner } else { &selected_runner };
    let r_name = effective_runner.parent().and_then(|p| p.file_name())
        .map(|name| name.to_string_lossy().into_owned()).unwrap_or_else(|| "victory".into());
    let dlss_active = ctx.settings.dlss_mode.trim().to_ascii_lowercase() != "off";
    let res_lbl = if ctx.settings.display_mode.trim() == "1920x1080" { "1080p" } else { "1440p" };
    let (fps, _us) = crate::launcher::frame_pacer_env(ctx.settings.frame_pacer);
    let fps_lbl = if fps == 1000 { "FPS: UNCAPPED".to_string() } else { format!("FPS: {fps} CAP") };
    let reticle_supported = crate::runners::is_viper_aware_runner(effective_runner);
    let runner_ready = effective_runner.is_file();
    let title_ready = std::path::Path::new(&ctx.settings.exe).is_file();
    let labels = [
        if runner_ready { format!("RUNNER · {r_name}") } else { "SET UP RUNNER".into() },
        ctx.settings.dlss_mode_label().to_string(),
        ctx.settings.framegen_label(),
        format!("RES: {res_lbl}"),
        fps_lbl,
        format!("MODS: {}", if ctx.settings.viper_mods { "ON" } else { "OFF" }),
        format!("GAME KBM: {}", if ctx.settings.game_kbm { "ON" } else { "OFF" }),
        if !reticle_supported { "MAP FIX: N/A" } else if ctx.settings.map_reticle_fix {
            "MAP FIX: ON"
        } else { "MAP FIX: OFF" }.into(),
    ];
    for ((rect, control), label) in l.controls.iter().zip(labels.iter()) {
        let accent = match control {
            PlayControl::Dlss => if dlss_active { COL_EMERALD } else { COL_MUTED },
            PlayControl::FrameGen => if ctx.settings.framegen_x > 0 && dlss_active { COL_CYAN } else { COL_MUTED },
            PlayControl::Mods => if ctx.settings.viper_mods { COL_EMERALD } else { COL_MUTED },
            PlayControl::GameKbm => if ctx.settings.game_kbm { COL_MUTED } else { COL_EMERALD },
            PlayControl::Resolution => if res_lbl == "1080p" { COL_EMERALD } else { COL_CYAN },
            PlayControl::FpsCap => if fps == 1000 { COL_EMERALD } else { COL_AMBER },
            PlayControl::Runner => COL_CYAN,
            PlayControl::MapReticleFix if !reticle_supported => {
                draw_pill(hdc, *rect, label, ctx.fonts.small_bold, COL_PANEL, COL_MUTED, COL_BORDER);
                continue;
            }
            PlayControl::MapReticleFix => if ctx.settings.map_reticle_fix { COL_EMERALD } else { COL_MUTED },
        };
        let target = if *control == PlayControl::Runner && !runner_ready { Target::Nav(2) } else { control.target() };
        draw_button(hdc, *rect, label, ctx.fonts.small_bold, ctx.hover == target, accent, target, hits);
    }
    let play_hint = if ctx.pending_launch {
        "Checking game files, preparing mods and starting the runner."
    } else if ctx.settings.viper_mods && !reticle_supported {
        "Mods use the 1080p fallback until a compatible patched runner is installed."
    } else if ctx.settings.viper_mods {
        "The VIper-aware runner is selected automatically for this modded launch."
    } else {
        "Open Mod Studio to set up your VIper modules and menu controls."
    };
    draw_text(hdc, play_hint, l.hint, ctx.fonts.small, COL_DIM, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    // ── Primary LAUNCH CTA + compact CACHE pill ───────────────────────────────
    let play_r = l.launch;
    let play_active = ctx.session.is_some();
    let play_target = if play_active {
        Target::LaunchOrStop
    } else if !title_ready {
        Target::BrowseExe
    } else if !runner_ready {
        Target::Nav(2)
    } else {
        Target::LaunchOrStop
    };
    let play_bd = if ctx.hover == play_target { COL_WHITE } else if play_active { COL_CORAL } else { COL_ORANGE };
    rounded_rect(hdc, play_r, if play_active { COL_CORAL } else { COL_PINK }, play_bd, 14);
    let play_in = RECT::new(play_r.left + 2, play_r.top + 2, play_r.right - 2, play_r.bottom - 2);
    if play_active {
        fill_gradient(hdc, play_in, COL_CORAL, rgb(176, 28, 62), false);
    } else {
        fill_gradient(hdc, play_in, COL_PINK, COL_ORANGE, false);
    }
    let play_lbl = if ctx.pending_launch {
        "STARTING…".into()
    } else if let Some(sess) = ctx.session {
        let secs = sess.started_at.elapsed().as_secs();
        format!("■  STOP GAME ({:02}:{:02})", secs / 60, secs % 60)
    } else if !title_ready {
        "SELECT GAME".into()
    } else if !runner_ready {
        "SET UP RUNNER".into()
    } else {
        "▶  LAUNCH".into()
    };
    let modded = ctx.settings.viper_mods && ctx.settings.active_runner_kind().is_victory_family();
    let (console, output) = if modded {
        if crate::runners::modded_native_1440(ctx.settings, reticle_supported) {
            ("SERIES X".into(), "1440p")
        } else {
            ("SERIES S".into(), "1080p")
        }
    } else {
        (ctx.settings.console_model.to_ascii_uppercase(), res_lbl)
    };
    let play_sub = if ctx.pending_launch || ctx.session.is_some() {
        ctx.status_text.to_string()
    } else if !title_ready {
        "Choose the executable for your game installation".into()
    } else if !runner_ready {
        "Open Runners to install or select a compatibility runner".into()
    } else {
        format!("{r_name}  ·  {console}  ·  {output}")
    };
    draw_text(hdc, &play_lbl, RECT::new(play_r.left + 14, play_r.top + 10, play_r.right - 14, play_r.top + 52), ctx.fonts.title, COL_WHITE, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    draw_text(hdc, &play_sub, RECT::new(play_r.left + 14, play_r.top + 50, play_r.right - 14, play_r.bottom - 10), ctx.fonts.small_bold, rgb(255, 232, 240), DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    if !ctx.pending_launch { hits.push((play_r, play_target)); }

    let prep_prog = ctx.session.as_ref().filter(|s| s.kind == crate::launcher::ProcessKind::Prepare).map(|s| s.parsed_progress.unwrap_or(2));
    let cache_ready = ctx.audit.shader_cache_ready && !needs_refresh && !ctx.cache_hash_mismatch;
    let tip_warning = ctx.system_tip.0 && !ctx.system_tip.1.is_empty();
    let cache_bg = if cache_ready { COL_EMERALD_BG } else if prep_prog.is_some() || tip_warning { COL_AMBER_BG } else { COL_CYAN_BG };
    let cache_fg = if cache_ready { COL_EMERALD } else if prep_prog.is_some() || tip_warning { COL_AMBER } else { COL_CYAN };
    rounded_rect(hdc, l.cache, cache_bg, if ctx.hover == Target::Prepare { COL_WHITE } else { cache_fg }, 14);
    let cache_lbl = if let Some(pct) = prep_prog {
        format!("PREPARING {pct}%")
    } else if !ctx.audit.shader_cache_ready {
        "PREPARE CACHE".into()
    } else if needs_refresh {
        "CACHE STALE · PREPARE".into()
    } else {
        "✓ CACHE READY".into()
    };
    draw_text(hdc, &cache_lbl, RECT::new(l.cache.left + 8, l.cache.top, l.cache.right - 8, l.cache.bottom), ctx.fonts.small_bold, cache_fg, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    hits.push((l.cache, Target::Prepare));

    // ── Crash auto-recovery: slim banner, never a modal, never touches saves ──
    if let Some(reason) = recovery {
        let rec = compute_recovery_layout(l.recovery_band);
        rounded_rect(hdc, rec.banner, COL_CORAL_BG, COL_AMBER, 10);
        draw_text(
            hdc,
            &format!("EARLY EXIT · {reason}"),
            RECT::new(rec.banner.left + 12, rec.banner.top, rec.button.left - 8, rec.banner.bottom),
            ctx.fonts.small,
            COL_TEXT,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        draw_button(
            hdc,
            rec.button,
            "SAFE LAUNCH (1080p \u{00B7} Stock Runner)",
            ctx.fonts.small_bold,
            ctx.hover == Target::SafeLaunch,
            COL_EMERALD,
            Target::SafeLaunch,
            hits,
        );
        draw_button(
            hdc,
            rec.dismiss,
            "\u{00D7}",
            ctx.fonts.small_bold,
            ctx.hover == Target::DismissRecovery,
            COL_MUTED,
            Target::DismissRecovery,
            hits,
        );
    }

    // ── Single actionable alert band (no green system-tip bar, no playtime bar) ─
    if l.alert.height() > 0 {
        let cr = l.alert;
        if let Some((code_tag, diag, _log_path)) = ctx.last_crash {
            rounded_rect(hdc, cr, COL_CORAL_BG, COL_BORDER, 12);
            draw_text(hdc, &format!("CRASH SUMMARY · EXIT {code_tag}"), RECT::new(cr.left + 16, cr.top + 10, cr.right - 386, cr.top + 32), ctx.fonts.small_bold, COL_CORAL, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            draw_text(hdc, diag, RECT::new(cr.left + 16, cr.top + 36, cr.right - 386, cr.bottom - 10), ctx.fonts.small, COL_TEXT, DT_LEFT | DT_VCENTER | DT_WORDBREAK);
            let dis_r = RECT::new(cr.right - 46, cr.top + 14, cr.right - 12, cr.top + 44);
            let zip_r = RECT::new(dis_r.left - 108, cr.top + 14, dis_r.left - 6, cr.top + 50);
            let log_r = RECT::new(zip_r.left - 96, cr.top + 14, zip_r.left - 6, cr.top + 50);
            if crate::guardian::has_last_known_good() {
                let sb_r = RECT::new(log_r.left - 116, cr.top + 14, log_r.left - 6, cr.top + 50);
                draw_button(hdc, sb_r, "SAFE BOOT", ctx.fonts.small_bold, ctx.hover == Target::SafeBootRollback, COL_EMERALD, Target::SafeBootRollback, hits);
            }
            draw_button(hdc, log_r, "OPEN LOG", ctx.fonts.small_bold, ctx.hover == Target::OpenCurrentLog, COL_CYAN, Target::OpenCurrentLog, hits);
            draw_button(hdc, zip_r, "EXPORT ZIP", ctx.fonts.small_bold, ctx.hover == Target::ExportAiBundle, COL_AMBER, Target::ExportAiBundle, hits);
            draw_button(hdc, dis_r, "\u{00D7}", ctx.fonts.small_bold, ctx.hover == Target::DismissCrash, COL_MUTED, Target::DismissCrash, hits);
        } else if setup_needed {
            rounded_rect(hdc, cr, COL_PANEL, COL_BORDER, 12);
            draw_text(hdc, "3-STEP FIRST-RUN ONBOARDING", RECT::new(cr.left + 16, cr.top + 10, cr.right - 360, cr.top + 32), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            let step1 = if !ctx.settings.game_dir.trim().is_empty() && std::path::Path::new(&ctx.settings.game_dir).is_dir() { "1. Game Folder: OK" } else { "1. Pick Game Folder" };
            let step2 = if ctx.settings.resolved_runner().is_file() { "2. NVIDIA Auto-Setup: OK" } else { "2. Click 1-Click NVIDIA Auto-Setup" };
            let step3 = if ctx.settings.active_preset.eq_ignore_ascii_case("auto") { "3. Hit Play (AUTO pre-selected)" } else { "3. Hit Play" };
            draw_text(hdc, &format!("{step1}  ·  {step2}  ·  {step3}"), RECT::new(cr.left + 16, cr.top + 38, cr.right - 360, cr.bottom - 10), ctx.fonts.small, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            let auto_r = RECT::new(cr.right - 292, cr.top + 20, cr.right - 14, cr.bottom - 20);
            draw_button(hdc, auto_r, "1-CLICK AUTO-SETUP", ctx.fonts.small_bold, ctx.hover == Target::OneClickAutoSetup, COL_EMERALD, Target::OneClickAutoSetup, hits);
            let br_r = RECT::new(auto_r.left - 134, cr.top + 20, auto_r.left - 8, cr.bottom - 20);
            draw_button(hdc, br_r, "BROWSE EXE...", ctx.fonts.small_bold, ctx.hover == Target::BrowseExe, COL_AMBER, Target::BrowseExe, hits);
        } else if let Some(doc) = doctor {
            rounded_rect(hdc, cr, COL_PANEL, COL_BORDER, 12);
            let hdr = format!(
                "AUTO-DOCTOR · {} · {:.2} FPS AVG ({:.1}–{:.1}) · GPU {:.1} MS",
                doc.diagnosis.to_ascii_uppercase(), doc.avg_fps, doc.min_fps, doc.max_fps, doc.gpu_ms
            );
            draw_text(hdc, &hdr, RECT::new(cr.left + 16, cr.top + 10, cr.right - 360, cr.top + 32), ctx.fonts.small_bold, COL_AMBER, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            draw_text(hdc, &doc.advice, RECT::new(cr.left + 16, cr.top + 38, cr.right - 360, cr.bottom - 10), ctx.fonts.small, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            let cp_r = RECT::new(cr.right - 118, cr.top + 20, cr.right - 14, cr.bottom - 20);
            draw_button(hdc, cp_r, "COPY MD", ctx.fonts.small_bold, ctx.hover == Target::CopyBenchmarkMd, COL_CYAN, Target::CopyBenchmarkMd, hits);
            let mut next_right = cp_r.left - 8;
            if let Some(fix) = doc.recommended_fix {
                let fx_r = RECT::new(next_right - 136, cr.top + 20, next_right, cr.bottom - 20);
                draw_button(hdc, fx_r, fix.label(), ctx.fonts.small_bold, ctx.hover == Target::ApplyDoctorFix, COL_AMBER, Target::ApplyDoctorFix, hits);
                next_right = fx_r.left - 8;
            }
            if ctx.beats_baseline {
                let pr_r = RECT::new(next_right - 166, cr.top + 20, next_right, cr.bottom - 20);
                draw_button(hdc, pr_r, "PROMOTE BASELINE (+5%)", ctx.fonts.small_bold, ctx.hover == Target::PromoteBaseline, COL_EMERALD, Target::PromoteBaseline, hits);
            }
        }
    }

    // ── Two bottom cards: Live Hardware & Pre-Flight | Last Session ───────────
    let left_card = l.left_card;
    let right_card = l.right_card;
    rounded_rect(hdc, left_card, COL_PANEL, COL_BORDER, 14);
    let pf = crate::preflight::evaluate(ctx.settings, ctx.sys, ctx.audit);
    draw_text(hdc, "LIVE HARDWARE & PRE-FLIGHT", RECT::new(left_card.left + 14, left_card.top + 8, left_card.right - 14, left_card.top + 30), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    let bars_x = left_card.left + 14;
    let bars_w = ((left_card.width() - 36) * 48) / 100;
    let mut by = left_card.top + 36;
    let tex_pct: u32 = ctx.settings.texture_room_percent.trim().parse().unwrap_or(85);
    let vram_gb = if ctx.sys.vram_gb > 0.5 { ctx.sys.vram_gb } else { 12.0 };
    let ceil_mb = ((vram_gb * 1024.0) * (tex_pct as f64 / 100.0)) as u32;
    let ram_used = (ctx.sys.total_ram_gb - ctx.sys.avail_ram_gb).max(0.0);
    let ram_pct = ctx.ram_history.last().copied().unwrap_or(ctx.sys.mem_load_pct.min(100));
    let com_used = (ctx.sys.total_commit_gb - ctx.sys.avail_commit_gb).max(0.0);
    let com_pct = ctx.commit_history.last().copied().unwrap_or(0);
    let bar_rows = [
        (format!("VRAM {:.1}G · {}% CEIL (~{} MB)", vram_gb, tex_pct, ceil_mb), tex_pct.clamp(5, 100), if tex_pct >= 92 { COL_AMBER } else { COL_EMERALD }),
        (format!("RAM {:.1}/{:.1} GB ({}%)", ram_used, ctx.sys.total_ram_gb, ram_pct), ram_pct.clamp(2, 100), if ram_pct >= 88 { COL_CORAL } else { COL_CYAN }),
        (format!("COMMIT {:.1}/{:.1} GB ({}%)", com_used, ctx.sys.total_commit_gb, com_pct), com_pct.clamp(2, 100), if com_pct >= 88 { COL_CORAL } else if com_pct >= 72 { COL_AMBER } else { COL_PINK }),
    ];
    for (lbl, pct, col) in bar_rows {
        if by + 24 > left_card.bottom - 6 { break; }
        draw_text(hdc, &lbl, RECT::new(bars_x, by, bars_x + bars_w, by + 16), ctx.fonts.small, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        draw_progress_bar(hdc, RECT::new(bars_x, by + 17, bars_x + bars_w, by + 23), pct, col);
        by += 27;
    }
    let chk_x = bars_x + bars_w + 14;
    let mut cy = left_card.top + 36;
    for (ok, msg) in &pf.checks {
        if cy + 16 > left_card.bottom - 6 { break; }
        let prefix = if *ok { "✓ " } else { "! " };
        draw_text(hdc, &format!("{prefix}{msg}"), RECT::new(chk_x, cy, left_card.right - 12, cy + 16), ctx.fonts.small, if *ok { COL_EMERALD } else { COL_AMBER }, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        cy += 17;
    }

    rounded_rect(hdc, right_card, COL_PANEL, COL_BORDER, 14);
    let vlog_r = RECT::new(right_card.right - 104, right_card.top + 8, right_card.right - 12, right_card.top + 30);
    draw_button(hdc, vlog_r, "VIEW LOGS", ctx.fonts.small_bold, ctx.hover == Target::ViewLogsQuick, COL_CYAN, Target::ViewLogsQuick, hits);
    draw_text(hdc, "LAST SESSION", RECT::new(right_card.left + 14, right_card.top + 8, vlog_r.left - 8, right_card.top + 30), ctx.fonts.small_bold, COL_ORANGE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let ry = right_card.top + 36;
    let sess_summary = if let Some(rec) = ctx.recent_sessions.iter().find(|rec| {
        rec.duration_secs >= 5 && rec.kind.eq_ignore_ascii_case(crate::launcher::ProcessKind::Game.label())
    }) {
        format!("{} · {} · {}s · {} · {}", rec.runner, rec.console, rec.duration_secs, rec.peak_fps, ctx.playtime_label)
    } else {
        format!("No completed session recorded yet · {}", ctx.playtime_label)
    };
    draw_text(hdc, &sess_summary, RECT::new(right_card.left + 14, ry, right_card.right - 14, ry + 18), ctx.fonts.small_bold, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
}

unsafe fn draw_viper_panel(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    draw_text(
        hdc,
        "RUNNERS / VIPER MODS",
        RECT::new(r.left + 24, r.top + 14, r.right - 130, r.top + 44),
        ctx.fonts.heading,
        COL_WHITE,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    let back_r = RECT::new(r.right - 116, r.top + 16, r.right - 20, r.top + 48);
    draw_button(
        hdc,
        back_r,
        "BACK",
        ctx.fonts.small_bold,
        ctx.hover == Target::ViperPanelBack,
        COL_CYAN,
        Target::ViperPanelBack,
        hits,
    );
    draw_line(hdc, r.left + 24, r.top + 54, r.right - 24, r.top + 54, COL_BORDER, 1);

    let installed = crate::viper::is_installed();
    let ver = crate::viper::installed_version();
    let ver_txt = if !ver.is_empty() {
        format!("v{} \u{00B7} installed", ver)
    } else if installed {
        "installed (version unknown)".to_string()
    } else {
        "not installed".to_string()
    };
    draw_text(
        hdc,
        &format!("VIper: {}", ver_txt),
        RECT::new(r.left + 24, r.top + 62, r.right - 24, r.top + 86),
        ctx.fonts.small_bold,
        if installed { COL_EMERALD } else { COL_AMBER },
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text(
        hdc,
        "Compatibility: VIctory-NVIDIA Bridge (victory.exe + <game>.viper)",
        RECT::new(r.left + 24, r.top + 88, r.right - 24, r.top + 110),
        ctx.fonts.small,
        COL_CYAN,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text(
        hdc,
        crate::viper::TRAINER_HOTKEYS,
        RECT::new(r.left + 24, r.top + 112, r.right - 24, r.top + 172),
        ctx.fonts.small,
        COL_TEXT,
        DT_LEFT | DT_WORDBREAK,
    );

    let btn_y = r.top + 180;
    let b1 = RECT::new(r.left + 24, btn_y, r.left + 212, btn_y + 34);
    draw_button(
        hdc,
        b1,
        "CHECK & UPDATE VIPER",
        ctx.fonts.small_bold,
        ctx.hover == Target::ViperCheckUpdate,
        COL_CYAN,
        Target::ViperCheckUpdate,
        hits,
    );
    let mut bx = b1.right + 10;
    if ctx.viper_update_ready {
        let b2 = RECT::new(bx, btn_y, bx + 154, btn_y + 34);
        draw_button(
            hdc,
            b2,
            "INSTALL UPDATE",
            ctx.fonts.small_bold,
            ctx.hover == Target::ViperInstallUpdate,
            COL_EMERALD,
            Target::ViperInstallUpdate,
            hits,
        );
        bx = b2.right + 10;
    }
    let b3 = RECT::new(bx, btn_y, bx + 118, btn_y + 34);
    draw_button(
        hdc,
        b3,
        "ROLLBACK",
        ctx.fonts.small_bold,
        ctx.hover == Target::ViperRollback,
        COL_AMBER,
        Target::ViperRollback,
        hits,
    );
    bx = b3.right + 10;
    let br = RECT::new(bx, btn_y, bx + 112, btn_y + 34);
    draw_button(
        hdc,
        br,
        "RE-PATCH",
        ctx.fonts.small_bold,
        ctx.hover == Target::ViperRepatch,
        COL_CYAN,
        Target::ViperRepatch,
        hits,
    );
    bx = br.right + 10;
    let b4 = RECT::new(bx, btn_y, bx + 168, btn_y + 34);
    draw_button(
        hdc,
        b4,
        "OPEN MODS FOLDER",
        ctx.fonts.small_bold,
        ctx.hover == Target::ViperOpenModsDir,
        COL_TEXT,
        Target::ViperOpenModsDir,
        hits,
    );

    let status_y = btn_y + 42;
    let status_txt = if ctx.viper_status.is_empty() { "Ready" } else { ctx.viper_status };
    draw_text(
        hdc,
        status_txt,
        RECT::new(r.left + 24, status_y, r.right - 24, status_y + 24),
        ctx.fonts.small,
        if ctx.viper_update_ready { COL_EMERALD } else { COL_MUTED },
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let list_top = status_y + 30;
    if list_top + 60 > r.bottom {
        return;
    }
    let list_r = RECT::new(r.left + 20, list_top, r.right - 20, r.bottom - 14);
    rounded_rect(hdc, list_r, COL_SIDEBAR, COL_BORDER, 12);
    let game_dir = std::path::Path::new(&ctx.settings.game_dir);
    let mods = crate::viper::scan_mods(game_dir);
    let count = crate::viper::active_mod_count(game_dir);
    draw_text(
        hdc,
        &format!("INSTALLED MODS \u{00B7} {} ACTIVE", count),
        RECT::new(list_r.left + 14, list_r.top + 8, list_r.right - 14, list_r.top + 30),
        ctx.fonts.small_bold,
        COL_CYAN,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    draw_text(
        hdc,
        "\u{25CF} Ready for Custom Rust Mods",
        RECT::new(list_r.left + 14, list_r.top + 30, list_r.right - 14, list_r.top + 50),
        ctx.fonts.small,
        COL_EMERALD,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let mut y = list_r.top + 54;
    if mods.is_empty() {
        draw_text(
            hdc,
            "No mods detected. Add a .dll to the mods folder, then rescan from the RUNNERS tab.",
            RECT::new(list_r.left + 14, y, list_r.right - 14, y + 24),
            ctx.fonts.small,
            COL_MUTED,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        return;
    }
    for (idx, m) in mods.iter().enumerate() {
        if y + 40 > list_r.bottom - 6 {
            break;
        }
        let row = RECT::new(list_r.left + 10, y, list_r.right - 10, y + 38);
        rounded_rect(hdc, row, COL_PANEL, COL_BORDER, 8);
        let state = if m.enabled { "ON" } else { "OFF" };
        let col = if m.enabled { COL_EMERALD } else { COL_DIM };
        draw_text(
            hdc,
            &format!("{}  [{}]", m.name, state),
            RECT::new(row.left + 12, row.top, row.right - 104, row.bottom),
            ctx.fonts.small,
            col,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        let tgl = RECT::new(row.right - 96, row.top + 5, row.right - 8, row.bottom - 5);
        draw_button(
            hdc,
            tgl,
            "TOGGLE",
            ctx.fonts.small_bold,
            ctx.hover == Target::ViperToggleMod(idx),
            COL_CYAN,
            Target::ViperToggleMod(idx),
            hits,
        );
        y += 44;
    }
}

unsafe fn draw_runners(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    rounded_rect(hdc, r, COL_PANEL, COL_BORDER, 16);
    if ctx.viper_panel {
        draw_viper_panel(hdc, r, ctx, hits);
        return;
    }
    draw_text(hdc, "MULTI-RUNNER HUB", RECT::new(r.left + 24, r.top + 16, (r.right - 590).max(r.left + 180), r.top + 46), ctx.fonts.heading, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let (sub, sub_col) = if let Some(ref err) = ctx.portwatch.error {
        (
            format!("Adapter: {}  ·  Sync failed: {}", ctx.settings.active_runner_kind().badge(), err),
            COL_AMBER,
        )
    } else {
        (
            format!("Adapter: {}  ·  Source: {} ({})", ctx.settings.active_runner_kind().badge(), ctx.portwatch.source_url, ctx.portwatch.synced_at),
            COL_CYAN,
        )
    };
    draw_text(hdc, &sub, RECT::new(r.left + 24, r.top + 46, r.left + 560, r.top + 66), ctx.fonts.small, sub_col, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    // Clean 3-button Header (Cache tools sit neatly in the Installed Runners footer)
    let b_sync = RECT::new(r.right - 130, r.top + 20, r.right - 20, r.top + 54);
    let sync_lbl = if ctx.portwatch_syncing { "SYNCING..." } else { "SYNC LIVE" };
    draw_button(hdc, b_sync, sync_lbl, ctx.fonts.small_bold, ctx.hover == Target::SyncPortWatch, COL_PINK, Target::SyncPortWatch, hits);
    let b_pw = RECT::new(b_sync.left - 124, r.top + 20, b_sync.left - 10, r.top + 54);
    draw_button(hdc, b_pw, "TRACKERS.TXT", ctx.fonts.small_bold, ctx.hover == Target::OpenTrackersFile, COL_CYAN, Target::OpenTrackersFile, hits);
    let b_dir = RECT::new(b_pw.left - 124, r.top + 20, b_pw.left - 10, r.top + 54);
    draw_button(hdc, b_dir, "RUNNERS DIR", ctx.fonts.small_bold, ctx.hover == Target::OpenRunnersDir, COL_TEXT, Target::OpenRunnersDir, hits);
    let b_url = RECT::new(b_dir.left - 144, r.top + 20, b_dir.left - 10, r.top + 54);
    draw_button(hdc, b_url, "BUILD FROM URL...", ctx.fonts.small_bold, ctx.hover == Target::BuildCustomRepo, COL_EMERALD, Target::BuildCustomRepo, hits);
    let b_viper = RECT::new(b_url.left - 128, r.top + 20, b_url.left - 10, r.top + 54);
    draw_button(hdc, b_viper, "VIper Mods", ctx.fonts.small_bold, ctx.hover == Target::ViperPanelOpen, COL_PINK, Target::ViperPanelOpen, hits);

    draw_line(hdc, r.left + 24, r.top + 74, r.right - 24, r.top + 74, COL_BORDER, 1);

    let gap = 16;
    let left_w = ((r.width() - 48 - gap) * 46) / 100;
    let left_r = RECT::new(r.left + 20, r.top + 84, r.left + 20 + left_w, r.bottom - 16);
    let right_r = RECT::new(left_r.right + gap, r.top + 120, r.right - 20, r.bottom - 16);

    // LEFT PANE: Installed Local Runners
    rounded_rect(hdc, left_r, COL_SIDEBAR, COL_BORDER, 12);
    let add_r = RECT::new(left_r.right - 64, left_r.top + 8, left_r.right - 10, left_r.top + 32);
    draw_button(hdc, add_r, "ADD...", ctx.fonts.small_bold, ctx.hover == Target::BrowseRunner, COL_WHITE, Target::BrowseRunner, hits);
    let ref_r = RECT::new(add_r.left - 68, left_r.top + 8, add_r.left - 6, left_r.top + 32);
    draw_button(hdc, ref_r, "RESCAN", ctx.fonts.small_bold, ctx.hover == Target::RescanRunners, COL_MUTED, Target::RescanRunners, hits);
    let junk_r = RECT::new(ref_r.left - 74, left_r.top + 8, ref_r.left - 6, left_r.top + 32);
    draw_button(hdc, junk_r, "CLEANUP", ctx.fonts.small_bold, ctx.hover == Target::CleanJunkRunners, COL_AMBER, Target::CleanJunkRunners, hits);
    draw_text(hdc, "LOCAL PATCHED BUILDS", RECT::new(left_r.left + 14, left_r.top + 10, (junk_r.left - 6).max(left_r.left + 140), left_r.top + 30), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    let active_runner_lc = ctx.settings.resolved_runner().to_string_lossy().to_ascii_lowercase();
    let runners_root = runners_dir();
    let mut y = left_r.top + 42;
    let r_start = ctx.runner_scroll.min(ctx.runners.len().saturating_sub(1));
    for (idx, run) in ctx.runners.iter().enumerate().skip(r_start) {
        if y + 60 > left_r.bottom - 8 {
            break;
        }
        let cr = RECT::new(left_r.left + 10, y, left_r.right - 10, y + 58);
        let is_active = run.path.to_string_lossy().to_ascii_lowercase() == active_runner_lc;
        let hov = ctx.hover == Target::SelectRunner(idx);
        rounded_rect(
            hdc,
            cr,
            if is_active { COL_CYAN_BG } else if hov { COL_PANEL_HOVER } else { COL_PANEL },
            if is_active { COL_CYAN } else if hov { COL_BORDER_HI } else { COL_BORDER },
            10,
        );
        // Push SelectRunner FIRST so DEL / ROLLBACK / CycleRunnerKind sit on top in hit_test!
        hits.push((cr, Target::SelectRunner(idx)));

        let badge_r = RECT::new(cr.right - 154, cr.top + 14, cr.right - 10, cr.bottom - 14);
        let del_r = RECT::new(badge_r.left - 50, cr.top + 14, badge_r.left - 6, cr.bottom - 14);
        let in_runners = run.path.starts_with(&runners_root);
        let show_del = in_runners && !is_active;
        let slug_chk = crate::runners::runner_slug(&run.path, run.kind);
        let prof_tag = if Settings::has_runner_profile(&slug_chk) { " · PROF" } else { "" };
        let dlss_ready = crate::runners::has_dlss_dlls_beside(&run.path);
        let has_sdk_script = !dlss_ready
            && Settings::app_dir()
                .join("runners_src")
                .join(&slug_chk)
                .join("scripts")
                .join("get-nvidia-sdks.ps1")
                .is_file();
        let has_update = !run.repo.is_empty();
        let mut btn_right = if show_del { del_r.left - 6 } else { badge_r.left - 6 };
        let rb_r_opt = if run.has_backup {
            let rr = RECT::new(btn_right - 78, cr.top + 14, btn_right, cr.bottom - 14);
            btn_right = rr.left - 6;
            Some(rr)
        } else {
            None
        };
        let upd_r_opt = if has_update {
            let ur = RECT::new(btn_right - 68, cr.top + 14, btn_right, cr.bottom - 14);
            btn_right = ur.left - 6;
            Some(ur)
        } else {
            None
        };
        let sdk_r_opt = if has_sdk_script {
            let sr = RECT::new(btn_right - 80, cr.top + 14, btn_right, cr.bottom - 14);
            btn_right = sr.left - 6;
            Some(sr)
        } else {
            None
        };
        let text_right = btn_right - 6;

        let title_str = if !run.commit.is_empty() {
            format!("{}  ·  @{}{}", run.name, run.commit, prof_tag)
        } else {
            format!("{}{}", run.name, prof_tag)
        };
        draw_text(hdc, &title_str, RECT::new(cr.left + 12, cr.top + 6, text_right.max(cr.left + 120), cr.top + 26), ctx.fonts.body_bold, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let dlss_tag = if crate::runners::is_viper_aware_runner(&run.path) { "  ·  DLSS / FG + VIPER MODS" } else if dlss_ready { "  ·  DLSS / FG READY (F1 MENU · F3 STATS)" } else { "" };
        let sub_r = if !run.built_at.is_empty() {
            format!("{}  ·  Updated {}  ·  Cache: {}{}", run.size_label, run.built_at, run.cache_label, dlss_tag)
        } else {
            format!("{}  ·  Cache: {}{}", run.size_label, run.cache_label, dlss_tag)
        };
        draw_text(hdc, &sub_r, RECT::new(cr.left + 12, cr.top + 30, text_right.max(cr.left + 120), cr.bottom - 6), ctx.fonts.small, if dlss_ready { COL_EMERALD } else { COL_MUTED }, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        if is_active {
            draw_button(hdc, badge_r, ctx.settings.active_runner_kind().badge(), ctx.fonts.small_bold, ctx.hover == Target::CycleRunnerKind, COL_CYAN, Target::CycleRunnerKind, hits);
        } else {
            draw_pill(hdc, badge_r, run.kind.badge(), ctx.fonts.small_bold, COL_PANEL_ALT, COL_TEXT, COL_BORDER);
        }
        if show_del {
            draw_button(hdc, del_r, "DEL", ctx.fonts.small_bold, ctx.hover == Target::DeleteRunner(idx), COL_CORAL, Target::DeleteRunner(idx), hits);
        }
        if let Some(rb_r) = rb_r_opt {
            draw_button(hdc, rb_r, "ROLLBACK", ctx.fonts.small_bold, ctx.hover == Target::RollbackRunner(idx), COL_AMBER, Target::RollbackRunner(idx), hits);
        }
        if let Some(upd_r) = upd_r_opt {
            draw_button(hdc, upd_r, "UPDATE", ctx.fonts.small_bold, ctx.hover == Target::UpdateRunner(idx), COL_CYAN, Target::UpdateRunner(idx), hits);
        }
        if let Some(sdk_r) = sdk_r_opt {
            draw_button(hdc, sdk_r, "GET DLSS", ctx.fonts.small_bold, ctx.hover == Target::FetchNvidiaSdks(idx), COL_EMERALD, Target::FetchNvidiaSdks(idx), hits);
        }
        y += 64;
    }

    let cf_top = left_r.bottom - 42;
    if cf_top > y + 4 {
        let cw = (left_r.width() - 36) / 3;
        draw_button(hdc, RECT::new(left_r.left + 10, cf_top, left_r.left + 10 + cw, left_r.bottom - 8), "CACHE DIR", ctx.fonts.small_bold, ctx.hover == Target::OpenCacheDir, COL_ORANGE, Target::OpenCacheDir, hits);
        draw_button(hdc, RECT::new(left_r.left + 18 + cw, cf_top, left_r.left + 18 + cw * 2, left_r.bottom - 8), "BACKUP CACHE", ctx.fonts.small_bold, ctx.hover == Target::ExportCacheZip, COL_EMERALD, Target::ExportCacheZip, hits);
        draw_button(hdc, RECT::new(left_r.left + 26 + cw * 2, cf_top, left_r.right - 10, left_r.bottom - 8), "CLEAR CACHE", ctx.fonts.small_bold, ctx.hover == Target::ClearActiveCache, COL_CORAL, Target::ClearActiveCache, hits);
    }

    // RIGHT PANE: Real-Time PortWatch VI Scanner Feed
    rounded_rect(hdc, right_r, COL_SIDEBAR, COL_BORDER, 12);
    draw_text(hdc, "LIVE TRACKER & GITHUB FAILOVER FEED (SCROLLABLE)", RECT::new(right_r.left + 14, right_r.top + 10, right_r.right - 14, right_r.top + 30), ctx.fonts.small_bold, COL_PINK, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    if let Some(ref err) = ctx.portwatch.error {
        if ctx.portwatch.projects.is_empty() {
            draw_text(
                hdc,
                &format!("Could not reach portwatch-vi.xyz:
{err}

Click SYNC LIVE to retry or PORTWATCH VI to open in browser."),
                RECT::new(right_r.left + 16, right_r.top + 44, right_r.right - 16, right_r.bottom - 16),
                ctx.fonts.body,
                COL_AMBER,
                DT_LEFT | DT_WORDBREAK,
            );
            return;
        }
    }

    if ctx.portwatch.projects.is_empty() {
        let msg = if ctx.portwatch_syncing {
            "Fetching live standings from https://portwatch-vi.xyz/tracker.json ..."
        } else {
            "Click SYNC LIVE to scan the latest EDITION VI PC ports, forks, and ray-tracing builds from portwatch-vi.xyz."
        };
        draw_text(hdc, msg, RECT::new(right_r.left + 16, right_r.top + 48, right_r.right - 16, right_r.top + 120), ctx.fonts.body, COL_MUTED, DT_LEFT | DT_WORDBREAK);
        return;
    }

    let mut py = right_r.top + 40;
    let start_idx = ctx.portwatch_scroll.min(ctx.portwatch.projects.len().saturating_sub(1));
    for (idx, proj) in ctx.portwatch.projects.iter().enumerate().skip(start_idx) {
        if py + 52 > right_r.bottom - 8 {
            break;
        }
        let pr = RECT::new(right_r.left + 10, py, right_r.right - 10, py + 48);
        rounded_rect(hdc, pr, if idx % 2 == 0 { COL_PANEL } else { COL_PANEL_ALT }, COL_BORDER, 10);

        let pct_r = RECT::new(pr.left + 8, pr.top + 10, pr.left + 68, pr.bottom - 10);
        let (pbg, pfg) = if proj.score >= 50.0 {
            (COL_EMERALD_BG, COL_EMERALD)
        } else if proj.score >= 30.0 {
            (COL_CYAN_BG, COL_CYAN)
        } else {
            (COL_PANEL_ALT, COL_MUTED)
        };
        let pct_txt = if proj.score > 0.0 { format!("{:.1}%", proj.score) } else { "LIVE".into() };
        draw_pill(hdc, pct_r, &pct_txt, ctx.fonts.small_bold, pbg, pfg, pfg);

        let name_lc = proj.name.to_ascii_lowercase();
        let slug_lc = proj.repo_slug();
        let repo_lc = proj.repo.to_ascii_lowercase();
        let matched_runner = ctx.runners.iter().find(|r| {
            matches_portwatch_project(r, &runners_root, &name_lc, &slug_lc, &repo_lc)
        });
        let installed = matched_runner.is_some();
        let remote_sha = ctx.portwatch.remote_sha_for(&proj.repo);
        let local_sha = matched_runner.map(|r| r.commit.as_str()).unwrap_or("");
        let has_new_commit = installed
            && !local_sha.is_empty()
            && remote_sha.map(|rs| !rs.eq_ignore_ascii_case(local_sha)).unwrap_or(false);
        let up_to_date = installed
            && !has_new_commit
            && matched_runner.map(|r| !r.built_at.is_empty()).unwrap_or(false);
        let has_repo = !proj.is_private && proj.repo.contains('/');
        let right_pad = if has_repo { 196 } else { 96 };

        let title = if proj.is_private {
            format!("{} (PRIVATE)", proj.name)
        } else if !proj.repo.is_empty() {
            format!("{}  ·  {}", proj.name, proj.repo)
        } else {
            proj.name.clone()
        };
        draw_text(hdc, &title, RECT::new(pct_r.right + 10, pr.top + 4, pr.right - right_pad, pr.top + 24), ctx.fonts.body_bold, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let detail = if !proj.summary.is_empty() {
            format!("{} — {}", proj.stage, proj.summary)
        } else {
            proj.stage.clone()
        };
        let detail = crate::portwatch::sanitize_tracker_text(&detail);
        draw_text(hdc, &detail, RECT::new(pct_r.right + 10, pr.top + 24, pr.right - right_pad, pr.bottom - 4), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

        let open_r = RECT::new(pr.right - 82, pr.top + 9, pr.right - 8, pr.bottom - 9);
        let lbl = if proj.is_private { "TRACK" } else { "GITHUB" };
        draw_button(hdc, open_r, lbl, ctx.fonts.small_bold, ctx.hover == Target::OpenPortWatchRepo(idx), COL_CYAN, Target::OpenPortWatchRepo(idx), hits);

        if has_repo {
            let build_r = RECT::new(open_r.left - 104, pr.top + 9, open_r.left - 6, pr.bottom - 9);
            if has_new_commit {
                let hov = ctx.hover == Target::BuildPortWatchRepo(idx);
                rounded_rect(hdc, build_r, if hov { rgb(86, 56, 16) } else { COL_AMBER_BG }, COL_AMBER, 8);
                draw_text(hdc, "⚡ NEW COMMIT", build_r, ctx.fonts.small_bold, if hov { COL_WHITE } else { COL_AMBER }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                hits.push((build_r, Target::BuildPortWatchRepo(idx)));
            } else if up_to_date {
                let hov = ctx.hover == Target::BuildPortWatchRepo(idx);
                rounded_rect(hdc, build_r, if hov { rgb(18, 72, 54) } else { COL_EMERALD_BG }, COL_EMERALD, 8);
                draw_text(hdc, "✓ UP TO DATE", build_r, ctx.fonts.small_bold, if hov { COL_WHITE } else { COL_EMERALD }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                hits.push((build_r, Target::BuildPortWatchRepo(idx)));
            } else {
                let blbl = if installed { "UPDATE" } else { "GET/BUILD" };
                let bcol = if installed { COL_CYAN } else { COL_PINK };
                draw_button(hdc, build_r, blbl, ctx.fonts.small_bold, ctx.hover == Target::BuildPortWatchRepo(idx), bcol, Target::BuildPortWatchRepo(idx), hits);
            }
        }
        py += 54;
    }
}

unsafe fn draw_library(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    rounded_rect(hdc, r, COL_PANEL, COL_BORDER, 16);

    // Header row (two-tier so buttons never collide with title at narrower widths)
    let b_bk = RECT::new(r.right - 134, r.top + 18, r.right - 20, r.top + 50);
    let bk_lbl = format!("BACKUP ({})", ctx.backup_count);
    draw_button(hdc, b_bk, &bk_lbl, ctx.fonts.small_bold, ctx.hover == Target::BackupSaves, COL_EMERALD, Target::BackupSaves, hits);
    let b_rst = RECT::new(b_bk.left - 114, r.top + 18, b_bk.left - 8, r.top + 50);
    draw_button(hdc, b_rst, "RESTORE", ctx.fonts.small_bold, ctx.hover == Target::RestoreLatestSave, COL_AMBER, Target::RestoreLatestSave, hits);
    let b_mod = RECT::new(b_rst.left - 102, r.top + 18, b_rst.left - 8, r.top + 50);
    let mod_lbl = format!("MODS ({})", ctx.mod_count);
    draw_button(hdc, b_mod, &mod_lbl, ctx.fonts.small_bold, ctx.hover == Target::OpenModsDir, COL_PINK, Target::OpenModsDir, hits);
    let b3 = RECT::new(b_mod.left - 98, r.top + 18, b_mod.left - 8, r.top + 50);
    draw_button(hdc, b3, "RESCAN", ctx.fonts.small_bold, ctx.hover == Target::Rescan, COL_CYAN, Target::Rescan, hits);

    draw_text(hdc, "TOOLS & ASSETS", RECT::new(r.left + 24, r.top + 16, (b3.left - 12).max(r.left + 160), r.top + 46), ctx.fonts.heading, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let sub = format!("Build {}  ·  {}  ·  {}", ctx.settings.version_label(), ctx.data_label, ctx.file_count_label);
    draw_text(hdc, &sub, RECT::new(r.left + 24, r.top + 46, (b3.left - 12).max(r.left + 220), r.top + 66), ctx.fonts.small, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    draw_line(hdc, r.left + 24, r.top + 80, r.right - 24, r.top + 80, COL_BORDER, 1);

    // Table header
    let mut y = r.top + 92;
    draw_text(hdc, "COMPONENT", RECT::new(r.left + 28, y, r.left + 230, y + 22), ctx.fonts.small_bold, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    draw_text(hdc, "STATUS", RECT::new(r.left + 240, y, r.left + 334, y + 22), ctx.fonts.small_bold, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    draw_text(hdc, "SIZE / DETAIL", RECT::new(r.left + 344, y, r.left + 536, y + 22), ctx.fonts.small_bold, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    draw_text(hdc, "RESOLVED PATH", RECT::new(r.left + 546, y, r.right - 28, y + 22), ctx.fonts.small_bold, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    y += 30;

    for (idx, item) in ctx.audit.items.iter().enumerate() {
        let row_r = RECT::new(r.left + 20, y, r.right - 20, y + 46);
        if row_r.bottom > r.bottom - 62 {
            break;
        }
        rounded_rect(hdc, row_r, if idx % 2 == 0 { COL_PANEL_ALT } else { COL_SIDEBAR }, COL_BORDER, 10);
        draw_text(hdc, item.name, RECT::new(row_r.left + 12, row_r.top + 4, row_r.left + 214, row_r.top + 24), ctx.fonts.body_bold, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        draw_text(hdc, item.role, RECT::new(row_r.left + 12, row_r.top + 24, row_r.left + 214, row_r.bottom - 4), ctx.fonts.small, COL_DIM, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        let pill_r = RECT::new(row_r.left + 220, row_r.top + 10, row_r.left + 314, row_r.bottom - 10);
        let is_optional = idx == 7;
        let (bg, fg, lbl) = if item.present {
            (COL_EMERALD_BG, COL_EMERALD, "FOUND")
        } else if is_optional {
            (COL_PANEL, COL_MUTED, "OPTIONAL")
        } else {
            (COL_CORAL_BG, COL_CORAL, "MISSING")
        };
        draw_pill(hdc, pill_r, lbl, ctx.fonts.small_bold, bg, fg, fg);

        draw_text(hdc, &item.detail, RECT::new(row_r.left + 324, row_r.top, row_r.left + 516, row_r.bottom), ctx.fonts.small_bold, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        draw_text(hdc, &item.path, RECT::new(row_r.left + 526, row_r.top, row_r.right - 14, row_r.bottom), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_PATH_ELLIPSIS);
        y += 52;
    }

    // Interactive Mod / Patch Toggle Strip (when items exist in mods\)
    if !ctx.mods.is_empty() && y + 40 <= r.bottom - 56 {
        let mr = RECT::new(r.left + 20, y + 2, r.right - 20, y + 36);
        rounded_rect(hdc, mr, COL_SIDEBAR, COL_BORDER, 8);
        draw_text(hdc, "MODS / PATCHES:", RECT::new(mr.left + 12, mr.top, mr.left + 130, mr.bottom), ctx.fonts.small_bold, COL_PINK, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let mut mx = mr.left + 134;
        for (mi, mitem) in ctx.mods.iter().enumerate() {
            let mw = 132;
            if mx + mw > mr.right - 10 { break; }
            let pr = RECT::new(mx, mr.top + 4, mx + mw, mr.bottom - 4);
            let hov = ctx.hover == Target::ToggleMod(mi);
            let lbl = format!("{} {}", if mitem.enabled { "●" } else { "○" }, mitem.name);
            rounded_rect(hdc, pr, if mitem.enabled { COL_EMERALD_BG } else if hov { COL_PANEL_HOVER } else { COL_PANEL }, if mitem.enabled { COL_EMERALD } else { COL_BORDER }, 6);
            draw_text(hdc, &lbl, pr, ctx.fonts.small_bold, if mitem.enabled { COL_EMERALD } else { COL_MUTED }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            hits.push((pr, Target::ToggleMod(mi)));
            mx += mw + 6;
        }
    }

    // Warnings footer inside Library (critical only; user can dismiss it)
    let warn = ctx.audit.warnings.first().filter(|w| Some(w.as_str()) != ctx.dismissed_warning);
    if let Some(warn) = warn {
        let wr = RECT::new(r.left + 20, r.bottom - 50, r.right - 20, r.bottom - 14);
        rounded_rect(hdc, wr, COL_AMBER_BG, COL_AMBER, 10);
        let close_r = RECT::new(wr.right - 36, wr.top + 6, wr.right - 8, wr.bottom - 6);
        rounded_rect(hdc, close_r, COL_AMBER_BG, COL_AMBER, 6);
        draw_text(hdc, "×", close_r, ctx.fonts.small_bold, COL_AMBER, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        hits.push((close_r, Target::DismissWarning));
        draw_text(hdc, &format!("NOTE: {warn}"), RECT::new(wr.left + 14, wr.top, wr.right - 44, wr.bottom), ctx.fonts.small_bold, COL_AMBER, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    } else {
        let fx_note = if ctx.settings.resolved_runner().to_string_lossy().to_ascii_lowercase().contains("ztrx") {
            "All core checks passed. Note: ztrx has no fidelityfx.rs — host FSR is inactive."
        } else {
            "All core build checks passed. Game files remain untouched on disk."
        };
        draw_text(hdc, fx_note, RECT::new(r.left + 24, r.bottom - 42, r.right - 24, r.bottom - 16), ctx.fonts.small, COL_EMERALD, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    }
}

unsafe fn draw_tuning(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    rounded_rect(hdc, r, COL_PANEL, COL_BORDER, 16);
    draw_text(hdc, "ADVANCED / ENGINEERING", RECT::new(r.left + 24, r.top + 16, r.left + 380, r.top + 46), ctx.fonts.heading, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    // Top-right header toolbar: V11 RESET | A/B TEST | HIGH | BALANCED | LOW
    let p3 = RECT::new(r.right - 104, r.top + 20, r.right - 20, r.top + 52);
    draw_button(hdc, p3, "LOW", ctx.fonts.small_bold, ctx.hover == Target::ApplyPreset(2), COL_AMBER, Target::ApplyPreset(2), hits);
    let p2 = RECT::new(p3.left - 118, r.top + 20, p3.left - 8, r.top + 52);
    draw_button(hdc, p2, "BALANCED", ctx.fonts.small_bold, ctx.hover == Target::ApplyPreset(1), COL_CYAN, Target::ApplyPreset(1), hits);
    let p1 = RECT::new(p2.left - 92, r.top + 20, p2.left - 8, r.top + 52);
    draw_button(hdc, p1, "HIGH", ctx.fonts.small_bold, ctx.hover == Target::ApplyPreset(0), COL_PINK, Target::ApplyPreset(0), hits);
    let ab_r = RECT::new(p1.left - 166, r.top + 20, p1.left - 8, r.top + 52);
    let ab_exp = crate::ab_bench::AbExperiment::from_id(&ctx.settings.ab_experiment);
    let ab_col = if ab_exp == crate::ab_bench::AbExperiment::Off { COL_MUTED } else { COL_EMERALD };
    draw_button(hdc, ab_r, ab_exp.label(), ctx.fonts.small_bold, ctx.hover == Target::CycleAbExperiment, ab_col, Target::CycleAbExperiment, hits);
    let rst_r = RECT::new(ab_r.left - 134, r.top + 20, ab_r.left - 8, r.top + 52);
    draw_button(hdc, rst_r, "RESET DEFAULTS", ctx.fonts.small_bold, ctx.hover == Target::ResetV11Perf, COL_CORAL, Target::ResetV11Perf, hits);
    let flt_r = RECT::new(rst_r.left - 116, r.top + 20, rst_r.left - 8, r.top + 52);
    let flt_lbl = format!("FILTER: {}", ctx.adv_filter);
    draw_button(hdc, flt_r, &flt_lbl, ctx.fonts.small_bold, ctx.hover == Target::CycleAdvFilter, COL_CYAN, Target::CycleAdvFilter, hits);

    let active_env_count = crate::launcher::build_alt_env(ctx.settings).len();
    let tuning_sub = format!(
        "{active_env_count} verified env flags active  ·  Click any section header to collapse/expand  ·  Scroll for more"
    );
    draw_text(hdc, &tuning_sub, RECT::new(r.left + 24, r.top + 46, flt_r.left - 12, r.top + 66), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    draw_line(hdc, r.left + 24, r.top + 74, r.right - 24, r.top + 74, COL_BORDER, 1);

    let clip_top = r.top + 78;
    let clip_bot = r.bottom - 6;
    let saved_dc = SaveDC(hdc);
    IntersectClipRect(hdc, r.left + 2, clip_top, r.right - 2, clip_bot);
    let mut card_hits: Vec<(RECT, Target)> = Vec::with_capacity(64);

    let left_x = r.left + 24;
    let inner_w = r.width() - 56; // leaves 8px right margin for scrollbar
    let row_h = 54;
    let row_gap = 8;
    let start_y = r.top + 84 - ctx.tuning_scroll as i32;
    let mut y = start_y;

    // Helper: collapsible section header with active-count badge
    let draw_sec_hdr = |hdc: HDC,
                        sec_idx: usize,
                        title: &str,
                        on_cnt: usize,
                        tot_cnt: usize,
                        y_pos: i32,
                        hits: &mut Vec<(RECT, Target)>| {
        let collapsed = ctx.adv_collapsed[sec_idx];
        let hr = RECT::new(left_x, y_pos, left_x + inner_w, y_pos + 28);
        let hov = ctx.hover == Target::ToggleAdvSection(sec_idx);
        rounded_rect(hdc, hr, if hov { COL_PANEL_HOVER } else { COL_SIDEBAR }, if hov { COL_BORDER_HI } else { COL_BORDER }, 8);
        let arrow = if collapsed { "▸" } else { "▾" };
        draw_text(
            hdc,
            &format!("{arrow}  {title}"),
            RECT::new(hr.left + 12, hr.top, hr.right - 130, hr.bottom),
            ctx.fonts.small_bold,
            COL_WHITE,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        let badge_r = RECT::new(hr.right - 118, hr.top + 4, hr.right - 8, hr.bottom - 4);
        let badge_lbl = format!("{on_cnt}/{tot_cnt} ON");
        draw_pill(
            hdc,
            badge_r,
            &badge_lbl,
            ctx.fonts.small_bold,
            if on_cnt > 0 { COL_CYAN_BG } else { COL_PANEL },
            if on_cnt > 0 { COL_CYAN } else { COL_MUTED },
            if on_cnt > 0 { COL_CYAN } else { COL_BORDER },
        );
        hits.push((hr, Target::ToggleAdvSection(sec_idx)));
    };

    // Helper: clean flat settings row with 1px hairline border (no competing neon outlines)
    let draw_adv_card = |hdc: HDC,
                         cr: RECT,
                         title: &str,
                         desc: &str,
                         on: bool,
                         is_exp: bool,
                         pill_lbl: &str,
                         target: Target,
                         hits: &mut Vec<(RECT, Target)>| {
        let hov = ctx.hover == target;
        let bg = if hov {
            COL_PANEL_HOVER
        } else if on {
            COL_PANEL_ALT
        } else {
            COL_PANEL
        };
        let bd = if hov { COL_BORDER_HI } else { COL_BORDER };
        rounded_rect(hdc, cr, bg, bd, 8);

        let pill_w = 92;
        let pill = RECT::new(cr.right - pill_w - 8, cr.top + 8, cr.right - 8, cr.top + 28);
        let exp_w = 40;
        let title_right = if is_exp { pill.left - exp_w - 8 } else { pill.left - 6 };
        draw_text(
            hdc,
            title,
            RECT::new(cr.left + 12, cr.top + 7, title_right, cr.top + 27),
            ctx.fonts.small_bold,
            COL_WHITE,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        if is_exp {
            let exp_r = RECT::new(pill.left - exp_w - 4, cr.top + 9, pill.left - 4, cr.top + 27);
            rounded_rect(hdc, exp_r, COL_AMBER_BG, COL_AMBER, 8);
            draw_text(hdc, "EXP", exp_r, ctx.fonts.small_bold, COL_AMBER, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
        draw_text(
            hdc,
            desc,
            RECT::new(cr.left + 12, cr.top + 28, cr.right - 10, cr.bottom - 6),
            ctx.fonts.small,
            COL_MUTED,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        let pcol = if is_exp { COL_AMBER } else { COL_CYAN };
        draw_pill(
            hdc,
            pill,
            pill_lbl,
            ctx.fonts.small_bold,
            if on { pcol } else { COL_SIDEBAR },
            if on { COL_SIDEBAR } else { COL_MUTED },
            if on { pcol } else { COL_BORDER },
        );
        hits.push((cr, target));
    };

    let runner_disp = ctx
        .settings
        .resolved_runner()
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("victory.exe")
        .to_string();
    let dgpu_desc = format!("Sets Windows GpuPreference=2 for {runner_disp} on hybrid GPUs.");

    let runner_path = ctx.settings.resolved_runner();
    let is_sl = crate::runners::is_streamline_runner(&runner_path);
    let c3_gap = 10;
    let c3_w = (inner_w - c3_gap * 2) / 3;

    // ── Section 0: NVIDIA STREAMLINE & IN-GAME MENU (synced to victory-settings.txt) ──
    let s0_items: [(&str, &str, bool, bool, &str, Target); 6] = [
        ("DLSS MODE", "VICTORY_DLSS_MODE (victory-settings.txt)", ctx.settings.dlss_mode != "off", false, ctx.settings.dlss_mode_label(), Target::CycleDlssMode),
        ("FRAME GENERATION", "VICTORY_FRAMEGEN_X (2x-6x on RTX 40/50)", ctx.settings.framegen_x > 0, false, &ctx.settings.framegen_label(), Target::CycleFrameGen),
        ("NATIVE 1440P", "VICTORY_NATIVE_1440P=1 (2560x1440 Series X)", ctx.settings.display_mode == "2560x1440" || (is_sl && ctx.settings.console_model.eq_ignore_ascii_case("series-x")), false, if is_sl && ctx.settings.console_model.eq_ignore_ascii_case("series-x") { "1440P" } else { ctx.settings.display_mode_label() }, Target::CycleDisplayMode),
        ("FULLSCREEN (NO BORDER)", "VICTORY_FULLSCREEN=1 (F1 borderless)", ctx.settings.borderless, false, if ctx.settings.borderless { "ON" } else { "OFF" }, Target::ToggleBorderless),
        ("TEXTURE ROOM %", "VICTORY_TEXTURE_ROOM_PERCENT cap", true, false, &ctx.settings.texture_room_label(), Target::CycleTextureRoom),
        ("RAY TRACING (BVH)", "VICTORY_BVH_BUILDER (keep OFF for speed)", ctx.settings.bvh_builder, true, if ctx.settings.bvh_builder { "ON" } else { "OFF" }, Target::ToggleBvhBuilder),
    ];
    let s0_on = s0_items.iter().filter(|x| x.2).count();
    draw_sec_hdr(hdc, 0, "SECTION 0 · NVIDIA STREAMLINE & IN-GAME MENU (victory-settings.txt)", s0_on, s0_items.len(), y, &mut card_hits);
    y += 34;
    if !ctx.adv_collapsed[0] {
        for (i, (t, d, on, exp, plbl, tgt)) in s0_items.iter().enumerate() {
            let col = (i % 3) as i32;
            let row = (i / 3) as i32;
            let cr = RECT::new(left_x + col * (c3_w + c3_gap), y + row * (row_h + row_gap), left_x + col * (c3_w + c3_gap) + c3_w, y + row * (row_h + row_gap) + row_h);
            draw_adv_card(hdc, cr, t, d, *on, *exp, plbl, *tgt, &mut card_hits);
        }
        y += ((s0_items.len() + 2) / 3) as i32 * (row_h + row_gap) + 6;
    }

    // ── Section 1: SYSTEM & HOST SCHEDULING (2-col grid) ────────────────────
    let s1_items: [(&str, &str, bool, bool, &str, Target); 7] = [
        ("FORCE DEDICATED GPU (HIGH PERF)", &dgpu_desc, ctx.settings.prefer_dgpu, false, if ctx.settings.prefer_dgpu { "ON" } else { "OFF" }, Target::TogglePreferDgpu),
        ("HIGH PRIORITY & NO THROTTLING", "Boosts active runner to High priority and disables EcoQoS.", ctx.settings.high_priority, false, if ctx.settings.high_priority { "ON" } else { "OFF" }, Target::ToggleHighPriority),
        ("ZERO-OVERHEAD PLAY MODE", "Auto-minimizes Game Master & suspends all background polling while playing.", ctx.settings.zero_overhead, false, if ctx.settings.zero_overhead { "ON" } else { "OFF" }, Target::ToggleZeroOverhead),
        ("MOUSE CAPTURE / HIDE CURSOR", "VICTORY_MOUSE_CAPTURE=1 (hides & clips Windows cursor inside game).", ctx.settings.mouse_capture, false, if ctx.settings.mouse_capture { "ON" } else { "OFF" }, Target::ToggleMouseCapture),
        ("ISOLATED PER-RUNNER CACHE", "Per-fork VICTORY_CACHE_DIR (keep OFF to share global cache).", ctx.settings.isolated_cache, false, if ctx.settings.isolated_cache { "ON" } else { "OFF" }, Target::ToggleIsolatedCache),
        ("FAST CORES", "Pin submit & relay threads to performance P-cores.", ctx.settings.fast_cores, false, if ctx.settings.fast_cores { "ON" } else { "OFF" }, Target::ToggleFastCores),
        ("1MS TIMER", "High-resolution Windows 1ms multimedia frame pacing.", ctx.settings.timer_1ms, false, if ctx.settings.timer_1ms { "ON" } else { "OFF" }, Target::ToggleTimer1ms),
    ];
    let s1_on = s1_items.iter().filter(|x| x.2).count();
    draw_sec_hdr(hdc, 1, "SECTION 1 · SYSTEM & HOST SCHEDULING", s1_on, s1_items.len(), y, &mut card_hits);
    y += 34;
    if !ctx.adv_collapsed[1] {
        let c2_gap = 12;
        let c2_w = (inner_w - c2_gap) / 2;
        for (i, (t, d, on, exp, plbl, tgt)) in s1_items.iter().enumerate() {
            let col = (i % 2) as i32;
            let row = (i / 2) as i32;
            let cx = left_x + col * (c2_w + c2_gap);
            let cy = y + row * (row_h + row_gap);
            let cr = RECT::new(cx, cy, cx + c2_w, cy + row_h);
            draw_adv_card(hdc, cr, t, d, *on, *exp, plbl, *tgt, &mut card_hits);
            if *tgt == Target::ToggleIsolatedCache && ctx.settings.isolated_cache {
                let seed_r = RECT::new(cr.right - 198, cr.top + 8, cr.right - 106, cr.top + 28);
                draw_button(hdc, seed_r, "SEED CACHE", ctx.fonts.small_bold, ctx.hover == Target::SeedIsolatedCache, COL_EMERALD, Target::SeedIsolatedCache, &mut card_hits);
            }
        }
        y += 3 * (row_h + row_gap) + 6;
    }

    // ── Section 2: VRAM, TEXTURES & BUFFERS (3-col grid) ────────────────────
    let buf_lbl = ctx.settings.card_buffers_label();
    let buf_on = !ctx.settings.card_buffers_min_mb.trim().is_empty();
    let tex_lbl = ctx.settings.texture_room_label();
    let q2l_lbl = if ctx.settings.queue2_landing_mb.is_empty() { "96 MB" } else { ctx.settings.queue2_landing_mb.as_str() };
    let s2_items: [(&str, &str, bool, bool, &str, Target); 8] = [
        ("VRAM BUF", "Min GPU buffer scan size", buf_on, false, buf_lbl.as_str(), Target::CycleCardBuffers),
        ("TEXTURE ROOM %", "VICTORY_TEXTURE_ROOM_PERCENT cap", true, false, tex_lbl.as_str(), Target::CycleTextureRoom),
        ("TEX NO WAIT", "Skip waits on title texture memory", ctx.settings.texture_no_wait, false, if ctx.settings.texture_no_wait { "ON" } else { "OFF" }, Target::ToggleTextureNoWait),
        ("NO RESIDENCY WAIT", "VICTORY_WAIT_RESIDENT=0 (no stalls)", ctx.settings.no_wait_resident, false, if ctx.settings.no_wait_resident { "ON" } else { "OFF" }, Target::ToggleNoWaitResident),
        ("JOIN COPIES", "Merges small GPU copy ranges", ctx.settings.join_copies, false, if ctx.settings.join_copies { "ON" } else { "OFF" }, Target::ToggleJoinCopies),
        ("QUEUE2 (3)", "Second copy queue for textures", ctx.settings.queue2, false, if ctx.settings.queue2 { "ON" } else { "OFF" }, Target::ToggleQueue2),
        ("QUEUE2 LAND", "Copy-queue landing buffer MB", !ctx.settings.queue2_landing_mb.is_empty(), false, q2l_lbl, Target::CycleQueue2Landing),
        ("INPLACE BUF", "Experimental: in-place title buffer mapping", ctx.settings.inplace_buf, true, if ctx.settings.inplace_buf { "ON" } else { "OFF" }, Target::ToggleInplaceBuf),
    ];
    let s2_on = s2_items.iter().filter(|x| x.2).count();
    let s2_title = if is_sl { "SECTION 2 · VRAM, TEXTURES & BUFFERS  [COOL_FOX]" } else { "SECTION 2 · VRAM, TEXTURES & BUFFERS" };
    draw_sec_hdr(hdc, 2, s2_title, s2_on, s2_items.len(), y, &mut card_hits);
    y += 34;
    if !ctx.adv_collapsed[2] {
        for (i, (t, d, on, exp, plbl, tgt)) in s2_items.iter().enumerate() {
            let col = (i % 3) as i32;
            let row = (i / 3) as i32;
            let cr = RECT::new(left_x + col * (c3_w + c3_gap), y + row * (row_h + row_gap), left_x + col * (c3_w + c3_gap) + c3_w, y + row * (row_h + row_gap) + row_h);
            draw_adv_card(hdc, cr, t, d, *on, *exp, plbl, *tgt, &mut card_hits);
        }
        y += ((s2_items.len() + 2) / 3) as i32 * (row_h + row_gap) + 6;
    }

    // ── Section 3: GPU PIPELINE & PARALLELISM (3-col grid) ──────────────────
    let relay_lbl = ctx.settings.relay_label();
    let wait_lbl = if ctx.settings.pipeline_wait_ms > 0 { format!("{}ms", ctx.settings.pipeline_wait_ms) } else { "OFF".into() };
    let s3_items: [(&str, &str, bool, bool, &str, Target); 12] = [
        ("EDIT BINDINGS.INI", "Mouse & keyboard bindings (bindings.ini)", true, false, "OPEN", Target::EditBindings),
        ("ASYNC RELAY", "Sends work to GPU before waiting", ctx.settings.relay_mode > 0, false, relay_lbl, Target::CycleRelayMode),
        ("ASYNC SUBMIT", "Submit shader work without blocking", ctx.settings.async_submit, false, if ctx.settings.async_submit { "ON" } else { "OFF" }, Target::ToggleAsyncSubmit),
        ("PIPE WAIT", "Per-frame pipeline build budget", ctx.settings.pipeline_wait_ms > 0, false, wait_lbl.as_str(), Target::CyclePipelineWait),
        ("WIDE BACK", "Reads GPU results in parallel", ctx.settings.wide_back, false, if ctx.settings.wide_back { "ON" } else { "OFF" }, Target::ToggleWideBack),
        ("WIDE REFRESH", "8-thread parallel copy refreshes", ctx.settings.wide_refresh, false, if ctx.settings.wide_refresh { "ON" } else { "OFF" }, Target::ToggleWideRefresh),
        ("WIDE MERGE", "8-thread parallel GPU writeback", ctx.settings.wide_merge, false, if ctx.settings.wide_merge { "ON" } else { "OFF" }, Target::ToggleWideMerge),
        ("GPU REHASH", "Batches repeated GPU hash passes", ctx.settings.card_rehash_runs, false, if ctx.settings.card_rehash_runs { "ON" } else { "OFF" }, Target::ToggleCardRehash),
        ("INDIRECT WINDOW", "Batch indirect draws in one window", ctx.settings.indirect_window, false, if ctx.settings.indirect_window { "ON" } else { "OFF" }, Target::ToggleIndirectWindow),
        ("SHADER MERGE", "Shadow merge gap 64 / runs 4096", ctx.settings.merge_passes, false, if ctx.settings.merge_passes { "ON" } else { "OFF" }, Target::ToggleMergePasses),
        ("THIN LISTS", "Parallel draw-call translation", ctx.settings.thin_lists, false, if ctx.settings.thin_lists { "ON" } else { "OFF" }, Target::ToggleThinLists),
        ("HOIST CLAMPS", "Hoist indirect clamps (GPU cut)", ctx.settings.hoist_clamps, false, if ctx.settings.hoist_clamps { "ON" } else { "OFF" }, Target::ToggleHoistClamps),
    ];
    let s3_on = s3_items.iter().filter(|x| x.2).count();
    let s3_title = if is_sl { "SECTION 3 · GPU PIPELINE & PARALLELISM  [COOL_FOX]" } else { "SECTION 3 · GPU PIPELINE & PARALLELISM" };
    draw_sec_hdr(hdc, 3, s3_title, s3_on, s3_items.len(), y, &mut card_hits);
    y += 34;
    if !ctx.adv_collapsed[3] {
        for (i, (t, d, on, exp, plbl, tgt)) in s3_items.iter().enumerate() {
            let col = (i % 3) as i32;
            let row = (i / 3) as i32;
            let cr = RECT::new(left_x + col * (c3_w + c3_gap), y + row * (row_h + row_gap), left_x + col * (c3_w + c3_gap) + c3_w, y + row * (row_h + row_gap) + row_h);
            draw_adv_card(hdc, cr, t, d, *on, *exp, plbl, *tgt, &mut card_hits);
        }
        y += ((s3_items.len() + 2) / 3) as i32 * (row_h + row_gap) + 6;
    }

    // ── Section 4: DISPLAY, VISUALS & HUD (3-col grid + Upscaler/Loop row) ──
    let disp_lbl = ctx.settings.display_mode_label();
    let hud_sub = if ctx.settings.hud_overlay { ctx.settings.hud_corner_label() } else { "Titlebar stats active" };
    let pacer_lbl = match ctx.settings.frame_pacer {
        24 => "24 FPS · 48 FG",
        30 => "30 FPS · 60 FG",
        36 => "36 FPS · 72 FG",
        _ => "OFF (Uncapped)",
    };
    let s4_items: [(&str, &str, bool, bool, &str, Target); 7] = [
        ("MFG UNLOCKER", "RTX 20/30 DLSS multi-frame gen (opt-in)", ctx.settings.mfg_unlocker, false, if ctx.settings.mfg_unlocker { "ON" } else { "OFF" }, Target::MfgUnlockerToggle),
        ("MEMORY STACK", "Slot evict / allocator trim / budget pack", ctx.settings.memory_stack, false, if ctx.settings.memory_stack { "ON" } else { "OFF" }, Target::MemoryStackToggle),
        ("FRAME PACER", "FPS cap for smooth 2x Frame Gen", ctx.settings.frame_pacer != 0, false, pacer_lbl, Target::CycleFramePacer),
        ("DISPLAY CAP", "4K / 1080P / 900P / 720P output", true, false, disp_lbl, Target::CycleDisplayMode),
        ("AMBIENT SHADE", "GI shade fill + crease AO", ctx.settings.ambient_fill, false, if ctx.settings.ambient_fill { "ON" } else { "OFF" }, Target::ToggleAmbientFill),
        ("BVH BUILDER", "Ray-trace BVH acceleration", ctx.settings.bvh_builder, true, if ctx.settings.bvh_builder { "ON" } else { "OFF" }, Target::ToggleBvhBuilder),
        ("FLOAT HUD", hud_sub, ctx.settings.hud_overlay, false, if ctx.settings.hud_overlay { "ON" } else { "OFF" }, Target::ToggleHudOverlay),
    ];
    let s4_on = s4_items.iter().filter(|x| x.2).count();
    draw_sec_hdr(hdc, 4, "SECTION 4 · DISPLAY, VISUALS & HUD", s4_on, s4_items.len(), y, &mut card_hits);
    y += 34;
    if !ctx.adv_collapsed[4] {
        for (i, (t, d, on, exp, plbl, tgt)) in s4_items.iter().enumerate() {
            let col = (i % 3) as i32;
            let row = (i / 3) as i32;
            let cr = RECT::new(left_x + col * (c3_w + c3_gap), y + row * (row_h + row_gap), left_x + col * (c3_w + c3_gap) + c3_w, y + row * (row_h + row_gap) + row_h);
            draw_adv_card(hdc, cr, t, d, *on, *exp, plbl, *tgt, &mut card_hits);
        }
        y += ((s4_items.len() + 2) / 3) as i32 * (row_h + row_gap);

        let last_h = 68;
        // NVIDIA-only path — the host upscaler DLL folder row has been removed.
        let sl_card = RECT::new(left_x, y, left_x + inner_w, y + last_h);
        rounded_rect(hdc, sl_card, COL_PANEL_ALT, COL_BORDER, 11);
        draw_text(hdc, "SHADER LOOP LIMIT (VICTORY_SHADER_LOOP_LIMIT)", RECT::new(sl_card.left + 12, sl_card.top + 6, sl_card.right - 12, sl_card.top + 24), ctx.fonts.small_bold, COL_PINK, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let seg_gap = 6;
        let seg_w = ((sl_card.width() - 24 - seg_gap * 5) / 6).max(44);
        for (idx, preset) in SHADER_PRESETS.iter().enumerate() {
            let sx = sl_card.left + 12 + idx as i32 * (seg_w + seg_gap);
            let sr = RECT::new(sx, sl_card.top + 28, sx + seg_w, sl_card.bottom - 10);
            let selected = (idx == 0 && ctx.settings.shader_loop_limit.trim().is_empty())
                || ctx.settings.shader_loop_limit.trim() == *preset;
            let hovered = ctx.hover == Target::SetShaderLimit(idx);
            rounded_rect(
                hdc,
                sr,
                if selected { COL_CYAN_BG } else if hovered { COL_PANEL_HOVER } else { COL_SIDEBAR },
                if selected { COL_CYAN } else { COL_BORDER },
                8,
            );
            draw_text(hdc, preset, sr, ctx.fonts.small_bold, if selected { COL_CYAN } else { COL_TEXT }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            card_hits.push((sr, Target::SetShaderLimit(idx)));
        }
        y += last_h + 10;
    }

    // ── Section 5: DIAGNOSTICS & DEBUG (collapsed by default) ───────────────
    let s5_items: [(&str, &str, bool, bool, &str, Target); 3] = [
        ("D3D12 DRED", "GPU fault breadcrumbs", ctx.settings.dred, false, if ctx.settings.dred { "ON" } else { "OFF" }, Target::ToggleDred),
        ("GPU TIMING", "Per-pass GPU ms telemetry", ctx.settings.gpu_timing, false, if ctx.settings.gpu_timing { "ON" } else { "OFF" }, Target::ToggleGpuTiming),
        ("CPU PROFILER", "Dump VICTORY_PROFILE=1 hotspots", ctx.settings.profiler_on, false, if ctx.settings.profiler_on { "ON" } else { "OFF" }, Target::ToggleProfiler),
    ];
    let s5_on = s5_items.iter().filter(|x| x.2).count();
    draw_sec_hdr(hdc, 5, "SECTION 5 · DIAGNOSTICS & DEBUG", s5_on, s5_items.len(), y, &mut card_hits);
    y += 34;
    if !ctx.adv_collapsed[5] {
        for (i, (t, d, on, exp, plbl, tgt)) in s5_items.iter().enumerate() {
            let col = (i % 3) as i32;
            let cr = RECT::new(left_x + col * (c3_w + c3_gap), y, left_x + col * (c3_w + c3_gap) + c3_w, y + row_h);
            draw_adv_card(hdc, cr, t, d, *on, *exp, plbl, *tgt, &mut card_hits);
        }
        y += row_h + 10;
    }

    // Clean vertical scrollbar on right edge
    let total_h = (y - start_y).max(1);
    let view_h = (clip_bot - clip_top).max(1);
    if total_h > view_h {
        let track_r = RECT::new(r.right - 12, clip_top + 4, r.right - 6, clip_bot - 4);
        rounded_rect(hdc, track_r, COL_SIDEBAR, COL_BORDER, 3);
        let track_h = track_r.height();
        let thumb_h = ((track_h * view_h) / total_h).clamp(28, track_h);
        let max_sc = (total_h - view_h).max(1);
        let thumb_y = track_r.top + ((track_h - thumb_h) * (ctx.tuning_scroll as i32).min(max_sc)) / max_sc;
        let thumb_r = RECT::new(track_r.left, thumb_y, track_r.right, thumb_y + thumb_h);
        rounded_rect(hdc, thumb_r, COL_CYAN, COL_CYAN, 3);
    }

    hits.extend(card_hits.into_iter().filter(|(rc, _)| rc.bottom > clip_top && rc.top < clip_bot));
    RestoreDC(hdc, saved_dc);
}

unsafe fn draw_logs(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    rounded_rect(hdc, r, COL_PANEL, COL_BORDER, 16);
    draw_text(hdc, "LIVE LOGS", RECT::new(r.left + 24, r.top + 18, (r.right - 760).max(r.left + 140), r.top + 50), ctx.fonts.heading, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    draw_text(hdc, "Scroll with mouse wheel. Select a session log on the left or export a local system report.", RECT::new(r.left + 24, r.top + 50, r.left + 580, r.top + 70), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    let b3 = RECT::new(r.right - 156, r.top + 22, r.right - 20, r.top + 56);
    draw_button(hdc, b3, "EXPORT REPORT", ctx.fonts.small_bold, ctx.hover == Target::ExportReport, COL_ORANGE, Target::ExportReport, hits);
    let b2 = RECT::new(b3.left - 134, r.top + 22, b3.left - 8, r.top + 56);
    draw_button(hdc, b2, "OPEN LOGS DIR", ctx.fonts.small_bold, ctx.hover == Target::OpenLogsDir, COL_CYAN, Target::OpenLogsDir, hits);
    let b1 = RECT::new(b2.left - 108, r.top + 22, b2.left - 8, r.top + 56);
    draw_button(hdc, b1, "OPEN LOG", ctx.fonts.small_bold, ctx.hover == Target::OpenCurrentLog, COL_TEXT, Target::OpenCurrentLog, hits);
    let b_ai = RECT::new(b1.left - 134, r.top + 22, b1.left - 8, r.top + 56);
    draw_button(hdc, b_ai, "AI DEBUG BUNDLE", ctx.fonts.small_bold, ctx.hover == Target::ExportAiBundle, COL_PINK, Target::ExportAiBundle, hits);
    let b_cmp = RECT::new(b_ai.left - 144, r.top + 22, b_ai.left - 8, r.top + 56);
    let cmp_col = if ctx.show_log_compare { COL_EMERALD } else { COL_CYAN };
    draw_button(hdc, b_cmp, "COMPARE LAST 2", ctx.fonts.small_bold, ctx.hover == Target::ToggleCompareLogs, cmp_col, Target::ToggleCompareLogs, hits);
    let b_bm = RECT::new(b_cmp.left - 144, r.top + 22, b_cmp.left - 8, r.top + 56);
    draw_button(hdc, b_bm, "BENCHMARK RUN", ctx.fonts.small_bold, ctx.hover == Target::BenchmarkRun, COL_AMBER, Target::BenchmarkRun, hits);
    let b_cln = RECT::new(b_bm.left - 104, r.top + 22, b_bm.left - 8, r.top + 56);
    draw_button(hdc, b_cln, "CLEAN LOGS", ctx.fonts.small_bold, ctx.hover == Target::CleanOldLogs, COL_CORAL, Target::CleanOldLogs, hits);

    draw_line(hdc, r.left + 24, r.top + 80, r.right - 24, r.top + 80, COL_BORDER, 1);

    // Split: Left recent logs list (240px) | Right terminal viewer
    let list_r = RECT::new(r.left + 20, r.top + 92, r.left + 264, r.bottom - 18);
    let term_r = RECT::new(list_r.right + 14, r.top + 92, r.right - 20, r.bottom - 18);

    rounded_rect(hdc, list_r, COL_SIDEBAR, COL_BORDER, 12);
    draw_text(hdc, "RECENT LOGS", RECT::new(list_r.left + 12, list_r.top + 10, list_r.right - 12, list_r.top + 28), ctx.fonts.small_bold, COL_PINK, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    if ctx.recent_logs.is_empty() {
        draw_text(hdc, "No logs yet.\nPress LAUNCH or\nPREPARE to start.", RECT::new(list_r.left + 14, list_r.top + 42, list_r.right - 14, list_r.top + 120), ctx.fonts.small, COL_DIM, DT_LEFT | DT_WORDBREAK);
    } else {
        for (i, entry) in ctx.recent_logs.iter().enumerate() {
            let iy = list_r.top + 36 + i as i32 * 44;
            if iy + 40 > list_r.bottom - 110 {
                break;
            }
            let ir = RECT::new(list_r.left + 8, iy, list_r.right - 8, iy + 38);
            let sel = i == ctx.selected_log;
            let hov = ctx.hover == Target::SelectLog(i);
            rounded_rect(
                hdc,
                ir,
                if sel { COL_CYAN_BG } else if hov { COL_PANEL_HOVER } else { COL_PANEL },
                if sel { COL_CYAN } else { COL_BORDER },
                8,
            );
            draw_text(hdc, &entry.name, RECT::new(ir.left + 8, ir.top + 2, ir.right - 8, ir.top + 20), ctx.fonts.small_bold, if sel { COL_WHITE } else { COL_TEXT }, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            draw_text(hdc, &entry.size_label, RECT::new(ir.left + 8, ir.top + 20, ir.right - 8, ir.bottom - 2), ctx.fonts.small, COL_DIM, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            hits.push((ir, Target::SelectLog(i)));
        }
    }

    if let Some(best) = best_session(ctx.recent_sessions) {
        let br2 = RECT::new(list_r.left + 8, list_r.bottom - 102, list_r.right - 8, list_r.bottom - 58);
        if br2.top > list_r.top + 120 {
            rounded_rect(hdc, br2, COL_PANEL_ALT, COL_CYAN, 8);
            draw_text(hdc, &format!("BEST: {} ({}s)", best.runner, best.duration_secs), RECT::new(br2.left + 8, br2.top + 4, br2.right - 8, br2.top + 22), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            draw_text(hdc, &format!("{} · {}", best.peak_fps, best.console), RECT::new(br2.left + 8, br2.top + 22, br2.right - 8, br2.bottom - 4), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        }
    }
    if let Some(last) = ctx.recent_sessions.first() {
        let br = RECT::new(list_r.left + 8, list_r.bottom - 52, list_r.right - 8, list_r.bottom - 8);
        rounded_rect(hdc, br, COL_PANEL_ALT, COL_EMERALD, 8);
        draw_text(hdc, &format!("LAST: {} ({}s)", last.runner, last.duration_secs), RECT::new(br.left + 8, br.top + 4, br.right - 8, br.top + 22), ctx.fonts.small_bold, COL_EMERALD, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        draw_text(hdc, &format!("{} · {}", last.exit_code, last.peak_fps), RECT::new(br.left + 8, br.top + 22, br.right - 8, br.bottom - 4), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    }

    // Terminal area (with optional GPU timing summary strip)
    let mut term_r = term_r;
    if let Some(gpu_sum) = summarize_gpu_timings(ctx.log_lines) {
        let strip = RECT::new(term_r.left, term_r.top, term_r.right, term_r.top + 30);
        rounded_rect(hdc, strip, COL_CYAN_BG, COL_CYAN, 8);
        draw_text(hdc, &gpu_sum, RECT::new(strip.left + 12, strip.top, strip.right - 12, strip.bottom), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        term_r.top += 38;
    }
    if !ctx.slow_shaders.is_empty() || !ctx.settings.skip_pipelines.trim().is_empty() {
        let bar = RECT::new(term_r.left, term_r.top, term_r.right, term_r.top + 34);
        rounded_rect(hdc, bar, COL_PANEL_ALT, COL_BORDER, 8);
        draw_text(hdc, "SKIP SHADERS:", RECT::new(bar.left + 10, bar.top, bar.left + 112, bar.bottom), ctx.fonts.small_bold, COL_PINK, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let clr_r = RECT::new(bar.right - 88, bar.top + 4, bar.right - 6, bar.bottom - 4);
        draw_button(hdc, clr_r, "CLEAR", ctx.fonts.small_bold, ctx.hover == Target::ClearSkipShaders, COL_MUTED, Target::ClearSkipShaders, hits);
        let mut sx = bar.left + 114;
        for (si, sh) in ctx.slow_shaders.iter().enumerate() {
            let pw = 116;
            if sx + pw > clr_r.left - 6 {
                break;
            }
            let pr = RECT::new(sx, bar.top + 4, sx + pw, bar.bottom - 4);
            let skipped = ctx.settings.is_hash_skipped(&sh.hash);
            let short_h: String = sh.hash.chars().take(8).collect();
            let plbl = if let Some(ms) = sh.ms {
                format!("{short_h} {:.0}ms", ms)
            } else {
                short_h
            };
            let hov = ctx.hover == Target::ToggleSkipShader(si);
            rounded_rect(hdc, pr, if skipped { COL_CORAL_BG } else if hov { COL_PANEL_HOVER } else { COL_SIDEBAR }, if skipped { COL_CORAL } else { COL_BORDER }, 6);
            draw_text(hdc, &plbl, pr, ctx.fonts.small_bold, if skipped { COL_CORAL } else { COL_TEXT }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            hits.push((pr, Target::ToggleSkipShader(si)));
            sx += pw + 6;
        }
        term_r.top += 42;
    }
    // Live RAM / Commit / VRAM Headroom Sparkline card
    if ctx.free_ram_history.len() >= 2 {
        let sp_r = RECT::new(term_r.left, term_r.top, term_r.right, term_r.top + 54);
        rounded_rect(hdc, sp_r, COL_PANEL_ALT, COL_BORDER, 10);
        let cw = (sp_r.width() - 28) / 3;
        let free_pct = ctx.free_ram_history.last().copied().unwrap_or(0);
        let com_gb = ctx.avail_commit_history.last().copied().unwrap_or(0);
        let vram_pct = ctx.vram_headroom_history.last().copied().unwrap_or(0);
        let cards = [
            (format!("FREE RAM {}%", free_pct), ctx.free_ram_history, COL_EMERALD),
            (format!("AVAIL COMMIT {} GB", com_gb), ctx.avail_commit_history, COL_CYAN),
            (format!("VRAM CEIL {}%", vram_pct), ctx.vram_headroom_history, COL_PINK),
        ];
        for (ci, (lbl, samples, col)) in cards.iter().enumerate() {
            let cx = sp_r.left + 10 + ci as i32 * (cw + 4);
            draw_text(hdc, lbl, RECT::new(cx, sp_r.top + 4, cx + cw, sp_r.top + 20), ctx.fonts.small_bold, *col, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            draw_sparkline(hdc, RECT::new(cx, sp_r.top + 22, cx + cw - 8, sp_r.bottom - 6), samples, *col);
        }
        term_r.top += 60;
    }

    // In-App A/B Log Comparator (COMPARE LAST 2 RUNS)
    if ctx.show_log_compare {
        let cmp_r = RECT::new(term_r.left, term_r.top, term_r.right, term_r.top + 96);
        rounded_rect(hdc, cmp_r, COL_PANEL_ALT, COL_CYAN, 10);
        if let Some(cmp) = ctx.log_comparison {
            let win_col = if cmp.winner == "NEW" { COL_EMERALD } else if cmp.winner == "PREV" { COL_AMBER } else { COL_CYAN };
            draw_text(hdc, &format!("COMPARE LAST 2 RUNS  ·  {}", cmp.delta_summary), RECT::new(cmp_r.left + 12, cmp_r.top + 6, cmp_r.right - 12, cmp_r.top + 24), ctx.fonts.small_bold, win_col, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            let half = (cmp_r.width() - 30) / 2;
            for (idx, (tag, st_r, bd_col)) in [
                ("NEW", &cmp.run_a, if cmp.winner == "NEW" { COL_EMERALD } else { COL_BORDER }),
                ("PREV", &cmp.run_b, if cmp.winner == "PREV" { COL_AMBER } else { COL_BORDER }),
            ].iter().enumerate() {
                let bx = cmp_r.left + 10 + idx as i32 * (half + 10);
                let br = RECT::new(bx, cmp_r.top + 28, bx + half, cmp_r.bottom - 8);
                rounded_rect(hdc, br, COL_SIDEBAR, *bd_col, 8);
                let fps_s = match (st_r.avg_fps, st_r.min_fps, st_r.max_fps) {
                    (Some(a), Some(mn), Some(mx)) => format!("World {a:.1} FPS ({mn:.1}-{mx:.1})"),
                    _ => "No open-world FPS".into(),
                };
                let gpu_s = st_r.avg_gpu_ms.map(|g| format!("{g:.0}ms GPU")).unwrap_or_else(|| "n/a GPU".into());
                let l1 = format!("{tag}: {} · {} · {} · {}", st_r.name, st_r.console, st_r.resolution, st_r.flags_summary);
                let l2 = format!("{fps_s} · {gpu_s} · Mem:{} Copy:{} Room:{}", st_r.host_mem_warns, st_r.card_copy_warns, st_r.no_room_warns);
                draw_text(hdc, &l1, RECT::new(br.left + 8, br.top + 4, br.right - 8, br.top + 26), ctx.fonts.small_bold, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                draw_text(hdc, &l2, RECT::new(br.left + 8, br.top + 28, br.right - 8, br.bottom - 4), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            }
        } else {
            draw_text(hdc, "COMPARE LAST 2 RUNS: Need at least 2 GM6-*.log files in logs\\ (use BENCHMARK RUN for full FPS telemetry).", RECT::new(cmp_r.left + 14, cmp_r.top + 10, cmp_r.right - 14, cmp_r.bottom - 10), ctx.fonts.body, COL_MUTED, DT_LEFT | DT_VCENTER | DT_WORDBREAK);
        }
        term_r.top += 102;
    }

    // Log filter strip (ALL / ERRORS / WARNS / FPS) + COPY TAIL
    let fbar = RECT::new(term_r.left, term_r.top, term_r.right, term_r.top + 30);
    let flabels = ["ALL LINES", "ERRORS", "WARNINGS", "FPS / GPU"];
    let mut fx = fbar.left;
    for (fi, flbl) in flabels.iter().enumerate() {
        let fw = 92;
        let fr = RECT::new(fx, fbar.top, fx + fw, fbar.bottom - 2);
        let sel = ctx.log_filter == fi;
        let hov = ctx.hover == Target::SetLogFilter(fi);
        rounded_rect(hdc, fr, if sel { COL_CYAN_BG } else if hov { COL_PANEL_HOVER } else { COL_SIDEBAR }, if sel { COL_CYAN } else { COL_BORDER }, 6);
        draw_text(hdc, flbl, fr, ctx.fonts.small_bold, if sel { COL_CYAN } else { COL_MUTED }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        hits.push((fr, Target::SetLogFilter(fi)));
        fx += fw + 6;
    }
    let cp_r = RECT::new(fbar.right - 108, fbar.top, fbar.right, fbar.bottom - 2);
    draw_button(hdc, cp_r, "COPY TAIL", ctx.fonts.small_bold, ctx.hover == Target::CopyTail, COL_EMERALD, Target::CopyTail, hits);
    term_r.top += 34;

    rounded_rect(hdc, term_r, rgb(10, 8, 18), COL_BORDER, 12);
    let saved = SaveDC(hdc);
    IntersectClipRect(hdc, term_r.left + 10, term_r.top + 10, term_r.right - 10, term_r.bottom - 10);

    let filtered: Vec<&String> = ctx.log_lines.iter().filter(|l| {
        let lo = l.to_ascii_lowercase();
        match ctx.log_filter {
            1 => !crate::diagnostics::is_known_wave32_note(l) && (lo.contains("error") || lo.contains("panic") || lo.contains("failed") || lo.contains("exception") || lo.contains("removed")),
            2 => lo.contains("warn"),
            3 => lo.contains("fps") || lo.contains("ms/frame") || lo.contains("pipeline") || lo.contains("gpu"),
            _ => true,
        }
    }).collect();

    if filtered.is_empty() {
        let empty_msg = if ctx.log_lines.is_empty() { "Waiting for runner output..." } else { "No lines match the active filter." };
        draw_text(hdc, empty_msg, RECT::new(term_r.left + 16, term_r.top + 16, term_r.right - 16, term_r.top + 40), ctx.fonts.mono, COL_DIM, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    } else {
        let line_h = 19;
        let visible = ((term_r.height() - 24) / line_h).max(1) as usize;
        let mut visual_rows: Vec<(String, DWORD)> = Vec::new();
        let max_cols = ((term_r.width() - 32) / 7).clamp(60, 180) as usize;
        for line in &filtered {
            let lo = line.to_ascii_lowercase();
            let col = if crate::diagnostics::is_known_wave32_note(line) {
                COL_CYAN
            } else if lo.contains("error") || lo.contains("panic") || lo.contains("1455") || lo.contains("failed") {
                COL_CORAL
            } else if lo.contains("warn") {
                COL_AMBER
            } else if line.starts_with("===") || lo.contains("ready") || lo.contains("present") {
                COL_CYAN
            } else {
                COL_TEXT
            };
            if line.chars().count() <= max_cols {
                visual_rows.push(((*line).clone(), col));
            } else {
                let mut cur = String::new();
                for ch in line.chars() {
                    cur.push(ch);
                    if cur.chars().count() >= max_cols {
                        visual_rows.push((std::mem::take(&mut cur), col));
                    }
                }
                if !cur.is_empty() {
                    visual_rows.push((cur, col));
                }
            }
        }
        let total = visual_rows.len();
        let max_scroll = total.saturating_sub(visible);
        let scroll = ctx.log_scroll.min(max_scroll);
        // scroll = 0 means pinned to bottom (latest lines)
        let start = total.saturating_sub(visible + scroll);
        let end = (start + visible).min(total);
        for (row, (line, col)) in visual_rows[start..end].iter().enumerate() {
            let ly = term_r.top + 12 + row as i32 * line_h;
            draw_text(hdc, line, RECT::new(term_r.left + 14, ly, term_r.right - 14, ly + line_h), ctx.fonts.mono, *col, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        }
    }
    RestoreDC(hdc, saved);
}


fn human_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= MB { format!("{:.1} MB", b / MB) }
    else if b >= KB { format!("{:.1} KB", b / KB) }
    else { format!("{bytes} B") }
}

unsafe fn draw_bench_input(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    rounded_rect(hdc, r, COL_PANEL, COL_BORDER, 16);
    let b_ai = RECT::new(r.right - 154, r.top + 18, r.right - 20, r.top + 52);
    draw_button(hdc, b_ai, "AI DEBUG BUNDLE", ctx.fonts.small_bold, ctx.hover == Target::ExportAiBundle, COL_PINK, Target::ExportAiBundle, hits);
    let b_csv = RECT::new(b_ai.left - 128, r.top + 18, b_ai.left - 8, r.top + 52);
    draw_button(hdc, b_csv, "SESSIONS CSV", ctx.fonts.small_bold, ctx.hover == Target::OpenSessionsCsv, COL_EMERALD, Target::OpenSessionsCsv, hits);

    draw_text(hdc, "SAVES & BENCH", RECT::new(r.left + 24, r.top + 16, (b_csv.left - 10).max(r.left + 220), r.top + 46), ctx.fonts.heading, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    draw_text(hdc, "1-Click Save Export/Import + auto-backup, controller status, and A/B runner scorecard. Native keyboard & mouse handled by VIctory-NVIDIA.", RECT::new(r.left + 24, r.top + 46, (b_csv.left - 10).max(r.left + 260), r.top + 66), ctx.fonts.small, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    draw_line(hdc, r.left + 24, r.top + 74, r.right - 24, r.top + 74, COL_BORDER, 1);

    // ---- 1-Click Save Manager (%LOCALAPPDATA%\victory\data or VICTORY_DATA_DIR -> backups\saves) ----
    let save_y = r.top + 82;
    let sv_dir = crate::saves::save_data_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|| "(not found)".into());
    let b_exp = RECT::new(r.left + 24, save_y, r.left + 244, save_y + 30);
    draw_button(hdc, b_exp, "EXPORT SAVES (.ZIP)", ctx.fonts.small_bold, ctx.hover == Target::ExportSaves, COL_EMERALD, Target::ExportSaves, hits);
    let b_imp = RECT::new(b_exp.right + 10, save_y, b_exp.right + 170, save_y + 30);
    draw_button(hdc, b_imp, "IMPORT / RESTORE", ctx.fonts.small_bold, ctx.hover == Target::ImportSaves, COL_AMBER, Target::ImportSaves, hits);
    let auto_on = ctx.settings.auto_backup_before_update;
    let b_pin = RECT::new(b_imp.right + 10, save_y, b_imp.right + 160, save_y + 30);
    draw_button(hdc, b_pin, if ctx.settings.pinned_baseline_locked { "BASELINE LOCKED" } else { "PIN BASELINE" }, ctx.fonts.small_bold, ctx.hover == Target::PinBaseline, COL_CYAN, Target::PinBaseline, hits);
    let b_rb = RECT::new(b_pin.right + 10, save_y, b_pin.right + 130, save_y + 30);
    draw_button(hdc, b_rb, "ROLLBACK", ctx.fonts.small_bold, ctx.hover == Target::RollbackBaseline, COL_AMBER, Target::RollbackBaseline, hits);
    let b_auto = RECT::new(b_rb.right + 10, save_y, b_rb.right + 280, save_y + 30);
    draw_button(hdc, b_auto, if auto_on { "AUTO-BACKUP BEFORE UPDATE: ON" } else { "AUTO-BACKUP BEFORE UPDATE: OFF" }, ctx.fonts.small_bold, ctx.hover == Target::ToggleAutoBackupBeforeUpdate, if auto_on { COL_CYAN } else { COL_MUTED }, Target::ToggleAutoBackupBeforeUpdate, hits);
    let sub = format!("Save data: {}", crate::config::truncate_utf8_mid(&sv_dir, 90));
    draw_text(hdc, &sub, RECT::new(r.left + 24, save_y + 34, r.right - 24, save_y + 52), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    let gap = 16;
    let left_w = ((r.width() - 48 - gap) * 50) / 100;
    let left_r = RECT::new(r.left + 20, r.top + 120, r.left + 20 + left_w, r.bottom - 16);
    let right_r = RECT::new(left_r.right + gap, r.top + 120, r.right - 20, r.bottom - 16);

    // LEFT PANE: Primary Controller status (native keyboard/mouse handled by VIctory-NVIDIA; VICTORY_MOUSE_CAPTURE=1)
    rounded_rect(hdc, left_r, COL_SIDEBAR, COL_BORDER, 12);

    let primary_pad = ctx.sys.xinput_pad_details.iter().find(|p| p.connected).copied().unwrap_or(ctx.sys.xinput_pad_details[0]);
    let pad_card = RECT::new(left_r.left + 10, left_r.top + 10, left_r.right - 10, left_r.top + 62);
    let pad_active = primary_pad.connected;
    rounded_rect(
        hdc,
        pad_card,
        if pad_active { COL_EMERALD_BG } else { COL_PANEL },
        if pad_active { COL_EMERALD } else { COL_CYAN },
        10,
    );
    let dev_title = if primary_pad.connected {
        format!("PRIMARY CONTROLLER (XINPUT #{})  ·  {}", primary_pad.slot + 1, primary_pad.battery_label)
    } else {
        "NO CONTROLLER - NATIVE KEYBOARD & MOUSE".to_string()
    };
    draw_text(hdc, &dev_title, RECT::new(pad_card.left + 12, pad_card.top + 5, pad_card.right - 124, pad_card.top + 25), ctx.fonts.body_bold, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let dev_sub = if pad_active {
        format!("Buttons: 0x{:04X} · Rumble strength/haptics controlled by game Controls menu & runner HLE (paused in launcher while playing)", primary_pad.buttons)
    } else {
        "WASD Move · IJKL Camera · Rumble/haptics controlled by game Controls menu & runner HLE".into()
    };
    draw_text(hdc, &dev_sub, RECT::new(pad_card.left + 12, pad_card.top + 26, pad_card.right - 124, pad_card.bottom - 5), ctx.fonts.small, if pad_active { COL_EMERALD } else { COL_MUTED }, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    if primary_pad.connected {
        let rb = RECT::new(pad_card.right - 114, pad_card.top + 10, pad_card.right - 10, pad_card.bottom - 10);
        draw_button(hdc, rb, "TEST RUMBLE", ctx.fonts.small_bold, ctx.hover == Target::RumblePad(primary_pad.slot), COL_CYAN, Target::RumblePad(primary_pad.slot), hits);
    }

    // KBM stand-in keybind remapper removed; native keyboard & mouse handled by VIctory-NVIDIA (VICTORY_MOUSE_CAPTURE=1).

    // ---- SAVE SNAPSHOTS (.zip in backups\saves\) : filename, size, timestamp, OPEN FOLDER / RESTORE ----
    {
        let snaps_y0 = pad_card.bottom + 10;
        let snaps_bottom = left_r.bottom - 10;
        let header_r = RECT::new(left_r.left + 10, snaps_y0, left_r.right - 10, snaps_y0 + 24);
        draw_text(hdc, "SAVE SNAPSHOTS (backups\\saves)", RECT::new(header_r.left, header_r.top, header_r.right - 110, header_r.bottom), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let open_r = RECT::new(header_r.right - 104, header_r.top, header_r.right, header_r.top + 24);
        draw_button(hdc, open_r, "OPEN FOLDER", ctx.fonts.small_bold, ctx.hover == Target::OpenSnapshotFolder, COL_CYAN, Target::OpenSnapshotFolder, hits);
        let mut sy = header_r.bottom + 6;
        let row_h = 52;
        if ctx.save_snapshots.is_empty() {
            draw_text(hdc, "No .zip save snapshots yet. Click EXPORT SAVES (.ZIP) or BACKUP to create one.", RECT::new(left_r.left + 12, sy + 4, left_r.right - 12, sy + 24), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_WORDBREAK);
        }
        for (si, snap) in ctx.save_snapshots.iter().enumerate() {
            if sy + row_h > snaps_bottom { break; }
            let row = RECT::new(left_r.left + 10, sy, left_r.right - 10, sy + row_h - 6);
            rounded_rect(hdc, row, COL_PANEL, COL_BORDER, 8);
            draw_text(hdc, &snap.name, RECT::new(row.left + 10, row.top + 4, row.right - 86, row.top + 22), ctx.fonts.small_bold, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            let meta = format!("{}  \u{00B7}  {}", human_size(snap.size_bytes), snap.timestamp);
            draw_text(hdc, &meta, RECT::new(row.left + 10, row.top + 24, row.right - 86, row.bottom - 4), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
            let rst = RECT::new(row.right - 80, row.top + 8, row.right - 8, row.top + 32);
            draw_button(hdc, rst, "RESTORE", ctx.fonts.small_bold, ctx.hover == Target::RestoreSnapshot(si), COL_AMBER, Target::RestoreSnapshot(si), hits);
            sy += row_h;
        }
    }

    // RIGHT PANE: Shader Translator Census Card + Live FPS Curve + Runner Benchmark Leaderboard
    rounded_rect(hdc, right_r, COL_SIDEBAR, COL_BORDER, 12);
    let mut right_top = right_r.top + 10;

    // v10.0 Live Shader Translator Census Card + RUN CENSUS button
    let sc_r = RECT::new(right_r.left + 10, right_top, right_r.right - 10, right_top + 64);
    let sc_ok = ctx.shader_census.total > 0 && ctx.shader_census.refused == 0;
    rounded_rect(hdc, sc_r, if sc_ok { COL_EMERALD_BG } else { COL_PANEL }, if sc_ok { COL_EMERALD } else { COL_CYAN }, 10);
    let sc_btn = RECT::new(sc_r.right - 122, sc_r.top + 6, sc_r.right - 8, sc_r.top + 30);
    let sc_blbl = if ctx.census_running { "SCANNING..." } else { "RUN CENSUS" };
    draw_button(hdc, sc_btn, sc_blbl, ctx.fonts.small_bold, ctx.hover == Target::RunShaderCensus, COL_CYAN, Target::RunShaderCensus, hits);
    let sc_hdr = if ctx.shader_census.total > 0 {
        format!("SHADER TRANSLATOR CENSUS  ·  {} / {} TRANSLATED", ctx.shader_census.translated, ctx.shader_census.total)
    } else {
        format!("{} SHADER TRANSLATOR · RUN CENSUS TO VERIFY", runner_badge(ctx.settings))
    };
    draw_text(hdc, &sc_hdr, RECT::new(sc_r.left + 12, sc_r.top + 6, sc_btn.left - 8, sc_r.top + 26), ctx.fonts.small_bold, if sc_ok { COL_EMERALD } else { COL_CYAN }, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    draw_text(hdc, &ctx.shader_census.summary, RECT::new(sc_r.left + 12, sc_r.top + 28, sc_r.right - 12, sc_r.bottom - 4), ctx.fonts.small, COL_TEXT, DT_LEFT | DT_WORDBREAK);
    right_top = sc_r.bottom + 8;

    if ctx.fps_history.len() >= 2 {
        let gr = RECT::new(right_r.left + 10, right_top, right_r.right - 10, right_top + 64);
        rounded_rect(hdc, gr, COL_PANEL, COL_BORDER, 8);
        let cur_fps = *ctx.fps_history.last().unwrap_or(&0) as f64 / 10.0;
        let peak_f = ctx.fps_history.iter().copied().max().unwrap_or(0) as f64 / 10.0;
        let gtitle = format!("LIVE / LAST SESSION FPS CURVE  ·  NOW {:.1} FPS  ·  PEAK {:.1} FPS", cur_fps, peak_f);
        draw_text(hdc, &gtitle, RECT::new(gr.left + 10, gr.top + 4, gr.right - 10, gr.top + 22), ctx.fonts.small_bold, COL_EMERALD, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let scaled: Vec<u32> = ctx.fps_history.iter().map(|&v| ((v * 100) / 350).min(100)).collect();
        draw_sparkline(hdc, RECT::new(gr.left + 10, gr.top + 24, gr.right - 10, gr.bottom - 6), &scaled, COL_EMERALD);
        right_top = gr.bottom + 8;
    }
    if !ctx.runner_benches.is_empty() {
        draw_text(hdc, "RUNNER A/B HEAD-TO-HEAD SCORECARD", RECT::new(right_r.left + 14, right_top, right_r.right - 14, right_top + 20), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        right_top += 22;
        let card_n = ctx.runner_benches.len().min(3) as i32;
        let ab_w = ((right_r.width() - 20 - (card_n - 1) * 8) / card_n).max(110);
        for (bi, rb) in ctx.runner_benches.iter().take(3).enumerate() {
            let bx = right_r.left + 10 + bi as i32 * (ab_w + 8);
            let br = RECT::new(bx, right_top, bx + ab_w, right_top + 50);
            let lead = bi == 0;
            rounded_rect(hdc, br, if lead { COL_EMERALD_BG } else { COL_PANEL }, if lead { COL_EMERALD } else { COL_BORDER }, 8);
            let rhead = format!("{}{}", if lead { "★ " } else { "" }, rb.runner);
            draw_text(hdc, &rhead, RECT::new(br.left + 8, br.top + 4, br.right - 8, br.top + 22), ctx.fonts.small_bold, if lead { COL_EMERALD } else { COL_WHITE }, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            let rsub = format!("Best {:.1} · Avg {:.1} FPS ({}x)", rb.best_fps, rb.avg_fps, rb.runs);
            draw_text(hdc, &rsub, RECT::new(br.left + 8, br.top + 24, br.right - 8, br.bottom - 4), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        }
        right_top += 56;
    }
    draw_text(hdc, "SESSION BENCHMARK LEADERBOARD", RECT::new(right_r.left + 14, right_top, right_r.right - 14, right_top + 20), ctx.fonts.small_bold, COL_ORANGE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    // Sessions under 10 s are aborted launches, not benchmarks.
    let eligible = leaderboard_sessions(ctx.recent_sessions);
    if eligible.is_empty() {
        draw_text(hdc, "No benchmark sessions yet.\n\nLaunch EDITION VI and play for at least 10 seconds — Game Master automatically logs FPS, duration, exit code, and slowest shader per runner.", RECT::new(right_r.left + 16, right_top + 26, right_r.right - 16, right_r.bottom - 16), ctx.fonts.body, COL_MUTED, DT_LEFT | DT_WORDBREAK);
        return;
    }

    let best_ts = best_session(&eligible).map(|b| b.timestamp).unwrap_or_default();
    let mut sy = right_top + 24;
    for (idx, rec) in eligible.iter().enumerate() {
        if sy + 50 > right_r.bottom - 8 {
            break;
        }
        let sr = RECT::new(right_r.left + 10, sy, right_r.right - 10, sy + 46);
        let is_best = !best_ts.is_empty() && rec.timestamp == best_ts;
        rounded_rect(
            hdc,
            sr,
            if is_best { COL_EMERALD_BG } else if idx % 2 == 0 { COL_PANEL } else { COL_PANEL_ALT },
            if is_best { COL_EMERALD } else { COL_BORDER },
            10,
        );
        let head = format!(
            "{}{}  ·  {}  ·  {}s",
            if is_best { "★ BEST · " } else { "" },
            rec.runner,
            rec.console,
            rec.duration_secs
        );
        draw_text(hdc, &head, RECT::new(sr.left + 12, sr.top + 4, sr.right - 214, sr.top + 23), ctx.fonts.body_bold, if is_best { COL_EMERALD } else { COL_WHITE }, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let sub = format!("{}  ·  Exit: {}  ·  Top Shader: {}", rec.timestamp, rec.exit_code, rec.top_shader);
        draw_text(hdc, &sub, RECT::new(sr.left + 12, sr.top + 24, sr.right - 214, sr.bottom - 4), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

        let fps_r = RECT::new(sr.right - 206, sr.top + 8, sr.right - 10, sr.bottom - 8);
        draw_pill(hdc, fps_r, &rec.peak_fps, ctx.fonts.small_bold, COL_SIDEBAR, if is_best { COL_EMERALD } else { COL_CYAN }, if is_best { COL_EMERALD } else { COL_CYAN });
        sy += 50;
    }
}

/// DIAGNOSTICS tab: merges Game Files + Live Logs with clean sub-tabs + AI Debug Bundle.
unsafe fn draw_diagnostics(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    rounded_rect(hdc, r, COL_PANEL, COL_BORDER, 16);
    let bar = RECT::new(r.left + 16, r.top + 12, r.right - 16, r.top + 44);
    let tabs = ["Game Files", "Live Logs"];
    let tw = ((bar.width()) - 8) / 2;
    for (i, label) in tabs.iter().enumerate() {
        let tr = RECT::new(bar.left + i as i32 * (tw + 8), bar.top, bar.left + i as i32 * (tw + 8) + tw, bar.bottom);
        let active = ctx.diag_sub == i;
        let hov = ctx.hover == Target::DiagSub(i);
        rounded_rect(hdc, tr, if active { COL_CYAN_BG } else if hov { COL_PANEL_HOVER } else { COL_SIDEBAR }, if active { COL_CYAN } else { COL_BORDER }, 8);
        draw_text(hdc, label, tr, ctx.fonts.small_bold, if active { COL_CYAN } else { COL_MUTED }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        hits.push((tr, Target::DiagSub(i)));
    }
    draw_text(hdc, "DIAGNOSTICS", RECT::new(r.left + 24, r.top + 48, r.right - 24, r.top + 48 + 22), ctx.fonts.heading, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let inner = RECT::new(r.left + 8, r.top + 72, r.right - 8, r.bottom - 8);
    if ctx.diag_sub == 1 {
        draw_logs(hdc, inner, ctx, hits);
    } else {
        draw_library(hdc, inner, ctx, hits);
    }
    // AI Debug Bundle (Diagnostics)
    let ai = RECT::new(r.right - 150, r.top + 14, r.right - 18, r.top + 42);
    draw_button(hdc, ai, "AI DEBUG BUNDLE", ctx.fonts.small_bold, ctx.hover == Target::ExportAiBundle, COL_PINK, Target::ExportAiBundle, hits);
}

/// SETTINGS tab with Advanced sub-tab.
unsafe fn draw_settings_page(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    let bar = RECT::new(r.left + 16, r.top + 12, r.right - 16, r.top + 44);
    let tabs = ["Display & Everyday", "Advanced"];
    let tw = (bar.width() - 8) / 2;
    for (i, label) in tabs.iter().enumerate() {
        let tr = RECT::new(bar.left + i as i32 * (tw + 8), bar.top, bar.left + i as i32 * (tw + 8) + tw, bar.bottom);
        let active = ctx.settings_sub == i;
        let hov = ctx.hover == Target::SettingsSub(i);
        rounded_rect(hdc, tr, if active { COL_CYAN_BG } else if hov { COL_PANEL_HOVER } else { COL_SIDEBAR }, if active { COL_CYAN } else { COL_BORDER }, 8);
        draw_text(hdc, label, tr, ctx.fonts.small_bold, if active { COL_CYAN } else { COL_MUTED }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        hits.push((tr, Target::SettingsSub(i)));
    }
    let inner = RECT::new(r.left, r.top + 46, r.right, r.bottom);
    if ctx.settings_sub == 1 {
        draw_tuning(hdc, inner, ctx, hits);
    } else {
        draw_settings(hdc, inner, ctx, hits);
    }
}

unsafe fn draw_settings(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    rounded_rect(hdc, r, COL_PANEL, COL_BORDER, 16);

    let reset_r = RECT::new(r.right - 144, r.top + 20, r.right - 20, r.top + 54);
    draw_button(hdc, reset_r, "RESET DEFAULTS", ctx.fonts.small_bold, ctx.hover == Target::ResetDefaults, COL_CORAL, Target::ResetDefaults, hits);
    let open_r = RECT::new(reset_r.left - 146, r.top + 20, reset_r.left - 10, r.top + 54);
    draw_button(hdc, open_r, "OPEN .SETTINGS", ctx.fonts.small_bold, ctx.hover == Target::OpenSettingsFile, COL_CYAN, Target::OpenSettingsFile, hits);
    let th_r = RECT::new(open_r.left - 138, r.top + 20, open_r.left - 10, r.top + 54);
    draw_button(hdc, th_r, ctx.settings.theme_label(), ctx.fonts.small_bold, ctx.hover == Target::CycleTheme, COL_PINK, Target::CycleTheme, hits);
    let exp_p = RECT::new(th_r.left - 126, r.top + 20, th_r.left - 8, r.top + 54);
    draw_button(hdc, exp_p, "EXPORT .JSON", ctx.fonts.small_bold, ctx.hover == Target::ExportPresetJson, COL_EMERALD, Target::ExportPresetJson, hits);
    let imp_p = RECT::new(exp_p.left - 126, r.top + 20, exp_p.left - 8, r.top + 54);
    draw_button(hdc, imp_p, "IMPORT .JSON", ctx.fonts.small_bold, ctx.hover == Target::ImportPresetJson, COL_AMBER, Target::ImportPresetJson, hits);

    draw_text(hdc, "SETTINGS", RECT::new(r.left + 24, r.top + 16, (imp_p.left - 16).max(r.left + 140), r.top + 48), ctx.fonts.heading, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    draw_text(hdc, "All edits persist automatically to GameMaster.settings beside the application.", RECT::new(r.left + 24, r.top + 48, (imp_p.left - 16).max(r.left + 300), r.top + 68), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    draw_line(hdc, r.left + 24, r.top + 76, r.right - 24, r.top + 76, COL_BORDER, 1);

    let runner_disp = ctx.settings.resolved_runner().to_string_lossy().into_owned();
    let paths: [(&str, &str, Target); 3] = [
        ("Game Executable (exe)", &ctx.settings.exe, Target::BrowseExe),
        ("Game Data Folder (game_dir)", &ctx.settings.game_dir, Target::BrowseGameDir),
        ("Active Runner (runner)", &runner_disp, Target::BrowseRunner),
    ];
    let compact = r.height() < 500;
    let p_h = if compact { 40 } else { 46 };
    let p_step = if compact { 46 } else { 52 };
    let mut y = r.top + 84;
    for (idx, (lbl, val, target)) in paths.iter().enumerate() {
        let row = RECT::new(r.left + 24, y, r.right - 24, y + p_h);
        rounded_rect(hdc, row, COL_PANEL_ALT, COL_BORDER, 10);
        draw_text(hdc, lbl, RECT::new(row.left + 14, row.top + 3, row.left + 250, row.top + 20), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let display_val = if val.trim().is_empty() {
            "(Not set — click Browse or Paste)".to_string()
        } else {
            crate::config::truncate_utf8_mid(val, 72)
        };
        draw_text(hdc, &display_val, RECT::new(row.left + 14, row.top + 20, row.right - 216, row.bottom - 3), ctx.fonts.small, if val.trim().is_empty() { COL_MUTED } else { COL_TEXT }, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_PATH_ELLIPSIS);
        let btn = RECT::new(row.right - 116, row.top + 6, row.right - 10, row.bottom - 6);
        draw_button(hdc, btn, "BROWSE...", ctx.fonts.small_bold, ctx.hover == *target, COL_WHITE, *target, hits);
        let paste_tgt = Target::PastePath(idx);
        let paste_r = RECT::new(btn.left - 88, row.top + 6, btn.left - 8, row.bottom - 6);
        draw_button(hdc, paste_r, "PASTE", ctx.fonts.small_bold, ctx.hover == paste_tgt, COL_CYAN, paste_tgt, hits);
        y += p_step;
    }

    let box_h = if compact { 64 } else { 74 };
    let half_w = (r.width() - 48 - 16) / 2;
    let c_box = RECT::new(r.left + 24, y + 4, r.left + 24 + half_w, y + 4 + box_h);
    rounded_rect(hdc, c_box, COL_PANEL_ALT, COL_BORDER, 12);
    draw_text(hdc, "CONSOLE TARGET PROFILE", RECT::new(c_box.left + 14, c_box.top + 6, c_box.right - 14, c_box.top + 24), ctx.fonts.small_bold, COL_PINK, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let sw = (c_box.width() - 38) / 2;
    for (idx, (name, is_s)) in [("XBOX SERIES X", false), ("XBOX SERIES S", true)].iter().enumerate() {
        let sr = RECT::new(c_box.left + 14 + idx as i32 * (sw + 10), c_box.top + 26, c_box.left + 14 + idx as i32 * (sw + 10) + sw, c_box.bottom - 8);
        let active = ctx.settings.is_series_s() == *is_s;
        let tgt = Target::SetConsole(*is_s);
        let hov = ctx.hover == tgt;
        rounded_rect(hdc, sr, if active { COL_CYAN_BG } else if hov { COL_PANEL_HOVER } else { COL_SIDEBAR }, if active { COL_CYAN } else { COL_BORDER }, 8);
        draw_text(hdc, name, sr, ctx.fonts.small_bold, if active { COL_CYAN } else { COL_MUTED }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        hits.push((sr, tgt));
    }

    let w_box = RECT::new(c_box.right + 16, y + 4, r.right - 24, y + 4 + box_h);
    rounded_rect(hdc, w_box, COL_PANEL_ALT, COL_BORDER, 12);
    draw_text(hdc, "STARTUP WINDOW MODE", RECT::new(w_box.left + 14, w_box.top + 6, w_box.right - 14, w_box.top + 24), ctx.fonts.small_bold, COL_ORANGE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let wr = RECT::new(w_box.left + 14, w_box.top + 26, w_box.right - 14, w_box.bottom - 8);
    let hov_w = ctx.hover == Target::ToggleStartMaximized;
    rounded_rect(hdc, wr, if ctx.settings.start_maximized { COL_CYAN_BG } else if hov_w { COL_PANEL_HOVER } else { COL_SIDEBAR }, if ctx.settings.start_maximized { COL_CYAN } else { COL_BORDER }, 8);
    let w_lbl = if ctx.settings.start_maximized { "OPEN MAXIMIZED (CLICK FOR WINDOWED)" } else { "OPEN WINDOWED (CLICK FOR MAXIMIZED)" };
    draw_text(hdc, w_lbl, wr, ctx.fonts.small_bold, if ctx.settings.start_maximized { COL_CYAN } else { COL_MUTED }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    hits.push((wr, Target::ToggleStartMaximized));

    let m_top = c_box.bottom + 8;
    let m_h = if compact { 44 } else { 50 };
    let m_gap = 10;
    let m_w = (r.width() - 48 - m_gap * 4) / 5;
    let tdr_lbl = if ctx.sys.tdr_safe() { "TDR: SAFE (15s)" } else { "FIX TDR 15s" };
    let off_lbl = if ctx.settings.offline_mode { "OFFLINE: ON" } else { "OFFLINE: OFF" };
    let sys_tools: [(&str, DWORD, Target); 5] = [
        (tdr_lbl, if ctx.sys.tdr_safe() { COL_EMERALD } else { COL_CORAL }, Target::FixTdrDelay),
        ("VIRTUAL MEM", COL_ORANGE, Target::OpenVirtualMem),
        (off_lbl, if ctx.settings.offline_mode { COL_EMERALD } else { COL_MUTED }, Target::ToggleOfflineMode),
        ("KILL STRAYS", COL_AMBER, Target::KillStrayRunners),
        ("DESKTOP SHORTCUT", COL_CYAN, Target::CreateDesktopShortcut),
    ];
    for (ti, (tlbl, tcol, ttgt)) in sys_tools.iter().enumerate() {
        let tx = r.left + 24 + ti as i32 * (m_w + m_gap);
        let tr = RECT::new(tx, m_top, tx + m_w, m_top + m_h);
        draw_button(hdc, tr, tlbl, ctx.fonts.small_bold, ctx.hover == *ttgt, *tcol, *ttgt, hits);
    }

    draw_text(hdc, "TDR 15s prevents Windows from resetting your GPU driver during slow 3D frames.", RECT::new(r.left + 24, m_top + m_h + 2, r.right - 24, m_top + m_h + 18), ctx.fonts.small, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let l_top = m_top + m_h + 22;
    let l_box = RECT::new(r.left + 24, l_top, r.right - 24, (l_top + box_h).min(r.bottom - 10));
    if l_box.height() >= 48 {
        rounded_rect(hdc, l_box, COL_PANEL_ALT, COL_BORDER, 12);
        draw_text(hdc, "RUNNER LOG VERBOSITY (VICTORY_LOG)", RECT::new(l_box.left + 14, l_box.top + 6, l_box.right - 340, l_box.top + 24), ctx.fonts.small_bold, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let env_r = RECT::new(l_box.right - 156, l_box.top + 4, l_box.right - 12, l_box.top + 24);
        draw_button(hdc, env_r, "EDIT CUSTOM ENV", ctx.fonts.small_bold, ctx.hover == Target::EditCustomEnv, COL_PINK, Target::EditCustomEnv, hits);
        let arg_r = RECT::new(env_r.left - 148, l_box.top + 4, env_r.left - 8, l_box.top + 24);
        draw_button(hdc, arg_r, "EDIT TITLE ARGS", ctx.fonts.small_bold, ctx.hover == Target::EditTitleArgs, COL_ORANGE, Target::EditTitleArgs, hits);
        let lw = (l_box.width() - 28 - 30) / 4;
        for (idx, lvl) in LOG_LEVELS.iter().enumerate() {
            let lr = RECT::new(l_box.left + 14 + idx as i32 * (lw + 10), l_box.top + 28, l_box.left + 14 + idx as i32 * (lw + 10) + lw, l_box.bottom - 8);
            let active = ctx.settings.log_level == *lvl;
            let tgt = Target::SetLogLevel(idx);
            let hov = ctx.hover == tgt;
            rounded_rect(hdc, lr, if active { COL_CYAN_BG } else if hov { COL_PANEL_HOVER } else { COL_SIDEBAR }, if active { COL_CYAN } else { COL_BORDER }, 8);
            draw_text(hdc, &lvl.to_ascii_uppercase(), lr, ctx.fonts.small_bold, if active { COL_CYAN } else { COL_MUTED }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            hits.push((lr, tgt));
        }
    }
}

unsafe fn draw_dock(hdc: HDC, r: RECT, ctx: &RenderContext, hits: &mut Vec<(RECT, Target)>) {
    // Sleek 1-line status footer + compact LAUNCH (no clipped 3-line yellow spam).
    rounded_rect(hdc, r, COL_DOCK, COL_BORDER, 10);
    let runner_name = ctx.settings.resolved_runner().parent().and_then(|p| p.file_name()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "victory-nvidia".into());
    let console = if ctx.settings.is_series_s() { "SERIES S" } else { "SERIES X" };
    let dlss = if ctx.settings.dlss_mode == "off" { "no DLSS".to_string() } else { format!("DLSS + {}x FG", ctx.settings.framegen_x.max(2)) };
    let res = ctx.settings.display_mode.clone();
    let status = if ctx.session.is_some() { "Running".to_string() } else { "Ready".to_string() };
    let line = format!("{} · {} · {} · {} · {}", status, runner_name, console, res, dlss);
    draw_text(hdc, &line, RECT::new(r.left + 16, r.top, r.right - 200, r.bottom), ctx.fonts.small_bold, COL_TEXT, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    let launch_r = RECT::new(r.right - 180, r.top + 4, r.right - 12, r.bottom - 4);
    let active = ctx.session.is_some();
    if active { fill_gradient(hdc, launch_r, COL_CORAL, rgb(180, 32, 64), false); } else { fill_gradient(hdc, launch_r, COL_PINK, COL_ORANGE, false); }
    draw_text(hdc, if active { "STOP" } else { "LAUNCH" }, launch_r, ctx.fonts.small_bold, COL_WHITE, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    hits.push((launch_r, Target::LaunchOrStop));
    return;

    #[allow(unreachable_code)]
    let launch_w = 320;
    let feed_r = RECT::new(r.left, r.top, r.right - launch_w - 14, r.bottom);
    let deck_r = RECT::new(feed_r.right + 14, r.top, r.right, r.bottom);

    // Left: Live Activity & Console Feed (replaces the old dead empty space!)
    rounded_rect(hdc, feed_r, COL_DOCK, COL_BORDER, 16);
    let feed_title = if let Some(sess) = ctx.session {
        let secs = sess.started_at.elapsed().as_secs();
        let fps_seg = if let Some(ft) = sess.live_telemetry {
            format!(
                "  ·  {:.1} FPS ({:.0}ms | GPU {:.0}ms | {} draws, {} drop)",
                ft.fps, ft.frame_ms, ft.gpu_ms, ft.draws, ft.dropped_draws
            )
        } else {
            String::new()
        };
        if let Some(ps) = ctx.proc_stats {
            format!(
                "LIVE ({:02}:{:02}){}  ·  RAM {:.1}G / CMT {:.1}G (PK {:.1}G)",
                secs / 60,
                secs % 60,
                fps_seg,
                ps.working_set_gb,
                ps.private_commit_gb,
                ps.peak_ws_gb,
            )
        } else {
            format!("LIVE  ·  {} ({:02}:{:02}){}", sess.kind.label(), secs / 60, secs % 60, fps_seg)
        }
    } else if let Some(toast) = ctx.toast {
        format!("ACTIVITY  ·  {}", toast.to_ascii_uppercase())
    } else {
        "ACTIVITY FEED  ·  LOCAL BUILD — ALL FILES STAY ON THIS MACHINE".into()
    };
    draw_text(
        hdc,
        &feed_title,
        RECT::new(feed_r.left + 18, feed_r.top + 12, feed_r.right - 120, feed_r.top + 30),
        ctx.fonts.small_bold,
        if ctx.session.is_some() { COL_CYAN } else if ctx.toast.is_some() { COL_EMERALD } else { COL_PINK },
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    let open_log_btn = RECT::new(feed_r.right - 102, feed_r.top + 10, feed_r.right - 14, feed_r.top + 34);
    draw_button(hdc, open_log_btn, "VIEW LOGS", ctx.fonts.small_bold, ctx.hover == Target::ViewLogsQuick, COL_MUTED, Target::ViewLogsQuick, hits);

    draw_line(hdc, feed_r.left + 16, feed_r.top + 40, feed_r.right - 16, feed_r.top + 40, COL_BORDER, 1);

    if let Some(sess) = ctx.session {
        draw_text(hdc, &sess.phase, RECT::new(feed_r.left + 18, feed_r.top + 46, feed_r.right - 18, feed_r.top + 66), ctx.fonts.body_bold, COL_WHITE, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        let tail_start = ctx.log_lines.len().saturating_sub(2);
        for (i, line) in ctx.log_lines[tail_start..].iter().enumerate() {
            let ly = feed_r.top + 70 + i as i32 * 22;
            draw_text(hdc, line, RECT::new(feed_r.left + 18, ly, feed_r.right - 18, ly + 20), ctx.fonts.mono, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        }
    } else if !ctx.log_lines.is_empty() {
        let tail_start = ctx.log_lines.len().saturating_sub(3);
        for (i, line) in ctx.log_lines[tail_start..].iter().enumerate() {
            let ly = feed_r.top + 48 + i as i32 * 23;
            draw_text(hdc, line, RECT::new(feed_r.left + 18, ly, feed_r.right - 18, ly + 21), ctx.fonts.mono, COL_MUTED, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        }
    } else if let Some(warn) = ctx.audit.warnings.first().filter(|w| Some(w.as_str()) != ctx.dismissed_warning) {
        draw_text(
            hdc,
            warn,
            RECT::new(feed_r.left + 18, feed_r.top + 48, feed_r.right - 106, feed_r.bottom - 10),
            ctx.fonts.body,
            COL_AMBER,
            DT_LEFT | DT_WORDBREAK,
        );
        draw_button(
            hdc,
            RECT::new(feed_r.right - 90, feed_r.bottom - 32, feed_r.right - 16, feed_r.bottom - 10),
            "DISMISS",
            ctx.fonts.small_bold,
            ctx.hover == Target::DismissWarning,
            COL_AMBER,
            Target::DismissWarning,
            hits,
        );
    } else {
        draw_text(hdc, "System ready. Press LAUNCH (or Ctrl+L) to start, or PREPARE CACHE before your first session.", RECT::new(feed_r.left + 18, feed_r.top + 52, feed_r.right - 18, feed_r.bottom - 14), ctx.fonts.body, COL_MUTED, DT_LEFT | DT_WORDBREAK);
    }

    // Right: Launch Command Deck
    rounded_rect(hdc, deck_r, COL_PANEL, COL_BORDER, 16);
    let btn_r = RECT::new(deck_r.left + 16, deck_r.top + 14, deck_r.right - 16, deck_r.top + 72);
    let active = ctx.session.is_some();
    let hovered = ctx.hover == Target::LaunchOrStop;

    if active {
        fill_gradient(hdc, btn_r, COL_CORAL, rgb(180, 32, 64), false);
    } else {
        fill_gradient(hdc, btn_r, COL_PINK, COL_ORANGE, false);
    }
    if hovered {
        let br = CreateSolidBrush(COL_WHITE);
        FrameRect(hdc, &btn_r, br);
        DeleteObject(br);
    }
    let btn_label = if active { "STOP RUNNER" } else { "LAUNCH" };
    draw_text(hdc, btn_label, btn_r, ctx.fonts.title, COL_WHITE, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    hits.push((btn_r, Target::LaunchOrStop));

    // Real progress bar or smooth animated activity bar
    let track = RECT::new(deck_r.left + 16, deck_r.top + 84, deck_r.right - 16, deck_r.top + 94);
    rounded_rect(hdc, track, rgb(34, 26, 54), COL_BORDER, 5);
    if let Some(sess) = ctx.session {
        if let Some(pct) = sess.parsed_progress {
            draw_progress_bar(hdc, track, pct, COL_CYAN);
            draw_text(hdc, &format!("{pct}%  ·  {}", sess.kind.label()), RECT::new(deck_r.left + 16, deck_r.top + 98, deck_r.right - 16, deck_r.bottom - 8), ctx.fonts.small, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        } else {
            // Smooth indeterminate neon pulse
            let span = (track.width() / 3).max(40);
            let travel = (track.width() - span).max(1);
            let pos = (ctx.anim_tick.wrapping_mul(14) % (travel as u32 * 2)) as i32;
            let offset = if pos <= travel { pos } else { travel * 2 - pos };
            let seg = RECT::new(track.left + offset, track.top + 1, track.left + offset + span, track.bottom - 1);
            fill_gradient(hdc, seg, COL_CYAN, COL_PINK, false);
            draw_text(hdc, "RUNNING  ·  STREAMING LOGS", RECT::new(deck_r.left + 16, deck_r.top + 98, deck_r.right - 16, deck_r.bottom - 8), ctx.fonts.small, COL_CYAN, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        }
    } else {
        let console = if ctx.settings.is_series_s() { "SERIES S" } else { "SERIES X" };
        let hud = if ctx.settings.hud_overlay { "ON" } else { "OFF" };
        let hint = format!("{console} · F9 HUD {hud} · CTRL+L");
        draw_text(hdc, &hint, RECT::new(deck_r.left + 16, deck_r.top + 98, deck_r.right - 16, deck_r.bottom - 8), ctx.fonts.small, COL_DIM, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    }
}

/// Strictly matches a local discovered runner against a PortWatch Live Feed project.
/// Prevents `runners\alt\victory.exe` from falsely matching upstream `Marvisak/VIctory`
/// via substring path matching on `victory`.
pub(crate) fn matches_portwatch_project(
    r: &crate::runners::DiscoveredRunner,
    runners_root: &std::path::Path,
    name_lc: &str,
    slug_lc: &str,
    repo_lc: &str,
) -> bool {
    let rr = r.repo.to_ascii_lowercase();
    if !repo_lc.is_empty() && rr == repo_lc {
        return true;
    }
    if r.kind == crate::runners::RunnerKind::Alt && repo_lc == "marvisak/victory" {
        return false;
    }
    let parent_folder = r
        .path
        .parent()
        .and_then(|p| p.file_name())
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let in_runners_dir = r
        .path
        .parent()
        .and_then(|p| p.parent())
        .map(|gp| gp == runners_root)
        .unwrap_or(false);
    in_runners_dir
        && ((!slug_lc.is_empty() && parent_folder == slug_lc)
            || (!name_lc.is_empty() && parent_folder == name_lc))
}

#[cfg(test)]
mod tests {
    use super::{leaderboard_sessions, matches_portwatch_project};
    use super::RECT;
    use crate::telemetry::SessionRecord;
    use crate::runners::{DiscoveredRunner, RunnerKind};
    use std::path::PathBuf;

    #[test]
    fn mods_layout_never_overlaps_or_clips() {
        for (w, h) in [(1424, 976), (1920, 1080)] {
            let r = RECT::new(126, 76, w - 16, h - 52);
            let l = super::compute_mods_layout(r, 12);
            // MANDATORY hard geometric assertions.
            assert!(l.right_col.left > l.left_col.right, "must be a true 2-column grid");
            assert!(l.repatch_btn.bottom <= l.grid_rect.top, "action buttons belong in the top header");
            assert!(l.mods_pill.right < l.kbm_pill.left && l.kbm_pill.right < l.patched_pill.left, "strip pills must not overlap");
            for i in 1..l.guide_rows.len() {
                assert!(l.guide_rows[i].top >= l.guide_rows[i - 1].bottom, "guide rows must not overlap");
                assert!(l.guide_keys[i].left > l.guide_rows[i].left + 100, "key column must be fixed-width");
                assert!(l.guide_keys[i].right <= l.guide_rows[i].right, "key column must stay inside row");
            }
            assert!(l.backup_row.top >= l.guide_rows.last().unwrap().bottom, "backup row below guide");
            assert!(l.shield_row.top >= l.backup_row.bottom, "GateShield row below backup");
            assert!(l.shield_row.bottom <= l.footer_tip.top, "footer tip below GateShield");
            let rects = [l.strip, l.left_col, l.right_col, l.guide_card, l.backup_row, l.shield_row];
            for (i, rect) in rects.iter().enumerate() {
                assert!(rect.left >= r.left && rect.right <= r.right, "x clip {i}");
                assert!(rect.top >= r.top && rect.bottom <= r.bottom, "y clip {i}");
            }
            assert!(l.guide_card.bottom <= l.left_col.bottom, "right column must align with left");
            assert!(l.subtab_market.left > l.subtab_installed.right, "sub-tabs must not overlap");
            assert!(l.page_next.left > l.page_prev.right, "paging buttons must not overlap");
            assert!(l.page_label.left > l.page_next.right, "page label must not overlap buttons");
            if let Some(first_row) = l.mod_rows.first() {
                assert!(first_row.top >= l.page_prev.bottom, "mod rows must start below paging controls");
            }
        }
    }

    #[test]
    fn play_layout_never_overlaps_at_target_resolutions() {
        let overlaps = |a: &RECT, b: &RECT| -> bool {
            a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
        };
        for (w, h) in [(1424, 976), (1920, 1080)] {
            let r = RECT::new(126, 84, w - 16, h - 26);
            for alert_h in [0, 96] {
                let l = super::compute_play_layout(r, false, alert_h, false);
                assert!(l.strip.top > l.hero.bottom, "quick strip must sit below hero");
                assert!(l.hint.top >= l.controls[4].0.bottom, "hint must sit below config row 2");
                for i in 0..l.controls.len() {
                    for j in (i + 1)..l.controls.len() {
                        assert!(!overlaps(&l.controls[i].0, &l.controls[j].0), "config buttons {i}/{j} overlap");
                    }
                    let (rect, _) = l.controls[i];
                    assert!(rect.left >= r.left && rect.right <= r.right, "config button x clip {i}");
                    assert!(rect.top >= r.top && rect.bottom <= r.bottom, "config button y clip {i}");
                }
                assert!(!overlaps(&l.launch, &l.cache), "LAUNCH and CACHE pill overlap");
                assert!(l.actions.top > l.strip.bottom, "actions must sit below quick config");
                if alert_h > 0 {
                    assert!(l.alert.height() > 0);
                    assert!(l.alert.top >= l.actions.bottom);
                    assert!(l.left_card.top >= l.alert.bottom, "bottom cards must sit below alert");
                } else {
                    assert!(l.left_card.top >= l.actions.bottom);
                }
                assert!(l.right_card.left > l.left_card.right, "two bottom cards must not overlap");
                assert!(l.left_card.bottom <= r.bottom && l.right_card.bottom <= r.bottom, "clip bottom cards");
            }
        }
    }

    #[test]
    fn recovery_banner_uses_shared_non_overlapping_hit_rects() {
        let r = RECT::new(126, 84, 1408, 950);
        let l = super::compute_play_layout(r, false, 96, true);
        let rec = super::compute_recovery_layout(l.recovery_band);
        assert!(rec.banner.height() > 0);
        assert!(rec.button.left > rec.banner.left && rec.button.right < rec.banner.right);
        assert!(rec.dismiss.left >= rec.button.right, "dismiss must not cover SAFE LAUNCH");
        assert!(rec.banner.top >= l.actions.bottom, "banner sits below the CTA row");
        assert!(rec.button.contains(rec.button.left + 8, rec.button.top + 8), "painted rect is the hit rect");
        let plain = super::compute_play_layout(r, false, 0, false);
        assert_eq!(plain.recovery_band.width(), 0, "no phantom banner when recovery is absent");
        let _ = l.alert;
    }

    #[test]
    fn market_scroll_is_bounded_for_nine_plus_mods() {
        let r = RECT::new(126, 76, 1408, 950);
        let page = super::compute_mods_layout(r, 12).mod_rows.len().max(1);
        assert!(page >= 4 && page <= 8);
        assert_eq!(super::clamp_market_scroll(0, 12, page), 0);
        assert_eq!(super::clamp_market_scroll(99, 12, page), 12 - page);
        assert_eq!(super::clamp_market_scroll(3, 12, page), 3.min(12 - page));
        assert_eq!(super::clamp_market_scroll(99, 0, page), 0, "empty list never scrolls");
        assert_eq!(super::clamp_market_scroll(5, 12, 0), 5, "zero page size is treated as 1 item");
    }

    #[test]
    fn leaderboard_filters_sessions_shorter_than_10_seconds() {
        let rec = |secs: u64, tag: &str| SessionRecord {
            timestamp: tag.into(),
            runner: "victory".into(),
            adapter: "RTX".into(),
            console: "series-x".into(),
            kind: "GAME RUNNER".into(),
            duration_secs: secs,
            exit_code: "0".into(),
            peak_fps: "60".into(),
            top_shader: "-".into(),
        };
        let sessions = vec![rec(9, "too-short"), rec(10, "boundary"), rec(74, "real")];
        let shown = leaderboard_sessions(&sessions);
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[0].timestamp, "boundary");
        assert_eq!(shown[1].timestamp, "real");
        assert!(leaderboard_sessions(&[rec(0, "instant"), rec(3, "abort")]).is_empty());
    }

    #[test]
    fn alt_does_not_match_marvisak_victory() {
        let runners_root = PathBuf::from(r"C:\GM\runners");
        let alt = DiscoveredRunner {
            name: "alt".into(),
            path: runners_root.join("alt").join("victory.exe"),
            kind: RunnerKind::Alt,
            size_label: "9.5 MB".into(),
            cache_label: "global".into(),
            has_backup: false,
            repo: String::new(),
            commit: String::new(),
            built_at: String::new(),
        };
        assert!(!matches_portwatch_project(
            &alt,
            &runners_root,
            "victory",
            "victory",
            "marvisak/victory"
        ));
    }
}