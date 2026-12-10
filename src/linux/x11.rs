use std::ffi::{c_char, c_int, c_long, c_short, c_uint, c_ulong, c_void, CStr};
use std::ptr::{null, null_mut};

use crate::clicker::MouseButton;
use crate::keys::vk_to_keysym;

pub type Display = c_void;
pub type Visual = c_void;
pub type Drawable = c_ulong;
pub type Window = c_ulong;
pub type Pixmap = c_ulong;
pub type Atom = c_ulong;
pub type Colormap = c_ulong;
pub type Cursor = c_ulong;
pub type Time = c_ulong;
pub type KeySym = c_ulong;
pub type KeyCode = u8;
pub type GC = *mut c_void;
pub type XftFont = c_void;
pub type XftDraw = c_void;
pub type Bool = c_int;
pub type Status = c_int;

// X11 Event Types
pub const KEY_PRESS: c_int = 2;
pub const KEY_RELEASE: c_int = 3;
pub const BUTTON_PRESS: c_int = 4;
pub const BUTTON_RELEASE: c_int = 5;
pub const MOTION_NOTIFY: c_int = 6;
pub const LEAVE_NOTIFY: c_int = 8;
pub const FOCUS_IN: c_int = 9;
pub const FOCUS_OUT: c_int = 10;
pub const EXPOSE: c_int = 12;
pub const CONFIGURE_NOTIFY: c_int = 22;
pub const CLIENT_MESSAGE: c_int = 33;
pub const GENERIC_EVENT: c_int = 35;

// X11 Event Masks
pub const KEY_PRESS_MASK: c_long = 1 << 0;
pub const KEY_RELEASE_MASK: c_long = 1 << 1;
pub const BUTTON_PRESS_MASK: c_long = 1 << 2;
pub const BUTTON_RELEASE_MASK: c_long = 1 << 3;
pub const LEAVE_WINDOW_MASK: c_long = 1 << 5;
pub const POINTER_MOTION_MASK: c_long = 1 << 6;
pub const EXPOSURE_MASK: c_long = 1 << 15;
pub const STRUCTURE_NOTIFY_MASK: c_long = 1 << 17;
pub const FOCUS_CHANGE_MASK: c_long = 1 << 21;

// X11 Modifier Masks
pub const LOCK_MASK: c_uint = 1 << 1; // CapsLock
pub const CONTROL_MASK: c_uint = 1 << 2;
pub const MOD2_MASK: c_uint = 1 << 4; // NumLock

// X11 Grab / Window / Property constants
pub const GRAB_MODE_ASYNC: c_int = 1;
pub const CURRENT_TIME: c_ulong = 0;
pub const INPUT_OUTPUT: c_uint = 1;
pub const CW_BACK_PIXEL: c_ulong = 1 << 1;
pub const CW_BORDER_PIXEL: c_ulong = 1 << 3;
pub const CW_OVERRIDE_REDIRECT: c_ulong = 1 << 9;
pub const CW_EVENT_MASK: c_ulong = 1 << 11;
pub const PROP_MODE_REPLACE: c_int = 0;
pub const XA_ATOM: Atom = 4;
pub const XA_CARDINAL: Atom = 6;
pub const XA_WINDOW: Atom = 33;
pub const LINE_SOLID: c_int = 0;
pub const CAP_ROUND: c_int = 2;
pub const JOIN_ROUND: c_int = 1;
pub const XC_CROSSHAIR: c_uint = 34;

// SizeHints flags
pub const P_POSITION: c_long = 1 << 2;
pub const P_MIN_SIZE: c_long = 1 << 4;
pub const P_MAX_SIZE: c_long = 1 << 5;

// XInput2 constants
pub const XI_ALL_DEVICES: c_int = 0;
pub const XI_SLAVE_POINTER: c_int = 3;
pub const XI_RAW_BUTTON_PRESS: c_int = 15;
pub const XI_RAW_BUTTON_RELEASE: c_int = 16;

// POSIX poll / pipe / fcntl
pub const POLLIN: i16 = 0x0001;
pub const O_NONBLOCK: c_int = 2048;
pub const F_GETFL: c_int = 3;
pub const F_SETFL: c_int = 4;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct PollFd {
    pub fd: c_int,
    pub events: i16,
    pub revents: i16,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union XEvent {
    pub r#type: c_int,
    pub xkey: XKeyEvent,
    pub xbutton: XButtonEvent,
    pub xmotion: XMotionEvent,
    pub xconfigure: XConfigureEvent,
    pub xclient: XClientMessageEvent,
    pub xcookie: XGenericEventCookie,
    pub pad: [c_long; 24],
}

impl Default for XEvent {
    fn default() -> Self {
        Self { pad: [0; 24] }
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct XKeyEvent {
    pub r#type: c_int,
    pub serial: c_ulong,
    pub send_event: Bool,
    pub display: *mut Display,
    pub window: Window,
    pub root: Window,
    pub subwindow: Window,
    pub time: Time,
    pub x: c_int,
    pub y: c_int,
    pub x_root: c_int,
    pub y_root: c_int,
    pub state: c_uint,
    pub keycode: c_uint,
    pub same_screen: Bool,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct XButtonEvent {
    pub r#type: c_int,
    pub serial: c_ulong,
    pub send_event: Bool,
    pub display: *mut Display,
    pub window: Window,
    pub root: Window,
    pub subwindow: Window,
    pub time: Time,
    pub x: c_int,
    pub y: c_int,
    pub x_root: c_int,
    pub y_root: c_int,
    pub state: c_uint,
    pub button: c_uint,
    pub same_screen: Bool,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct XMotionEvent {
    pub r#type: c_int,
    pub serial: c_ulong,
    pub send_event: Bool,
    pub display: *mut Display,
    pub window: Window,
    pub root: Window,
    pub subwindow: Window,
    pub time: Time,
    pub x: c_int,
    pub y: c_int,
    pub x_root: c_int,
    pub y_root: c_int,
    pub state: c_uint,
    pub is_hint: c_char,
    pub same_screen: Bool,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct XConfigureEvent {
    pub r#type: c_int,
    pub serial: c_ulong,
    pub send_event: Bool,
    pub display: *mut Display,
    pub event: Window,
    pub window: Window,
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
    pub border_width: c_int,
    pub above: Window,
    pub override_redirect: Bool,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct XClientMessageEvent {
    pub r#type: c_int,
    pub serial: c_ulong,
    pub send_event: Bool,
    pub display: *mut Display,
    pub window: Window,
    pub message_type: Atom,
    pub format: c_int,
    pub data: [c_long; 5],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct XGenericEventCookie {
    pub r#type: c_int,
    pub serial: c_ulong,
    pub send_event: Bool,
    pub display: *mut Display,
    pub extension: c_int,
    pub evtype: c_int,
    pub cookie: c_uint,
    pub data: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct XIValuatorState {
    pub mask_len: c_int,
    pub mask: *mut u8,
    pub values: *mut f64,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct XIRawEvent {
    pub r#type: c_int,
    pub serial: c_ulong,
    pub send_event: Bool,
    pub display: *mut Display,
    pub extension: c_int,
    pub evtype: c_int,
    pub time: Time,
    pub deviceid: c_int,
    pub sourceid: c_int,
    pub detail: c_int,
    pub flags: c_int,
    pub valuators: XIValuatorState,
    pub raw_values: *mut f64,
}

#[repr(C)]
pub struct XIEventMask {
    pub deviceid: c_int,
    pub mask_len: c_int,
    pub mask: *mut u8,
}

#[repr(C)]
pub struct XIDeviceInfo {
    pub deviceid: c_int,
    pub name: *mut c_char,
    pub r#use: c_int,
    pub attachment: c_int,
    pub enabled: Bool,
    pub num_classes: c_int,
    pub classes: *mut *mut c_void,
}

#[repr(C)]
#[derive(Default)]
pub struct XSizeHints {
    pub flags: c_long,
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
    pub min_width: c_int,
    pub min_height: c_int,
    pub max_width: c_int,
    pub max_height: c_int,
    pub width_inc: c_int,
    pub height_inc: c_int,
    pub min_aspect_x: c_int,
    pub min_aspect_y: c_int,
    pub max_aspect_x: c_int,
    pub max_aspect_y: c_int,
    pub base_width: c_int,
    pub base_height: c_int,
    pub win_gravity: c_int,
}

#[repr(C)]
#[derive(Default)]
pub struct XSetWindowAttributes {
    pub background_pixmap: Pixmap,
    pub background_pixel: c_ulong,
    pub border_pixmap: Pixmap,
    pub border_pixel: c_ulong,
    pub bit_gravity: c_int,
    pub win_gravity: c_int,
    pub backing_store: c_int,
    pub backing_planes: c_ulong,
    pub backing_pixel: c_ulong,
    pub save_under: Bool,
    pub event_mask: c_long,
    pub do_not_propagate_mask: c_long,
    pub override_redirect: Bool,
    pub colormap: Colormap,
    pub cursor: Cursor,
}

#[repr(C)]
#[derive(Default)]
pub struct XWindowAttributes {
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
    pub border_width: c_int,
    pub depth: c_int,
    pub visual: *mut Visual,
    pub root: Window,
    pub class: c_int,
    pub bit_gravity: c_int,
    pub win_gravity: c_int,
    pub backing_store: c_int,
    pub backing_planes: c_ulong,
    pub backing_pixel: c_ulong,
    pub save_under: Bool,
    pub colormap: Colormap,
    pub map_installed: Bool,
    pub map_state: c_int,
    pub all_event_masks: c_long,
    pub your_event_mask: c_long,
    pub do_not_propagate_mask: c_long,
    pub override_redirect: Bool,
    pub screen: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct XRenderColor {
    pub red: u16,
    pub green: u16,
    pub blue: u16,
    pub alpha: u16,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct XftColor {
    pub pixel: c_ulong,
    pub color: XRenderColor,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct XGlyphInfo {
    pub width: u16,
    pub height: u16,
    pub x: c_short,
    pub y: c_short,
    pub x_off: c_short,
    pub y_off: c_short,
}

extern "C" {
    pub fn pipe(fds: *mut c_int) -> c_int;
    pub fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
    pub fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    pub fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
    pub fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
    pub fn close(fd: c_int) -> c_int;
}

#[link(name = "X11")]
extern "C" {
    pub fn XInitThreads() -> Status;
    pub fn XOpenDisplay(display_name: *const c_char) -> *mut Display;
    pub fn XCloseDisplay(display: *mut Display) -> c_int;
    pub fn XDefaultScreen(display: *mut Display) -> c_int;
    pub fn XRootWindow(display: *mut Display, screen_number: c_int) -> Window;
    pub fn XDefaultVisual(display: *mut Display, screen_number: c_int) -> *mut Visual;
    pub fn XDefaultColormap(display: *mut Display, screen_number: c_int) -> Colormap;
    pub fn XDefaultDepth(display: *mut Display, screen_number: c_int) -> c_int;
    pub fn XDisplayWidth(display: *mut Display, screen_number: c_int) -> c_int;
    pub fn XDisplayHeight(display: *mut Display, screen_number: c_int) -> c_int;
    pub fn XConnectionNumber(display: *mut Display) -> c_int;

    pub fn XCreateSimpleWindow(
        display: *mut Display,
        parent: Window,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
        border_width: c_uint,
        border: c_ulong,
        background: c_ulong,
    ) -> Window;
    pub fn XCreateWindow(
        display: *mut Display,
        parent: Window,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
        border_width: c_uint,
        depth: c_int,
        class: c_uint,
        visual: *mut Visual,
        valuemask: c_ulong,
        attributes: *mut XSetWindowAttributes,
    ) -> Window;
    pub fn XDestroyWindow(display: *mut Display, w: Window) -> c_int;
    pub fn XMapWindow(display: *mut Display, w: Window) -> c_int;
    pub fn XMapRaised(display: *mut Display, w: Window) -> c_int;
    pub fn XUnmapWindow(display: *mut Display, w: Window) -> c_int;
    pub fn XMoveWindow(display: *mut Display, w: Window, x: c_int, y: c_int) -> c_int;
    pub fn XMoveResizeWindow(
        display: *mut Display,
        w: Window,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
    ) -> c_int;
    pub fn XStoreName(display: *mut Display, w: Window, window_name: *const c_char) -> c_int;
    pub fn XInternAtom(display: *mut Display, atom_name: *const c_char, only_if_exists: Bool) -> Atom;
    pub fn XSetWMProtocols(
        display: *mut Display,
        w: Window,
        protocols: *mut Atom,
        count: c_int,
    ) -> Status;
    pub fn XSetWMNormalHints(display: *mut Display, w: Window, hints: *mut XSizeHints);
    pub fn XChangeProperty(
        display: *mut Display,
        w: Window,
        property: Atom,
        r#type: Atom,
        format: c_int,
        mode: c_int,
        data: *const u8,
        nelements: c_int,
    ) -> c_int;
    pub fn XSelectInput(display: *mut Display, w: Window, event_mask: c_long) -> c_int;

    pub fn XCreatePixmap(
        display: *mut Display,
        d: Drawable,
        width: c_uint,
        height: c_uint,
        depth: c_uint,
    ) -> Pixmap;
    pub fn XFreePixmap(display: *mut Display, pixmap: Pixmap) -> c_int;
    pub fn XCreateGC(
        display: *mut Display,
        d: Drawable,
        valuemask: c_ulong,
        values: *mut c_void,
    ) -> GC;
    pub fn XFreeGC(display: *mut Display, gc: GC) -> c_int;
    pub fn XSetForeground(display: *mut Display, gc: GC, foreground: c_ulong) -> c_int;
    pub fn XSetLineAttributes(
        display: *mut Display,
        gc: GC,
        line_width: c_uint,
        line_style: c_int,
        cap_style: c_int,
        join_style: c_int,
    ) -> c_int;
    pub fn XFillRectangle(
        display: *mut Display,
        d: Drawable,
        gc: GC,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
    ) -> c_int;
    pub fn XDrawRectangle(
        display: *mut Display,
        d: Drawable,
        gc: GC,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
    ) -> c_int;
    pub fn XFillArc(
        display: *mut Display,
        d: Drawable,
        gc: GC,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
        angle1: c_int,
        angle2: c_int,
    ) -> c_int;
    pub fn XDrawArc(
        display: *mut Display,
        d: Drawable,
        gc: GC,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
        angle1: c_int,
        angle2: c_int,
    ) -> c_int;
    pub fn XDrawLine(
        display: *mut Display,
        d: Drawable,
        gc: GC,
        x1: c_int,
        y1: c_int,
        x2: c_int,
        y2: c_int,
    ) -> c_int;
    pub fn XCopyArea(
        display: *mut Display,
        src: Drawable,
        dest: Drawable,
        gc: GC,
        src_x: c_int,
        src_y: c_int,
        width: c_uint,
        height: c_uint,
        dest_x: c_int,
        dest_y: c_int,
    ) -> c_int;

    pub fn XFlush(display: *mut Display) -> c_int;
    pub fn XSync(display: *mut Display, discard: Bool) -> c_int;
    pub fn XPending(display: *mut Display) -> c_int;
    pub fn XNextEvent(display: *mut Display, event_return: *mut XEvent) -> c_int;

    pub fn XQueryPointer(
        display: *mut Display,
        w: Window,
        root_return: *mut Window,
        child_return: *mut Window,
        root_x_return: *mut c_int,
        root_y_return: *mut c_int,
        win_x_return: *mut c_int,
        win_y_return: *mut c_int,
        mask_return: *mut c_uint,
    ) -> Bool;
    pub fn XQueryKeymap(display: *mut Display, keys_return: *mut c_char) -> c_int;
    pub fn XKeysymToKeycode(display: *mut Display, keysym: KeySym) -> KeyCode;
    pub fn XkbKeycodeToKeysym(
        display: *mut Display,
        kc: KeyCode,
        group: c_int,
        level: c_int,
    ) -> KeySym;
    pub fn XkbSetDetectableAutoRepeat(
        display: *mut Display,
        detectable: Bool,
        supported_rtrn: *mut Bool,
    ) -> Bool;

    pub fn XGrabKey(
        display: *mut Display,
        keycode: c_int,
        modifiers: c_uint,
        grab_window: Window,
        owner_events: Bool,
        pointer_mode: c_int,
        keyboard_mode: c_int,
    ) -> c_int;
    pub fn XUngrabKey(
        display: *mut Display,
        keycode: c_int,
        modifiers: c_uint,
        grab_window: Window,
    ) -> c_int;
    pub fn XGrabKeyboard(
        display: *mut Display,
        grab_window: Window,
        owner_events: Bool,
        pointer_mode: c_int,
        keyboard_mode: c_int,
        time: Time,
    ) -> c_int;
    pub fn XUngrabKeyboard(display: *mut Display, time: Time) -> c_int;
    pub fn XGrabPointer(
        display: *mut Display,
        grab_window: Window,
        owner_events: Bool,
        event_mask: c_uint,
        pointer_mode: c_int,
        keyboard_mode: c_int,
        confine_to: Window,
        cursor: Cursor,
        time: Time,
    ) -> c_int;
    pub fn XUngrabPointer(display: *mut Display, time: Time) -> c_int;
    pub fn XCreateFontCursor(display: *mut Display, shape: c_uint) -> Cursor;
    pub fn XFreeCursor(display: *mut Display, cursor: Cursor) -> c_int;
    pub fn XBell(display: *mut Display, percent: c_int) -> c_int;
    pub fn XLookupString(
        event_struct: *mut XKeyEvent,
        buffer_return: *mut c_char,
        bytes_buffer: c_int,
        keysym_return: *mut KeySym,
        status_in_out: *mut c_void,
    ) -> c_int;

    pub fn XGetWindowAttributes(
        display: *mut Display,
        w: Window,
        window_attributes_return: *mut XWindowAttributes,
    ) -> Status;
    pub fn XTranslateCoordinates(
        display: *mut Display,
        src_w: Window,
        dest_w: Window,
        src_x: c_int,
        src_y: c_int,
        dest_x_return: *mut c_int,
        dest_y_return: *mut c_int,
        child_return: *mut Window,
    ) -> Bool;
    pub fn XGetWindowProperty(
        display: *mut Display,
        w: Window,
        property: Atom,
        long_offset: c_long,
        long_length: c_long,
        delete: Bool,
        req_type: Atom,
        actual_type_return: *mut Atom,
        actual_format_return: *mut c_int,
        nitems_return: *mut c_ulong,
        bytes_after_return: *mut c_ulong,
        prop_return: *mut *mut u8,
    ) -> c_int;
    pub fn XFree(data: *mut c_void) -> c_int;
    pub fn XGetEventData(display: *mut Display, cookie: *mut XGenericEventCookie) -> Bool;
    pub fn XFreeEventData(display: *mut Display, cookie: *mut XGenericEventCookie);
    pub fn XQueryExtension(
        display: *mut Display,
        name: *const c_char,
        major_opcode_return: *mut c_int,
        first_event_return: *mut c_int,
        first_error_return: *mut c_int,
    ) -> Bool;
}

#[link(name = "Xtst")]
extern "C" {
    pub fn XTestFakeButtonEvent(
        dpy: *mut Display,
        button: c_uint,
        is_press: Bool,
        delay: c_ulong,
    ) -> c_int;
    pub fn XTestFakeKeyEvent(
        dpy: *mut Display,
        keycode: c_uint,
        is_press: Bool,
        delay: c_ulong,
    ) -> c_int;
    pub fn XTestFakeMotionEvent(
        dpy: *mut Display,
        screen: c_int,
        x: c_int,
        y: c_int,
        delay: c_ulong,
    ) -> c_int;
}

#[link(name = "Xi")]
extern "C" {
    pub fn XIQueryVersion(
        dpy: *mut Display,
        major_version_inout: *mut c_int,
        minor_version_inout: *mut c_int,
    ) -> Status;
    pub fn XISelectEvents(
        dpy: *mut Display,
        win: Window,
        masks: *mut XIEventMask,
        num_masks: c_int,
    ) -> c_int;
    pub fn XIQueryDevice(
        dpy: *mut Display,
        deviceid: c_int,
        ndevices_return: *mut c_int,
    ) -> *mut XIDeviceInfo;
    pub fn XIFreeDeviceInfo(info: *mut XIDeviceInfo);
}

#[link(name = "Xft")]
extern "C" {
    pub fn XftFontOpenName(
        dpy: *mut Display,
        screen: c_int,
        name: *const c_char,
    ) -> *mut XftFont;
    pub fn XftFontClose(dpy: *mut Display, pub_font: *mut XftFont);
    pub fn XftDrawCreate(
        dpy: *mut Display,
        drawable: Drawable,
        visual: *mut Visual,
        colormap: Colormap,
    ) -> *mut XftDraw;
    pub fn XftDrawDestroy(draw: *mut XftDraw);
    pub fn XftColorAllocValue(
        dpy: *mut Display,
        visual: *mut Visual,
        cmap: Colormap,
        color: *const XRenderColor,
        result: *mut XftColor,
    ) -> Bool;
    pub fn XftColorFree(
        dpy: *mut Display,
        visual: *mut Visual,
        cmap: Colormap,
        color: *mut XftColor,
    );
    pub fn XftDrawStringUtf8(
        draw: *mut XftDraw,
        color: *const XftColor,
        pub_font: *mut XftFont,
        x: c_int,
        y: c_int,
        string: *const u8,
        len: c_int,
    );
    pub fn XftTextExtentsUtf8(
        dpy: *mut Display,
        pub_font: *mut XftFont,
        string: *const u8,
        len: c_int,
        extents: *mut XGlyphInfo,
    );
}

/// Convert a Win32 `COLORREF` (`R | G<<8 | B<<16`) into an X11 24-bit TrueColor pixel (`0x00RRGGBB`).
#[inline]
pub const fn rgb_to_x11_pixel(color: u32) -> c_ulong {
    let r = (color & 0xFF) as c_ulong;
    let g = ((color >> 8) & 0xFF) as c_ulong;
    let b = ((color >> 16) & 0xFF) as c_ulong;
    (r << 16) | (g << 8) | b
}

/// Convert a Win32 `COLORREF` into an `XRenderColor` (16-bit per channel).
#[inline]
pub const fn rgb_to_xrender(color: u32) -> XRenderColor {
    let r = (color & 0xFF) as u16;
    let g = ((color >> 8) & 0xFF) as u16;
    let b = ((color >> 16) & 0xFF) as u16;
    XRenderColor {
        red: r * 257,
        green: g * 257,
        blue: b * 257,
        alpha: 0xFFFF,
    }
}

/// Map `MouseButton` to X11 button number (1 = Left, 2 = Middle, 3 = Right).
#[inline]
pub const fn x11_mouse_button(btn: MouseButton) -> c_uint {
    match btn {
        MouseButton::Left => 1,
        MouseButton::Middle => 2,
        MouseButton::Right => 3,
    }
}

/// Map UI button index (`0 = Left, 1 = Right, 2 = Middle`) to X11 button number (`1, 3, 2`).
#[inline]
pub const fn x11_button_from_index(idx: u32) -> c_uint {
    match idx {
        1 => 3,
        2 => 2,
        _ => 1,
    }
}

/// Map UI button index (`0 = Left, 1 = Right, 2 = Middle`) to X11 pointer state mask (`Button1Mask/3Mask/2Mask`).
#[inline]
pub const fn x11_button_mask_from_index(idx: u32) -> c_uint {
    match idx {
        1 => 1 << 10, // Button3Mask (Right)
        2 => 1 << 9,  // Button2Mask (Middle)
        _ => 1 << 8,  // Button1Mask (Left)
    }
}

pub struct XDisplayGuard(pub *mut Display);

impl XDisplayGuard {
    pub fn open() -> Option<Self> {
        let dpy = unsafe { XOpenDisplay(null()) };
        if dpy.is_null() {
            None
        } else {
            Some(Self(dpy))
        }
    }
}

impl Drop for XDisplayGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                XCloseDisplay(self.0);
            }
        }
    }
}

/// Find the XInput2 device ID of the virtual XTest pointer so `HoldMouse` mode ignores synthetic clicks.
pub fn find_xtest_pointer_device_id(dpy: *mut Display) -> Option<i32> {
    unsafe {
        let mut count: c_int = 0;
        let devs = XIQueryDevice(dpy, XI_ALL_DEVICES, &mut count);
        if devs.is_null() || count <= 0 {
            return None;
        }
        let mut found = None;
        for i in 0..(count as usize) {
            let info = &*devs.add(i);
            if info.r#use == XI_SLAVE_POINTER && !info.name.is_null() {
                let name = CStr::from_ptr(info.name).to_string_lossy();
                if name.to_ascii_lowercase().contains("xtest") {
                    found = Some(info.deviceid);
                    break;
                }
            }
        }
        XIFreeDeviceInfo(devs);
        found
    }
}

/// Check if a canonical virtual key `vk` is currently held down on the X11 server.
pub fn is_key_down_x11(dpy: *mut Display, vk: u16) -> bool {
    let Some(sym) = vk_to_keysym(vk) else {
        return false;
    };
    unsafe {
        let kc = XKeysymToKeycode(dpy, sym as KeySym);
        if kc == 0 {
            return false;
        }
        let mut keys = [0u8; 32];
        XQueryKeymap(dpy, keys.as_mut_ptr() as *mut c_char);
        let byte_idx = (kc as usize) / 8;
        let bit_idx = (kc as usize) % 8;
        byte_idx < keys.len() && (keys[byte_idx] & (1 << bit_idx)) != 0
    }
}

/// Query root pointer coordinates `(x, y)` and current button/modifier mask.
pub fn query_pointer_root(dpy: *mut Display) -> Option<(i32, i32, c_uint)> {
    unsafe {
        let screen = XDefaultScreen(dpy);
        let root = XRootWindow(dpy, screen);
        let mut root_ret: Window = 0;
        let mut child_ret: Window = 0;
        let mut rx: c_int = 0;
        let mut ry: c_int = 0;
        let mut wx: c_int = 0;
        let mut wy: c_int = 0;
        let mut mask: c_uint = 0;
        if XQueryPointer(
            dpy,
            root,
            &mut root_ret,
            &mut child_ret,
            &mut rx,
            &mut ry,
            &mut wx,
            &mut wy,
            &mut mask,
        ) != 0
        {
            Some((rx, ry, mask))
        } else {
            None
        }
    }
}

/// Check whether `our_win` is the topmost window under root coordinates `(px, py)`.
pub fn is_window_topmost_at_point(
    dpy: *mut Display,
    our_win: Window,
    px: i32,
    py: i32,
) -> bool {
    unsafe {
        let screen = XDefaultScreen(dpy);
        let root = XRootWindow(dpy, screen);

        let atom = XInternAtom(dpy, b"_NET_CLIENT_LIST_STACKING\0".as_ptr() as *const c_char, 1);
        if atom != 0 {
            let mut actual_type: Atom = 0;
            let mut actual_format: c_int = 0;
            let mut nitems: c_ulong = 0;
            let mut bytes_after: c_ulong = 0;
            let mut prop: *mut u8 = null_mut();
            let res = XGetWindowProperty(
                dpy,
                root,
                atom,
                0,
                1024,
                0,
                XA_WINDOW,
                &mut actual_type,
                &mut actual_format,
                &mut nitems,
                &mut bytes_after,
                &mut prop,
            );
            if res == 0 && !prop.is_null() && actual_format == 32 && nitems > 0 {
                let wins = std::slice::from_raw_parts(prop as *const Window, nitems as usize);
                // Stacking list is bottom-to-top; iterate in reverse to find topmost window at (px, py)
                let mut result = None;
                for &w in wins.iter().rev() {
                    let mut attrs = XWindowAttributes::default();
                    if XGetWindowAttributes(dpy, w, &mut attrs) != 0 && attrs.map_state == 2 {
                        let mut abs_x: c_int = 0;
                        let mut abs_y: c_int = 0;
                        let mut child: Window = 0;
                        if XTranslateCoordinates(dpy, w, root, 0, 0, &mut abs_x, &mut abs_y, &mut child)
                            != 0
                        {
                            if px >= abs_x
                                && px < abs_x + attrs.width
                                && py >= abs_y
                                && py < abs_y + attrs.height
                            {
                                result = Some(w == our_win);
                                break;
                            }
                        }
                    }
                }
                XFree(prop as *mut c_void);
                if let Some(is_ours) = result {
                    return is_ours;
                }
            } else if !prop.is_null() {
                XFree(prop as *mut c_void);
            }
        }

        // Fallback: check child window under pointer
        let mut root_ret: Window = 0;
        let mut child_ret: Window = 0;
        let mut rx: c_int = 0;
        let mut ry: c_int = 0;
        let mut wx: c_int = 0;
        let mut wy: c_int = 0;
        let mut mask: c_uint = 0;
        if XQueryPointer(
            dpy,
            root,
            &mut root_ret,
            &mut child_ret,
            &mut rx,
            &mut ry,
            &mut wx,
            &mut wy,
            &mut mask,
        ) != 0
        {
            if child_ret == our_win {
                return true;
            }
            if child_ret != 0 {
                let mut dummy_x = 0;
                let mut dummy_y = 0;
                let mut sub: Window = 0;
                if XTranslateCoordinates(dpy, root, child_ret, px, py, &mut dummy_x, &mut dummy_y, &mut sub) != 0 {
                    return sub == our_win;
                }
            }
        }
        false
    }
}
