use std::ffi::{c_char, c_void, CStr};

pub type Id = *mut c_void;
pub type Class = *mut c_void;
pub type Sel = *mut c_void;
pub type Ivar = *mut c_void;
pub type Bool = i8;

pub const YES: Bool = 1;
pub const NO: Bool = 0;
pub const NIL: Id = std::ptr::null_mut();

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct NSPoint {
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct NSSize {
    pub width: f64,
    pub height: f64,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct NSRect {
    pub origin: NSPoint,
    pub size: NSSize,
}

impl NSRect {
    #[inline]
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            origin: NSPoint { x, y },
            size: NSSize { width, height },
        }
    }
}

#[link(name = "objc")]
extern "C" {
    pub fn objc_getClass(name: *const c_char) -> Class;
    pub fn sel_registerName(name: *const c_char) -> Sel;
    pub fn objc_msgSend();
    #[cfg(target_arch = "x86_64")]
    pub fn objc_msgSend_stret();
    pub fn objc_allocateClassPair(superclass: Class, name: *const c_char, extra_bytes: usize) -> Class;
    pub fn objc_registerClassPair(cls: Class);
    pub fn class_addMethod(cls: Class, name: Sel, imp: *const c_void, types: *const c_char) -> Bool;
    pub fn class_addIvar(
        cls: Class,
        name: *const c_char,
        size: usize,
        alignment: u8,
        types: *const c_char,
    ) -> Bool;
    pub fn class_getInstanceVariable(cls: Class, name: *const c_char) -> Ivar;
    pub fn ivar_getOffset(ivar: Ivar) -> isize;
    pub fn objc_autoreleasePoolPush() -> *mut c_void;
    pub fn objc_autoreleasePoolPop(pool: *mut c_void);
}

/// RAII Objective-C autorelease pool guard for callbacks and background dispatches.
pub struct AutoreleasePool(*mut c_void);

impl AutoreleasePool {
    #[inline]
    pub unsafe fn new() -> Self {
        Self(objc_autoreleasePoolPush())
    }
}

impl Drop for AutoreleasePool {
    #[inline]
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                objc_autoreleasePoolPop(self.0);
            }
        }
    }
}

/// Non-variadic typed Objective-C message send.
/// Always transmutes `objc_msgSend` to the exact fixed argument signature required by Apple ARM64 & x86_64 ABIs.
#[macro_export]
macro_rules! msg_send {
    ($obj:expr, $sel:expr => $ret:ty) => {{
        let f: unsafe extern "C" fn($crate::macos::objc::Id, $crate::macos::objc::Sel) -> $ret =
            std::mem::transmute($crate::macos::objc::objc_msgSend as *const std::ffi::c_void);
        f($obj, $sel)
    }};
    ($obj:expr, $sel:expr, $($arg:expr => $aty:ty),+ => $ret:ty) => {{
        let f: unsafe extern "C" fn($crate::macos::objc::Id, $crate::macos::objc::Sel, $($aty),+) -> $ret =
            std::mem::transmute($crate::macos::objc::objc_msgSend as *const std::ffi::c_void);
        f($obj, $sel, $($arg),+)
    }};
}

/// Send an Objective-C message returning `NSRect` (uses `objc_msgSend_stret` on x86_64, `objc_msgSend` on aarch64).
#[inline]
pub unsafe fn msg_send_rect0(obj: Id, s: Sel) -> NSRect {
    #[cfg(target_arch = "x86_64")]
    {
        let f: unsafe extern "C" fn(*mut NSRect, Id, Sel) =
            std::mem::transmute(objc_msgSend_stret as *const c_void);
        let mut rect = NSRect::default();
        f(&mut rect, obj, s);
        rect
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let f: unsafe extern "C" fn(Id, Sel) -> NSRect =
            std::mem::transmute(objc_msgSend as *const c_void);
        f(obj, s)
    }
}

/// Send an Objective-C message with 1 argument returning `NSRect`.
#[inline]
pub unsafe fn msg_send_rect1<A>(obj: Id, s: Sel, a: A) -> NSRect {
    #[cfg(target_arch = "x86_64")]
    {
        let f: unsafe extern "C" fn(*mut NSRect, Id, Sel, A) =
            std::mem::transmute(objc_msgSend_stret as *const c_void);
        let mut rect = NSRect::default();
        f(&mut rect, obj, s, a);
        rect
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let f: unsafe extern "C" fn(Id, Sel, A) -> NSRect =
            std::mem::transmute(objc_msgSend as *const c_void);
        f(obj, s, a)
    }
}

#[inline]
pub unsafe fn cls(name: &[u8]) -> Class {
    debug_assert!(name.ends_with(&[0]));
    objc_getClass(name.as_ptr() as *const c_char)
}

#[inline]
pub unsafe fn sel(name: &[u8]) -> Sel {
    debug_assert!(name.ends_with(&[0]));
    sel_registerName(name.as_ptr() as *const c_char)
}

/// Create an autoreleased `NSString` directly from UTF-8 bytes without NUL-termination overhead.
pub unsafe fn ns_string(s: &str) -> Id {
    const NS_UTF8_STRING_ENCODING: usize = 4;
    let alloc: Id = msg_send!(cls(b"NSString\0"), sel(b"alloc\0") => Id);
    let init: Id = msg_send!(
        alloc,
        sel(b"initWithBytes:length:encoding:\0"),
        s.as_ptr() as *const c_void => *const c_void,
        s.len() => usize,
        NS_UTF8_STRING_ENCODING => usize
        => Id
    );
    msg_send!(init, sel(b"autorelease\0") => Id)
}

/// Convert an `NSString` into a Rust `String`.
pub unsafe fn ns_string_to_rust(ns: Id) -> String {
    if ns.is_null() {
        return String::new();
    }
    let ptr: *const c_char = msg_send!(ns, sel(b"UTF8String\0") => *const c_char);
    if ptr.is_null() {
        String::new()
    } else {
        CStr::from_ptr(ptr).to_string_lossy().into_owned()
    }
}

/// Create an autoreleased `NSColor` from 0-255 RGB values.
pub unsafe fn ns_color_rgb(r: u8, g: u8, b: u8, a: f64) -> Id {
    msg_send!(
        cls(b"NSColor\0"),
        sel(b"colorWithSRGBRed:green:blue:alpha:\0"),
        (r as f64) / 255.0 => f64,
        (g as f64) / 255.0 => f64,
        (b as f64) / 255.0 => f64,
        a => f64
        => Id
    )
}

pub unsafe fn add_usize_ivar(klass: Class, name: &[u8]) {
    debug_assert!(name.ends_with(&[0]));
    let size = std::mem::size_of::<usize>();
    let align = std::mem::align_of::<usize>().trailing_zeros() as u8;
    let encoding: &[u8] = if size == 8 { b"Q\0" } else { b"I\0" };
    class_addIvar(
        klass,
        name.as_ptr() as *const c_char,
        size,
        align,
        encoding.as_ptr() as *const c_char,
    );
}

pub unsafe fn set_ivar_usize(obj: Id, name: &[u8], value: usize) {
    debug_assert!(name.ends_with(&[0]));
    let object_cls: Class = msg_send!(obj, sel(b"class\0") => Class);
    let ivar = class_getInstanceVariable(object_cls, name.as_ptr() as *const c_char);
    if !ivar.is_null() {
        let offset = ivar_getOffset(ivar);
        let ptr = (obj as *mut u8).offset(offset) as *mut usize;
        *ptr = value;
    }
}

pub unsafe fn get_ivar_usize(obj: Id, name: &[u8]) -> usize {
    debug_assert!(name.ends_with(&[0]));
    let object_cls: Class = msg_send!(obj, sel(b"class\0") => Class);
    let ivar = class_getInstanceVariable(object_cls, name.as_ptr() as *const c_char);
    if !ivar.is_null() {
        let offset = ivar_getOffset(ivar);
        let ptr = (obj as *const u8).offset(offset) as *const usize;
        *ptr
    } else {
        0
    }
}
