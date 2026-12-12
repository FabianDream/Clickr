use std::ffi::{c_char, c_void};
use std::ptr::null_mut;
use std::sync::Once;

use super::cg::*;
use super::objc::*;
use crate::clicker::{update_window_bounds, APP_IS_ACTIVE};
use crate::hotkeys::RebindTarget;
use crate::msg_send;
use crate::ui::*;

const ICON_64_PNG: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon_64.png"));

const NS_WINDOW_STYLE_TITLED: usize = 1 << 0;
const NS_WINDOW_STYLE_CLOSABLE: usize = 1 << 1;
const NS_WINDOW_STYLE_MINIATURIZABLE: usize = 1 << 2;
const NS_BACKING_STORE_BUFFERED: usize = 2;
const NS_TEXT_ALIGNMENT_LEFT: usize = 0;
const NS_TEXT_ALIGNMENT_CENTER: usize = 1;
const NS_FOCUS_RING_NONE: usize = 1;
const NS_BUTTON_TYPE_RADIO: usize = 4;
const NS_CONTROL_SIZE_SMALL: usize = 1;
const NS_BEZEL_STYLE_ROUNDED: usize = 1;
const NS_TRACKING_MOUSE_ENTERED_AND_EXITED: usize = 0x01;
const NS_TRACKING_ACTIVE_IN_ACTIVE_APP: usize = 0x40;
const NS_TRACKING_IN_VISIBLE_RECT: usize = 0x200;

static REGISTER_CLASSES: Once = Once::new();

#[inline]
fn rgb_f64(color: u32) -> (f64, f64, f64) {
    let r = (color & 0xFF) as f64 / 255.0;
    let g = ((color >> 8) & 0xFF) as f64 / 255.0;
    let b = ((color >> 16) & 0xFF) as f64 / 255.0;
    (r, g, b)
}

#[inline]
unsafe fn cg_set_fill(ctx: CGContextRef, color: u32) {
    let (r, g, b) = rgb_f64(color);
    CGContextSetRGBFillColor(ctx, r, g, b, 1.0);
}

#[inline]
unsafe fn cg_set_stroke(ctx: CGContextRef, color: u32) {
    let (r, g, b) = rgb_f64(color);
    CGContextSetRGBStrokeColor(ctx, r, g, b, 1.0);
}

unsafe fn draw_rounded_rect(
    ctx: CGContextRef,
    rect: CGRect,
    radius: f64,
    fill_color: u32,
    stroke_color: u32,
) {
    // Inset by 0.5pt so 1pt stroke renders crisply on Retina and 1x displays
    let inset = CGRect::new(
        rect.origin.x + 0.5,
        rect.origin.y + 0.5,
        (rect.size.width - 1.0).max(1.0),
        (rect.size.height - 1.0).max(1.0),
    );
    let path = CGPathCreateWithRoundedRect(inset, radius, radius, std::ptr::null());
    if !path.is_null() {
        cg_set_fill(ctx, fill_color);
        cg_set_stroke(ctx, stroke_color);
        CGContextSetLineWidth(ctx, 1.0);
        CGContextAddPath(ctx, path);
        CGContextDrawPath(ctx, K_CG_PATH_FILL_STROKE);
        CGPathRelease(path);
    }
}

pub struct MacControls {
    pub app: Id,
    pub window: Id,
    pub content_view: Id,
    pub delegate: Id,
    pub font_reg: Id,
    pub font_bold: Id,
    pub color_text_primary: Id,
    pub color_text_muted: Id,
    pub color_white: Id,

    pub btn_start: Id,
    pub btn_hotkeys: Id,
    pub combo_trigger_mode: Id,

    pub lbl_timing: Id,
    pub radio_interval: Id,
    pub lbl_radio_interval: Id,
    pub radio_rate: Id,
    pub lbl_radio_rate: Id,

    pub edit_hr: Id,
    pub lbl_hr: Id,
    pub edit_min: Id,
    pub lbl_min: Id,
    pub edit_sec: Id,
    pub lbl_sec: Id,
    pub edit_ms: Id,
    pub lbl_ms: Id,

    pub edit_rate: Id,
    pub combo_rate_unit: Id,

    pub lbl_buttons: Id,
    pub radio_mouse: Id,
    pub lbl_radio_mouse: Id,
    pub radio_keyboard: Id,
    pub lbl_radio_keyboard: Id,
    pub combo_mouse_btn: Id,
    pub combo_click_type: Id,
    pub btn_key_target: Id,

    pub lbl_location: Id,
    pub radio_loc_current: Id,
    pub lbl_radio_loc_current: Id,
    pub radio_loc_specific: Id,
    pub lbl_radio_loc_specific: Id,
    pub lbl_loc_x: Id,
    pub edit_loc_x: Id,
    pub lbl_loc_y: Id,
    pub edit_loc_y: Id,
    pub btn_pick_pos: Id,

    pub lbl_amount: Id,
    pub edit_amount: Id,
}

// ---------- Custom NSView / NSObject callbacks ----------

extern "C" fn view_is_flipped(_this: Id, _cmd: Sel) -> Bool {
    YES
}

extern "C" fn view_accepts_first_mouse(_this: Id, _cmd: Sel, _event: Id) -> Bool {
    YES
}

extern "C" fn content_draw_rect(this: Id, _cmd: Sel, _dirty_rect: NSRect) {
    unsafe {
        let _pool = AutoreleasePool::new();
        let gfx_cls = cls(b"NSGraphicsContext\0");
        let current_gfx: Id = msg_send!(gfx_cls, sel(b"currentContext\0") => Id);
        if current_gfx.is_null() {
            return;
        }
        let ctx: CGContextRef = msg_send!(current_gfx, sel(b"CGContext\0") => CGContextRef);
        if ctx.is_null() {
            return;
        }

        let bounds = msg_send_rect0(this, sel(b"bounds\0"));
        cg_set_fill(ctx, COLOR_BG);
        CGContextFillRect(ctx, bounds);

        // 1. Elevated Section Cards (exact match to Win32 draw_ui_chrome)
        for (x, y, w, h) in [
            (14.0, 60.0, 524.0, 78.0),  // Timing card
            (14.0, 148.0, 524.0, 76.0), // Target & Location card
            (14.0, 234.0, 524.0, 38.0), // Repeat card
        ] {
            draw_rounded_rect(
                ctx,
                CGRect::new(x, y, w, h),
                4.0,
                COLOR_CARD,
                COLOR_CARD_BORDER,
            );
        }

        // Subtle divider between Target and Location inside Card 2
        cg_set_stroke(ctx, rgb(39, 39, 47));
        CGContextSetLineWidth(ctx, 1.0);
        CGContextMoveToPoint(ctx, 26.0, 186.5);
        CGContextAddLineToPoint(ctx, 526.0, 186.5);
        CGContextStrokePath(ctx);

        // 2. Rounded pill frames around visible Edit fields
        super::app::with_app_ref(|app| {
            let edit_list = [
                (app.controls.edit_hr, RECT_EDIT_HR),
                (app.controls.edit_min, RECT_EDIT_MIN),
                (app.controls.edit_sec, RECT_EDIT_SEC),
                (app.controls.edit_ms, RECT_EDIT_MS),
                (app.controls.edit_rate, RECT_EDIT_RATE),
                (app.controls.edit_amount, RECT_EDIT_AMOUNT),
                (app.controls.edit_loc_x, RECT_EDIT_LOC_X),
                (app.controls.edit_loc_y, RECT_EDIT_LOC_Y),
            ];
            for (edit, (x, y, w, _h)) in edit_list {
                let hidden: Bool = msg_send!(edit, sel(b"isHidden\0") => Bool);
                if hidden == NO {
                    let is_loc_edit =
                        edit == app.controls.edit_loc_x || edit == app.controls.edit_loc_y;
                    let enabled = !app.state.is_running
                        && (!is_loc_edit
                            || (app.state.input_mode == 0 && app.state.location_mode == 1));
                    let fill = if enabled { COLOR_SURFACE } else { COLOR_SURFACE_DIS };
                    let border = if enabled {
                        COLOR_BORDER_SUBTLE
                    } else {
                        COLOR_BORDER_DIS
                    };
                    draw_rounded_rect(
                        ctx,
                        CGRect::new((x - 2) as f64, (y - 3) as f64, (w + 4) as f64, 26.0),
                        3.0,
                        fill,
                        border,
                    );
                }
            }
        });
    }
}

extern "C" fn button_draw_rect(this: Id, _cmd: Sel, _dirty_rect: NSRect) {
    unsafe {
        let _pool = AutoreleasePool::new();
        let ctl_id = get_ivar_usize(this, b"clickr_id\0");
        let gfx_cls = cls(b"NSGraphicsContext\0");
        let current_gfx: Id = msg_send!(gfx_cls, sel(b"currentContext\0") => Id);
        if current_gfx.is_null() {
            return;
        }
        let ctx: CGContextRef = msg_send!(current_gfx, sel(b"CGContext\0") => CGContextRef);
        if ctx.is_null() {
            return;
        }

        let bounds = msg_send_rect0(this, sel(b"bounds\0"));
        let parent_bg = if matches!(ctl_id, ID_BTN_KEY_TARGET | ID_BTN_PICK_POS) {
            COLOR_CARD
        } else {
            COLOR_BG
        };
        cg_set_fill(ctx, parent_bg);
        CGContextFillRect(ctx, bounds);

        super::app::with_app_ref(|app| {
            let Some(btn_state) = app.button_visual_state(ctl_id) else {
                return;
            };

            let (bg_color, border_color, text_color, use_bold) = match ctl_id {
                ID_BTN_START => {
                    let text_color = rgb(255, 255, 255);
                    if !btn_state.enabled {
                        (rgb(39, 39, 45), rgb(63, 63, 72), rgb(113, 113, 122), true)
                    } else if app.state.is_running {
                        let (bg, border) = if btn_state.pressed {
                            (rgb(190, 18, 60), rgb(251, 113, 133))
                        } else if btn_state.hovered {
                            (rgb(244, 63, 94), rgb(253, 164, 175))
                        } else {
                            (rgb(225, 29, 72), rgb(251, 113, 133))
                        };
                        (bg, border, text_color, true)
                    } else {
                        let (bg, border) = if btn_state.pressed {
                            (rgb(29, 78, 216), rgb(96, 165, 250))
                        } else if btn_state.hovered {
                            (rgb(59, 130, 246), rgb(147, 197, 253))
                        } else {
                            (rgb(37, 99, 235), rgb(96, 165, 250))
                        };
                        (bg, border, text_color, true)
                    }
                }
                ID_BTN_HOTKEYS => secondary_button_colors(
                    app.state.rebind_target == RebindTarget::Hotkey,
                    !btn_state.enabled,
                    btn_state.pressed,
                    btn_state.hovered,
                ),
                ID_BTN_KEY_TARGET => secondary_button_colors(
                    app.state.rebind_target == RebindTarget::TargetKey,
                    !btn_state.enabled,
                    btn_state.pressed,
                    btn_state.hovered,
                ),
                ID_BTN_PICK_POS => secondary_button_colors(
                    app.state.rebind_target == RebindTarget::PickLocation,
                    !btn_state.enabled,
                    btn_state.pressed,
                    btn_state.hovered,
                ),
                _ => return,
            };

            draw_rounded_rect(ctx, bounds, 3.5, bg_color, border_color);

            if ctl_id == ID_BTN_START {
                let dot_color = if !btn_state.enabled {
                    rgb(113, 113, 122)
                } else if app.state.is_running {
                    rgb(254, 205, 211)
                } else {
                    rgb(191, 219, 254)
                };
                let cy = bounds.size.height * 0.5;
                cg_set_fill(ctx, dot_color);
                CGContextFillEllipseInRect(ctx, CGRect::new(14.0, cy - 4.0, 8.0, 8.0));
            }

            if !btn_state.title.is_empty() {
                let (tr, tg, tb) = rgb_f64(text_color);
                let ns_text_color: Id = msg_send!(
                    cls(b"NSColor\0"),
                    sel(b"colorWithSRGBRed:green:blue:alpha:\0"),
                    tr => f64,
                    tg => f64,
                    tb => f64,
                    1.0 => f64
                    => Id
                );
                let font = if use_bold {
                    app.controls.font_bold
                } else {
                    app.controls.font_reg
                };

                let keys: [Id; 2] = [
                    ns_string("NSFont"),
                    ns_string("NSColor"),
                ];
                let vals: [Id; 2] = [font, ns_text_color];
                let attrs: Id = msg_send!(
                    cls(b"NSDictionary\0"),
                    sel(b"dictionaryWithObjects:forKeys:count:\0"),
                    vals.as_ptr() => *const Id,
                    keys.as_ptr() => *const Id,
                    2usize => usize
                    => Id
                );

                let title_ns = ns_string(&btn_state.title);
                let text_size: NSSize = {
                    let f: unsafe extern "C" fn(Id, Sel, Id) -> NSSize =
                        std::mem::transmute(objc_msgSend as *const c_void);
                    f(title_ns, sel(b"sizeWithAttributes:\0"), attrs)
                };

                let left_pad = if ctl_id == ID_BTN_START { 10.0 } else { 0.0 };
                let avail_w = bounds.size.width - left_pad;
                let draw_x = left_pad + ((avail_w - text_size.width) * 0.5).max(0.0);
                let draw_y = ((bounds.size.height - text_size.height) * 0.5 - 0.5).max(0.0);
                let draw_rect = NSRect::new(draw_x, draw_y, text_size.width + 2.0, text_size.height);

                let f: unsafe extern "C" fn(Id, Sel, NSRect, Id) =
                    std::mem::transmute(objc_msgSend as *const c_void);
                f(title_ns, sel(b"drawInRect:withAttributes:\0"), draw_rect, attrs);
            }
        });
    }
}

extern "C" fn button_mouse_entered(this: Id, _cmd: Sel, _event: Id) {
    unsafe {
        let ctl_id = get_ivar_usize(this, b"clickr_id\0");
        super::app::set_button_hovered(ctl_id, true);
    }
}

extern "C" fn button_mouse_exited(this: Id, _cmd: Sel, _event: Id) {
    unsafe {
        let ctl_id = get_ivar_usize(this, b"clickr_id\0");
        super::app::set_button_hovered(ctl_id, false);
    }
}

extern "C" fn button_mouse_down(this: Id, _cmd: Sel, _event: Id) {
    unsafe {
        let ctl_id = get_ivar_usize(this, b"clickr_id\0");
        super::app::set_button_pressed(ctl_id, true);
    }
}

extern "C" fn button_mouse_up(this: Id, _cmd: Sel, event: Id) {
    unsafe {
        let _pool = AutoreleasePool::new();
        let ctl_id = get_ivar_usize(this, b"clickr_id\0");
        super::app::set_button_pressed(ctl_id, false);

        let loc_in_win: NSPoint = {
            let f: unsafe extern "C" fn(Id, Sel) -> NSPoint =
                std::mem::transmute(objc_msgSend as *const c_void);
            f(event, sel(b"locationInWindow\0"))
        };
        let local_pt: NSPoint = {
            let f: unsafe extern "C" fn(Id, Sel, NSPoint, Id) -> NSPoint =
                std::mem::transmute(objc_msgSend as *const c_void);
            f(this, sel(b"convertPoint:fromView:\0"), loc_in_win, NIL)
        };
        let bounds = msg_send_rect0(this, sel(b"bounds\0"));
        let inside = local_pt.x >= 0.0
            && local_pt.x <= bounds.size.width
            && local_pt.y >= 0.0
            && local_pt.y <= bounds.size.height;
        if inside {
            super::app::handle_button_click(ctl_id);
        }
    }
}

extern "C" fn label_mouse_up(this: Id, _cmd: Sel, _event: Id) {
    unsafe {
        let tag: isize = msg_send!(this, sel(b"tag\0") => isize);
        if tag > 0 {
            super::app::handle_label_click(tag as usize);
        }
    }
}

// ---------- AppDelegate / WindowDelegate / NSTextFieldDelegate ----------

extern "C" fn delegate_should_terminate_after_last_window(_this: Id, _cmd: Sel, _app: Id) -> Bool {
    YES
}

extern "C" fn delegate_did_become_active(_this: Id, _cmd: Sel, _notif: Id) {
    APP_IS_ACTIVE.store(true, std::sync::atomic::Ordering::Release);
    if is_accessibility_trusted() {
        crate::hotkeys::ensure_event_tap_installed();
    }
}

extern "C" fn delegate_did_resign_active(_this: Id, _cmd: Sel, _notif: Id) {
    APP_IS_ACTIVE.store(false, std::sync::atomic::Ordering::Release);
}

extern "C" fn delegate_will_terminate(_this: Id, _cmd: Sel, _notif: Id) {
    super::app::handle_will_terminate();
}

extern "C" fn delegate_window_did_move(_this: Id, _cmd: Sel, _notif: Id) {
    super::app::handle_window_moved();
}

extern "C" fn delegate_window_did_resign_key(_this: Id, _cmd: Sel, _notif: Id) {
    super::app::handle_window_resign_key();
}

extern "C" fn delegate_on_timing_radio(_this: Id, _cmd: Sel, sender: Id) {
    unsafe {
        let tag: isize = msg_send!(sender, sel(b"tag\0") => isize);
        super::app::handle_timing_radio(tag as usize);
    }
}

extern "C" fn delegate_on_input_radio(_this: Id, _cmd: Sel, sender: Id) {
    unsafe {
        let tag: isize = msg_send!(sender, sel(b"tag\0") => isize);
        super::app::handle_input_radio(tag as usize);
    }
}

extern "C" fn delegate_on_location_radio(_this: Id, _cmd: Sel, sender: Id) {
    unsafe {
        let tag: isize = msg_send!(sender, sel(b"tag\0") => isize);
        super::app::handle_location_radio(tag as usize);
    }
}

extern "C" fn delegate_on_combo_changed(_this: Id, _cmd: Sel, sender: Id) {
    unsafe {
        let tag: isize = msg_send!(sender, sel(b"tag\0") => isize);
        super::app::handle_combo_changed(tag as usize);
    }
}

extern "C" fn delegate_control_text_did_change(_this: Id, _cmd: Sel, notif: Id) {
    unsafe {
        let _pool = AutoreleasePool::new();
        let field: Id = msg_send!(notif, sel(b"object\0") => Id);
        if field.is_null() {
            return;
        }
        let tag: isize = msg_send!(field, sel(b"tag\0") => isize);
        let id = tag as usize;
        if matches!(
            id,
            ID_EDIT_HR | ID_EDIT_MIN | ID_EDIT_SEC | ID_EDIT_MS | ID_EDIT_AMOUNT
        ) {
            let current = get_control_text(field);
            if !current.chars().all(|c| c.is_ascii_digit()) {
                let cleaned: String = current.chars().filter(|c| c.is_ascii_digit()).collect();
                set_control_text(field, &cleaned);
            }
        }
    }
}

extern "C" fn delegate_control_text_did_end_editing(_this: Id, _cmd: Sel, _notif: Id) {
    super::app::handle_edit_end();
}

extern "C" fn delegate_check_for_updates(_this: Id, _cmd: Sel, _sender: Id) {
    super::app::handle_manual_update_check();
}

unsafe fn register_objc_classes() {
    REGISTER_CLASSES.call_once(|| {
        let ns_view = cls(b"NSView\0");
        let ns_text_field = cls(b"NSTextField\0");
        let ns_object = cls(b"NSObject\0");

        // 1. ClickrContentView : NSView
        let content_cls = objc_allocateClassPair(ns_view, b"ClickrContentView\0".as_ptr() as *const c_char, 0);
        class_addMethod(content_cls, sel(b"isFlipped\0"), view_is_flipped as *const c_void, b"c@:\0".as_ptr() as *const c_char);
        class_addMethod(content_cls, sel(b"drawRect:\0"), content_draw_rect as *const c_void, b"v@:{CGRect={CGPoint=dd}{CGSize=dd}}\0".as_ptr() as *const c_char);
        objc_registerClassPair(content_cls);

        // 2. ClickrButton : NSView
        let btn_cls = objc_allocateClassPair(ns_view, b"ClickrButton\0".as_ptr() as *const c_char, 0);
        add_usize_ivar(btn_cls, b"clickr_id\0");
        class_addMethod(btn_cls, sel(b"isFlipped\0"), view_is_flipped as *const c_void, b"c@:\0".as_ptr() as *const c_char);
        class_addMethod(btn_cls, sel(b"acceptsFirstMouse:\0"), view_accepts_first_mouse as *const c_void, b"c@:@\0".as_ptr() as *const c_char);
        class_addMethod(btn_cls, sel(b"drawRect:\0"), button_draw_rect as *const c_void, b"v@:{CGRect={CGPoint=dd}{CGSize=dd}}\0".as_ptr() as *const c_char);
        class_addMethod(btn_cls, sel(b"mouseEntered:\0"), button_mouse_entered as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(btn_cls, sel(b"mouseExited:\0"), button_mouse_exited as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(btn_cls, sel(b"mouseDown:\0"), button_mouse_down as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(btn_cls, sel(b"mouseUp:\0"), button_mouse_up as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        objc_registerClassPair(btn_cls);

        // 3. ClickrLabel : NSTextField (clickable radio labels)
        let lbl_cls = objc_allocateClassPair(ns_text_field, b"ClickrLabel\0".as_ptr() as *const c_char, 0);
        class_addMethod(lbl_cls, sel(b"mouseUp:\0"), label_mouse_up as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        objc_registerClassPair(lbl_cls);

        // 4. ClickrAppDelegate : NSObject
        let del_cls = objc_allocateClassPair(ns_object, b"ClickrAppDelegate\0".as_ptr() as *const c_char, 0);
        class_addMethod(del_cls, sel(b"applicationShouldTerminateAfterLastWindowClosed:\0"), delegate_should_terminate_after_last_window as *const c_void, b"c@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"applicationDidBecomeActive:\0"), delegate_did_become_active as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"applicationDidResignActive:\0"), delegate_did_resign_active as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"applicationWillTerminate:\0"), delegate_will_terminate as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"windowDidMove:\0"), delegate_window_did_move as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"windowDidResignKey:\0"), delegate_window_did_resign_key as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"onTimingRadio:\0"), delegate_on_timing_radio as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"onInputRadio:\0"), delegate_on_input_radio as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"onLocationRadio:\0"), delegate_on_location_radio as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"onComboChanged:\0"), delegate_on_combo_changed as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"controlTextDidChange:\0"), delegate_control_text_did_change as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"controlTextDidEndEditing:\0"), delegate_control_text_did_end_editing as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        class_addMethod(del_cls, sel(b"checkForUpdates:\0"), delegate_check_for_updates as *const c_void, b"v@:@\0".as_ptr() as *const c_char);
        objc_registerClassPair(del_cls);
    });
}

// ---------- Control Creation & Manipulation Helpers ----------

unsafe fn set_tooltip(view: Id, tip: &str) {
    msg_send!(view, sel(b"setToolTip:\0"), ns_string(tip) => Id => ());
}

unsafe fn create_custom_button(
    parent: Id,
    (x, y, w, h): (i32, i32, i32, i32),
    id: usize,
    tip: &str,
) -> Id {
    let alloc: Id = msg_send!(cls(b"ClickrButton\0"), sel(b"alloc\0") => Id);
    let btn: Id = msg_send!(
        alloc,
        sel(b"initWithFrame:\0"),
        NSRect::new(x as f64, y as f64, w as f64, h as f64) => NSRect
        => Id
    );
    set_ivar_usize(btn, b"clickr_id\0", id);
    set_tooltip(btn, tip);

    // Attach hover tracking area
    let ta_alloc: Id = msg_send!(cls(b"NSTrackingArea\0"), sel(b"alloc\0") => Id);
    let opts = NS_TRACKING_MOUSE_ENTERED_AND_EXITED
        | NS_TRACKING_ACTIVE_IN_ACTIVE_APP
        | NS_TRACKING_IN_VISIBLE_RECT;
    let ta: Id = msg_send!(
        ta_alloc,
        sel(b"initWithRect:options:owner:userInfo:\0"),
        NSRect::new(0.0, 0.0, w as f64, h as f64) => NSRect,
        opts => usize,
        btn => Id,
        NIL => Id
        => Id
    );
    msg_send!(btn, sel(b"addTrackingArea:\0"), ta => Id => ());
    msg_send!(ta, sel(b"release\0") => ());

    msg_send!(parent, sel(b"addSubview:\0"), btn => Id => ());
    msg_send!(btn, sel(b"release\0") => ());
    btn
}

unsafe fn create_label(
    parent: Id,
    text: &str,
    (x, y, w, h): (i32, i32, i32, i32),
    id: usize,
    font: Id,
    text_color: Id,
    tip: Option<&str>,
) -> Id {
    let class_name = if id > 0 { b"ClickrLabel\0".as_slice() } else { b"NSTextField\0".as_slice() };
    let alloc: Id = msg_send!(cls(class_name), sel(b"alloc\0") => Id);
    // Offset Y slightly (+3pt) so single-line NSTextField centers vertically within Win32's 22-26px row height
    let lbl: Id = msg_send!(
        alloc,
        sel(b"initWithFrame:\0"),
        NSRect::new(x as f64, (y + 3) as f64, w as f64, (h - 3).max(16) as f64) => NSRect
        => Id
    );
    msg_send!(lbl, sel(b"setStringValue:\0"), ns_string(text) => Id => ());
    msg_send!(lbl, sel(b"setBezeled:\0"), NO => Bool => ());
    msg_send!(lbl, sel(b"setDrawsBackground:\0"), NO => Bool => ());
    msg_send!(lbl, sel(b"setEditable:\0"), NO => Bool => ());
    msg_send!(lbl, sel(b"setSelectable:\0"), NO => Bool => ());
    msg_send!(lbl, sel(b"setFont:\0"), font => Id => ());
    msg_send!(lbl, sel(b"setTextColor:\0"), text_color => Id => ());
    msg_send!(lbl, sel(b"setAlignment:\0"), NS_TEXT_ALIGNMENT_LEFT => usize => ());
    msg_send!(lbl, sel(b"setTag:\0"), id as isize => isize => ());
    if let Some(t) = tip {
        set_tooltip(lbl, t);
    }
    msg_send!(parent, sel(b"addSubview:\0"), lbl => Id => ());
    msg_send!(lbl, sel(b"release\0") => ());
    lbl
}

unsafe fn create_radio(
    parent: Id,
    (x, y, w, h): (i32, i32, i32, i32),
    id: usize,
    delegate: Id,
    action_sel: Sel,
    tip: &str,
) -> Id {
    let alloc: Id = msg_send!(cls(b"NSButton\0"), sel(b"alloc\0") => Id);
    let btn: Id = msg_send!(
        alloc,
        sel(b"initWithFrame:\0"),
        NSRect::new(x as f64, y as f64, w as f64, h as f64) => NSRect
        => Id
    );
    msg_send!(btn, sel(b"setButtonType:\0"), NS_BUTTON_TYPE_RADIO => usize => ());
    msg_send!(btn, sel(b"setControlSize:\0"), NS_CONTROL_SIZE_SMALL => usize => ());
    msg_send!(btn, sel(b"setTitle:\0"), ns_string("") => Id => ());
    msg_send!(btn, sel(b"setTag:\0"), id as isize => isize => ());
    msg_send!(btn, sel(b"setTarget:\0"), delegate => Id => ());
    msg_send!(btn, sel(b"setAction:\0"), action_sel => Sel => ());
    set_tooltip(btn, tip);
    msg_send!(parent, sel(b"addSubview:\0"), btn => Id => ());
    msg_send!(btn, sel(b"release\0") => ());
    btn
}

unsafe fn create_edit(
    parent: Id,
    text: &str,
    (x, y, w, h): (i32, i32, i32, i32),
    id: usize,
    font: Id,
    text_color: Id,
    delegate: Id,
    tip: Option<&str>,
) -> Id {
    let alloc: Id = msg_send!(cls(b"NSTextField\0"), sel(b"alloc\0") => Id);
    let edit: Id = msg_send!(
        alloc,
        sel(b"initWithFrame:\0"),
        NSRect::new(x as f64, (y + 1) as f64, w as f64, (h - 1).max(18) as f64) => NSRect
        => Id
    );
    msg_send!(edit, sel(b"setStringValue:\0"), ns_string(text) => Id => ());
    msg_send!(edit, sel(b"setBordered:\0"), NO => Bool => ());
    msg_send!(edit, sel(b"setBezeled:\0"), NO => Bool => ());
    msg_send!(edit, sel(b"setDrawsBackground:\0"), NO => Bool => ());
    msg_send!(edit, sel(b"setFocusRingType:\0"), NS_FOCUS_RING_NONE => usize => ());
    msg_send!(edit, sel(b"setEditable:\0"), YES => Bool => ());
    msg_send!(edit, sel(b"setSelectable:\0"), YES => Bool => ());
    msg_send!(edit, sel(b"setFont:\0"), font => Id => ());
    msg_send!(edit, sel(b"setTextColor:\0"), text_color => Id => ());
    msg_send!(edit, sel(b"setAlignment:\0"), NS_TEXT_ALIGNMENT_CENTER => usize => ());
    msg_send!(edit, sel(b"setTag:\0"), id as isize => isize => ());
    msg_send!(edit, sel(b"setDelegate:\0"), delegate => Id => ());
    let cell: Id = msg_send!(edit, sel(b"cell\0") => Id);
    if !cell.is_null() {
        msg_send!(cell, sel(b"setUsesSingleLineMode:\0"), YES => Bool => ());
        msg_send!(cell, sel(b"setScrollable:\0"), YES => Bool => ());
    }
    if let Some(t) = tip {
        set_tooltip(edit, t);
    }
    msg_send!(parent, sel(b"addSubview:\0"), edit => Id => ());
    msg_send!(edit, sel(b"release\0") => ());
    edit
}

unsafe fn create_combo(
    parent: Id,
    (x, y, w, _h): (i32, i32, i32, i32),
    id: usize,
    font: Id,
    delegate: Id,
    tip: &str,
) -> Id {
    let alloc: Id = msg_send!(cls(b"NSPopUpButton\0"), sel(b"alloc\0") => Id);
    let combo: Id = msg_send!(
        alloc,
        sel(b"initWithFrame:pullsDown:\0"),
        NSRect::new(x as f64, y as f64, w as f64, 26.0) => NSRect,
        NO => Bool
        => Id
    );
    msg_send!(combo, sel(b"setBezelStyle:\0"), NS_BEZEL_STYLE_ROUNDED => usize => ());
    msg_send!(combo, sel(b"setFont:\0"), font => Id => ());
    msg_send!(combo, sel(b"setTag:\0"), id as isize => isize => ());
    msg_send!(combo, sel(b"setTarget:\0"), delegate => Id => ());
    msg_send!(combo, sel(b"setAction:\0"), sel(b"onComboChanged:\0") => Sel => ());
    set_tooltip(combo, tip);
    msg_send!(parent, sel(b"addSubview:\0"), combo => Id => ());
    msg_send!(combo, sel(b"release\0") => ());
    combo
}

pub fn get_control_text(ctrl: Id) -> String {
    unsafe {
        let ns: Id = msg_send!(ctrl, sel(b"stringValue\0") => Id);
        ns_string_to_rust(ns)
    }
}

pub fn set_control_text(ctrl: Id, text: &str) {
    unsafe {
        let _pool = AutoreleasePool::new();
        msg_send!(ctrl, sel(b"setStringValue:\0"), ns_string(text) => Id => ());
    }
}

pub fn button_set_checked(btn: Id, checked: bool) {
    unsafe {
        let state: isize = if checked { 1 } else { 0 };
        msg_send!(btn, sel(b"setState:\0"), state => isize => ());
    }
}

pub fn combobox_add_string(combo: Id, text: &str) {
    unsafe {
        let _pool = AutoreleasePool::new();
        msg_send!(combo, sel(b"addItemWithTitle:\0"), ns_string(text) => Id => ());
    }
}

pub fn combobox_set_cursel(combo: Id, index: usize) {
    unsafe {
        let count: isize = msg_send!(combo, sel(b"numberOfItems\0") => isize);
        if count > 0 {
            let clamped = (index as isize).min(count - 1).max(0);
            msg_send!(combo, sel(b"selectItemAtIndex:\0"), clamped => isize => ());
        }
    }
}

pub fn combobox_get_cursel(combo: Id) -> usize {
    unsafe {
        let idx: isize = msg_send!(combo, sel(b"indexOfSelectedItem\0") => isize);
        if idx < 0 { 0 } else { idx as usize }
    }
}

pub fn update_click_type_options(combo: Id, input_mode: u32, current_click_type: usize) {
    unsafe {
        msg_send!(combo, sel(b"removeAllItems\0") => ());
        if input_mode == 0 {
            combobox_add_string(combo, "Single");
            combobox_add_string(combo, "Double");
            combobox_add_string(combo, "Hold");
            combobox_set_cursel(combo, current_click_type.min(2));
        } else {
            combobox_add_string(combo, "Press");
            combobox_add_string(combo, "Hold");
            let sel = if current_click_type == 2 { 1 } else { 0 };
            combobox_set_cursel(combo, sel);
        }
    }
}

pub fn get_click_type_from_combo(combo: Id, input_mode: u32) -> usize {
    let cursel = combobox_get_cursel(combo);
    if input_mode == 0 {
        cursel.min(2)
    } else if cursel == 1 {
        2
    } else {
        0
    }
}

pub fn update_trigger_mode_options(combo: Id, input_mode: u32, current_trigger_mode: usize) {
    unsafe {
        msg_send!(combo, sel(b"removeAllItems\0") => ());
        combobox_add_string(combo, "Toggle (Hotkey)");
        combobox_add_string(combo, "Hold (Hotkey)");
        if input_mode == 0 {
            combobox_add_string(combo, "Hold Mouse Click");
            combobox_set_cursel(combo, current_trigger_mode.min(2));
        } else {
            combobox_set_cursel(combo, current_trigger_mode.min(1));
        }
    }
}

pub fn update_timing_visibility(controls: &MacControls, timing_mode: u32) {
    let hide_interval: Bool = if timing_mode == 0 { NO } else { YES };
    let hide_rate: Bool = if timing_mode == 0 { YES } else { NO };
    unsafe {
        for ctrl in [
            controls.edit_hr,
            controls.lbl_hr,
            controls.edit_min,
            controls.lbl_min,
            controls.edit_sec,
            controls.lbl_sec,
            controls.edit_ms,
            controls.lbl_ms,
        ] {
            msg_send!(ctrl, sel(b"setHidden:\0"), hide_interval => Bool => ());
        }
        msg_send!(controls.edit_rate, sel(b"setHidden:\0"), hide_rate => Bool => ());
        msg_send!(controls.combo_rate_unit, sel(b"setHidden:\0"), hide_rate => Bool => ());
        redraw_chrome(controls);
    }
}

pub fn update_input_visibility(controls: &MacControls, input_mode: u32) {
    let hide_mouse: Bool = if input_mode == 0 { NO } else { YES };
    let hide_kbd: Bool = if input_mode == 0 { YES } else { NO };
    unsafe {
        msg_send!(controls.combo_mouse_btn, sel(b"setHidden:\0"), hide_mouse => Bool => ());
        msg_send!(controls.btn_key_target, sel(b"setHidden:\0"), hide_kbd => Bool => ());
        msg_send!(controls.combo_click_type, sel(b"setHidden:\0"), NO => Bool => ());
    }
}

pub fn update_location_state(controls: &MacControls, input_mode: u32, location_mode: u32, is_running: bool) {
    let is_mouse = input_mode == 0 && !is_running;
    let enable_radios: Bool = if is_mouse { YES } else { NO };
    let enable_inputs: Bool = if is_mouse && location_mode == 1 { YES } else { NO };

    unsafe {
        msg_send!(controls.radio_loc_current, sel(b"setEnabled:\0"), enable_radios => Bool => ());
        msg_send!(controls.radio_loc_specific, sel(b"setEnabled:\0"), enable_radios => Bool => ());
        msg_send!(controls.edit_loc_x, sel(b"setEnabled:\0"), enable_inputs => Bool => ());
        msg_send!(controls.edit_loc_y, sel(b"setEnabled:\0"), enable_inputs => Bool => ());

        let loc_edit_color = if enable_inputs == YES {
            controls.color_white
        } else {
            controls.color_text_muted
        };
        msg_send!(controls.edit_loc_x, sel(b"setTextColor:\0"), loc_edit_color => Id => ());
        msg_send!(controls.edit_loc_y, sel(b"setTextColor:\0"), loc_edit_color => Id => ());

        let loc_lbl_color = if is_mouse {
            controls.color_text_primary
        } else {
            controls.color_text_muted
        };
        for lbl in [
            controls.lbl_location,
            controls.lbl_radio_loc_current,
            controls.lbl_radio_loc_specific,
        ] {
            msg_send!(lbl, sel(b"setTextColor:\0"), loc_lbl_color => Id => ());
        }
        redraw_chrome(controls);
    }
}

pub fn set_controls_enabled(controls: &MacControls, enabled: bool, input_mode: u32, location_mode: u32) {
    let flag: Bool = if enabled { YES } else { NO };
    unsafe {
        for ctrl in [
            controls.combo_trigger_mode,
            controls.radio_interval,
            controls.radio_rate,
            controls.edit_hr,
            controls.edit_min,
            controls.edit_sec,
            controls.edit_ms,
            controls.edit_rate,
            controls.combo_rate_unit,
            controls.radio_mouse,
            controls.radio_keyboard,
            controls.combo_mouse_btn,
            controls.combo_click_type,
            controls.edit_amount,
        ] {
            msg_send!(ctrl, sel(b"setEnabled:\0"), flag => Bool => ());
        }

        let edit_color = if enabled {
            controls.color_white
        } else {
            controls.color_text_muted
        };
        for edit in [
            controls.edit_hr,
            controls.edit_min,
            controls.edit_sec,
            controls.edit_ms,
            controls.edit_rate,
            controls.edit_amount,
        ] {
            msg_send!(edit, sel(b"setTextColor:\0"), edit_color => Id => ());
        }

        let primary_lbl_color = if enabled {
            controls.color_text_primary
        } else {
            controls.color_text_muted
        };
        for lbl in [
            controls.lbl_timing,
            controls.lbl_radio_rate,
            controls.lbl_radio_interval,
            controls.lbl_buttons,
            controls.lbl_radio_mouse,
            controls.lbl_radio_keyboard,
            controls.lbl_amount,
        ] {
            msg_send!(lbl, sel(b"setTextColor:\0"), primary_lbl_color => Id => ());
        }

        update_location_state(controls, input_mode, location_mode, !enabled);
    }
}

pub fn redraw_chrome(controls: &MacControls) {
    unsafe {
        msg_send!(controls.content_view, sel(b"setNeedsDisplay:\0"), YES => Bool => ());
    }
}

pub fn redraw_button(btn: Id) {
    unsafe {
        msg_send!(btn, sel(b"setNeedsDisplay:\0"), YES => Bool => ());
    }
}

/// Sync `WINDOW_RECT_*` atomics with the window's current frame in CoreGraphics top-left coordinates.
pub fn sync_window_bounds(window: Id) {
    unsafe {
        let frame = msg_send_rect0(window, sel(b"frame\0"));
        let screen_h = primary_screen_height();
        let left = frame.origin.x.round() as i32;
        let top = (screen_h - (frame.origin.y + frame.size.height)).round() as i32;
        let right = (frame.origin.x + frame.size.width).round() as i32;
        let bottom = (screen_h - frame.origin.y).round() as i32;
        update_window_bounds(left, top, right, bottom);
    }
}

/// Read the window's top-left position in CoreGraphics screen coordinates.
pub fn window_top_left_cg(window: Id) -> (i32, i32) {
    unsafe {
        let frame = msg_send_rect0(window, sel(b"frame\0"));
        let screen_h = primary_screen_height();
        let x = frame.origin.x.round() as i32;
        let y = (screen_h - (frame.origin.y + frame.size.height)).round() as i32;
        (x, y)
    }
}

unsafe fn setup_menu_bar(app: Id, delegate: Id) {
    let main_menu: Id = msg_send!(cls(b"NSMenu\0"), sel(b"new\0") => Id);

    // 1. App Menu (Clickr)
    let app_menu_item: Id = msg_send!(cls(b"NSMenuItem\0"), sel(b"new\0") => Id);
    let app_menu: Id = msg_send!(cls(b"NSMenu\0"), sel(b"new\0") => Id);

    let add_item = |menu: Id, title: &str, action: Option<Sel>, target: Id, key: &str| {
        let item_alloc: Id = msg_send!(cls(b"NSMenuItem\0"), sel(b"alloc\0") => Id);
        let act = action.unwrap_or(null_mut());
        let item: Id = msg_send!(
            item_alloc,
            sel(b"initWithTitle:action:keyEquivalent:\0"),
            ns_string(title) => Id,
            act => Sel,
            ns_string(key) => Id
            => Id
        );
        if !target.is_null() {
            msg_send!(item, sel(b"setTarget:\0"), target => Id => ());
        }
        msg_send!(menu, sel(b"addItem:\0"), item => Id => ());
        msg_send!(item, sel(b"release\0") => ());
    };

    add_item(app_menu, "About Clickr", Some(sel(b"orderFrontStandardAboutPanel:\0")), app, "");
    let sep1: Id = msg_send!(cls(b"NSMenuItem\0"), sel(b"separatorItem\0") => Id);
    msg_send!(app_menu, sel(b"addItem:\0"), sep1 => Id => ());
    add_item(app_menu, "Check for Updates...", Some(sel(b"checkForUpdates:\0")), delegate, "");
    let sep2: Id = msg_send!(cls(b"NSMenuItem\0"), sel(b"separatorItem\0") => Id);
    msg_send!(app_menu, sel(b"addItem:\0"), sep2 => Id => ());
    add_item(app_menu, "Hide Clickr", Some(sel(b"hide:\0")), app, "h");
    add_item(app_menu, "Quit Clickr", Some(sel(b"terminate:\0")), app, "q");

    msg_send!(app_menu_item, sel(b"setSubmenu:\0"), app_menu => Id => ());
    msg_send!(main_menu, sel(b"addItem:\0"), app_menu_item => Id => ());
    msg_send!(app_menu, sel(b"release\0") => ());
    msg_send!(app_menu_item, sel(b"release\0") => ());

    // 2. Edit Menu (standard Copy/Paste shortcuts inside coordinate/rate text fields)
    let edit_menu_item: Id = msg_send!(cls(b"NSMenuItem\0"), sel(b"new\0") => Id);
    let edit_menu: Id = msg_send!(cls(b"NSMenu\0"), sel(b"alloc\0") => Id);
    let edit_menu: Id = msg_send!(edit_menu, sel(b"initWithTitle:\0"), ns_string("Edit") => Id => Id);
    add_item(edit_menu, "Cut", Some(sel(b"cut:\0")), NIL, "x");
    add_item(edit_menu, "Copy", Some(sel(b"copy:\0")), NIL, "c");
    add_item(edit_menu, "Paste", Some(sel(b"paste:\0")), NIL, "v");
    add_item(edit_menu, "Select All", Some(sel(b"selectAll:\0")), NIL, "a");
    msg_send!(edit_menu_item, sel(b"setSubmenu:\0"), edit_menu => Id => ());
    msg_send!(main_menu, sel(b"addItem:\0"), edit_menu_item => Id => ());
    msg_send!(edit_menu, sel(b"release\0") => ());
    msg_send!(edit_menu_item, sel(b"release\0") => ());

    msg_send!(app, sel(b"setMainMenu:\0"), main_menu => Id => ());
    msg_send!(main_menu, sel(b"release\0") => ());
}

unsafe fn set_dock_icon_fallback(app: Id) {
    let bundle: Id = msg_send!(cls(b"NSBundle\0"), sel(b"mainBundle\0") => Id);
    let bundle_path_ns: Id = msg_send!(bundle, sel(b"bundlePath\0") => Id);
    let bundle_path = ns_string_to_rust(bundle_path_ns);
    if bundle_path.ends_with(".app") {
        return;
    }

    let ns_data: Id = msg_send!(
        cls(b"NSData\0"),
        sel(b"dataWithBytes:length:\0"),
        ICON_64_PNG.as_ptr() as *const c_void => *const c_void,
        ICON_64_PNG.len() => usize
        => Id
    );
    if !ns_data.is_null() {
        let img_alloc: Id = msg_send!(cls(b"NSImage\0"), sel(b"alloc\0") => Id);
        let img: Id = msg_send!(img_alloc, sel(b"initWithData:\0"), ns_data => Id => Id);
        if !img.is_null() {
            msg_send!(app, sel(b"setApplicationIconImage:\0"), img => Id => ());
            msg_send!(img, sel(b"release\0") => ());
        }
    }
}

pub fn create_macos_ui(pos_x: i32, pos_y: i32) -> MacControls {
    unsafe {
        let _pool = AutoreleasePool::new();
        register_objc_classes();

        let app: Id = msg_send!(cls(b"NSApplication\0"), sel(b"sharedApplication\0") => Id);
        msg_send!(app, sel(b"setActivationPolicy:\0"), 0isize => isize => Bool);

        let dark_appearance: Id = msg_send!(
            cls(b"NSAppearance\0"),
            sel(b"appearanceNamed:\0"),
            ns_string("NSAppearanceNameDarkAqua") => Id
            => Id
        );
        if !dark_appearance.is_null() {
            msg_send!(app, sel(b"setAppearance:\0"), dark_appearance => Id => ());
        }

        let delegate: Id = msg_send!(cls(b"ClickrAppDelegate\0"), sel(b"new\0") => Id);
        msg_send!(app, sel(b"setDelegate:\0"), delegate => Id => ());

        setup_menu_bar(app, delegate);
        set_dock_icon_fallback(app);

        let style_mask = NS_WINDOW_STYLE_TITLED | NS_WINDOW_STYLE_CLOSABLE | NS_WINDOW_STYLE_MINIATURIZABLE;
        let win_alloc: Id = msg_send!(cls(b"NSWindow\0"), sel(b"alloc\0") => Id);
        let window: Id = msg_send!(
            win_alloc,
            sel(b"initWithContentRect:styleMask:backing:defer:\0"),
            NSRect::new(0.0, 0.0, UI_CLIENT_WIDTH as f64, UI_CLIENT_HEIGHT as f64) => NSRect,
            style_mask => usize,
            NS_BACKING_STORE_BUFFERED => usize,
            NO => Bool
            => Id
        );

        msg_send!(window, sel(b"setTitle:\0"), ns_string("Clickr") => Id => ());
        msg_send!(window, sel(b"setReleasedWhenClosed:\0"), NO => Bool => ());
        msg_send!(window, sel(b"setDelegate:\0"), delegate => Id => ());
        if !dark_appearance.is_null() {
            msg_send!(window, sel(b"setAppearance:\0"), dark_appearance => Id => ());
        }

        let (br, bg, bb) = rgb_f64(COLOR_BG);
        let bg_color: Id = msg_send!(
            cls(b"NSColor\0"),
            sel(b"colorWithSRGBRed:green:blue:alpha:\0"),
            br => f64,
            bg => f64,
            bb => f64,
            1.0 => f64
            => Id
        );
        msg_send!(window, sel(b"setBackgroundColor:\0"), bg_color => Id => ());

        // Position window (restore saved CG top-left coordinates if visible, else center)
        if pos_x != -1 && pos_y != -1 && is_point_on_any_display(pos_x + 40, pos_y + 40) {
            let win_frame = msg_send_rect0(window, sel(b"frame\0"));
            let screen_h = primary_screen_height();
            let cocoa_y = screen_h - (pos_y as f64) - win_frame.size.height;
            let origin = NSPoint {
                x: pos_x as f64,
                y: cocoa_y,
            };
            msg_send!(window, sel(b"setFrameOrigin:\0"), origin => NSPoint => ());
        } else {
            msg_send!(window, sel(b"center\0") => ());
        }

        let content_alloc: Id = msg_send!(cls(b"ClickrContentView\0"), sel(b"alloc\0") => Id);
        let content_view: Id = msg_send!(
            content_alloc,
            sel(b"initWithFrame:\0"),
            NSRect::new(0.0, 0.0, UI_CLIENT_WIDTH as f64, UI_CLIENT_HEIGHT as f64) => NSRect
            => Id
        );
        msg_send!(window, sel(b"setContentView:\0"), content_view => Id => ());
        msg_send!(content_view, sel(b"release\0") => ());

        let font_reg_tmp: Id = msg_send!(
            cls(b"NSFont\0"),
            sel(b"systemFontOfSize:weight:\0"),
            12.5f64 => f64,
            0.23f64 => f64
            => Id
        );
        let font_reg: Id = msg_send!(font_reg_tmp, sel(b"retain\0") => Id);

        let font_bold_tmp: Id = msg_send!(
            cls(b"NSFont\0"),
            sel(b"systemFontOfSize:weight:\0"),
            13.0f64 => f64,
            0.40f64 => f64
            => Id
        );
        let font_bold: Id = msg_send!(font_bold_tmp, sel(b"retain\0") => Id);

        let (pr, pg, pb) = rgb_f64(COLOR_TEXT_PRIMARY);
        let color_text_primary_tmp: Id = msg_send!(
            cls(b"NSColor\0"),
            sel(b"colorWithSRGBRed:green:blue:alpha:\0"),
            pr => f64,
            pg => f64,
            pb => f64,
            1.0 => f64
            => Id
        );
        let color_text_primary: Id = msg_send!(color_text_primary_tmp, sel(b"retain\0") => Id);

        let (mr, mg, mb) = rgb_f64(COLOR_TEXT_MUTED);
        let color_text_muted_tmp: Id = msg_send!(
            cls(b"NSColor\0"),
            sel(b"colorWithSRGBRed:green:blue:alpha:\0"),
            mr => f64,
            mg => f64,
            mb => f64,
            1.0 => f64
            => Id
        );
        let color_text_muted: Id = msg_send!(color_text_muted_tmp, sel(b"retain\0") => Id);

        let color_white_tmp: Id = msg_send!(
            cls(b"NSColor\0"),
            sel(b"colorWithSRGBRed:green:blue:alpha:\0"),
            1.0f64 => f64,
            1.0f64 => f64,
            1.0f64 => f64,
            1.0f64 => f64
            => Id
        );
        let color_white: Id = msg_send!(color_white_tmp, sel(b"retain\0") => Id);

        // 1. Top Action Bar
        let btn_start = create_custom_button(content_view, (14, 14, 212, 36), ID_BTN_START, TIP_BTN_START);
        let btn_hotkeys = create_custom_button(content_view, (234, 14, 114, 36), ID_BTN_HOTKEYS, TIP_BTN_HOTKEYS);
        let combo_trigger_mode = create_combo(content_view, (356, 18, 182, 26), ID_COMBO_TRIGGER_MODE, font_reg, delegate, TIP_COMBO_TRIGGER_MODE);

        // 2. Card 1 - Timing Mode
        let timing_sel = sel(b"onTimingRadio:\0");
        let lbl_timing = create_label(content_view, "Timing", (26, 69, 72, 22), 0, font_reg, color_text_primary, None);
        let radio_rate = create_radio(content_view, (104, 69, 20, 22), ID_RADIO_RATE, delegate, timing_sel, TIP_RADIO_RATE);
        let lbl_radio_rate = create_label(content_view, "Click Rate", (128, 69, 86, 22), ID_LBL_RADIO_RATE, font_reg, color_text_primary, Some(TIP_RADIO_RATE));
        let radio_interval = create_radio(content_view, (226, 69, 20, 22), ID_RADIO_INTERVAL, delegate, timing_sel, TIP_RADIO_INTERVAL);
        let lbl_radio_interval = create_label(content_view, "Click Interval", (250, 69, 110, 22), ID_LBL_RADIO_INTERVAL, font_reg, color_text_primary, Some(TIP_RADIO_INTERVAL));

        let edit_hr = create_edit(content_view, "0", RECT_EDIT_HR, ID_EDIT_HR, font_reg, color_white, delegate, None);
        let lbl_hr = create_label(content_view, "hr", (76, 99, 28, 26), 0, font_reg, color_text_muted, None);
        let edit_min = create_edit(content_view, "0", RECT_EDIT_MIN, ID_EDIT_MIN, font_reg, color_white, delegate, None);
        let lbl_min = create_label(content_view, "min", (162, 99, 38, 26), 0, font_reg, color_text_muted, None);
        let edit_sec = create_edit(content_view, "0", RECT_EDIT_SEC, ID_EDIT_SEC, font_reg, color_white, delegate, None);
        let lbl_sec = create_label(content_view, "sec", (258, 99, 34, 26), 0, font_reg, color_text_muted, None);
        let edit_ms = create_edit(content_view, "100", RECT_EDIT_MS, ID_EDIT_MS, font_reg, color_white, delegate, Some(TIP_EDIT_MS));
        let lbl_ms = create_label(content_view, "ms", (366, 99, 32, 26), 0, font_reg, color_text_muted, None);

        let edit_rate = create_edit(content_view, "50", RECT_EDIT_RATE, ID_EDIT_RATE, font_reg, color_white, delegate, Some(TIP_EDIT_RATE));
        let combo_rate_unit = create_combo(content_view, (112, 99, 414, 26), ID_COMBO_RATE_UNIT, font_reg, delegate, TIP_RADIO_RATE);
        for unit_label in [
            "Clicks / Second (CPS)",
            "Clicks / Minute (CPM)",
            "Clicks / Hour (CPH)",
        ] {
            combobox_add_string(combo_rate_unit, unit_label);
        }

        // 3. Card 2 - Target & Location
        let input_sel = sel(b"onInputRadio:\0");
        let lbl_buttons = create_label(content_view, "Target", (26, 156, 72, 24), 0, font_reg, color_text_primary, None);
        let radio_mouse = create_radio(content_view, (104, 156, 20, 24), ID_RADIO_MOUSE, delegate, input_sel, TIP_RADIO_MOUSE);
        let lbl_radio_mouse = create_label(content_view, "Mouse", (128, 156, 64, 24), ID_LBL_RADIO_MOUSE, font_reg, color_text_primary, Some(TIP_RADIO_MOUSE));
        let radio_keyboard = create_radio(content_view, (200, 156, 20, 24), ID_RADIO_KEYBOARD, delegate, input_sel, TIP_RADIO_KEYBOARD);
        let lbl_radio_keyboard = create_label(content_view, "Keyboard", (224, 156, 84, 24), ID_LBL_RADIO_KEYBOARD, font_reg, color_text_primary, Some(TIP_RADIO_KEYBOARD));

        let combo_mouse_btn = create_combo(content_view, (316, 156, 102, 26), ID_COMBO_MOUSE_BTN, font_reg, delegate, TIP_COMBO_MOUSE_BTN);
        for btn_label in ["Left", "Right", "Middle"] {
            combobox_add_string(combo_mouse_btn, btn_label);
        }
        let btn_key_target = create_custom_button(content_view, (316, 155, 102, 26), ID_BTN_KEY_TARGET, TIP_BTN_KEY_TARGET);
        let combo_click_type = create_combo(content_view, (426, 156, 100, 26), ID_COMBO_CLICK_TYPE, font_reg, delegate, TIP_COMBO_CLICK_TYPE);

        let loc_sel = sel(b"onLocationRadio:\0");
        let lbl_location = create_label(content_view, "Location", (26, 193, 72, 24), 0, font_reg, color_text_primary, None);
        let radio_loc_current = create_radio(content_view, (104, 193, 20, 24), ID_RADIO_LOC_CURRENT, delegate, loc_sel, TIP_RADIO_LOC_CURRENT);
        let lbl_radio_loc_current = create_label(content_view, "Current", (128, 193, 64, 24), ID_LBL_RADIO_LOC_CURRENT, font_reg, color_text_primary, Some(TIP_RADIO_LOC_CURRENT));
        let radio_loc_specific = create_radio(content_view, (200, 193, 20, 24), ID_RADIO_LOC_SPECIFIC, delegate, loc_sel, TIP_RADIO_LOC_SPECIFIC);
        let lbl_radio_loc_specific = create_label(content_view, "Specific", (224, 193, 70, 24), ID_LBL_RADIO_LOC_SPECIFIC, font_reg, color_text_primary, Some(TIP_RADIO_LOC_SPECIFIC));
        let lbl_loc_x = create_label(content_view, "X:", (300, 193, 24, 24), 0, font_reg, color_text_muted, None);
        let edit_loc_x = create_edit(content_view, "0", RECT_EDIT_LOC_X, ID_EDIT_LOC_X, font_reg, color_white, delegate, None);
        let lbl_loc_y = create_label(content_view, "Y:", (380, 193, 24, 24), 0, font_reg, color_text_muted, None);
        let edit_loc_y = create_edit(content_view, "0", RECT_EDIT_LOC_Y, ID_EDIT_LOC_Y, font_reg, color_white, delegate, None);
        let btn_pick_pos = create_custom_button(content_view, (460, 192, 66, 26), ID_BTN_PICK_POS, TIP_BTN_PICK_POS);

        // 4. Card 3 - Repeat Amount
        let lbl_amount = create_label(content_view, "Click Amount (0 = forever):", (26, 241, 236, 24), 0, font_reg, color_text_primary, None);
        let edit_amount = create_edit(content_view, "0", RECT_EDIT_AMOUNT, ID_EDIT_AMOUNT, font_reg, color_white, delegate, Some(TIP_EDIT_AMOUNT));

        MacControls {
            app,
            window,
            content_view,
            delegate,
            font_reg,
            font_bold,
            color_text_primary,
            color_text_muted,
            color_white,
            btn_start,
            btn_hotkeys,
            combo_trigger_mode,
            lbl_timing,
            radio_interval,
            lbl_radio_interval,
            radio_rate,
            lbl_radio_rate,
            edit_hr,
            lbl_hr,
            edit_min,
            lbl_min,
            edit_sec,
            lbl_sec,
            edit_ms,
            lbl_ms,
            edit_rate,
            combo_rate_unit,
            lbl_buttons,
            radio_mouse,
            lbl_radio_mouse,
            radio_keyboard,
            lbl_radio_keyboard,
            combo_mouse_btn,
            combo_click_type,
            btn_key_target,
            lbl_location,
            radio_loc_current,
            lbl_radio_loc_current,
            radio_loc_specific,
            lbl_radio_loc_specific,
            lbl_loc_x,
            edit_loc_x,
            lbl_loc_y,
            edit_loc_y,
            btn_pick_pos,
            lbl_amount,
            edit_amount,
        }
    }
}

pub fn show_info_alert(title: &str, message: &str, is_warning: bool) {
    unsafe {
        let _pool = AutoreleasePool::new();
        let alert: Id = msg_send!(cls(b"NSAlert\0"), sel(b"new\0") => Id);
        msg_send!(alert, sel(b"setMessageText:\0"), ns_string(title) => Id => ());
        msg_send!(alert, sel(b"setInformativeText:\0"), ns_string(message) => Id => ());
        let style: usize = if is_warning { 0 } else { 1 }; // NSAlertStyleWarning = 0, Informational = 1
        msg_send!(alert, sel(b"setAlertStyle:\0"), style => usize => ());
        msg_send!(alert, sel(b"addButtonWithTitle:\0"), ns_string("OK") => Id => Id);
        msg_send!(alert, sel(b"runModal\0") => isize);
        msg_send!(alert, sel(b"release\0") => ());
    }
}

pub fn show_update_prompt(title: &str, message: &str) -> bool {
    unsafe {
        let _pool = AutoreleasePool::new();
        let alert: Id = msg_send!(cls(b"NSAlert\0"), sel(b"new\0") => Id);
        msg_send!(alert, sel(b"setMessageText:\0"), ns_string(title) => Id => ());
        msg_send!(alert, sel(b"setInformativeText:\0"), ns_string(message) => Id => ());
        msg_send!(alert, sel(b"setAlertStyle:\0"), 1usize => usize => ());
        msg_send!(alert, sel(b"addButtonWithTitle:\0"), ns_string("Update Now") => Id => Id);
        msg_send!(alert, sel(b"addButtonWithTitle:\0"), ns_string("Later") => Id => Id);
        let resp: isize = msg_send!(alert, sel(b"runModal\0") => isize);
        msg_send!(alert, sel(b"release\0") => ());
        resp == 1000 // NSAlertFirstButtonReturn
    }
}

pub fn show_accessibility_alert() {
    unsafe {
        let _pool = AutoreleasePool::new();
        let alert: Id = msg_send!(cls(b"NSAlert\0"), sel(b"new\0") => Id);
        msg_send!(alert, sel(b"setMessageText:\0"), ns_string("Accessibility Permission Required") => Id => ());
        msg_send!(
            alert,
            sel(b"setInformativeText:\0"),
            ns_string("Clickr needs macOS Accessibility permission to simulate clicks/keystrokes and listen for your global hotkey.\n\nOpen System Settings → Privacy & Security → Accessibility and enable Clickr.\n\nIf Clickr is already switched on but this keeps appearing (common after an update), click \"Fix Permission\". It removes the outdated entry so you can enable Clickr again.") => Id
            => ()
        );
        msg_send!(alert, sel(b"setAlertStyle:\0"), 0usize => usize => ());
        msg_send!(alert, sel(b"addButtonWithTitle:\0"), ns_string("Open System Settings") => Id => Id);
        msg_send!(alert, sel(b"addButtonWithTitle:\0"), ns_string("Fix Permission") => Id => Id);
        msg_send!(alert, sel(b"addButtonWithTitle:\0"), ns_string("Cancel") => Id => Id);
        let resp: isize = msg_send!(alert, sel(b"runModal\0") => isize);
        msg_send!(alert, sel(b"release\0") => ());
        if resp == 1000 {
            let _ = std::process::Command::new("/usr/bin/open")
                .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
                .spawn();
        } else if resp == 1001 {
            let _ = reset_accessibility_permission();
            let _ = prompt_accessibility_permission();
            let _ = std::process::Command::new("/usr/bin/open")
                .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
                .spawn();
        }
    }
}
