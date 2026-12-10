use std::ffi::{c_int, c_uint, c_ulong, CString};
use std::ptr::{null, null_mut};

use super::x11::*;
use crate::hotkeys::{vk_to_string, RebindTarget};
use crate::ui::*;

const ICON_32_ARGB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon_32.argb"));
const ICON_64_ARGB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon_64.argb"));

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

pub struct UiSnapshot {
    pub is_running: bool,
    pub rebind_target: RebindTarget,
    pub timing_mode: u32,
    pub input_mode: u32,
    pub location_mode: u32,
    pub trigger_mode: usize,
    pub rate_unit: usize,
    pub mouse_btn: usize,
    pub click_type: usize,
    pub hotkey: u32,
    pub target_key: u16,
    pub hr: String,
    pub min: String,
    pub sec: String,
    pub ms: String,
    pub rate: String,
    pub loc_x: String,
    pub loc_y: String,
    pub amount: String,
    pub hovered_id: usize,
    pub pressed_id: usize,
    pub focused_edit: usize,
    pub btn_hotkeys_label: String,
    pub btn_key_label: String,
    pub btn_pick_label: String,
}

pub struct ControlHit {
    pub id: usize,
    pub rect: Rect,
    pub enabled: bool,
    pub tooltip: Option<&'static str>,
}

pub fn rect_for_edit(id: usize) -> Option<Rect> {
    let (x, y, w, h) = match id {
        ID_EDIT_HR => RECT_EDIT_HR,
        ID_EDIT_MIN => RECT_EDIT_MIN,
        ID_EDIT_SEC => RECT_EDIT_SEC,
        ID_EDIT_MS => RECT_EDIT_MS,
        ID_EDIT_RATE => RECT_EDIT_RATE,
        ID_EDIT_AMOUNT => RECT_EDIT_AMOUNT,
        ID_EDIT_LOC_X => RECT_EDIT_LOC_X,
        ID_EDIT_LOC_Y => RECT_EDIT_LOC_Y,
        _ => return None,
    };
    Some(Rect::new(x - 2, y - 3, w + 4, h + 6))
}

pub fn combo_rect(id: usize) -> Option<Rect> {
    match id {
        ID_COMBO_TRIGGER_MODE => Some(Rect::new(356, 18, 182, 26)),
        ID_COMBO_RATE_UNIT => Some(Rect::new(112, 99, 414, 26)),
        ID_COMBO_MOUSE_BTN => Some(Rect::new(316, 156, 102, 26)),
        ID_COMBO_CLICK_TYPE => Some(Rect::new(426, 156, 100, 26)),
        _ => None,
    }
}

pub fn combo_items(id: usize, input_mode: u32) -> Vec<&'static str> {
    match id {
        ID_COMBO_TRIGGER_MODE => {
            if input_mode == 0 {
                vec!["Toggle (Hotkey)", "Hold (Hotkey)", "Hold Mouse Click"]
            } else {
                vec!["Toggle (Hotkey)", "Hold (Hotkey)"]
            }
        }
        ID_COMBO_RATE_UNIT => vec![
            "Clicks / Second (CPS)",
            "Clicks / Minute (CPM)",
            "Clicks / Hour (CPH)",
        ],
        ID_COMBO_MOUSE_BTN => vec!["Left", "Right", "Middle"],
        ID_COMBO_CLICK_TYPE => {
            if input_mode == 0 {
                vec!["Single", "Double", "Hold"]
            } else {
                vec!["Press", "Hold"]
            }
        }
        _ => Vec::new(),
    }
}

pub fn build_hit_list(s: &UiSnapshot) -> Vec<ControlHit> {
    let en = !s.is_running;
    let is_interval = s.timing_mode == 0;
    let is_mouse = s.input_mode == 0;
    let loc_edits_enabled = en && is_mouse && s.location_mode == 1;

    let mut list = Vec::with_capacity(28);
    list.push(ControlHit { id: ID_BTN_START, rect: Rect::new(14, 14, 212, 36), enabled: true, tooltip: Some(TIP_BTN_START) });
    list.push(ControlHit { id: ID_BTN_HOTKEYS, rect: Rect::new(234, 14, 114, 36), enabled: en, tooltip: Some(TIP_BTN_HOTKEYS) });
    list.push(ControlHit { id: ID_COMBO_TRIGGER_MODE, rect: Rect::new(356, 18, 182, 26), enabled: en, tooltip: Some(TIP_COMBO_TRIGGER_MODE) });

    list.push(ControlHit { id: ID_RADIO_RATE, rect: Rect::new(104, 69, 20, 22), enabled: en, tooltip: Some(TIP_RADIO_RATE) });
    list.push(ControlHit { id: ID_LBL_RADIO_RATE, rect: Rect::new(128, 69, 86, 22), enabled: en, tooltip: Some(TIP_RADIO_RATE) });
    list.push(ControlHit { id: ID_RADIO_INTERVAL, rect: Rect::new(226, 69, 20, 22), enabled: en, tooltip: Some(TIP_RADIO_INTERVAL) });
    list.push(ControlHit { id: ID_LBL_RADIO_INTERVAL, rect: Rect::new(250, 69, 110, 22), enabled: en, tooltip: Some(TIP_RADIO_INTERVAL) });

    if is_interval {
        list.push(ControlHit { id: ID_EDIT_HR, rect: rect_for_edit(ID_EDIT_HR).unwrap(), enabled: en, tooltip: None });
        list.push(ControlHit { id: ID_EDIT_MIN, rect: rect_for_edit(ID_EDIT_MIN).unwrap(), enabled: en, tooltip: None });
        list.push(ControlHit { id: ID_EDIT_SEC, rect: rect_for_edit(ID_EDIT_SEC).unwrap(), enabled: en, tooltip: None });
        list.push(ControlHit { id: ID_EDIT_MS, rect: rect_for_edit(ID_EDIT_MS).unwrap(), enabled: en, tooltip: Some(TIP_EDIT_MS) });
    } else {
        list.push(ControlHit { id: ID_EDIT_RATE, rect: rect_for_edit(ID_EDIT_RATE).unwrap(), enabled: en, tooltip: Some(TIP_EDIT_RATE) });
        list.push(ControlHit { id: ID_COMBO_RATE_UNIT, rect: Rect::new(112, 99, 414, 26), enabled: en, tooltip: Some(TIP_RADIO_RATE) });
    }

    list.push(ControlHit { id: ID_RADIO_MOUSE, rect: Rect::new(104, 156, 20, 24), enabled: en, tooltip: Some(TIP_RADIO_MOUSE) });
    list.push(ControlHit { id: ID_LBL_RADIO_MOUSE, rect: Rect::new(128, 156, 64, 24), enabled: en, tooltip: Some(TIP_RADIO_MOUSE) });
    list.push(ControlHit { id: ID_RADIO_KEYBOARD, rect: Rect::new(200, 156, 20, 24), enabled: en, tooltip: Some(TIP_RADIO_KEYBOARD) });
    list.push(ControlHit { id: ID_LBL_RADIO_KEYBOARD, rect: Rect::new(224, 156, 84, 24), enabled: en, tooltip: Some(TIP_RADIO_KEYBOARD) });

    if is_mouse {
        list.push(ControlHit { id: ID_COMBO_MOUSE_BTN, rect: Rect::new(316, 156, 102, 26), enabled: en, tooltip: Some(TIP_COMBO_MOUSE_BTN) });
    } else {
        list.push(ControlHit { id: ID_BTN_KEY_TARGET, rect: Rect::new(316, 155, 102, 26), enabled: en, tooltip: Some(TIP_BTN_KEY_TARGET) });
    }
    list.push(ControlHit { id: ID_COMBO_CLICK_TYPE, rect: Rect::new(426, 156, 100, 26), enabled: en, tooltip: Some(TIP_COMBO_CLICK_TYPE) });

    list.push(ControlHit { id: ID_RADIO_LOC_CURRENT, rect: Rect::new(104, 193, 20, 24), enabled: en && is_mouse, tooltip: Some(TIP_RADIO_LOC_CURRENT) });
    list.push(ControlHit { id: ID_LBL_RADIO_LOC_CURRENT, rect: Rect::new(128, 193, 64, 24), enabled: en && is_mouse, tooltip: Some(TIP_RADIO_LOC_CURRENT) });
    list.push(ControlHit { id: ID_RADIO_LOC_SPECIFIC, rect: Rect::new(200, 193, 20, 24), enabled: en && is_mouse, tooltip: Some(TIP_RADIO_LOC_SPECIFIC) });
    list.push(ControlHit { id: ID_LBL_RADIO_LOC_SPECIFIC, rect: Rect::new(224, 193, 70, 24), enabled: en && is_mouse, tooltip: Some(TIP_RADIO_LOC_SPECIFIC) });
    list.push(ControlHit { id: ID_EDIT_LOC_X, rect: rect_for_edit(ID_EDIT_LOC_X).unwrap(), enabled: loc_edits_enabled, tooltip: None });
    list.push(ControlHit { id: ID_EDIT_LOC_Y, rect: rect_for_edit(ID_EDIT_LOC_Y).unwrap(), enabled: loc_edits_enabled, tooltip: None });
    list.push(ControlHit { id: ID_BTN_PICK_POS, rect: Rect::new(460, 192, 66, 26), enabled: en && is_mouse, tooltip: Some(TIP_BTN_PICK_POS) });
    list.push(ControlHit { id: ID_EDIT_AMOUNT, rect: rect_for_edit(ID_EDIT_AMOUNT).unwrap(), enabled: en, tooltip: Some(TIP_EDIT_AMOUNT) });
    list
}

pub struct X11Ui {
    pub dpy: *mut Display,
    pub screen: c_int,
    pub root: Window,
    pub visual: *mut Visual,
    pub cmap: Colormap,
    pub depth: c_int,
    pub window: Window,
    pub wm_delete_atom: Atom,
    pub back_buf: Pixmap,
    pub gc: GC,
    pub xft_draw: *mut XftDraw,
    pub font_reg: *mut XftFont,
    pub font_bold: *mut XftFont,
    pub font_small: *mut XftFont,
    pub popup_win: Window,
    pub tooltip_win: Window,
    pub tooltip_visible: bool,
}

impl X11Ui {
    pub fn new(pos_x: i32, pos_y: i32) -> Option<Self> {
        unsafe {
            XInitThreads();
            let dpy = XOpenDisplay(null());
            if dpy.is_null() {
                return None;
            }
            let screen = XDefaultScreen(dpy);
            let root = XRootWindow(dpy, screen);
            let visual = XDefaultVisual(dpy, screen);
            let cmap = XDefaultColormap(dpy, screen);
            let depth = XDefaultDepth(dpy, screen);

            let mut dummy_sup: Bool = 0;
            XkbSetDetectableAutoRepeat(dpy, 1, &mut dummy_sup);

            let screen_w = XDisplayWidth(dpy, screen);
            let screen_h = XDisplayHeight(dpy, screen);
            let mut wx = (screen_w - UI_CLIENT_WIDTH) / 2;
            let mut wy = (screen_h - UI_CLIENT_HEIGHT) / 2;
            if pos_x >= 0
                && pos_y >= 0
                && pos_x + 40 < screen_w
                && pos_y + 40 < screen_h
            {
                wx = pos_x;
                wy = pos_y;
            }

            let window = XCreateSimpleWindow(
                dpy,
                root,
                wx,
                wy,
                UI_CLIENT_WIDTH as c_uint,
                UI_CLIENT_HEIGHT as c_uint,
                0,
                rgb_to_x11_pixel(COLOR_BG),
                rgb_to_x11_pixel(COLOR_BG),
            );

            let title = CString::new("Clickr").unwrap();
            XStoreName(dpy, window, title.as_ptr());

            // Fixed size window hints
            let mut hints = XSizeHints {
                flags: P_MIN_SIZE | P_MAX_SIZE | P_POSITION,
                x: wx,
                y: wy,
                min_width: UI_CLIENT_WIDTH,
                min_height: UI_CLIENT_HEIGHT,
                max_width: UI_CLIENT_WIDTH,
                max_height: UI_CLIENT_HEIGHT,
                ..Default::default()
            };
            XSetWMNormalHints(dpy, window, &mut hints);

            let wm_delete_atom = XInternAtom(dpy, b"WM_DELETE_WINDOW\0".as_ptr() as *const i8, 0);
            let mut prots = [wm_delete_atom];
            XSetWMProtocols(dpy, window, prots.as_mut_ptr(), 1);

            // Request dark titlebar from GTK/GNOME/KDE window managers
            let dark_atom = XInternAtom(dpy, b"_GTK_THEME_VARIANT\0".as_ptr() as *const i8, 0);
            let utf8_atom = XInternAtom(dpy, b"UTF8_STRING\0".as_ptr() as *const i8, 0);
            if dark_atom != 0 && utf8_atom != 0 {
                XChangeProperty(
                    dpy,
                    window,
                    dark_atom,
                    utf8_atom,
                    8,
                    PROP_MODE_REPLACE,
                    b"dark".as_ptr(),
                    4,
                );
            }

            // Set _NET_WM_ICON from embedded 32x32 + 64x64 ARGB icon data
            set_window_icon(dpy, window);

            XSelectInput(
                dpy,
                window,
                EXPOSURE_MASK
                    | KEY_PRESS_MASK
                    | KEY_RELEASE_MASK
                    | BUTTON_PRESS_MASK
                    | BUTTON_RELEASE_MASK
                    | POINTER_MOTION_MASK
                    | LEAVE_WINDOW_MASK
                    | STRUCTURE_NOTIFY_MASK
                    | FOCUS_CHANGE_MASK,
            );

            let back_buf = XCreatePixmap(
                dpy,
                window,
                UI_CLIENT_WIDTH as c_uint,
                UI_CLIENT_HEIGHT as c_uint,
                depth as c_uint,
            );
            let gc = XCreateGC(dpy, back_buf, 0, null_mut());
            let xft_draw = XftDrawCreate(dpy, back_buf, visual, cmap);

            let font_reg = open_font(dpy, screen, &["sans-10:weight=demibold", "DejaVu Sans-10:bold", "sans-10", "fixed"]);
            let font_bold = open_font(dpy, screen, &["sans-10.5:weight=bold", "DejaVu Sans-10.5:bold", "sans-10:bold", "fixed"]);
            let font_small = open_font(dpy, screen, &["sans-9", "DejaVu Sans-9", "fixed"]);

            let mut swa = XSetWindowAttributes {
                background_pixel: rgb_to_x11_pixel(COLOR_SURFACE),
                border_pixel: rgb_to_x11_pixel(COLOR_BORDER_SUBTLE),
                override_redirect: 1,
                event_mask: EXPOSURE_MASK
                    | BUTTON_PRESS_MASK
                    | BUTTON_RELEASE_MASK
                    | POINTER_MOTION_MASK
                    | LEAVE_WINDOW_MASK
                    | KEY_PRESS_MASK,
                ..Default::default()
            };
            let popup_win = XCreateWindow(
                dpy,
                root,
                0,
                0,
                160,
                80,
                1,
                depth,
                INPUT_OUTPUT,
                visual,
                CW_BACK_PIXEL | CW_BORDER_PIXEL | CW_OVERRIDE_REDIRECT | CW_EVENT_MASK,
                &mut swa,
            );

            let mut tip_swa = XSetWindowAttributes {
                background_pixel: rgb_to_x11_pixel(COLOR_CARD),
                border_pixel: rgb_to_x11_pixel(COLOR_BORDER_SUBTLE),
                override_redirect: 1,
                event_mask: EXPOSURE_MASK,
                ..Default::default()
            };
            let tooltip_win = XCreateWindow(
                dpy,
                root,
                0,
                0,
                200,
                32,
                1,
                depth,
                INPUT_OUTPUT,
                visual,
                CW_BACK_PIXEL | CW_BORDER_PIXEL | CW_OVERRIDE_REDIRECT | CW_EVENT_MASK,
                &mut tip_swa,
            );

            XMapWindow(dpy, window);
            if pos_x >= 0 && pos_y >= 0 && pos_x + 40 < screen_w && pos_y + 40 < screen_h {
                XMoveWindow(dpy, window, wx, wy);
            }
            XFlush(dpy);

            Some(Self {
                dpy,
                screen,
                root,
                visual,
                cmap,
                depth,
                window,
                wm_delete_atom,
                back_buf,
                gc,
                xft_draw,
                font_reg,
                font_bold,
                font_small,
                popup_win,
                tooltip_win,
                tooltip_visible: false,
            })
        }
    }

    pub fn render_main(&self, s: &UiSnapshot) {
        unsafe {
            // 1. Background
            fill_rect(self.dpy, self.back_buf, self.gc, 0, 0, UI_CLIENT_WIDTH, UI_CLIENT_HEIGHT, COLOR_BG);

            // 2. Cards (exact dimensions matching Windows & macOS)
            for (x, y, w, h) in [
                (14, 60, 524, 78),
                (14, 148, 524, 76),
                (14, 234, 524, 38),
            ] {
                draw_rounded_rect(self.dpy, self.back_buf, self.gc, x, y, w, h, 4, COLOR_CARD, COLOR_CARD_BORDER);
            }

            // Divider inside Card 2
            XSetForeground(self.dpy, self.gc, rgb_to_x11_pixel(rgb(39, 39, 47)));
            XDrawLine(self.dpy, self.back_buf, self.gc, 26, 186, 526, 186);

            let en = !s.is_running;
            let is_interval = s.timing_mode == 0;
            let is_mouse = s.input_mode == 0;

            // 3. Top Action Bar
            let hk_name = vk_to_string(s.hotkey);
            let start_text = if s.is_running {
                format!("STOP ({})", hk_name)
            } else {
                format!("START ({})", hk_name)
            };
            self.draw_button(ID_BTN_START, Rect::new(14, 14, 212, 36), &start_text, true, s);
            self.draw_button(ID_BTN_HOTKEYS, Rect::new(234, 14, 114, 36), &s.btn_hotkeys_label, en, s);
            let trig_items = combo_items(ID_COMBO_TRIGGER_MODE, s.input_mode);
            let trig_label = trig_items.get(s.trigger_mode).copied().unwrap_or("Toggle (Hotkey)");
            self.draw_combo(ID_COMBO_TRIGGER_MODE, Rect::new(356, 18, 182, 26), trig_label, en, s);

            // 4. Card 1 - Timing
            let lbl_col = if en { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED };
            self.draw_text(26, 69, 72, 22, "Timing", lbl_col, self.font_reg, false);
            self.draw_radio(104, 69, 20, 22, !is_interval, en);
            self.draw_text(128, 69, 86, 22, "Click Rate", lbl_col, self.font_reg, false);
            self.draw_radio(226, 69, 20, 22, is_interval, en);
            self.draw_text(250, 69, 110, 22, "Click Interval", lbl_col, self.font_reg, false);

            if is_interval {
                self.draw_edit(ID_EDIT_HR, &s.hr, en, s);
                self.draw_text(76, 99, 28, 26, "hr", COLOR_TEXT_MUTED, self.font_reg, false);
                self.draw_edit(ID_EDIT_MIN, &s.min, en, s);
                self.draw_text(162, 99, 38, 26, "min", COLOR_TEXT_MUTED, self.font_reg, false);
                self.draw_edit(ID_EDIT_SEC, &s.sec, en, s);
                self.draw_text(258, 99, 34, 26, "sec", COLOR_TEXT_MUTED, self.font_reg, false);
                self.draw_edit(ID_EDIT_MS, &s.ms, en, s);
                self.draw_text(366, 99, 32, 26, "ms", COLOR_TEXT_MUTED, self.font_reg, false);
            } else {
                self.draw_edit(ID_EDIT_RATE, &s.rate, en, s);
                let unit_items = combo_items(ID_COMBO_RATE_UNIT, s.input_mode);
                let unit_label = unit_items.get(s.rate_unit).copied().unwrap_or("Clicks / Second (CPS)");
                self.draw_combo(ID_COMBO_RATE_UNIT, Rect::new(112, 99, 414, 26), unit_label, en, s);
            }

            // 5. Card 2 - Target & Location
            self.draw_text(26, 156, 72, 24, "Target", lbl_col, self.font_reg, false);
            self.draw_radio(104, 156, 20, 24, is_mouse, en);
            self.draw_text(128, 156, 64, 24, "Mouse", lbl_col, self.font_reg, false);
            self.draw_radio(200, 156, 20, 24, !is_mouse, en);
            self.draw_text(224, 156, 84, 24, "Keyboard", lbl_col, self.font_reg, false);

            if is_mouse {
                let m_items = combo_items(ID_COMBO_MOUSE_BTN, s.input_mode);
                let m_label = m_items.get(s.mouse_btn).copied().unwrap_or("Left");
                self.draw_combo(ID_COMBO_MOUSE_BTN, Rect::new(316, 156, 102, 26), m_label, en, s);
            } else {
                self.draw_button(ID_BTN_KEY_TARGET, Rect::new(316, 155, 102, 26), &s.btn_key_label, en, s);
            }
            let ct_items = combo_items(ID_COMBO_CLICK_TYPE, s.input_mode);
            let ct_idx = if is_mouse {
                s.click_type.min(2)
            } else if s.click_type == 2 {
                1
            } else {
                0
            };
            let ct_label = ct_items.get(ct_idx).copied().unwrap_or("Single");
            self.draw_combo(ID_COMBO_CLICK_TYPE, Rect::new(426, 156, 100, 26), ct_label, en, s);

            let loc_lbl_col = if en && is_mouse { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED };
            let loc_en = en && is_mouse;
            let loc_edit_en = loc_en && s.location_mode == 1;
            self.draw_text(26, 193, 72, 24, "Location", loc_lbl_col, self.font_reg, false);
            self.draw_radio(104, 193, 20, 24, s.location_mode == 0, loc_en);
            self.draw_text(128, 193, 64, 24, "Current", loc_lbl_col, self.font_reg, false);
            self.draw_radio(200, 193, 20, 24, s.location_mode == 1, loc_en);
            self.draw_text(224, 193, 70, 24, "Specific", loc_lbl_col, self.font_reg, false);
            self.draw_text(300, 193, 24, 24, "X:", COLOR_TEXT_MUTED, self.font_reg, false);
            self.draw_edit(ID_EDIT_LOC_X, &s.loc_x, loc_edit_en, s);
            self.draw_text(380, 193, 24, 24, "Y:", COLOR_TEXT_MUTED, self.font_reg, false);
            self.draw_edit(ID_EDIT_LOC_Y, &s.loc_y, loc_edit_en, s);
            self.draw_button(ID_BTN_PICK_POS, Rect::new(460, 192, 66, 26), &s.btn_pick_label, loc_en, s);

            // 6. Card 3 - Repeat Amount
            let amt_label = if is_mouse {
                "Click Amount (0 = forever):"
            } else {
                "Press Amount (0 = forever):"
            };
            self.draw_text(26, 241, 236, 24, amt_label, lbl_col, self.font_reg, false);
            self.draw_edit(ID_EDIT_AMOUNT, &s.amount, en, s);

            XCopyArea(
                self.dpy,
                self.back_buf,
                self.window,
                self.gc,
                0,
                0,
                UI_CLIENT_WIDTH as c_uint,
                UI_CLIENT_HEIGHT as c_uint,
                0,
                0,
            );
            XFlush(self.dpy);
        }
    }

    unsafe fn draw_button(&self, id: usize, r: Rect, label: &str, enabled: bool, s: &UiSnapshot) {
        let is_hovered = enabled && s.hovered_id == id;
        let is_pressed = enabled && s.pressed_id == id;

        let (bg, border, text_col, use_bold) = match id {
            ID_BTN_START => {
                let text_col = rgb(255, 255, 255);
                if !enabled {
                    (rgb(39, 39, 45), rgb(63, 63, 72), rgb(113, 113, 122), true)
                } else if s.is_running {
                    let (bg, b) = if is_pressed {
                        (rgb(190, 18, 60), rgb(251, 113, 133))
                    } else if is_hovered {
                        (rgb(244, 63, 94), rgb(253, 164, 175))
                    } else {
                        (rgb(225, 29, 72), rgb(251, 113, 133))
                    };
                    (bg, b, text_col, true)
                } else {
                    let (bg, b) = if is_pressed {
                        (rgb(29, 78, 216), rgb(96, 165, 250))
                    } else if is_hovered {
                        (rgb(59, 130, 246), rgb(147, 197, 253))
                    } else {
                        (rgb(37, 99, 235), rgb(96, 165, 250))
                    };
                    (bg, b, text_col, true)
                }
            }
            ID_BTN_HOTKEYS => secondary_button_colors(s.rebind_target == RebindTarget::Hotkey, !enabled, is_pressed, is_hovered),
            ID_BTN_KEY_TARGET => secondary_button_colors(s.rebind_target == RebindTarget::TargetKey, !enabled, is_pressed, is_hovered),
            ID_BTN_PICK_POS => secondary_button_colors(s.rebind_target == RebindTarget::PickLocation, !enabled, is_pressed, is_hovered),
            _ => return,
        };

        draw_rounded_rect(self.dpy, self.back_buf, self.gc, r.x, r.y, r.w, r.h, 4, bg, border);

        if id == ID_BTN_START {
            let dot = if !enabled {
                rgb(113, 113, 122)
            } else if s.is_running {
                rgb(254, 205, 211)
            } else {
                rgb(191, 219, 254)
            };
            let cy = r.y + r.h / 2;
            XSetForeground(self.dpy, self.gc, rgb_to_x11_pixel(dot));
            XFillArc(self.dpy, self.back_buf, self.gc, r.x + 14, cy - 4, 8, 8, 0, 360 * 64);
        }

        let font = if use_bold { self.font_bold } else { self.font_reg };
        let tx = if id == ID_BTN_START { r.x + 10 } else { r.x };
        let tw = if id == ID_BTN_START { r.w - 10 } else { r.w };
        self.draw_text(tx, r.y, tw, r.h, label, text_col, font, true);
    }

    unsafe fn draw_combo(&self, id: usize, r: Rect, label: &str, enabled: bool, s: &UiSnapshot) {
        let hovered = enabled && s.hovered_id == id;
        let bg = if !enabled {
            COLOR_SURFACE_DIS
        } else if hovered {
            rgb(48, 48, 56)
        } else {
            COLOR_SURFACE
        };
        let border = if !enabled {
            COLOR_BORDER_DIS
        } else if hovered {
            rgb(88, 88, 102)
        } else {
            COLOR_BORDER_SUBTLE
        };
        let text_col = if enabled { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED };
        draw_rounded_rect(self.dpy, self.back_buf, self.gc, r.x, r.y, r.w, r.h, 3, bg, border);
        self.draw_text(r.x + 8, r.y, r.w - 24, r.h, label, text_col, self.font_reg, false);
        // Subtle dropdown chevron
        let cx = r.x + r.w - 14;
        let cy = r.y + r.h / 2 - 1;
        XSetForeground(self.dpy, self.gc, rgb_to_x11_pixel(COLOR_TEXT_MUTED));
        XDrawLine(self.dpy, self.back_buf, self.gc, cx - 3, cy - 1, cx, cy + 2);
        XDrawLine(self.dpy, self.back_buf, self.gc, cx, cy + 2, cx + 3, cy - 1);
    }

    unsafe fn draw_edit(&self, id: usize, text: &str, enabled: bool, s: &UiSnapshot) {
        let Some(r) = rect_for_edit(id) else {
            return;
        };
        let focused = enabled && s.focused_edit == id;
        let bg = if enabled { COLOR_SURFACE } else { COLOR_SURFACE_DIS };
        let border = if focused {
            rgb(56, 189, 248)
        } else if enabled {
            COLOR_BORDER_SUBTLE
        } else {
            COLOR_BORDER_DIS
        };
        draw_rounded_rect(self.dpy, self.back_buf, self.gc, r.x, r.y, r.w, r.h, 3, bg, border);

        let text_col = if enabled { rgb(255, 255, 255) } else { COLOR_TEXT_MUTED };
        self.draw_text(r.x + 2, r.y, r.w - 4, r.h, text, text_col, self.font_reg, true);

        if focused {
            let tw = text_width(self.dpy, self.font_reg, text);
            let caret_x = r.x + r.w / 2 + tw / 2 + 1;
            let caret_x = caret_x.min(r.x + r.w - 4);
            XSetForeground(self.dpy, self.gc, rgb_to_x11_pixel(rgb(255, 255, 255)));
            XDrawLine(self.dpy, self.back_buf, self.gc, caret_x, r.y + 5, caret_x, r.y + r.h - 5);
        }
    }

    unsafe fn draw_radio(&self, x: i32, y: i32, w: i32, h: i32, checked: bool, enabled: bool) {
        let cx = x + w / 2;
        let cy = y + h / 2;
        let rad = 7;
        let ring_col = if !enabled {
            COLOR_BORDER_DIS
        } else if checked {
            rgb(59, 130, 246)
        } else {
            rgb(112, 112, 128)
        };
        let fill_col = if enabled { COLOR_SURFACE } else { COLOR_SURFACE_DIS };
        XSetForeground(self.dpy, self.gc, rgb_to_x11_pixel(fill_col));
        XFillArc(self.dpy, self.back_buf, self.gc, cx - rad, cy - rad, (rad * 2) as c_uint, (rad * 2) as c_uint, 0, 360 * 64);
        XSetForeground(self.dpy, self.gc, rgb_to_x11_pixel(ring_col));
        XDrawArc(self.dpy, self.back_buf, self.gc, cx - rad, cy - rad, (rad * 2) as c_uint, (rad * 2) as c_uint, 0, 360 * 64);

        if checked {
            let dot_col = if enabled { rgb(59, 130, 246) } else { rgb(96, 110, 140) };
            XSetForeground(self.dpy, self.gc, rgb_to_x11_pixel(dot_col));
            XFillArc(self.dpy, self.back_buf, self.gc, cx - 3, cy - 3, 7, 7, 0, 360 * 64);
        }
    }

    unsafe fn draw_text(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        text: &str,
        color: u32,
        font: *mut XftFont,
        centered: bool,
    ) {
        draw_xft_text(self.dpy, self.visual, self.cmap, self.xft_draw, font, x, y, w, h, text, color, centered);
    }

    pub fn show_popup_menu(&self, root_x: i32, root_y: i32, width: i32, items: &[&str], selected: Option<usize>, hovered: Option<usize>) {
        let item_h = 26;
        let height = (items.len() as i32) * item_h + 4;
        unsafe {
            XMoveResizeWindow(self.dpy, self.popup_win, root_x, root_y, width as c_uint, height as c_uint);
            XMapRaised(self.dpy, self.popup_win);
            self.render_popup_menu(width, items, selected, hovered);
        }
    }

    pub fn render_popup_menu(&self, width: i32, items: &[&str], selected: Option<usize>, hovered: Option<usize>) {
        let item_h = 26;
        let height = (items.len() as i32) * item_h + 4;
        unsafe {
            let draw = XftDrawCreate(self.dpy, self.popup_win, self.visual, self.cmap);
            fill_rect(self.dpy, self.popup_win, self.gc, 0, 0, width, height, COLOR_SURFACE);
            for (idx, item) in items.iter().enumerate() {
                let iy = 2 + (idx as i32) * item_h;
                let is_hov = hovered == Some(idx);
                let is_sel = selected == Some(idx);
                if is_hov {
                    fill_rect(self.dpy, self.popup_win, self.gc, 2, iy, width - 4, item_h, rgb(37, 99, 235));
                } else if is_sel {
                    fill_rect(self.dpy, self.popup_win, self.gc, 2, iy, width - 4, item_h, rgb(48, 48, 58));
                }
                draw_xft_text(
                    self.dpy,
                    self.visual,
                    self.cmap,
                    draw,
                    self.font_reg,
                    10,
                    iy,
                    width - 16,
                    item_h,
                    item,
                    COLOR_TEXT_PRIMARY,
                    false,
                );
            }
            XftDrawDestroy(draw);
            XFlush(self.dpy);
        }
    }

    pub fn hide_popup_menu(&self) {
        unsafe {
            XUnmapWindow(self.dpy, self.popup_win);
            XFlush(self.dpy);
        }
    }

    pub fn show_tooltip(&mut self, root_x: i32, root_y: i32, text: &str) {
        let lines: Vec<&str> = text.lines().collect();
        unsafe {
            let mut max_w = 0i32;
            for line in &lines {
                max_w = max_w.max(text_width(self.dpy, self.font_small, line));
            }
            let w = (max_w + 16).min(360).max(80);
            let line_h = 17;
            let h = (lines.len() as i32) * line_h + 10;

            let sw = XDisplayWidth(self.dpy, self.screen);
            let sh = XDisplayHeight(self.dpy, self.screen);
            let tx = (root_x + 12).min(sw - w - 6).max(4);
            let ty = if root_y + 20 + h > sh {
                (root_y - h - 8).max(4)
            } else {
                root_y + 20
            };

            XMoveResizeWindow(self.dpy, self.tooltip_win, tx, ty, w as c_uint, h as c_uint);
            XMapRaised(self.dpy, self.tooltip_win);
            let draw = XftDrawCreate(self.dpy, self.tooltip_win, self.visual, self.cmap);
            fill_rect(self.dpy, self.tooltip_win, self.gc, 0, 0, w, h, COLOR_CARD);
            for (i, line) in lines.iter().enumerate() {
                draw_xft_text(
                    self.dpy,
                    self.visual,
                    self.cmap,
                    draw,
                    self.font_small,
                    8,
                    5 + (i as i32) * line_h,
                    w - 16,
                    line_h,
                    line,
                    COLOR_TEXT_PRIMARY,
                    false,
                );
            }
            XftDrawDestroy(draw);
            XFlush(self.dpy);
            self.tooltip_visible = true;
        }
    }

    pub fn hide_tooltip(&mut self) {
        if self.tooltip_visible {
            unsafe {
                XUnmapWindow(self.dpy, self.tooltip_win);
                XFlush(self.dpy);
            }
            self.tooltip_visible = false;
        }
    }

    pub fn show_dialog(&self, title: &str, message: &str, yes_no: bool) -> bool {
        let lines: Vec<&str> = message.lines().collect();
        let w = 380i32;
        let line_h = 19i32;
        let h = (110 + (lines.len() as i32) * line_h).max(150);

        unsafe {
            let mut parent_x = 100;
            let mut parent_y = 100;
            let mut attrs = XWindowAttributes::default();
            if XGetWindowAttributes(self.dpy, self.window, &mut attrs) != 0 {
                let mut abs_x = 0;
                let mut abs_y = 0;
                let mut child = 0;
                if XTranslateCoordinates(self.dpy, self.window, self.root, 0, 0, &mut abs_x, &mut abs_y, &mut child) != 0 {
                    parent_x = abs_x + (attrs.width - w) / 2;
                    parent_y = abs_y + (attrs.height - h) / 2;
                }
            }

            let dlg = XCreateSimpleWindow(
                self.dpy,
                self.root,
                parent_x,
                parent_y,
                w as c_uint,
                h as c_uint,
                0,
                rgb_to_x11_pixel(COLOR_BG),
                rgb_to_x11_pixel(COLOR_BG),
            );
            if let Ok(c_title) = CString::new(title) {
                XStoreName(self.dpy, dlg, c_title.as_ptr());
            }
            let mut hints = XSizeHints {
                flags: P_MIN_SIZE | P_MAX_SIZE | P_POSITION,
                x: parent_x,
                y: parent_y,
                min_width: w,
                min_height: h,
                max_width: w,
                max_height: h,
                ..Default::default()
            };
            XSetWMNormalHints(self.dpy, dlg, &mut hints);
            let mut del = [self.wm_delete_atom];
            XSetWMProtocols(self.dpy, dlg, del.as_mut_ptr(), 1);
            XSelectInput(
                self.dpy,
                dlg,
                EXPOSURE_MASK | BUTTON_PRESS_MASK | BUTTON_RELEASE_MASK | POINTER_MOTION_MASK | KEY_PRESS_MASK,
            );
            XMapRaised(self.dpy, dlg);

            let btn1 = if yes_no {
                Rect::new(w - 220, h - 46, 100, 30)
            } else {
                Rect::new(w - 106, h - 46, 90, 30)
            };
            let btn2 = Rect::new(w - 110, h - 46, 94, 30);

            let mut hovered = 0usize;
            let draw_dlg = |hov: usize| {
                let draw = XftDrawCreate(self.dpy, dlg, self.visual, self.cmap);
                fill_rect(self.dpy, dlg, self.gc, 0, 0, w, h, COLOR_BG);
                draw_rounded_rect(self.dpy, dlg, self.gc, 12, 12, w - 24, h - 68, 4, COLOR_CARD, COLOR_CARD_BORDER);
                for (i, line) in lines.iter().enumerate() {
                    draw_xft_text(
                        self.dpy,
                        self.visual,
                        self.cmap,
                        draw,
                        self.font_reg,
                        24,
                        24 + (i as i32) * line_h,
                        w - 48,
                        line_h,
                        line,
                        COLOR_TEXT_PRIMARY,
                        false,
                    );
                }

                let b1_bg = if hov == 1 { rgb(59, 130, 246) } else { rgb(37, 99, 235) };
                draw_rounded_rect(self.dpy, dlg, self.gc, btn1.x, btn1.y, btn1.w, btn1.h, 4, b1_bg, rgb(96, 165, 250));
                draw_xft_text(
                    self.dpy,
                    self.visual,
                    self.cmap,
                    draw,
                    self.font_bold,
                    btn1.x,
                    btn1.y,
                    btn1.w,
                    btn1.h,
                    if yes_no { "Update Now" } else { "OK" },
                    rgb(255, 255, 255),
                    true,
                );

                if yes_no {
                    let b2_bg = if hov == 2 { rgb(50, 50, 58) } else { rgb(39, 39, 45) };
                    draw_rounded_rect(self.dpy, dlg, self.gc, btn2.x, btn2.y, btn2.w, btn2.h, 4, b2_bg, COLOR_BORDER_SUBTLE);
                    draw_xft_text(
                        self.dpy,
                        self.visual,
                        self.cmap,
                        draw,
                        self.font_reg,
                        btn2.x,
                        btn2.y,
                        btn2.w,
                        btn2.h,
                        "Later",
                        COLOR_TEXT_PRIMARY,
                        true,
                    );
                }
                XftDrawDestroy(draw);
                XFlush(self.dpy);
            };

            draw_dlg(hovered);
            let result: bool;
            let mut ev = XEvent::default();
            loop {
                XNextEvent(self.dpy, &mut ev);
                match ev.r#type {
                    EXPOSE => draw_dlg(hovered),
                    MOTION_NOTIFY => {
                        let m = ev.xmotion;
                        if m.window == dlg {
                            let new_hov = if btn1.contains(m.x, m.y) {
                                1
                            } else if yes_no && btn2.contains(m.x, m.y) {
                                2
                            } else {
                                0
                            };
                            if new_hov != hovered {
                                hovered = new_hov;
                                draw_dlg(hovered);
                            }
                        }
                    }
                    BUTTON_RELEASE => {
                        let b = ev.xbutton;
                        if b.window == dlg && b.button == 1 {
                            if btn1.contains(b.x, b.y) {
                                result = true;
                                break;
                            }
                            if yes_no && btn2.contains(b.x, b.y) {
                                result = false;
                                break;
                            }
                        }
                    }
                    KEY_PRESS => {
                        let mut k = ev.xkey;
                        let sym = XkbKeycodeToKeysym(self.dpy, k.keycode as u8, 0, 0);
                        let _ = &mut k;
                        if sym == 0xFF0D {
                            result = true;
                            break;
                        } else if sym == 0xFF1B {
                            result = false;
                            break;
                        }
                    }
                    CLIENT_MESSAGE => {
                        let c = ev.xclient;
                        if c.window == dlg && (c.data[0] as Atom) == self.wm_delete_atom {
                            result = false;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            XDestroyWindow(self.dpy, dlg);
            XFlush(self.dpy);
            result
        }
    }
}

impl Drop for X11Ui {
    fn drop(&mut self) {
        unsafe {
            if !self.xft_draw.is_null() {
                XftDrawDestroy(self.xft_draw);
            }
            if !self.font_reg.is_null() {
                XftFontClose(self.dpy, self.font_reg);
            }
            if !self.font_bold.is_null() {
                XftFontClose(self.dpy, self.font_bold);
            }
            if !self.font_small.is_null() {
                XftFontClose(self.dpy, self.font_small);
            }
            if self.popup_win != 0 {
                XDestroyWindow(self.dpy, self.popup_win);
            }
            if self.tooltip_win != 0 {
                XDestroyWindow(self.dpy, self.tooltip_win);
            }
            if !self.gc.is_null() {
                XFreeGC(self.dpy, self.gc);
            }
            if self.back_buf != 0 {
                XFreePixmap(self.dpy, self.back_buf);
            }
            if self.window != 0 {
                XDestroyWindow(self.dpy, self.window);
            }
            if !self.dpy.is_null() {
                XCloseDisplay(self.dpy);
            }
        }
    }
}

unsafe fn open_font(dpy: *mut Display, screen: c_int, names: &[&str]) -> *mut XftFont {
    for &name in names {
        if let Ok(c) = CString::new(name) {
            let f = XftFontOpenName(dpy, screen, c.as_ptr());
            if !f.is_null() {
                return f;
            }
        }
    }
    null_mut()
}

unsafe fn set_window_icon(dpy: *mut Display, window: Window) {
    let icon_atom = XInternAtom(dpy, b"_NET_WM_ICON\0".as_ptr() as *const i8, 0);
    if icon_atom == 0 {
        return;
    }
    let mut data: Vec<c_ulong> = Vec::with_capacity(2 + 32 * 32 + 2 + 64 * 64);
    for (dim, bytes) in [(32usize, ICON_32_ARGB), (64usize, ICON_64_ARGB)] {
        data.push(dim as c_ulong);
        data.push(dim as c_ulong);
        for chunk in bytes.chunks_exact(4) {
            let argb = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            data.push(argb as c_ulong);
        }
    }
    XChangeProperty(
        dpy,
        window,
        icon_atom,
        XA_CARDINAL,
        32,
        PROP_MODE_REPLACE,
        data.as_ptr() as *const u8,
        data.len() as c_int,
    );
}

unsafe fn fill_rect(dpy: *mut Display, d: Drawable, gc: GC, x: i32, y: i32, w: i32, h: i32, color: u32) {
    XSetForeground(dpy, gc, rgb_to_x11_pixel(color));
    XFillRectangle(dpy, d, gc, x, y, w.max(0) as c_uint, h.max(0) as c_uint);
}

unsafe fn draw_rounded_rect(
    dpy: *mut Display,
    d: Drawable,
    gc: GC,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    r: i32,
    fill: u32,
    border: u32,
) {
    let r = r.min(w / 2).min(h / 2).max(1);
    let d_arc = (r * 2) as c_uint;

    // Fill interior
    XSetForeground(dpy, gc, rgb_to_x11_pixel(fill));
    XFillRectangle(dpy, d, gc, x + r, y, (w - r * 2).max(0) as c_uint, h.max(0) as c_uint);
    XFillRectangle(dpy, d, gc, x, y + r, w.max(0) as c_uint, (h - r * 2).max(0) as c_uint);
    XFillArc(dpy, d, gc, x, y, d_arc, d_arc, 90 * 64, 90 * 64);
    XFillArc(dpy, d, gc, x + w - r * 2, y, d_arc, d_arc, 0, 90 * 64);
    XFillArc(dpy, d, gc, x, y + h - r * 2, d_arc, d_arc, 180 * 64, 90 * 64);
    XFillArc(dpy, d, gc, x + w - r * 2, y + h - r * 2, d_arc, d_arc, 270 * 64, 90 * 64);

    // Stroke 1px border
    XSetLineAttributes(dpy, gc, 1, LINE_SOLID, CAP_ROUND, JOIN_ROUND);
    XSetForeground(dpy, gc, rgb_to_x11_pixel(border));
    XDrawLine(dpy, d, gc, x + r, y, x + w - r - 1, y);
    XDrawLine(dpy, d, gc, x + r, y + h - 1, x + w - r - 1, y + h - 1);
    XDrawLine(dpy, d, gc, x, y + r, x, y + h - r - 1);
    XDrawLine(dpy, d, gc, x + w - 1, y + r, x + w - 1, y + h - r - 1);
    XDrawArc(dpy, d, gc, x, y, d_arc - 1, d_arc - 1, 90 * 64, 90 * 64);
    XDrawArc(dpy, d, gc, x + w - r * 2, y, d_arc - 1, d_arc - 1, 0, 90 * 64);
    XDrawArc(dpy, d, gc, x, y + h - r * 2, d_arc - 1, d_arc - 1, 180 * 64, 90 * 64);
    XDrawArc(dpy, d, gc, x + w - r * 2, y + h - r * 2, d_arc - 1, d_arc - 1, 270 * 64, 90 * 64);
}

unsafe fn text_width(dpy: *mut Display, font: *mut XftFont, text: &str) -> i32 {
    if font.is_null() || text.is_empty() {
        return 0;
    }
    let mut ext = XGlyphInfo::default();
    XftTextExtentsUtf8(dpy, font, text.as_ptr(), text.len() as c_int, &mut ext);
    ext.x_off as i32
}

unsafe fn draw_xft_text(
    dpy: *mut Display,
    visual: *mut Visual,
    cmap: Colormap,
    draw: *mut XftDraw,
    font: *mut XftFont,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: &str,
    color: u32,
    centered: bool,
) {
    if draw.is_null() || font.is_null() || text.is_empty() {
        return;
    }
    let xr = rgb_to_xrender(color);
    let mut xft_col = XftColor::default();
    if XftColorAllocValue(dpy, visual, cmap, &xr, &mut xft_col) == 0 {
        return;
    }
    let mut ext = XGlyphInfo::default();
    XftTextExtentsUtf8(dpy, font, text.as_ptr(), text.len() as c_int, &mut ext);
    let draw_x = if centered {
        x + ((w - ext.x_off as i32) / 2).max(0)
    } else {
        x
    };
    // Approximate baseline centering (cap height ~ 10-11px for 10pt sans)
    let baseline_y = y + (h + 10) / 2;
    XftDrawStringUtf8(
        draw,
        &xft_col,
        font,
        draw_x,
        baseline_y,
        text.as_ptr(),
        text.len() as c_int,
    );
    XftColorFree(dpy, visual, cmap, &mut xft_col);
}
