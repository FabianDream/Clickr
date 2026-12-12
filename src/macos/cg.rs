use std::ffi::{c_char, c_void};
use std::ptr::{null, null_mut};

use super::objc::{AutoreleasePool, NSPoint, NSRect, NSSize};

pub type CGPoint = NSPoint;
pub type CGSize = NSSize;
pub type CGRect = NSRect;

pub type CGEventRef = *mut c_void;
pub type CGEventSourceRef = *mut c_void;
pub type CGEventTapProxy = *mut c_void;
pub type CFMachPortRef = *mut c_void;
pub type CFRunLoopRef = *mut c_void;
pub type CFRunLoopSourceRef = *mut c_void;
pub type CFStringRef = *const c_void;
pub type CFArrayRef = *const c_void;
pub type CFDictionaryRef = *const c_void;
pub type CFNumberRef = *const c_void;
pub type CGContextRef = *mut c_void;
pub type CGPathRef = *const c_void;

pub type CGDirectDisplayID = u32;
pub type CGEventType = u32;
pub type CGEventField = u32;
pub type CGMouseButton = u32;
pub type CGEventTapLocation = u32;
pub type CGEventTapPlacement = u32;
pub type CGEventTapOptions = u32;
pub type CGEventSourceStateID = i32;
pub type CGWindowListOption = u32;
pub type CGPathDrawingMode = i32;

/// Magic tag written into `kCGEventSourceUserData` on every synthetic event emitted by Clickr
/// so `CGEventTap` can ignore our own simulated clicks/keys.
pub const CLICKR_EVENT_MAGIC: i64 = 0x434C_4B52_5F4D_4147;

pub const K_CG_EVENT_LEFT_MOUSE_DOWN: CGEventType = 1;
pub const K_CG_EVENT_LEFT_MOUSE_UP: CGEventType = 2;
pub const K_CG_EVENT_RIGHT_MOUSE_DOWN: CGEventType = 3;
pub const K_CG_EVENT_RIGHT_MOUSE_UP: CGEventType = 4;
pub const K_CG_EVENT_KEY_DOWN: CGEventType = 10;
pub const K_CG_EVENT_KEY_UP: CGEventType = 11;
pub const K_CG_EVENT_OTHER_MOUSE_DOWN: CGEventType = 25;
pub const K_CG_EVENT_OTHER_MOUSE_UP: CGEventType = 26;
pub const K_CG_EVENT_TAP_DISABLED_BY_TIMEOUT: CGEventType = 0xFFFF_FFFE;
pub const K_CG_EVENT_TAP_DISABLED_BY_USER_INPUT: CGEventType = 0xFFFF_FFFF;

pub const K_CG_MOUSE_BUTTON_LEFT: CGMouseButton = 0;
pub const K_CG_MOUSE_BUTTON_RIGHT: CGMouseButton = 1;
pub const K_CG_MOUSE_BUTTON_CENTER: CGMouseButton = 2;

pub const K_CG_MOUSE_EVENT_CLICK_STATE: CGEventField = 1;
pub const K_CG_MOUSE_EVENT_BUTTON_NUMBER: CGEventField = 3;
pub const K_CG_KEYBOARD_EVENT_AUTOREPEAT: CGEventField = 8;
pub const K_CG_KEYBOARD_EVENT_KEYCODE: CGEventField = 9;
pub const K_CG_EVENT_SOURCE_USER_DATA: CGEventField = 42;

pub const K_CG_HID_EVENT_TAP: CGEventTapLocation = 0;
pub const K_CG_HEAD_INSERT_EVENT_TAP: CGEventTapPlacement = 0;
pub const K_CG_EVENT_TAP_OPTION_DEFAULT: CGEventTapOptions = 0;
pub const K_CG_EVENT_SOURCE_STATE_HID_SYSTEM_STATE: CGEventSourceStateID = 1;

pub const K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY: CGWindowListOption = 1 << 0;
pub const K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS: CGWindowListOption = 1 << 4;

pub const K_CG_PATH_FILL_STROKE: CGPathDrawingMode = 3;

const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
const K_CF_NUMBER_SINT32_TYPE: isize = 3;

pub type CGEventTapCallBack = Option<
    unsafe extern "C" fn(
        proxy: CGEventTapProxy,
        event_type: CGEventType,
        event: CGEventRef,
        user_info: *mut c_void,
    ) -> CGEventRef,
>;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    pub fn CGEventSourceCreate(stateID: CGEventSourceStateID) -> CGEventSourceRef;
    pub fn CGEventCreate(source: CGEventSourceRef) -> CGEventRef;
    pub fn CGEventCreateMouseEvent(
        source: CGEventSourceRef,
        mouseType: CGEventType,
        mouseCursorPosition: CGPoint,
        mouseButton: CGMouseButton,
    ) -> CGEventRef;
    pub fn CGEventCreateKeyboardEvent(
        source: CGEventSourceRef,
        virtualKey: u16,
        keyDown: bool,
    ) -> CGEventRef;
    pub fn CGEventGetLocation(event: CGEventRef) -> CGPoint;
    pub fn CGEventSetIntegerValueField(event: CGEventRef, field: CGEventField, value: i64);
    pub fn CGEventGetIntegerValueField(event: CGEventRef, field: CGEventField) -> i64;
    pub fn CGEventPost(tap: CGEventTapLocation, event: CGEventRef);
    pub fn CGEventSourceKeyState(stateID: CGEventSourceStateID, key: u16) -> bool;
    pub fn CGEventSourceButtonState(stateID: CGEventSourceStateID, button: CGMouseButton) -> bool;
    pub fn CGWarpMouseCursorPosition(newCursorPosition: CGPoint) -> i32;
    pub fn CGEventTapCreate(
        tap: CGEventTapLocation,
        place: CGEventTapPlacement,
        options: CGEventTapOptions,
        eventsOfInterest: u64,
        callback: CGEventTapCallBack,
        userInfo: *mut c_void,
    ) -> CFMachPortRef;
    pub fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    pub fn CGMainDisplayID() -> CGDirectDisplayID;
    pub fn CGDisplayBounds(display: CGDirectDisplayID) -> CGRect;
    pub fn CGGetDisplaysWithPoint(
        point: CGPoint,
        maxDisplays: u32,
        displays: *mut CGDirectDisplayID,
        matchingDisplayCount: *mut u32,
    ) -> i32;
    pub fn CGWindowListCopyWindowInfo(
        option: CGWindowListOption,
        relativeToWindow: u32,
    ) -> CFArrayRef;

    // 2D Graphics drawing
    pub fn CGContextSetRGBFillColor(ctx: CGContextRef, r: f64, g: f64, b: f64, a: f64);
    pub fn CGContextSetRGBStrokeColor(ctx: CGContextRef, r: f64, g: f64, b: f64, a: f64);
    pub fn CGContextSetLineWidth(ctx: CGContextRef, width: f64);
    pub fn CGContextFillRect(ctx: CGContextRef, rect: CGRect);
    pub fn CGContextAddPath(ctx: CGContextRef, path: CGPathRef);
    pub fn CGContextDrawPath(ctx: CGContextRef, mode: CGPathDrawingMode);
    pub fn CGContextFillEllipseInRect(ctx: CGContextRef, rect: CGRect);
    pub fn CGContextMoveToPoint(ctx: CGContextRef, x: f64, y: f64);
    pub fn CGContextAddLineToPoint(ctx: CGContextRef, x: f64, y: f64);
    pub fn CGContextStrokePath(ctx: CGContextRef);
    pub fn CGPathCreateWithRoundedRect(
        rect: CGRect,
        cornerWidth: f64,
        cornerHeight: f64,
        transform: *const c_void,
    ) -> CGPathRef;
    pub fn CGPathRelease(path: CGPathRef);
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    pub static kCFRunLoopCommonModes: CFStringRef;
    pub static kCFBooleanTrue: *const c_void;
    pub static kCFTypeDictionaryKeyCallBacks: c_void;
    pub static kCFTypeDictionaryValueCallBacks: c_void;

    pub fn CFRelease(cf: *const c_void);
    pub fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: CFMachPortRef,
        order: isize,
    ) -> CFRunLoopSourceRef;
    pub fn CFMachPortInvalidate(port: CFMachPortRef);
    pub fn CFRunLoopGetMain() -> CFRunLoopRef;
    pub fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    pub fn CFRunLoopRemoveSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    pub fn CFArrayGetCount(theArray: CFArrayRef) -> isize;
    pub fn CFArrayGetValueAtIndex(theArray: CFArrayRef, idx: isize) -> *const c_void;
    pub fn CFDictionaryGetValue(theDict: CFDictionaryRef, key: *const c_void) -> *const c_void;
    pub fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        numValues: isize,
        keyCallBacks: *const c_void,
        valueCallBacks: *const c_void,
    ) -> CFDictionaryRef;
    pub fn CFNumberGetValue(number: CFNumberRef, theType: isize, valuePtr: *mut c_void) -> bool;
    pub fn CFStringCreateWithCString(
        alloc: *const c_void,
        cStr: *const c_char,
        encoding: u32,
    ) -> CFStringRef;
    pub fn CGRectMakeWithDictionaryRepresentation(
        dict: CFDictionaryRef,
        rect: *mut CGRect,
    ) -> bool;
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    pub static kAXTrustedCheckOptionPrompt: CFStringRef;
    pub fn AXIsProcessTrusted() -> bool;
    pub fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
}

#[link(name = "AppKit", kind = "framework")]
extern "C" {
    pub fn NSBeep();
}

#[link(name = "Foundation", kind = "framework")]
extern "C" {
    pub static NSApp: *mut c_void;
}

extern "C" {
    static _dispatch_main_q: c_void;
    fn dispatch_async_f(
        queue: *const c_void,
        context: *mut c_void,
        work: extern "C" fn(*mut c_void),
    );
}

extern "C" fn trampoline_main<F: FnOnce()>(ctx: *mut c_void) {
    unsafe {
        let _pool = AutoreleasePool::new();
        let boxed = Box::from_raw(ctx as *mut F);
        boxed();
    }
}

/// Dispatch a closure asynchronously onto the Cocoa main runloop with an autorelease pool.
pub fn dispatch_to_main<F: FnOnce() + Send + 'static>(f: F) {
    let ptr = Box::into_raw(Box::new(f)) as *mut c_void;
    unsafe {
        dispatch_async_f(&_dispatch_main_q, ptr, trampoline_main::<F>);
    }
}

/// Query current global mouse cursor coordinates in CoreGraphics top-left screen space.
pub fn current_cursor_location() -> CGPoint {
    unsafe {
        let ev = CGEventCreate(null_mut());
        if ev.is_null() {
            return CGPoint::default();
        }
        let pt = CGEventGetLocation(ev);
        CFRelease(ev);
        pt
    }
}

/// Return the height (in points) of the primary macOS display (used to convert between Cocoa bottom-left and CG top-left Y).
pub fn primary_screen_height() -> f64 {
    unsafe {
        let main_id = CGMainDisplayID();
        CGDisplayBounds(main_id).size.height
    }
}

/// Return true if `(x, y)` in CoreGraphics screen coordinates lies on any active display.
pub fn is_point_on_any_display(x: i32, y: i32) -> bool {
    unsafe {
        let mut display_id: CGDirectDisplayID = 0;
        let mut count: u32 = 0;
        let pt = CGPoint {
            x: x as f64,
            y: y as f64,
        };
        let err = CGGetDisplaysWithPoint(pt, 1, &mut display_id, &mut count);
        err == 0 && count > 0
    }
}

/// Check whether Clickr owns the topmost on-screen window at `(x, y)` in CG screen coordinates.
pub fn is_clickr_topmost_at_point(x: f64, y: f64) -> bool {
    unsafe {
        let list = CGWindowListCopyWindowInfo(
            K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY | K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS,
            0,
        );
        if list.is_null() {
            return false;
        }

        let key_bounds = CFStringCreateWithCString(
            null(),
            b"kCGWindowBounds\0".as_ptr() as *const c_char,
            K_CF_STRING_ENCODING_UTF8,
        );
        let key_pid = CFStringCreateWithCString(
            null(),
            b"kCGWindowOwnerPID\0".as_ptr() as *const c_char,
            K_CF_STRING_ENCODING_UTF8,
        );
        let key_layer = CFStringCreateWithCString(
            null(),
            b"kCGWindowLayer\0".as_ptr() as *const c_char,
            K_CF_STRING_ENCODING_UTF8,
        );

        let our_pid = std::process::id() as i32;
        let count = CFArrayGetCount(list);
        let mut is_ours = false;

        for i in 0..count {
            let dict = CFArrayGetValueAtIndex(list, i) as CFDictionaryRef;
            if dict.is_null() {
                continue;
            }

            let mut layer: i32 = 0;
            let layer_ref = CFDictionaryGetValue(dict, key_layer as *const c_void) as CFNumberRef;
            if !layer_ref.is_null() {
                CFNumberGetValue(layer_ref, K_CF_NUMBER_SINT32_TYPE, &mut layer as *mut i32 as *mut c_void);
            }
            if layer != 0 {
                continue;
            }

            let bounds_ref = CFDictionaryGetValue(dict, key_bounds as *const c_void) as CFDictionaryRef;
            if bounds_ref.is_null() {
                continue;
            }
            let mut rect = CGRect::default();
            if !CGRectMakeWithDictionaryRepresentation(bounds_ref, &mut rect) {
                continue;
            }
            if x >= rect.origin.x
                && x < rect.origin.x + rect.size.width
                && y >= rect.origin.y
                && y < rect.origin.y + rect.size.height
            {
                let mut pid: i32 = 0;
                let pid_ref = CFDictionaryGetValue(dict, key_pid as *const c_void) as CFNumberRef;
                if !pid_ref.is_null() {
                    CFNumberGetValue(pid_ref, K_CF_NUMBER_SINT32_TYPE, &mut pid as *mut i32 as *mut c_void);
                }
                is_ours = pid == our_pid;
                break;
            }
        }

        if !key_bounds.is_null() {
            CFRelease(key_bounds);
        }
        if !key_pid.is_null() {
            CFRelease(key_pid);
        }
        if !key_layer.is_null() {
            CFRelease(key_layer);
        }
        CFRelease(list);
        is_ours
    }
}

pub fn is_accessibility_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

pub fn prompt_accessibility_permission() -> bool {
    unsafe {
        let keys = [kAXTrustedCheckOptionPrompt as *const c_void];
        let values = [kCFBooleanTrue];
        let opts = CFDictionaryCreate(
            null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            &kCFTypeDictionaryKeyCallBacks as *const _ as *const c_void,
            &kCFTypeDictionaryValueCallBacks as *const _ as *const c_void,
        );
        let trusted = AXIsProcessTrustedWithOptions(opts);
        if !opts.is_null() {
            CFRelease(opts);
        }
        trusted
    }
}

pub const BUNDLE_ID: &str = "com.fabiandream.clickr";

/// Clears Clickr's (possibly stale) Accessibility entry in TCC. Needed because ad-hoc
/// signed builds get a new identity on every update, leaving a dead "enabled" toggle.
pub fn reset_accessibility_permission() -> bool {
    std::process::Command::new("/usr/bin/tccutil")
        .args(["reset", "Accessibility", BUNDLE_ID])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
