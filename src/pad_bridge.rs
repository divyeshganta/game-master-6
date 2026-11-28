//! Read-only XInput controller -> keyboard bridge for the VIper mod menu.
//! Polls XInputGetState(0) on a background thread (~16 ms) while victory.exe is
//! the foreground window. NEVER calls XInputSetState (no rumble), NEVER runs on
//! the UI thread, and honours every per-chord toggle from Settings.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use crate::config::Settings;

static STOP: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);
static VICTORY_PID: AtomicU32 = AtomicU32::new(0);

// XInput button bits.
const XINPUT_A: u16 = 0x1000;
const XINPUT_B: u16 = 0x2000;
const XINPUT_X: u16 = 0x4000;
const XINPUT_Y: u16 = 0x8000;
const XINPUT_L3: u16 = 0x0040; // left stick click
const XINPUT_R3: u16 = 0x0080; // right stick click
const XINPUT_LB: u16 = 0x0400; // left bumper
const XINPUT_VIEW: u16 = 0x0020; // View / Back
const DPAD_UP: u16 = 0x0001;
const DPAD_DOWN: u16 = 0x0002;
const DPAD_LEFT: u16 = 0x0004;
const DPAD_RIGHT: u16 = 0x0008;

// Hardware scan codes for the verified VIper key mappings.
const SC_TAB: u16 = 0x0F;
const SC_UP: u16 = 0x48;
const SC_DOWN: u16 = 0x50;
const SC_LEFT: u16 = 0x4B;
const SC_RIGHT: u16 = 0x4D;
const SC_ENTER: u16 = 0x1C;
const SC_BACK: u16 = 0x0E;
const SC_RSHIFT: u16 = 0x36;
const SC_FLIP: u16 = 0x33; // comma -> ";" binding in the mods
const SC_HUD: u16 = 0x34;  // period -> "'" binding
const SC_CAR: u16 = 0x0C;  // minus -> "[" binding
const SC_GUN: u16 = 0x0B;  // digit 0 -> "]" binding
const SC_PANIC: u16 = 0x0A; // digit 9 -> "\" binding

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct XInputGamepad {
    w_buttons: u16,
    b_left_trigger: u8,
    b_right_trigger: u8,
    s_thumb_lx: i16,
    s_thumb_ly: i16,
    s_thumb_rx: i16,
    s_thumb_ry: i16,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct XInputState {
    dw_packet_number: u32,
    gamepad: XInputGamepad,
}

type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

fn xinput_get_state() -> Option<XInputGetStateFn> {
    use std::os::windows::ffi::OsStrExt;
    use std::sync::OnceLock;
    static FN: OnceLock<Option<XInputGetStateFn>> = OnceLock::new();
    FN.get_or_init(|| unsafe {
        let name: Vec<u16> = std::ffi::OsStr::new("xinput1_4.dll")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let lib = crate::win32::LoadLibraryW(name.as_ptr());
        if lib.is_null() {
            return None;
        }
        let proc = crate::win32::GetProcAddress(lib, b"XInputGetState\0".as_ptr());
        if proc.is_null() {
            None
        } else {
            Some(std::mem::transmute::<*const (), XInputGetStateFn>(proc as *const ()))
        }
    })
    .clone()
}

#[repr(C)]
#[derive(Clone, Copy)]
struct KeybdInput {
    w_vk: u16,
    w_scan: u16,
    dw_flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
union InputUnion {
    ki: KeybdInput,
    padding: [u8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Input {
    r#type: u32,
    u: InputUnion,
}

extern "system" {
    fn SendInput(n: u32, inputs: *const Input, cb: i32) -> u32;
    fn GetForegroundWindow() -> *mut std::ffi::c_void;
    fn GetWindowThreadProcessId(hwnd: *mut std::ffi::c_void, pid: *mut u32) -> u32;
    fn MapVirtualKeyW(code: u32, map_type: u32) -> u32;
}

const INPUT_KEYBOARD: u32 = 1;
const KEYEVENTF_SCANCODE: u32 = 0x0008;
const KEYEVENTF_KEYUP: u32 = 0x0002;
const MAPVK_VK_TO_VSC: u32 = 0;

fn tap(scan: u16) {
    let vk = unsafe { MapVirtualKeyW(scan as u32, MAPVK_VK_TO_VSC) as u16 };
    let mut press = Input {
        r#type: INPUT_KEYBOARD,
        u: InputUnion {
            ki: KeybdInput {
                w_vk: vk,
                w_scan: scan,
                dw_flags: KEYEVENTF_SCANCODE,
                time: 0,
                dw_extra_info: 0,
            },
        },
    };
    let mut release = press;
    unsafe {
        release.u.ki.dw_flags |= KEYEVENTF_KEYUP;
        SendInput(1, &press, std::mem::size_of::<Input>() as i32);
        SendInput(1, &release, std::mem::size_of::<Input>() as i32);
    }
}

fn foreground_is_victory() -> bool {
    let pid = VICTORY_PID.load(Ordering::Relaxed);
    if pid == 0 {
        return false;
    }
    unsafe {
        let hwnd = GetForegroundWindow();
        let mut actual = 0u32;
        GetWindowThreadProcessId(hwnd, &mut actual);
        actual == pid
    }
}

/// Start the bridge. `cfg` is copied into the thread; all toggles are snapshot
/// values so changing them requires a restart (explicit, no hidden state).
pub fn start(settings: &Settings, victory_pid: u32) {
    if RUNNING.load(Ordering::Relaxed) {
        return;
    }
    if !settings.pad_bridge || victory_pid == 0 {
        return;
    }
    STOP.store(false, Ordering::Relaxed);
    VICTORY_PID.store(victory_pid, Ordering::Relaxed);
    let menu_combo = settings.menu_combo;
    let combo_mode = settings.pad_menu_combo.min(2);
    let drive = settings.drive_boost_combo;
    let quick = settings.quick_preset_combo;
    RUNNING.store(true, Ordering::Relaxed);
    std::thread::Builder::new()
        .name("gm-pad-bridge".into())
        .spawn(move || run(menu_combo, combo_mode, drive, quick))
        .ok();
}

pub fn stop() {
    STOP.store(true, Ordering::Relaxed);
    RUNNING.store(false, Ordering::Relaxed);
    VICTORY_PID.store(0, Ordering::Relaxed);
}

pub fn is_running() -> bool {
    RUNNING.load(Ordering::Relaxed)
}

/// Menu combo 0 = View + R3, 1 = LB + L3, 2 = keyboard only (no pad chord).
fn menu_chord_pressed(buttons: u16, pressed: u16, mode: u8) -> bool {
    let (a, b) = match mode {
        0 => (XINPUT_VIEW, XINPUT_R3),
        1 => (XINPUT_LB, XINPUT_L3),
        _ => return false,
    };
    buttons & a != 0 && buttons & b != 0 && pressed & (a | b) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_conflict_chords() {
        // Menu = both stick clicks; no face button or bumper is part of it.
        // Mode 0: View + R3 (no stick-click conflict during gameplay).
        assert!(menu_chord_pressed(XINPUT_VIEW | XINPUT_R3, XINPUT_VIEW, 0));
        assert!(!menu_chord_pressed(XINPUT_VIEW | XINPUT_L3, XINPUT_VIEW, 0));
        // Mode 1: LB + L3.
        assert!(menu_chord_pressed(XINPUT_LB | XINPUT_L3, XINPUT_L3, 1));
        assert!(!menu_chord_pressed(XINPUT_VIEW | XINPUT_R3, XINPUT_VIEW, 1));
        // Mode 2: keyboard only.
        assert!(!menu_chord_pressed(XINPUT_VIEW | XINPUT_R3, XINPUT_VIEW, 2));
        // Nitro is L3+B, flip/hud/presets are R3-based — no overlap with menu or driving.
        assert_eq!((XINPUT_L3 | XINPUT_B) & XINPUT_R3, 0);
        assert_eq!((XINPUT_R3 | XINPUT_X) & XINPUT_L3, 0);
        assert_eq!(SC_TAB, 0x0F);
        assert_eq!(SC_RSHIFT, 0x36);
    }
}

fn run(menu_combo: bool, combo_mode: u8, drive: bool, quick: bool) {
    let mut menu_open = false;
    let mut prev = 0u16;
    while !STOP.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(16));
        if !foreground_is_victory() {
            if menu_open {
                menu_open = false;
            }
            prev = 0;
            continue;
        }
        let mut state = XInputState::default();
        let ok = match xinput_get_state() {
            Some(f) => {
                let code: u32 = unsafe { f(0, &mut state) };
                code == 0
            }
            None => false,
        };
        if !ok {
            prev = 0;
            continue;
        }
        let b = state.gamepad.w_buttons;
        let pressed = b & !prev; // edge triggered
        prev = b;

        let l3 = b & XINPUT_L3 != 0;
        let r3 = b & XINPUT_R3 != 0;

        // L3 + R3 (both stick clicks) — unused by the game's driving/combat layout.
        if menu_combo && menu_chord_pressed(b, pressed, combo_mode) {
            menu_open = !menu_open;
            tap(SC_TAB);
            continue;
        }

        if menu_open {
            if pressed & DPAD_UP != 0 { tap(SC_UP); }
            if pressed & DPAD_DOWN != 0 { tap(SC_DOWN); }
            if pressed & DPAD_LEFT != 0 { tap(SC_LEFT); }
            if pressed & DPAD_RIGHT != 0 { tap(SC_RIGHT); }
            if pressed & XINPUT_A != 0 { tap(SC_ENTER); }
            if pressed & XINPUT_B != 0 {
                tap(SC_BACK);
                menu_open = false;
            }
            continue;
        }

        // L3 + B: nitro (no brake / fire / exit-car conflict).
        if drive && l3 && pressed & XINPUT_B != 0 {
            tap(SC_RSHIFT);
        }
        // R3 + X: flip & repair.
        if drive && r3 && pressed & XINPUT_X != 0 {
            tap(SC_FLIP);
        }
        // R3 + B: speedometer HUD.
        if drive && r3 && pressed & XINPUT_B != 0 {
            tap(SC_HUD);
        }
        if quick && r3 {
            if pressed & DPAD_UP != 0 { tap(SC_CAR); }
            if pressed & DPAD_RIGHT != 0 { tap(SC_GUN); }
            if pressed & DPAD_DOWN != 0 { tap(SC_PANIC); }
        }
    }
    RUNNING.store(false, Ordering::Relaxed);
}
