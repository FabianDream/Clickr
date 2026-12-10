use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

#[cfg(target_os = "windows")]
use std::ptr::null_mut;
#[cfg(target_os = "windows")]
use std::sync::atomic::AtomicIsize;
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::*;
#[cfg(target_os = "windows")]
use windows_sys::Win32::System::Threading::SetEvent;
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::clicker::WorkerSignal;
pub use crate::keys::is_lone_modifier;

pub const WM_APP_KEY_CAPTURED: u32 = 0x8002;
pub const WM_APP_LOCATION_CAPTURED: u32 = 0x8003;
pub const HOTKEY_ID_START_STOP: i32 = 1;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RebindTarget {
    None = 0,
    Hotkey = 1,
    TargetKey = 2,
    PickLocation = 3,
}

static REBIND_TARGET: AtomicU32 = AtomicU32::new(0);
#[cfg(target_os = "windows")]
static HOOK_HANDLE: AtomicIsize = AtomicIsize::new(0);
#[cfg(target_os = "windows")]
static MOUSE_HOOK_HANDLE: AtomicIsize = AtomicIsize::new(0);
#[cfg(target_os = "windows")]
static TARGET_HWND: AtomicIsize = AtomicIsize::new(0);

static MOUSE_MONITOR_ACTIVE: AtomicBool = AtomicBool::new(false);
static MOUSE_MONITOR_BTN: AtomicU32 = AtomicU32::new(0);
#[cfg(target_os = "windows")]
static MOUSE_MONITOR_DOWN_MSG: AtomicU32 = AtomicU32::new(WM_LBUTTONDOWN);
#[cfg(target_os = "windows")]
static MOUSE_MONITOR_UP_MSG: AtomicU32 = AtomicU32::new(WM_LBUTTONUP);
#[cfg(target_os = "windows")]
static MOUSE_MONITOR_WAKE_EVENT: AtomicIsize = AtomicIsize::new(0);
#[cfg(target_os = "windows")]
static MOUSE_MONITOR_HOOK: AtomicIsize = AtomicIsize::new(0);
static MOUSE_MONITOR_SIGNAL: Mutex<Option<Arc<WorkerSignal>>> = Mutex::new(None);

/// Convert a virtual key code into a human-readable display string without heap allocation for common keys.
pub fn vk_to_string(vk: u32) -> Cow<'static, str> {
    if let Some(common) = crate::keys::vk_to_string_common(vk) {
        return common;
    }

    #[cfg(target_os = "windows")]
    unsafe {
        let scan = MapVirtualKeyW(vk, 0); // MAPVK_VK_TO_VSC = 0
        if scan > 0 {
            let mut buf = [0u16; 64];
            let len = GetKeyNameTextW(
                (scan << 16) as i32,
                buf.as_mut_ptr(),
                buf.len() as i32,
            );
            if len > 0 {
                return Cow::Owned(String::from_utf16_lossy(&buf[..len as usize]));
            }
        }
    }

    Cow::Owned(format!("Key 0x{:02X}", vk))
}

/// Low-level keyboard hook callback.
/// Captures the next key pressed when rebinding and notifies the UI thread.
#[cfg(target_os = "windows")]
unsafe extern "system" fn low_level_keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 && (wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN) {
        let kbd = &*(lparam as *const KBDLLHOOKSTRUCT);
        let target = REBIND_TARGET.load(Ordering::Acquire);

        if target == RebindTarget::PickLocation as u32 {
            let hwnd = TARGET_HWND.load(Ordering::Acquire) as HWND;
            if hwnd != null_mut() {
                if kbd.vkCode == VK_ESCAPE as u32 {
                    // Cancel pick location
                    PostMessageW(
                        hwnd,
                        WM_APP_KEY_CAPTURED,
                        target as usize,
                        VK_ESCAPE as isize,
                    );
                    return 1;
                } else if kbd.vkCode == VK_SPACE as u32 || kbd.vkCode == VK_RETURN as u32 {
                    // Capture current cursor position on Space or Enter
                    let mut pt: POINT = std::mem::zeroed();
                    GetCursorPos(&mut pt);
                    PostMessageW(
                        hwnd,
                        WM_APP_LOCATION_CAPTURED,
                        pt.x as isize as usize,
                        pt.y as isize,
                    );
                    return 1;
                }
            }
        } else if target != 0 {
            // Ignore lone modifier keys like pressing Shift by itself
            if !is_lone_modifier(kbd.vkCode) {
                let hwnd = TARGET_HWND.load(Ordering::Acquire) as HWND;
                if hwnd != null_mut() {
                    PostMessageW(
                        hwnd,
                        WM_APP_KEY_CAPTURED,
                        target as usize,
                        kbd.vkCode as isize,
                    );
                    return 1; // Suppress key event from propagating
                }
            }
        }
    }

    CallNextHookEx(null_mut(), code, wparam, lparam)
}

/// Low-level mouse hook callback.
/// Captures mouse clicks across windows when in PickLocation mode.
#[cfg(target_os = "windows")]
unsafe extern "system" fn low_level_mouse_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 {
        let msg = wparam as u32;
        if msg == WM_LBUTTONDOWN || msg == WM_RBUTTONDOWN || msg == WM_MBUTTONDOWN {
            let target = REBIND_TARGET.load(Ordering::Acquire);
            if target == RebindTarget::PickLocation as u32 {
                let mouse = &*(lparam as *const MSLLHOOKSTRUCT);
                let hwnd = TARGET_HWND.load(Ordering::Acquire) as HWND;
                if hwnd != null_mut() {
                    let wnd = WindowFromPoint(mouse.pt);
                    let root = GetAncestor(wnd, GA_ROOT);
                    if wnd == hwnd || root == hwnd {
                        // Clicking inside Clickr cancels the pick
                        PostMessageW(
                            hwnd,
                            WM_APP_KEY_CAPTURED,
                            target as usize,
                            VK_ESCAPE as isize,
                        );
                    } else {
                        // Captured target position outside Clickr
                        PostMessageW(
                            hwnd,
                            WM_APP_LOCATION_CAPTURED,
                            mouse.pt.x as isize as usize,
                            mouse.pt.y as isize,
                        );
                    }
                    return 1; // Suppress click
                }
            }
        }
    }

    CallNextHookEx(null_mut(), code, wparam, lparam)
}

/// Begin capturing a key press for either Hotkey or TargetKey.
#[cfg(target_os = "windows")]
pub fn start_rebind(hwnd: HWND, target: RebindTarget) {
    stop_rebind(); // Clean up any existing hook

    REBIND_TARGET.store(target as u32, Ordering::Release);
    TARGET_HWND.store(hwnd as isize, Ordering::Release);

    unsafe {
        let hook = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(low_level_keyboard_proc),
            null_mut(),
            0,
        );
        HOOK_HANDLE.store(hook as isize, Ordering::Release);
    }
}

/// Begin capturing mouse click or keypress for picking desktop location.
#[cfg(target_os = "windows")]
pub fn start_pick_location(hwnd: HWND) {
    stop_rebind();

    REBIND_TARGET.store(RebindTarget::PickLocation as u32, Ordering::Release);
    TARGET_HWND.store(hwnd as isize, Ordering::Release);

    unsafe {
        let kbd_hook = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(low_level_keyboard_proc),
            null_mut(),
            0,
        );
        HOOK_HANDLE.store(kbd_hook as isize, Ordering::Release);

        let mouse_hook = SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(low_level_mouse_proc),
            null_mut(),
            0,
        );
        MOUSE_HOOK_HANDLE.store(mouse_hook as isize, Ordering::Release);
    }
}

/// Stop capturing key presses / mouse clicks and unhook any active low-level hooks.
#[cfg(target_os = "windows")]
pub fn stop_rebind() {
    REBIND_TARGET.store(0, Ordering::Release);
    let hook = HOOK_HANDLE.swap(0, Ordering::AcqRel) as HHOOK;
    if hook != null_mut() {
        unsafe {
            UnhookWindowsHookEx(hook);
        }
    }
    let mouse_hook = MOUSE_HOOK_HANDLE.swap(0, Ordering::AcqRel) as HHOOK;
    if mouse_hook != null_mut() {
        unsafe {
            UnhookWindowsHookEx(mouse_hook);
        }
    }
}

/// Register the global Start/Stop hotkey.
#[cfg(target_os = "windows")]
pub fn register_start_stop_hotkey(hwnd: HWND, vk: u32) -> bool {
    unsafe {
        RegisterHotKey(hwnd, HOTKEY_ID_START_STOP, MOD_NOREPEAT, vk) != 0
    }
}

/// Unregister the global Start/Stop hotkey.
#[cfg(target_os = "windows")]
pub fn unregister_start_stop_hotkey(hwnd: HWND) {
    unsafe {
        UnregisterHotKey(hwnd, HOTKEY_ID_START_STOP);
    }
}

/// Low-level mouse hook callback for HoldMouse trigger mode.
/// Detects physical hardware mouse button down and up events (filtering out synthetic clicks from SendInput).
#[cfg(target_os = "windows")]
unsafe extern "system" fn mouse_monitor_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 {
        let msg = wparam as u32;
        if msg != WM_MOUSEMOVE && MOUSE_MONITOR_ACTIVE.load(Ordering::Acquire) {
            let down_msg = MOUSE_MONITOR_DOWN_MSG.load(Ordering::Relaxed);
            let up_msg = MOUSE_MONITOR_UP_MSG.load(Ordering::Relaxed);

            if msg == down_msg || msg == up_msg {
                let mouse = &*(lparam as *const MSLLHOOKSTRUCT);
                // LLMHF_INJECTED is bit 0 of flags. If 0, event originated from real physical mouse hardware!
                if (mouse.flags & 1) == 0 {
                    crate::clicker::set_physical_mouse_down(msg == down_msg);
                    let wake = MOUSE_MONITOR_WAKE_EVENT.load(Ordering::Acquire) as HANDLE;
                    if !wake.is_null() {
                        SetEvent(wake);
                    }
                }
            }
        }
    }

    CallNextHookEx(null_mut(), code, wparam, lparam)
}

/// Begin monitoring physical mouse button down/up for HoldMouse trigger mode.
#[cfg(target_os = "windows")]
pub fn start_mouse_hold_monitor(btn: u32, signal: Arc<WorkerSignal>) {
    stop_mouse_hold_monitor();

    let (down_msg, up_msg, vkey) = match btn {
        1 => (WM_RBUTTONDOWN, WM_RBUTTONUP, VK_RBUTTON),
        2 => (WM_MBUTTONDOWN, WM_MBUTTONUP, VK_MBUTTON),
        _ => (WM_LBUTTONDOWN, WM_LBUTTONUP, VK_LBUTTON),
    };

    MOUSE_MONITOR_BTN.store(btn, Ordering::Release);
    MOUSE_MONITOR_DOWN_MSG.store(down_msg, Ordering::Relaxed);
    MOUSE_MONITOR_UP_MSG.store(up_msg, Ordering::Relaxed);
    MOUSE_MONITOR_WAKE_EVENT.store(signal.wake_handle_raw(), Ordering::Release);
    if let Ok(mut sig) = MOUSE_MONITOR_SIGNAL.lock() {
        *sig = Some(signal);
    }
    MOUSE_MONITOR_ACTIVE.store(true, Ordering::Release);

    // Check initial physical state of the button
    let is_down = unsafe { (GetAsyncKeyState(vkey as i32) as u16 & 0x8000) != 0 };
    crate::clicker::set_physical_mouse_down(is_down);

    unsafe {
        let hook = SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(mouse_monitor_proc),
            null_mut(),
            0,
        );
        MOUSE_MONITOR_HOOK.store(hook as isize, Ordering::Release);
    }
}

/// Stop monitoring physical mouse button and remove low-level mouse hook.
#[cfg(target_os = "windows")]
pub fn stop_mouse_hold_monitor() {
    MOUSE_MONITOR_ACTIVE.store(false, Ordering::Release);
    MOUSE_MONITOR_WAKE_EVENT.store(0, Ordering::Release);
    crate::clicker::set_physical_mouse_down(false);

    // Unhook before dropping Arc<WorkerSignal> so no hook callback can touch a closed event handle
    let hook = MOUSE_MONITOR_HOOK.swap(0, Ordering::AcqRel) as HHOOK;
    if hook != null_mut() {
        unsafe {
            UnhookWindowsHookEx(hook);
        }
    }
    if let Ok(mut sig) = MOUSE_MONITOR_SIGNAL.lock() {
        if let Some(signal) = sig.take() {
            signal.notify();
        }
    }
}

#[cfg(target_os = "macos")]
mod macos_tap {
    use super::*;
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use std::sync::atomic::AtomicPtr;
    use crate::clicker::{
        WINDOW_RECT_BOTTOM, WINDOW_RECT_LEFT, WINDOW_RECT_RIGHT, WINDOW_RECT_TOP,
    };
    use crate::keys::{cg_keycode_to_vk, VK_ESCAPE, VK_RETURN, VK_SPACE};
    use crate::macos::cg::*;

    static REGISTERED_HOTKEY: AtomicU32 = AtomicU32::new(0);
    static TAP_PORT: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
    static TAP_SOURCE: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

    unsafe extern "C" fn event_tap_callback(
        _proxy: CGEventTapProxy,
        event_type: CGEventType,
        event: CGEventRef,
        _user_info: *mut c_void,
    ) -> CGEventRef {
        if event_type == K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT
            || event_type == K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT
        {
            let port = TAP_PORT.load(Ordering::Acquire);
            if !port.is_null() {
                CGEventTapEnable(port, true);
            }
            return event;
        }

        if event.is_null() {
            return event;
        }

        // Ignore synthetic events injected by Clickr itself
        if CGEventGetIntegerValueField(event, K_CG_EVENT_SOURCE_USER_DATA) == CLICKR_EVENT_MAGIC {
            return event;
        }

        let target = REBIND_TARGET.load(Ordering::Acquire);
        if target != 0 {
            if target == RebindTarget::PickLocation as u32 {
                if event_type == K_CG_EVENT_KEY_DOWN {
                    let keycode = CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_KEYCODE) as u16;
                    let vk = cg_keycode_to_vk(keycode);
                    if vk == VK_ESCAPE as u32 {
                        dispatch_to_main(move || {
                            crate::macos::app::handle_key_captured(target, VK_ESCAPE as u32);
                        });
                        return null_mut();
                    } else if vk == VK_SPACE as u32 || vk == VK_RETURN as u32 {
                        let pt = CGEventGetLocation(event);
                        let x = pt.x.round() as i32;
                        let y = pt.y.round() as i32;
                        dispatch_to_main(move || {
                            crate::macos::app::handle_location_captured(x, y);
                        });
                        return null_mut();
                    }
                } else if event_type == K_CG_EVENT_LEFT_MOUSE_DOWN
                    || event_type == K_CG_EVENT_RIGHT_MOUSE_DOWN
                    || event_type == K_CG_EVENT_OTHER_MOUSE_DOWN
                {
                    let pt = CGEventGetLocation(event);
                    let left = WINDOW_RECT_LEFT.load(Ordering::Relaxed) as f64;
                    let top = WINDOW_RECT_TOP.load(Ordering::Relaxed) as f64;
                    let right = WINDOW_RECT_RIGHT.load(Ordering::Relaxed) as f64;
                    let bottom = WINDOW_RECT_BOTTOM.load(Ordering::Relaxed) as f64;

                    let inside_bounds = pt.x >= left && pt.x < right && pt.y >= top && pt.y < bottom;
                    if inside_bounds && is_clickr_topmost_at_point(pt.x, pt.y) {
                        dispatch_to_main(move || {
                            crate::macos::app::handle_key_captured(target, VK_ESCAPE as u32);
                        });
                    } else {
                        let x = pt.x.round() as i32;
                        let y = pt.y.round() as i32;
                        dispatch_to_main(move || {
                            crate::macos::app::handle_location_captured(x, y);
                        });
                    }
                    return null_mut();
                }
            } else if event_type == K_CG_EVENT_KEY_DOWN {
                let is_repeat = CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_AUTOREPEAT);
                if is_repeat == 0 {
                    let keycode = CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_KEYCODE) as u16;
                    let vk = cg_keycode_to_vk(keycode);
                    if vk != 0 && !is_lone_modifier(vk) {
                        dispatch_to_main(move || {
                            crate::macos::app::handle_key_captured(target, vk);
                        });
                        return null_mut();
                    }
                }
            }
            return event;
        }

        if MOUSE_MONITOR_ACTIVE.load(Ordering::Acquire) {
            let monitored_btn = MOUSE_MONITOR_BTN.load(Ordering::Relaxed);
            let matched = match monitored_btn {
                1 => {
                    if event_type == K_CG_EVENT_RIGHT_MOUSE_DOWN {
                        Some(true)
                    } else if event_type == K_CG_EVENT_RIGHT_MOUSE_UP {
                        Some(false)
                    } else {
                        None
                    }
                }
                2 => {
                    if event_type == K_CG_EVENT_OTHER_MOUSE_DOWN || event_type == K_CG_EVENT_OTHER_MOUSE_UP {
                        let btn_num = CGEventGetIntegerValueField(event, K_CG_MOUSE_EVENT_BUTTON_NUMBER);
                        if btn_num == K_CG_MOUSE_BUTTON_CENTER as i64 {
                            Some(event_type == K_CG_EVENT_OTHER_MOUSE_DOWN)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                _ => {
                    if event_type == K_CG_EVENT_LEFT_MOUSE_DOWN {
                        Some(true)
                    } else if event_type == K_CG_EVENT_LEFT_MOUSE_UP {
                        Some(false)
                    } else {
                        None
                    }
                }
            };

            if let Some(is_down) = matched {
                crate::clicker::set_physical_mouse_down(is_down);
                if let Ok(guard) = MOUSE_MONITOR_SIGNAL.lock() {
                    if let Some(sig) = guard.as_ref() {
                        sig.notify();
                    }
                }
            }
        }

        if event_type == K_CG_EVENT_KEY_DOWN {
            let is_repeat = CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_AUTOREPEAT);
            if is_repeat == 0 {
                let hotkey = REGISTERED_HOTKEY.load(Ordering::Acquire);
                if hotkey != 0 {
                    let keycode = CGEventGetIntegerValueField(event, K_CG_KEYBOARD_EVENT_KEYCODE) as u16;
                    let vk = cg_keycode_to_vk(keycode);
                    if vk == hotkey {
                        dispatch_to_main(|| {
                            crate::macos::app::handle_global_hotkey();
                        });
                        return null_mut();
                    }
                }
            }
        }

        event
    }

    pub fn ensure_event_tap_installed() -> bool {
        let existing = TAP_PORT.load(Ordering::Acquire);
        if !existing.is_null() {
            unsafe {
                CGEventTapEnable(existing, true);
            }
            return true;
        }

        let mask: u64 = (1u64 << K_CG_EVENT_KEY_DOWN)
            | (1u64 << K_CG_EVENT_LEFT_MOUSE_DOWN)
            | (1u64 << K_CG_EVENT_LEFT_MOUSE_UP)
            | (1u64 << K_CG_EVENT_RIGHT_MOUSE_DOWN)
            | (1u64 << K_CG_EVENT_RIGHT_MOUSE_UP)
            | (1u64 << K_CG_EVENT_OTHER_MOUSE_DOWN)
            | (1u64 << K_CG_EVENT_OTHER_MOUSE_UP);

        unsafe {
            let port = CGEventTapCreate(
                K_CG_HID_EVENT_TAP,
                K_CG_HEAD_INSERT_EVENT_TAP,
                K_CG_EVENT_TAP_OPTION_DEFAULT,
                mask,
                Some(event_tap_callback),
                null_mut(),
            );
            if port.is_null() {
                return false;
            }
            let source = CFMachPortCreateRunLoopSource(std::ptr::null(), port, 0);
            if source.is_null() {
                CFMachPortInvalidate(port);
                CFRelease(port);
                return false;
            }
            let main_rl = CFRunLoopGetMain();
            CFRunLoopAddSource(main_rl, source, kCFRunLoopCommonModes);
            CGEventTapEnable(port, true);

            TAP_PORT.store(port, Ordering::Release);
            TAP_SOURCE.store(source, Ordering::Release);
            true
        }
    }

    pub fn teardown_event_tap() {
        let source = TAP_SOURCE.swap(null_mut(), Ordering::AcqRel);
        let port = TAP_PORT.swap(null_mut(), Ordering::AcqRel);
        unsafe {
            if !source.is_null() {
                let main_rl = CFRunLoopGetMain();
                CFRunLoopRemoveSource(main_rl, source, kCFRunLoopCommonModes);
                CFRelease(source);
            }
            if !port.is_null() {
                CFMachPortInvalidate(port);
                CFRelease(port);
            }
        }
    }

    pub fn register_hotkey(vk: u32) -> bool {
        REGISTERED_HOTKEY.store(vk, Ordering::Release);
        ensure_event_tap_installed()
    }

    pub fn unregister_hotkey() {
        REGISTERED_HOTKEY.store(0, Ordering::Release);
    }

    pub fn start_rebind(target: RebindTarget) {
        REBIND_TARGET.store(target as u32, Ordering::Release);
        ensure_event_tap_installed();
    }

    pub fn start_pick_location() {
        REBIND_TARGET.store(RebindTarget::PickLocation as u32, Ordering::Release);
        ensure_event_tap_installed();
    }

    pub fn stop_rebind() {
        REBIND_TARGET.store(0, Ordering::Release);
    }

    pub fn start_mouse_hold_monitor(btn: u32, signal: Arc<WorkerSignal>) {
        stop_mouse_hold_monitor();
        MOUSE_MONITOR_BTN.store(btn, Ordering::Release);
        if let Ok(mut sig) = MOUSE_MONITOR_SIGNAL.lock() {
            *sig = Some(signal);
        }
        MOUSE_MONITOR_ACTIVE.store(true, Ordering::Release);

        let cg_btn = match btn {
            1 => K_CG_MOUSE_BUTTON_RIGHT,
            2 => K_CG_MOUSE_BUTTON_CENTER,
            _ => K_CG_MOUSE_BUTTON_LEFT,
        };
        let is_down = unsafe { CGEventSourceButtonState(K_CG_EVENT_SOURCE_STATE_HID_SYSTEM_STATE, cg_btn) };
        crate::clicker::set_physical_mouse_down(is_down);
        ensure_event_tap_installed();
    }

    pub fn stop_mouse_hold_monitor() {
        MOUSE_MONITOR_ACTIVE.store(false, Ordering::Release);
        crate::clicker::set_physical_mouse_down(false);
        if let Ok(mut sig) = MOUSE_MONITOR_SIGNAL.lock() {
            if let Some(signal) = sig.take() {
                signal.notify();
            }
        }
    }
}

#[cfg(target_os = "macos")]
pub use macos_tap::{
    ensure_event_tap_installed, register_hotkey as register_start_stop_hotkey,
    start_mouse_hold_monitor, start_pick_location, start_rebind, stop_mouse_hold_monitor,
    stop_rebind, teardown_event_tap, unregister_hotkey as unregister_start_stop_hotkey,
};

#[cfg(target_os = "linux")]
mod linux_hooks {
    use super::*;
    use std::sync::atomic::AtomicU32;

    static REGISTERED_HOTKEY: AtomicU32 = AtomicU32::new(0);

    pub fn register_hotkey(vk: u32) -> bool {
        REGISTERED_HOTKEY.store(vk, Ordering::Release);
        crate::linux::app::notify_hotkey_changed(vk);
        true
    }

    pub fn unregister_hotkey() {
        REGISTERED_HOTKEY.store(0, Ordering::Release);
        crate::linux::app::notify_hotkey_changed(0);
    }

    pub fn start_rebind(target: RebindTarget) {
        REBIND_TARGET.store(target as u32, Ordering::Release);
        crate::linux::app::notify_rebind_changed(target);
    }

    pub fn start_pick_location() {
        REBIND_TARGET.store(RebindTarget::PickLocation as u32, Ordering::Release);
        crate::linux::app::notify_rebind_changed(RebindTarget::PickLocation);
    }

    pub fn stop_rebind() {
        REBIND_TARGET.store(0, Ordering::Release);
        crate::linux::app::notify_rebind_changed(RebindTarget::None);
    }

    pub fn start_mouse_hold_monitor(btn: u32, signal: Arc<WorkerSignal>) {
        stop_mouse_hold_monitor();
        MOUSE_MONITOR_BTN.store(btn, Ordering::Release);
        if let Ok(mut sig) = MOUSE_MONITOR_SIGNAL.lock() {
            *sig = Some(signal);
        }
        MOUSE_MONITOR_ACTIVE.store(true, Ordering::Release);
        crate::linux::app::notify_mouse_monitor_changed();
    }

    pub fn stop_mouse_hold_monitor() {
        MOUSE_MONITOR_ACTIVE.store(false, Ordering::Release);
        crate::clicker::set_physical_mouse_down(false);
        crate::linux::app::notify_mouse_monitor_changed();
        if let Ok(mut sig) = MOUSE_MONITOR_SIGNAL.lock() {
            if let Some(signal) = sig.take() {
                signal.notify();
            }
        }
    }

    pub fn is_mouse_monitor_active() -> bool {
        MOUSE_MONITOR_ACTIVE.load(Ordering::Acquire)
    }

    pub fn monitored_mouse_button() -> u32 {
        MOUSE_MONITOR_BTN.load(Ordering::Acquire)
    }

    pub fn notify_mouse_monitor_state(is_down: bool) {
        crate::clicker::set_physical_mouse_down(is_down);
        if let Ok(guard) = MOUSE_MONITOR_SIGNAL.lock() {
            if let Some(sig) = guard.as_ref() {
                sig.notify();
            }
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux_hooks::{
    is_mouse_monitor_active, monitored_mouse_button, notify_mouse_monitor_state,
    register_hotkey as register_start_stop_hotkey, start_mouse_hold_monitor, start_pick_location,
    start_rebind, stop_mouse_hold_monitor, stop_rebind,
    unregister_hotkey as unregister_start_stop_hotkey,
};

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub fn start_mouse_hold_monitor(btn: u32, signal: Arc<WorkerSignal>) {
    MOUSE_MONITOR_BTN.store(btn, Ordering::Release);
    if let Ok(mut sig) = MOUSE_MONITOR_SIGNAL.lock() {
        *sig = Some(signal);
    }
    MOUSE_MONITOR_ACTIVE.store(true, Ordering::Release);
    crate::clicker::set_physical_mouse_down(false);
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub fn stop_mouse_hold_monitor() {
    MOUSE_MONITOR_ACTIVE.store(false, Ordering::Release);
    crate::clicker::set_physical_mouse_down(false);
    if let Ok(mut sig) = MOUSE_MONITOR_SIGNAL.lock() {
        if let Some(signal) = sig.take() {
            signal.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{
        VK_CONTROL, VK_ESCAPE, VK_F1, VK_F12, VK_F6, VK_LWIN, VK_MENU, VK_RETURN, VK_SHIFT,
        VK_SPACE, VK_TAB,
    };

    #[test]
    fn test_vk_to_string_function_keys() {
        assert_eq!(vk_to_string(VK_F1 as u32), "F1");
        assert_eq!(vk_to_string(VK_F6 as u32), "F6");
        assert_eq!(vk_to_string(VK_F12 as u32), "F12");
    }

    #[test]
    fn test_vk_to_string_standard_keys() {
        assert_eq!(vk_to_string(VK_SPACE as u32), "Space");
        assert_eq!(vk_to_string(VK_RETURN as u32), "Enter");
        assert_eq!(vk_to_string(VK_TAB as u32), "Tab");
        assert_eq!(vk_to_string(VK_ESCAPE as u32), "Esc");
    }

    #[test]
    fn test_vk_to_string_letters_and_digits() {
        assert_eq!(vk_to_string(b'A' as u32), "A");
        assert_eq!(vk_to_string(b'Z' as u32), "Z");
        assert_eq!(vk_to_string(b'0' as u32), "0");
        assert_eq!(vk_to_string(b'9' as u32), "9");
    }

    #[test]
    fn test_is_lone_modifier() {
        assert!(is_lone_modifier(VK_SHIFT as u32));
        assert!(is_lone_modifier(VK_CONTROL as u32));
        assert!(is_lone_modifier(VK_MENU as u32));
        assert!(is_lone_modifier(VK_LWIN as u32));
        assert!(!is_lone_modifier(VK_F6 as u32));
        assert!(!is_lone_modifier(VK_SPACE as u32));
        assert!(!is_lone_modifier(b'A' as u32));
    }

    #[test]
    fn test_rebind_targets() {
        assert_eq!(RebindTarget::None as u32, 0);
        assert_eq!(RebindTarget::Hotkey as u32, 1);
        assert_eq!(RebindTarget::TargetKey as u32, 2);
        assert_eq!(RebindTarget::PickLocation as u32, 3);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn test_mouse_hold_monitor_lifecycle() {
        let signal = Arc::new(WorkerSignal::new());
        start_mouse_hold_monitor(0, signal.clone());
        assert!(MOUSE_MONITOR_ACTIVE.load(Ordering::Acquire));
        assert_eq!(MOUSE_MONITOR_BTN.load(Ordering::Acquire), 0);

        stop_mouse_hold_monitor();
        assert!(!MOUSE_MONITOR_ACTIVE.load(Ordering::Acquire));
        assert!(!crate::clicker::is_physical_mouse_down());
    }
}
