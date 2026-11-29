//! Read-only XInput controller -> keyboard bridge for the VIper mod menu.
//! Polls XInputGetState(0..4) on a background thread (~16 ms) while victory.exe is
//! the foreground window. NEVER calls XInputSetState (no rumble), NEVER runs on
//! the UI thread, holds each simulated key for 40 ms so the game's key table sees
//! it reliably, and sets KEYEVENTF_EXTENDEDKEY on arrow keys / Right Shift.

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
const XINPUT_L3: u16 = 0x0040; // left stick click
const XINPUT_R3: u16 = 0x0080; // right stick click
const XINPUT_LB: u16 = 0x0400; // left bumper
const XINPUT_VIEW: u16 = 0x0020; // View / Back
const DPAD_UP: u16 = 0x0001;
const DPAD_DOWN: u16 = 0x0002;
const DPAD_LEFT: u16 = 0x0004;
const DPAD_RIGHT: u16 = 0x0008;

// Virtual-key + hardware scan code pairs (extended = true for Arrows / Right Shift).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct KeySpec {
    vk: u16,
    scan: u16,
    extended: bool,
}

const K_TAB: KeySpec = KeySpec { vk: 0x09, scan: 0x0F, extended: false };
const K_UP: KeySpec = KeySpec { vk: 0x26, scan: 0x48, extended: true };
const K_DOWN: KeySpec = KeySpec { vk: 0x28, scan: 0x50, extended: true };
const K_LEFT: KeySpec = KeySpec { vk: 0x25, scan: 0x4B, extended: true };
const K_RIGHT: KeySpec = KeySpec { vk: 0x27, scan: 0x4D, extended: true };
const K_ENTER: KeySpec = KeySpec { vk: 0x0D, scan: 0x1C, extended: false };
const K_BACK: KeySpec = KeySpec { vk: 0x08, scan: 0x0E, extended: false };
const K_RSHIFT: KeySpec = KeySpec { vk: 0xA1, scan: 0x36, extended: true };
const K_FLIP: KeySpec = KeySpec { vk: 0xBC, scan: 0x33, extended: false }; // ','
const K_CAR: KeySpec = KeySpec { vk: 0xBD, scan: 0x0C, extended: false };  // '-'
const K_GUN: KeySpec = KeySpec { vk: 0x30, scan: 0x0B, extended: false };  // '0'
const K_PANIC: KeySpec = KeySpec { vk: 0x39, scan: 0x0A, extended: false }; // '9'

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
    *FN.get_or_init(|| unsafe {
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
}

fn poll_any_controller() -> Option<u16> {
    let f = xinput_get_state()?;
    for slot in 0..4u32 {
        let mut state = XInputState::default();
        if unsafe { f(slot, &mut state) } == 0 {
            return Some(state.gamepad.w_buttons);
        }
    }
    None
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
}

const INPUT_KEYBOARD: u32 = 1;
const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;
const KEYEVENTF_KEYUP: u32 = 0x0002;

/// Press and hold for 40 ms before releasing so 24-60 FPS game key tables always register it.
fn tap(k: KeySpec) {
    let base_flags = if k.extended { KEYEVENTF_EXTENDEDKEY } else { 0 };
    let press = Input {
        r#type: INPUT_KEYBOARD,
        u: InputUnion {
            ki: KeybdInput {
                w_vk: k.vk,
                w_scan: k.scan,
                dw_flags: base_flags,
                time: 0,
                dw_extra_info: 0,
            },
        },
    };
    let release = Input {
        r#type: INPUT_KEYBOARD,
        u: InputUnion {
            ki: KeybdInput {
                w_vk: k.vk,
                w_scan: k.scan,
                dw_flags: base_flags | KEYEVENTF_KEYUP,
                time: 0,
                dw_extra_info: 0,
            },
        },
    };
    unsafe {
        SendInput(1, &press, std::mem::size_of::<Input>() as i32);
    }
    std::thread::sleep(Duration::from_millis(40));
    unsafe {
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

/// Menu combo:
/// - mode 0: View + R3 (OR View + L3 for convenience on either stick!)
/// - mode 1: LB + L3
/// - mode 2: keyboard only (no pad chord)
fn menu_chord_pressed(buttons: u16, pressed: u16, mode: u8) -> bool {
    match mode {
        0 => {
            let view_r3 = buttons & XINPUT_VIEW != 0
                && buttons & XINPUT_R3 != 0
                && pressed & (XINPUT_VIEW | XINPUT_R3) != 0;
            let view_l3 = buttons & XINPUT_VIEW != 0
                && buttons & XINPUT_L3 != 0
                && pressed & (XINPUT_VIEW | XINPUT_L3) != 0;
            view_r3 || view_l3
        }
        1 => {
            buttons & XINPUT_LB != 0
                && buttons & XINPUT_L3 != 0
                && pressed & (XINPUT_LB | XINPUT_L3) != 0
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_conflict_chords() {
        // Mode 0: View + R3 (and View + L3 alias).
        assert!(menu_chord_pressed(XINPUT_VIEW | XINPUT_R3, XINPUT_VIEW, 0));
        assert!(menu_chord_pressed(XINPUT_VIEW | XINPUT_L3, XINPUT_L3, 0));
        // Mode 1: LB + L3.
        assert!(menu_chord_pressed(XINPUT_LB | XINPUT_L3, XINPUT_L3, 1));
        assert!(!menu_chord_pressed(XINPUT_VIEW | XINPUT_R3, XINPUT_VIEW, 1));
        // Mode 2: keyboard only.
        assert!(!menu_chord_pressed(XINPUT_VIEW | XINPUT_R3, XINPUT_VIEW, 2));
        // Extended flags on arrows & Right Shift.
        assert!(K_UP.extended && K_DOWN.extended && K_LEFT.extended && K_RIGHT.extended);
        assert!(K_RSHIFT.extended);
        assert_eq!(K_TAB.scan, 0x0F);
        assert_eq!(K_RSHIFT.scan, 0x36);
    }
}

fn run(menu_combo: bool, combo_mode: u8, drive: bool, quick: bool) {
    let mut menu_open = false;
    let mut prev = 0u16;
    while !STOP.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(16));
        if !foreground_is_victory() {
            menu_open = false;
            prev = 0;
            continue;
        }
        let Some(b) = poll_any_controller() else {
            prev = 0;
            continue;
        };
        let pressed = b & !prev; // edge triggered
        prev = b;

        let l3 = b & XINPUT_L3 != 0;
        let r3 = b & XINPUT_R3 != 0;

        if menu_combo && menu_chord_pressed(b, pressed, combo_mode) {
            menu_open = !menu_open;
            tap(K_TAB);
            continue;
        }

        if menu_open {
            if pressed & DPAD_UP != 0 { tap(K_UP); }
            if pressed & DPAD_DOWN != 0 { tap(K_DOWN); }
            if pressed & DPAD_LEFT != 0 { tap(K_LEFT); }
            if pressed & DPAD_RIGHT != 0 { tap(K_RIGHT); }
            if pressed & XINPUT_A != 0 { tap(K_ENTER); }
            // Keep menu_open = true on B so backing out of a submenu never kills controller nav;
            // toggle View+R3 (or View+L3) again to exit controller menu mode.
            if pressed & XINPUT_B != 0 { tap(K_BACK); }
            continue;
        }

        if drive && l3 && pressed & XINPUT_B != 0 {
            tap(K_RSHIFT);
        }
        if drive && r3 && pressed & XINPUT_X != 0 {
            tap(K_FLIP);
        }
        if quick && r3 {
            if pressed & DPAD_UP != 0 { tap(K_CAR); }
            if pressed & DPAD_RIGHT != 0 { tap(K_GUN); }
            if pressed & DPAD_DOWN != 0 { tap(K_PANIC); }
        }
    }
    RUNNING.store(false, Ordering::Relaxed);
}
