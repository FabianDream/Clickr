use std::collections::VecDeque;
use std::ffi::{c_char, c_int, c_uint, c_void};
use std::ptr::null_mut;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::ui::*;
use super::x11::*;
use crate::clicker::*;
use crate::hotkeys::*;
use crate::keys::{keysym_to_vk, vk_to_keysym, VK_ESCAPE, VK_RETURN, VK_SPACE};
use crate::settings::*;
use crate::ui::*;
use crate::updater::{self, UpdateInfo, UpdateStatus};

enum LinuxEvent {
    WorkerStopped,
    HotkeyChanged(u32),
    RebindChanged(RebindTarget),
    MouseMonitorChanged,
    UpdateAvailable(UpdateInfo),
    UpdateNotFound(bool),
    UpdateCheckFailed(bool, String),
    UpdateInstallResult(Result<(), String>),
}

static EVENT_QUEUE: Mutex<VecDeque<LinuxEvent>> = Mutex::new(VecDeque::new());
static WAKE_WRITE_FD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);

fn push_event(ev: LinuxEvent) {
    if let Ok(mut q) = EVENT_QUEUE.lock() {
        q.push_back(ev);
    }
    let fd = WAKE_WRITE_FD.load(std::sync::atomic::Ordering::Acquire);
    if fd >= 0 {
        let byte: u8 = 1;
        unsafe {
            let _ = write(fd, &byte as *const u8 as *const c_void, 1);
        }
    }
}

pub fn notify_worker_stopped() {
    push_event(LinuxEvent::WorkerStopped);
}

pub fn notify_hotkey_changed(vk: u32) {
    push_event(LinuxEvent::HotkeyChanged(vk));
}

pub fn notify_rebind_changed(target: RebindTarget) {
    push_event(LinuxEvent::RebindChanged(target));
}

pub fn notify_mouse_monitor_changed() {
    push_event(LinuxEvent::MouseMonitorChanged);
}

fn parse_u64_or_0(s: &str) -> u64 {
    s.trim().parse::<u64>().unwrap_or(0)
}

fn parse_u64_or_default(s: &str, def: u64) -> u64 {
    s.trim().parse::<u64>().unwrap_or(def)
}

fn parse_i32_or_0(s: &str) -> i32 {
    s.trim().parse::<i32>().unwrap_or(0)
}

fn parse_f64_or_default(s: &str, def: f64) -> f64 {
    let s = s.trim();
    if let Ok(val) = s.parse::<f64>() {
        if val > 0.0 && !val.is_nan() && !val.is_infinite() {
            return val;
        }
    }
    def
}

fn non_empty_or(s: &str, default: &str) -> String {
    if s.is_empty() { default.to_string() } else { s.to_string() }
}

fn spawn_small_thread<F>(f: F)
where
    F: FnOnce() + Send + 'static,
{
    let _ = std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(f);
}

struct ActivePopup {
    combo_id: usize, // 0 = right-click context menu
    width: i32,
    items: Vec<&'static str>,
    selected: Option<usize>,
    hovered: Option<usize>,
}

struct LinuxApp {
    ui: X11Ui,
    state: AppState,
    last_saved_settings: Option<AppSettings>,
    rate_unit: usize,
    mouse_btn: usize,
    click_type: usize,
    hr: String,
    min: String,
    sec: String,
    ms: String,
    rate: String,
    loc_x: String,
    loc_y: String,
    amount: String,

    hovered_id: usize,
    pressed_id: usize,
    focused_edit: usize,
    edit_replace_on_type: bool,
    btn_hotkeys_label: String,
    btn_key_label: String,
    btn_pick_label: String,

    grabbed_hotkey_kc: Option<u8>,
    hotkey_held: bool,
    xi_opcode: Option<i32>,
    xtest_pointer_id: Option<i32>,
    pick_cursor: Cursor,

    hover_started: Option<Instant>,
    hover_mouse_root: (i32, i32),
    active_popup: Option<ActivePopup>,
    should_quit: bool,
}

impl LinuxApp {
    fn snapshot(&self) -> UiSnapshot {
        UiSnapshot {
            is_running: self.state.is_running,
            rebind_target: self.state.rebind_target,
            timing_mode: self.state.timing_mode,
            input_mode: self.state.input_mode,
            location_mode: self.state.location_mode,
            trigger_mode: self.state.trigger_mode as usize,
            rate_unit: self.rate_unit,
            mouse_btn: self.mouse_btn,
            click_type: self.click_type,
            hotkey: self.state.hotkey,
            target_key: self.state.target_key,
            hr: self.hr.clone(),
            min: self.min.clone(),
            sec: self.sec.clone(),
            ms: self.ms.clone(),
            rate: self.rate.clone(),
            loc_x: self.loc_x.clone(),
            loc_y: self.loc_y.clone(),
            amount: self.amount.clone(),
            hovered_id: self.hovered_id,
            pressed_id: self.pressed_id,
            focused_edit: self.focused_edit,
            btn_hotkeys_label: self.btn_hotkeys_label.clone(),
            btn_key_label: self.btn_key_label.clone(),
            btn_pick_label: self.btn_pick_label.clone(),
        }
    }

    fn redraw(&self) {
        self.ui.render_main(&self.snapshot());
    }

    fn sync_bounds(&mut self) {
        unsafe {
            let mut attrs = XWindowAttributes::default();
            if XGetWindowAttributes(self.ui.dpy, self.ui.window, &mut attrs) != 0 {
                let mut abs_x = 0;
                let mut abs_y = 0;
                let mut child = 0;
                if XTranslateCoordinates(
                    self.ui.dpy,
                    self.ui.window,
                    self.ui.root,
                    0,
                    0,
                    &mut abs_x,
                    &mut abs_y,
                    &mut child,
                ) != 0
                {
                    self.state.pos_x = abs_x;
                    self.state.pos_y = abs_y;
                    update_window_bounds(
                        abs_x,
                        abs_y,
                        abs_x + attrs.width,
                        abs_y + attrs.height,
                    );
                }
            }
        }
    }

    fn save_current_settings(&mut self) {
        let mut settings = AppSettings {
            hotkey: self.state.hotkey,
            target_key: self.state.target_key,
            trigger_mode: self.state.trigger_mode,
            timing_mode: self.state.timing_mode,
            hr: non_empty_or(&self.hr, "0"),
            min: non_empty_or(&self.min, "0"),
            sec: non_empty_or(&self.sec, "0"),
            ms: non_empty_or(&self.ms, "100"),
            rate: non_empty_or(&self.rate, "50"),
            rate_unit: self.rate_unit,
            input_mode: self.state.input_mode,
            mouse_btn: self.mouse_btn,
            click_type: self.click_type,
            location_mode: self.state.location_mode,
            target_x: parse_i32_or_0(&self.loc_x),
            target_y: parse_i32_or_0(&self.loc_y),
            click_amount: non_empty_or(&self.amount, "0"),
            pos_x: self.state.pos_x,
            pos_y: self.state.pos_y,
        };
        clamp_settings_limits(&mut settings);
        if self.last_saved_settings.as_ref() == Some(&settings) {
            return;
        }
        save_settings(&settings);
        self.last_saved_settings = Some(settings);
    }

    fn apply_global_hotkey(&mut self, vk: u32) {
        unsafe {
            if let Some(old_kc) = self.grabbed_hotkey_kc.take() {
                for mods in [0, LOCK_MASK, MOD2_MASK, LOCK_MASK | MOD2_MASK] {
                    XUngrabKey(self.ui.dpy, old_kc as c_int, mods, self.ui.root);
                }
            }
            if vk > 0 {
                if let Some(sym) = vk_to_keysym(vk as u16) {
                    let kc = XKeysymToKeycode(self.ui.dpy, sym);
                    if kc != 0 {
                        for mods in [0, LOCK_MASK, MOD2_MASK, LOCK_MASK | MOD2_MASK] {
                            XGrabKey(
                                self.ui.dpy,
                                kc as c_int,
                                mods,
                                self.ui.root,
                                0,
                                GRAB_MODE_ASYNC,
                                GRAB_MODE_ASYNC,
                            );
                        }
                        self.grabbed_hotkey_kc = Some(kc);
                    }
                }
            }
            XFlush(self.ui.dpy);
        }
    }

    fn apply_rebind_grab(&self, target: RebindTarget) {
        unsafe {
            if target == RebindTarget::None {
                XUngrabKeyboard(self.ui.dpy, CURRENT_TIME);
                XUngrabPointer(self.ui.dpy, CURRENT_TIME);
            } else if target == RebindTarget::PickLocation {
                XGrabKeyboard(
                    self.ui.dpy,
                    self.ui.root,
                    0,
                    GRAB_MODE_ASYNC,
                    GRAB_MODE_ASYNC,
                    CURRENT_TIME,
                );
                XGrabPointer(
                    self.ui.dpy,
                    self.ui.root,
                    0,
                    (BUTTON_PRESS_MASK | BUTTON_RELEASE_MASK) as c_uint,
                    GRAB_MODE_ASYNC,
                    GRAB_MODE_ASYNC,
                    0,
                    self.pick_cursor,
                    CURRENT_TIME,
                );
            } else {
                XGrabKeyboard(
                    self.ui.dpy,
                    self.ui.root,
                    0,
                    GRAB_MODE_ASYNC,
                    GRAB_MODE_ASYNC,
                    CURRENT_TIME,
                );
            }
            XFlush(self.ui.dpy);
        }
    }

    fn start_clicker(&mut self) {
        if self.state.is_running {
            return;
        }
        self.focused_edit = 0;

        let timing_mode = if self.state.timing_mode == 0 {
            TimingMode::Interval
        } else {
            TimingMode::Rate
        };
        let hr = parse_u64_or_0(&self.hr);
        let min = parse_u64_or_0(&self.min);
        let sec = parse_u64_or_0(&self.sec);
        let mut ms = parse_u64_or_default(&self.ms, 100);
        if timing_mode == TimingMode::Interval && hr == 0 && min == 0 && sec == 0 && ms < 10 {
            ms = 10;
            self.ms = "10".to_string();
        }

        let rate_unit = RateUnit::from_index(self.rate_unit);
        let raw_rate = parse_f64_or_default(&self.rate, 50.0);
        let max_rate = rate_unit.max_safe_rate();
        let rate = if raw_rate > max_rate {
            self.rate = format!("{}", max_rate as u64);
            max_rate
        } else {
            raw_rate
        };

        let interval = calculate_interval(timing_mode, hr, min, sec, ms, rate, rate_unit);

        let trigger_mode = match self.state.trigger_mode {
            1 => TriggerMode::Hold,
            2 => TriggerMode::HoldMouse,
            _ => TriggerMode::Toggle,
        };

        let click_type = match self.click_type {
            1 => ClickType::Double,
            2 => ClickType::Hold,
            _ => ClickType::Single,
        };

        let click_target = if self.state.input_mode == 0 {
            let btn = match self.mouse_btn {
                1 => MouseButton::Right,
                2 => MouseButton::Middle,
                _ => MouseButton::Left,
            };
            ClickTarget::Mouse(btn, click_type)
        } else {
            ClickTarget::Keyboard(self.state.target_key, click_type)
        };
        self.state.current_target = Some(click_target);

        let location = if self.state.input_mode == 0 && self.state.location_mode == 1 {
            MouseLocation::Specific(parse_i32_or_0(&self.loc_x), parse_i32_or_0(&self.loc_y))
        } else {
            MouseLocation::Current
        };

        let amount = parse_u64_or_0(&self.amount);
        let config = ClickerConfig {
            target: click_target,
            location,
            trigger_mode,
            hotkey: self.state.hotkey,
            interval,
            amount,
        };

        let signal = Arc::new(WorkerSignal::new());
        self.state.worker_signal = Some(signal.clone());
        self.state.is_running = true;

        if trigger_mode == TriggerMode::HoldMouse {
            let btn_to_monitor = if self.state.input_mode == 0 {
                self.mouse_btn as u32
            } else {
                0
            };
            start_mouse_hold_monitor(btn_to_monitor, signal.clone());
            // Check initial physical state of that mouse button
            if let Some((_, _, mask)) = query_pointer_root(self.ui.dpy) {
                let bmask = x11_button_mask_from_index(btn_to_monitor);
                set_physical_mouse_down((mask & bmask) != 0);
            }
        }

        self.save_current_settings();
        self.redraw();

        let win_raw = self.ui.window as isize;
        spawn_small_thread(move || {
            run_worker_loop(win_raw, signal, config);
        });
    }

    fn stop_clicker(&mut self) {
        if !self.state.is_running {
            return;
        }
        stop_mouse_hold_monitor();
        self.state.is_running = false;
        if let Some(signal) = self.state.worker_signal.take() {
            signal.stop();
        }
        self.state.current_target = None;
        self.redraw();
    }

    fn toggle_clicker(&mut self) {
        if self.state.is_running {
            self.stop_clicker();
        } else {
            self.start_clicker();
        }
    }

    fn cancel_active_rebind(&mut self) {
        if self.state.rebind_target == RebindTarget::None {
            return;
        }
        stop_rebind();
        self.apply_rebind_grab(RebindTarget::None);
        match self.state.rebind_target {
            RebindTarget::Hotkey => self.btn_hotkeys_label = "Set Hotkey".to_string(),
            RebindTarget::TargetKey => {
                let name = vk_to_string(self.state.target_key as u32);
                self.btn_key_label = format!("Key: {}", name);
            }
            RebindTarget::PickLocation => self.btn_pick_label = "Pick".to_string(),
            RebindTarget::None => {}
        }
        self.state.rebind_target = RebindTarget::None;
        self.redraw();
    }

    fn toggle_rebind_mode(&mut self, target: RebindTarget) {
        if self.state.rebind_target == target {
            self.cancel_active_rebind();
            return;
        }
        self.cancel_active_rebind();
        self.state.rebind_target = target;
        match target {
            RebindTarget::Hotkey => {
                self.btn_hotkeys_label = "Press key...".to_string();
                start_rebind(RebindTarget::Hotkey);
            }
            RebindTarget::TargetKey => {
                self.btn_key_label = "Press key...".to_string();
                start_rebind(RebindTarget::TargetKey);
            }
            RebindTarget::PickLocation => {
                self.btn_pick_label = "Click...".to_string();
                start_pick_location();
            }
            RebindTarget::None => {}
        }
        self.apply_rebind_grab(target);
        self.redraw();
    }

    fn set_timing_mode(&mut self, mode: u32) {
        if self.state.is_running || self.state.timing_mode == mode {
            return;
        }
        self.state.timing_mode = mode;
        self.focused_edit = 0;
        self.save_current_settings();
        self.redraw();
    }

    fn set_input_mode(&mut self, mode: u32) {
        if self.state.is_running || self.state.input_mode == mode {
            return;
        }
        self.state.input_mode = mode;
        self.focused_edit = 0;
        if mode == 1 {
            if self.click_type == 1 {
                self.click_type = 0;
            }
            if self.state.trigger_mode > 1 {
                self.state.trigger_mode = 1;
            }
        }
        self.save_current_settings();
        self.redraw();
    }

    fn set_location_mode(&mut self, mode: u32) {
        if self.state.is_running || self.state.input_mode != 0 || self.state.location_mode == mode {
            return;
        }
        self.state.location_mode = mode;
        self.focused_edit = 0;
        self.save_current_settings();
        self.redraw();
    }

    fn handle_key_captured(&mut self, vk: u32) {
        let target = self.state.rebind_target;
        stop_rebind();
        self.apply_rebind_grab(RebindTarget::None);
        self.state.rebind_target = RebindTarget::None;

        if target == RebindTarget::Hotkey {
            if vk != VK_ESCAPE as u32 {
                if vk == self.state.target_key as u32 {
                    unsafe {
                        XBell(self.ui.dpy, 0);
                    }
                    self.btn_hotkeys_label = "Key in use!".to_string();
                    self.state.rebind_target = RebindTarget::Hotkey;
                    start_rebind(RebindTarget::Hotkey);
                    self.apply_rebind_grab(RebindTarget::Hotkey);
                    self.redraw();
                    return;
                }
                unregister_start_stop_hotkey();
                register_start_stop_hotkey(vk);
                self.apply_global_hotkey(vk);
                self.state.hotkey = vk;
                self.save_current_settings();
            }
            self.btn_hotkeys_label = "Set Hotkey".to_string();
        } else if target == RebindTarget::TargetKey {
            if vk != VK_ESCAPE as u32 {
                if vk == self.state.hotkey {
                    unsafe {
                        XBell(self.ui.dpy, 0);
                    }
                    self.btn_key_label = "Key in use!".to_string();
                    self.state.rebind_target = RebindTarget::TargetKey;
                    start_rebind(RebindTarget::TargetKey);
                    self.apply_rebind_grab(RebindTarget::TargetKey);
                    self.redraw();
                    return;
                }
                self.state.target_key = vk as u16;
                self.save_current_settings();
            }
            let name = vk_to_string(self.state.target_key as u32);
            self.btn_key_label = format!("Key: {}", name);
        } else if target == RebindTarget::PickLocation {
            self.btn_pick_label = "Pick".to_string();
        }
        self.redraw();
    }

    fn handle_location_captured(&mut self, x: i32, y: i32) {
        stop_rebind();
        self.apply_rebind_grab(RebindTarget::None);
        self.state.rebind_target = RebindTarget::None;
        self.btn_pick_label = "Pick".to_string();
        self.state.target_x = x;
        self.state.target_y = y;
        self.loc_x = x.to_string();
        self.loc_y = y.to_string();
        self.state.location_mode = 1;
        self.save_current_settings();
        self.redraw();
    }

    fn open_combo(&mut self, id: usize) {
        let Some(r) = combo_rect(id) else {
            return;
        };
        let items = combo_items(id, self.state.input_mode);
        if items.is_empty() {
            return;
        }
        let selected = match id {
            ID_COMBO_TRIGGER_MODE => Some(self.state.trigger_mode as usize),
            ID_COMBO_RATE_UNIT => Some(self.rate_unit),
            ID_COMBO_MOUSE_BTN => Some(self.mouse_btn),
            ID_COMBO_CLICK_TYPE => {
                if self.state.input_mode == 0 {
                    Some(self.click_type.min(2))
                } else {
                    Some(if self.click_type == 2 { 1 } else { 0 })
                }
            }
            _ => None,
        };
        let mut root_x = 0;
        let mut root_y = 0;
        let mut child = 0;
        unsafe {
            XTranslateCoordinates(self.ui.dpy, self.ui.window, self.ui.root, r.x, r.y + r.h + 2, &mut root_x, &mut root_y, &mut child);
        }
        self.ui.show_popup_menu(root_x, root_y, r.w, &items, selected, selected);
        self.active_popup = Some(ActivePopup {
            combo_id: id,
            width: r.w,
            items,
            selected,
            hovered: selected,
        });
    }

    fn open_context_menu(&mut self, root_x: i32, root_y: i32) {
        let items = vec!["Check for Updates..."];
        let w = 166;
        self.ui.show_popup_menu(root_x, root_y, w, &items, None, None);
        self.active_popup = Some(ActivePopup {
            combo_id: 0,
            width: w,
            items,
            selected: None,
            hovered: None,
        });
    }

    fn close_popup(&mut self) {
        if self.active_popup.take().is_some() {
            self.ui.hide_popup_menu();
        }
    }

    fn trigger_update_check(&mut self, is_manual: bool) {
        if matches!(self.state.update_status, UpdateStatus::Checking | UpdateStatus::Downloading) {
            return;
        }
        self.state.update_status = UpdateStatus::Checking;
        spawn_update_check(is_manual, 0);
    }

    fn edit_string_mut(&mut self, id: usize) -> Option<&mut String> {
        match id {
            ID_EDIT_HR => Some(&mut self.hr),
            ID_EDIT_MIN => Some(&mut self.min),
            ID_EDIT_SEC => Some(&mut self.sec),
            ID_EDIT_MS => Some(&mut self.ms),
            ID_EDIT_RATE => Some(&mut self.rate),
            ID_EDIT_LOC_X => Some(&mut self.loc_x),
            ID_EDIT_LOC_Y => Some(&mut self.loc_y),
            ID_EDIT_AMOUNT => Some(&mut self.amount),
            _ => None,
        }
    }

    fn handle_edit_keypress(&mut self, kev: &mut XKeyEvent) {
        let id = self.focused_edit;
        if id == 0 || self.state.is_running {
            return;
        }
        let mut buf = [0u8; 16];
        let mut sym: KeySym = 0;
        let len = unsafe {
            XLookupString(
                kev as *mut XKeyEvent,
                buf.as_mut_ptr() as *mut c_char,
                buf.len() as c_int,
                &mut sym,
                null_mut(),
            )
        };

        if sym == 0xFF0D || sym == 0xFF8D || sym == 0xFF1B {
            self.focused_edit = 0;
            self.save_current_settings();
            self.redraw();
            return;
        }
        if sym == 0xFF09 {
            // Tab to next edit
            let order: &[usize] = if self.state.timing_mode == 0 {
                &[ID_EDIT_HR, ID_EDIT_MIN, ID_EDIT_SEC, ID_EDIT_MS, ID_EDIT_LOC_X, ID_EDIT_LOC_Y, ID_EDIT_AMOUNT]
            } else {
                &[ID_EDIT_RATE, ID_EDIT_LOC_X, ID_EDIT_LOC_Y, ID_EDIT_AMOUNT]
            };
            if let Some(pos) = order.iter().position(|&x| x == id) {
                for offset in 1..=order.len() {
                    let cand = order[(pos + offset) % order.len()];
                    let loc_ok = !(cand == ID_EDIT_LOC_X || cand == ID_EDIT_LOC_Y)
                        || (self.state.input_mode == 0 && self.state.location_mode == 1);
                    if loc_ok {
                        self.focused_edit = cand;
                        self.edit_replace_on_type = true;
                        break;
                    }
                }
            }
            self.redraw();
            return;
        }
        if (kev.state & CONTROL_MASK) != 0 && (sym == 0x0061 || sym == 0x0041) {
            self.edit_replace_on_type = true;
            return;
        }
        if sym == 0xFF08 || sym == 0xFFFF {
            let mut replace = self.edit_replace_on_type;
            if let Some(s) = self.edit_string_mut(id) {
                if replace {
                    s.clear();
                    replace = false;
                } else {
                    s.pop();
                }
            }
            self.edit_replace_on_type = replace;
            self.save_current_settings();
            self.redraw();
            return;
        }
        if len > 0 {
            let allow_dot = id == ID_EDIT_RATE;
            let allow_minus = id == ID_EDIT_LOC_X || id == ID_EDIT_LOC_Y;
            let mut replace = self.edit_replace_on_type;
            if let Some(s) = self.edit_string_mut(id) {
                for &b in &buf[..(len as usize)] {
                    let c = b as char;
                    let valid = c.is_ascii_digit()
                        || (allow_dot && c == '.' && (replace || !s.contains('.')))
                        || (allow_minus && c == '-' && (replace || s.is_empty()));
                    if valid {
                        if replace {
                            s.clear();
                            replace = false;
                        }
                        if s.len() < 10 {
                            s.push(c);
                        }
                    }
                }
            }
            self.edit_replace_on_type = replace;
            self.save_current_settings();
            self.redraw();
        }
    }

    fn process_internal_events(&mut self) {
        loop {
            let ev = EVENT_QUEUE.lock().ok().and_then(|mut q| q.pop_front());
            let Some(ev) = ev else {
                break;
            };
            match ev {
                LinuxEvent::WorkerStopped => self.stop_clicker(),
                LinuxEvent::HotkeyChanged(vk) => self.apply_global_hotkey(vk),
                LinuxEvent::RebindChanged(t) => self.apply_rebind_grab(t),
                LinuxEvent::MouseMonitorChanged => {}
                LinuxEvent::UpdateAvailable(info) => {
                    let tag = info.tag.clone();
                    let url = info.download_url.clone();
                    self.state.update_status = UpdateStatus::Available(Box::new(info));
                    let msg = format!(
                        "A new version of Clickr is available!\n\nCurrent version: v{}\nLatest version: {}\n\nWould you like to download and install it now?",
                        updater::CURRENT_VERSION,
                        tag
                    );
                    if self.ui.show_dialog("Clickr Update Available", &msg, true) {
                        self.save_current_settings();
                        self.state.update_status = UpdateStatus::Downloading;
                        spawn_small_thread(move || {
                            let res = updater::download_update(&url)
                                .and_then(|p| updater::apply_update(&p));
                            push_event(LinuxEvent::UpdateInstallResult(res));
                        });
                    }
                    self.redraw();
                }
                LinuxEvent::UpdateNotFound(is_manual) => {
                    self.state.update_status = UpdateStatus::UpToDate;
                    if is_manual {
                        let msg = format!(
                            "You are already using the latest version of Clickr (v{}).",
                            updater::CURRENT_VERSION
                        );
                        self.ui.show_dialog("Up to Date", &msg, false);
                        self.redraw();
                    }
                }
                LinuxEvent::UpdateCheckFailed(is_manual, err) => {
                    self.state.update_status = UpdateStatus::Failed(err.clone());
                    if is_manual {
                        self.ui.show_dialog("Update Check Failed", &format!("Failed to check for updates:\n\n{}", err), false);
                        self.redraw();
                    }
                }
                LinuxEvent::UpdateInstallResult(res) => match res {
                    Ok(()) => self.should_quit = true,
                    Err(err) => {
                        self.state.update_status = UpdateStatus::Failed(err.clone());
                        self.ui.show_dialog("Update Error", &format!("Failed to install update:\n\n{}", err), false);
                        self.redraw();
                    }
                },
            }
        }
    }

    fn handle_x_event(&mut self, ev: &mut XEvent) {
        unsafe {
            match ev.r#type {
                EXPOSE => {
                    if ev.xmotion.window == self.ui.window {
                        self.redraw();
                    } else if ev.xmotion.window == self.ui.popup_win {
                        if let Some(ref p) = self.active_popup {
                            self.ui.render_popup_menu(p.width, &p.items, p.selected, p.hovered);
                        }
                    }
                }
                CONFIGURE_NOTIFY => {
                    if ev.xconfigure.window == self.ui.window {
                        self.sync_bounds();
                    }
                }
                FOCUS_IN => {
                    if ev.xkey.window == self.ui.window {
                        APP_IS_ACTIVE.store(true, std::sync::atomic::Ordering::Release);
                    }
                }
                FOCUS_OUT => {
                    if ev.xkey.window == self.ui.window {
                        APP_IS_ACTIVE.store(false, std::sync::atomic::Ordering::Release);
                        if matches!(self.state.rebind_target, RebindTarget::Hotkey | RebindTarget::TargetKey) {
                            self.cancel_active_rebind();
                        }
                    }
                }
                LEAVE_NOTIFY => {
                    if ev.xmotion.window == self.ui.window {
                        self.hovered_id = 0;
                        self.hover_started = None;
                        self.ui.hide_tooltip();
                        self.redraw();
                    }
                }
                MOTION_NOTIFY => {
                    let m = ev.xmotion;
                    if m.window == self.ui.popup_win {
                        if let Some(ref mut p) = self.active_popup {
                            let idx = if m.y >= 2 { Some(((m.y - 2) / 26) as usize) } else { None }
                                .filter(|&i| i < p.items.len());
                            if idx != p.hovered {
                                p.hovered = idx;
                                self.ui.render_popup_menu(p.width, &p.items, p.selected, p.hovered);
                            }
                        }
                    } else if m.window == self.ui.window {
                        let snap = self.snapshot();
                        let hits = build_hit_list(&snap);
                        let new_hov = hits
                            .iter()
                            .find(|h| h.enabled && h.rect.contains(m.x, m.y))
                            .map(|h| h.id)
                            .unwrap_or(0);
                        self.hover_mouse_root = (m.x_root, m.y_root);
                        if new_hov != self.hovered_id {
                            self.hovered_id = new_hov;
                            self.ui.hide_tooltip();
                            self.hover_started = if new_hov != 0 { Some(Instant::now()) } else { None };
                            self.redraw();
                        }
                    }
                }
                BUTTON_PRESS => {
                    let b = ev.xbutton;
                    if self.state.rebind_target == RebindTarget::PickLocation {
                        if matches!(b.button, 1 | 2 | 3) {
                            let left = WINDOW_RECT_LEFT.load(std::sync::atomic::Ordering::Relaxed);
                            let top = WINDOW_RECT_TOP.load(std::sync::atomic::Ordering::Relaxed);
                            let right = WINDOW_RECT_RIGHT.load(std::sync::atomic::Ordering::Relaxed);
                            let bottom = WINDOW_RECT_BOTTOM.load(std::sync::atomic::Ordering::Relaxed);
                            if b.x_root >= left && b.x_root < right && b.y_root >= top && b.y_root < bottom {
                                self.handle_key_captured(VK_ESCAPE as u32);
                            } else {
                                self.handle_location_captured(b.x_root, b.y_root);
                            }
                        }
                        return;
                    }

                    self.ui.hide_tooltip();
                    self.hover_started = None;

                    if b.window == self.ui.popup_win {
                        if b.button == 1 {
                            if let Some(p) = self.active_popup.take() {
                                self.ui.hide_popup_menu();
                                let idx = if b.y >= 2 { Some(((b.y - 2) / 26) as usize) } else { None }
                                    .filter(|&i| i < p.items.len());
                                if let Some(sel) = idx {
                                    match p.combo_id {
                                        0 => self.trigger_update_check(true),
                                        ID_COMBO_TRIGGER_MODE => {
                                            self.state.trigger_mode = sel as u32;
                                            self.save_current_settings();
                                        }
                                        ID_COMBO_RATE_UNIT => {
                                            self.rate_unit = sel;
                                            self.save_current_settings();
                                        }
                                        ID_COMBO_MOUSE_BTN => {
                                            self.mouse_btn = sel;
                                            self.save_current_settings();
                                        }
                                        ID_COMBO_CLICK_TYPE => {
                                            self.click_type = if self.state.input_mode == 0 {
                                                sel.min(2)
                                            } else if sel == 1 {
                                                2
                                            } else {
                                                0
                                            };
                                            self.save_current_settings();
                                        }
                                        _ => {}
                                    }
                                }
                                self.redraw();
                            }
                        }
                        return;
                    }

                    if self.active_popup.is_some() {
                        self.close_popup();
                        self.redraw();
                        return;
                    }

                    if b.window == self.ui.window {
                        if b.button == 3 {
                            self.open_context_menu(b.x_root, b.y_root);
                            return;
                        }
                        if b.button == 1 {
                            let snap = self.snapshot();
                            let hits = build_hit_list(&snap);
                            let hit = hits.iter().find(|h| h.enabled && h.rect.contains(b.x, b.y));
                            let hit_id = hit.map(|h| h.id).unwrap_or(0);
                            if matches!(hit_id, ID_BTN_START | ID_BTN_HOTKEYS | ID_BTN_KEY_TARGET | ID_BTN_PICK_POS) {
                                self.pressed_id = hit_id;
                                self.focused_edit = 0;
                                self.redraw();
                            } else if rect_for_edit(hit_id).is_some() {
                                self.focused_edit = hit_id;
                                self.edit_replace_on_type = true;
                                self.redraw();
                            } else {
                                if self.focused_edit != 0 {
                                    self.focused_edit = 0;
                                    self.save_current_settings();
                                }
                                match hit_id {
                                    ID_RADIO_RATE | ID_LBL_RADIO_RATE => self.set_timing_mode(1),
                                    ID_RADIO_INTERVAL | ID_LBL_RADIO_INTERVAL => self.set_timing_mode(0),
                                    ID_RADIO_MOUSE | ID_LBL_RADIO_MOUSE => self.set_input_mode(0),
                                    ID_RADIO_KEYBOARD | ID_LBL_RADIO_KEYBOARD => self.set_input_mode(1),
                                    ID_RADIO_LOC_CURRENT | ID_LBL_RADIO_LOC_CURRENT => self.set_location_mode(0),
                                    ID_RADIO_LOC_SPECIFIC | ID_LBL_RADIO_LOC_SPECIFIC => self.set_location_mode(1),
                                    ID_COMBO_TRIGGER_MODE | ID_COMBO_RATE_UNIT | ID_COMBO_MOUSE_BTN | ID_COMBO_CLICK_TYPE => {
                                        self.open_combo(hit_id);
                                    }
                                    _ => self.redraw(),
                                }
                            }
                        }
                    }
                }
                BUTTON_RELEASE => {
                    let b = ev.xbutton;
                    if b.button == 1 && self.pressed_id != 0 {
                        let was = self.pressed_id;
                        self.pressed_id = 0;
                        let snap = self.snapshot();
                        let hits = build_hit_list(&snap);
                        let still_inside = hits
                            .iter()
                            .any(|h| h.id == was && h.enabled && h.rect.contains(b.x, b.y));
                        self.redraw();
                        if still_inside {
                            match was {
                                ID_BTN_START => self.toggle_clicker(),
                                ID_BTN_HOTKEYS => self.toggle_rebind_mode(RebindTarget::Hotkey),
                                ID_BTN_KEY_TARGET => self.toggle_rebind_mode(RebindTarget::TargetKey),
                                ID_BTN_PICK_POS => self.toggle_rebind_mode(RebindTarget::PickLocation),
                                _ => {}
                            }
                        }
                    }
                }
                KEY_PRESS => {
                    let mut k = ev.xkey;
                    let sym = XkbKeycodeToKeysym(self.ui.dpy, k.keycode as u8, 0, 0);
                    let vk = keysym_to_vk(sym);

                    if self.state.rebind_target == RebindTarget::PickLocation {
                        if vk == VK_ESCAPE as u32 {
                            self.handle_key_captured(VK_ESCAPE as u32);
                        } else if vk == VK_SPACE as u32 || vk == VK_RETURN as u32 {
                            if let Some((rx, ry, _)) = query_pointer_root(self.ui.dpy) {
                                self.handle_location_captured(rx, ry);
                            }
                        }
                        return;
                    }

                    if self.state.rebind_target != RebindTarget::None {
                        if vk != 0 && !is_lone_modifier(vk) {
                            self.handle_key_captured(vk);
                        }
                        return;
                    }

                    if self.active_popup.is_some() && vk == VK_ESCAPE as u32 {
                        self.close_popup();
                        self.redraw();
                        return;
                    }

                    if self.grabbed_hotkey_kc == Some(k.keycode as u8) && self.state.hotkey != 0 {
                        if !self.hotkey_held {
                            self.hotkey_held = true;
                            if self.state.trigger_mode == 1 {
                                if !self.state.is_running {
                                    self.start_clicker();
                                }
                            } else {
                                self.toggle_clicker();
                            }
                        }
                        return;
                    }

                    if k.window == self.ui.window {
                        if (k.state & CONTROL_MASK) != 0 && (sym == 0x0075 || sym == 0x0055) {
                            self.trigger_update_check(true);
                            return;
                        }
                        if self.focused_edit != 0 {
                            self.handle_edit_keypress(&mut k);
                        }
                    }
                }
                KEY_RELEASE => {
                    let k = ev.xkey;
                    if self.grabbed_hotkey_kc == Some(k.keycode as u8) {
                        self.hotkey_held = false;
                    }
                }
                CLIENT_MESSAGE => {
                    if ev.xclient.window == self.ui.window
                        && (ev.xclient.data[0] as Atom) == self.ui.wm_delete_atom
                    {
                        self.should_quit = true;
                    }
                }
                GENERIC_EVENT => {
                    if let Some(opcode) = self.xi_opcode {
                        if ev.xcookie.extension == opcode && XGetEventData(self.ui.dpy, &mut ev.xcookie) != 0 {
                            if !ev.xcookie.data.is_null() {
                                let raw = &*(ev.xcookie.data as *const XIRawEvent);
                                if is_mouse_monitor_active()
                                    && Some(raw.deviceid) != self.xtest_pointer_id
                                    && (raw.evtype == XI_RAW_BUTTON_PRESS || raw.evtype == XI_RAW_BUTTON_RELEASE)
                                {
                                    let expected_btn = x11_button_from_index(monitored_mouse_button());
                                    if raw.detail as c_uint == expected_btn {
                                        notify_mouse_monitor_state(raw.evtype == XI_RAW_BUTTON_PRESS);
                                    }
                                }
                            }
                            XFreeEventData(self.ui.dpy, &mut ev.xcookie);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn spawn_update_check(is_manual: bool, delay_ms: u64) {
    spawn_small_thread(move || {
        if delay_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        }
        match updater::check_for_updates() {
            Ok(Some(info)) => push_event(LinuxEvent::UpdateAvailable(info)),
            Ok(None) => push_event(LinuxEvent::UpdateNotFound(is_manual)),
            Err(e) => push_event(LinuxEvent::UpdateCheckFailed(is_manual, e)),
        }
    });
}

fn init_xinput2(dpy: *mut Display, root: Window) -> (Option<i32>, Option<i32>) {
    unsafe {
        let mut xi_opcode: c_int = 0;
        let mut ev_base: c_int = 0;
        let mut err_base: c_int = 0;
        let ext_name = b"XInputExtension\0";
        // Query extension opcode via XQueryExtension? XIQueryExtension queries version directly:
        let mut major: c_int = 2;
        let mut minor: c_int = 0;
        if XIQueryExtension(dpy, &mut major, &mut minor) != 0 {
            return (None, None);
        }
        // Obtain extension opcode via XInitExtension / XQueryExtension
        extern "C" {
            fn XQueryExtension(
                display: *mut Display,
                name: *const c_char,
                major_opcode_return: *mut c_int,
                first_event_return: *mut c_int,
                first_error_return: *mut c_int,
            ) -> Bool;
        }
        if XQueryExtension(
            dpy,
            ext_name.as_ptr() as *const c_char,
            &mut xi_opcode,
            &mut ev_base,
            &mut err_base,
        ) == 0
        {
            return (None, None);
        }

        let mut mask = [0u8; 4];
        mask[XI_RAW_BUTTON_PRESS as usize / 8] |= 1 << (XI_RAW_BUTTON_PRESS as usize % 8);
        mask[XI_RAW_BUTTON_RELEASE as usize / 8] |= 1 << (XI_RAW_BUTTON_RELEASE as usize % 8);
        let mut evmask = XIEventMask {
            deviceid: XI_ALL_DEVICES,
            mask_len: mask.len() as c_int,
            mask: mask.as_mut_ptr(),
        };
        XISelectEvents(dpy, root, &mut evmask, 1);
        XFlush(dpy);

        let xtest_id = find_xtest_pointer_device_id(dpy);
        (Some(xi_opcode), xtest_id)
    }
}

pub fn run() {
    updater::cleanup_old_version();
    let settings = load_settings();

    let Some(ui) = X11Ui::new(settings.pos_x, settings.pos_y) else {
        eprintln!("Clickr: Could not connect to X11 display ($DISPLAY). X11/XWayland is required.");
        return;
    };

    // Create non-blocking self-pipe for instant worker -> main thread wakeups
    let mut pipe_fds = [-1i32; 2];
    unsafe {
        if pipe(pipe_fds.as_mut_ptr()) == 0 {
            for fd in pipe_fds {
                let flags = fcntl(fd, F_GETFL);
                if flags >= 0 {
                    fcntl(fd, F_SETFL, flags | O_NONBLOCK);
                }
            }
            WAKE_WRITE_FD.store(pipe_fds[1], std::sync::atomic::Ordering::Release);
        }
    }

    let (xi_opcode, xtest_pointer_id) = init_xinput2(ui.dpy, ui.root);
    let pick_cursor = unsafe { XCreateFontCursor(ui.dpy, XC_CROSSHAIR) };

    let mut state = AppState::default();
    state.hotkey = settings.hotkey;
    state.target_key = settings.target_key;
    state.trigger_mode = settings.trigger_mode;
    state.timing_mode = settings.timing_mode;
    state.input_mode = settings.input_mode;
    state.location_mode = settings.location_mode;
    state.target_x = settings.target_x;
    state.target_y = settings.target_y;
    state.pos_x = settings.pos_x;
    state.pos_y = settings.pos_y;

    let key_name = vk_to_string(settings.target_key as u32);
    let mut app = LinuxApp {
        ui,
        state,
        last_saved_settings: Some(settings.clone()),
        rate_unit: settings.rate_unit,
        mouse_btn: settings.mouse_btn,
        click_type: settings.click_type,
        hr: settings.hr,
        min: settings.min,
        sec: settings.sec,
        ms: settings.ms,
        rate: settings.rate,
        loc_x: settings.target_x.to_string(),
        loc_y: settings.target_y.to_string(),
        amount: settings.click_amount,
        hovered_id: 0,
        pressed_id: 0,
        focused_edit: 0,
        edit_replace_on_type: false,
        btn_hotkeys_label: "Set Hotkey".to_string(),
        btn_key_label: format!("Key: {}", key_name),
        btn_pick_label: "Pick".to_string(),
        grabbed_hotkey_kc: None,
        hotkey_held: false,
        xi_opcode,
        xtest_pointer_id,
        pick_cursor,
        hover_started: None,
        hover_mouse_root: (0, 0),
        active_popup: None,
        should_quit: false,
    };

    app.sync_bounds();
    app.apply_global_hotkey(settings.hotkey);
    app.redraw();

    spawn_update_check(false, 800);

    let x_fd = unsafe { XConnectionNumber(app.ui.dpy) };
    let wake_read_fd = pipe_fds[0];
    let mut ev = XEvent::default();

    while !app.should_quit {
        unsafe {
            while XPending(app.ui.dpy) > 0 {
                XNextEvent(app.ui.dpy, &mut ev);
                app.handle_x_event(&mut ev);
                if app.should_quit {
                    break;
                }
            }
        }
        app.process_internal_events();
        if app.should_quit {
            break;
        }

        // Handle hover tooltip delay (450ms)
        let mut timeout_ms: c_int = -1;
        if let Some(started) = app.hover_started {
            if !app.ui.tooltip_visible && app.active_popup.is_none() && app.state.rebind_target == RebindTarget::None {
                let elapsed = started.elapsed().as_millis() as i32;
                if elapsed >= 450 {
                    let snap = app.snapshot();
                    let hits = build_hit_list(&snap);
                    if let Some(tip) = hits.iter().find(|h| h.id == app.hovered_id).and_then(|h| h.tooltip) {
                        app.ui.show_tooltip(app.hover_mouse_root.0, app.hover_mouse_root.1, tip);
                    }
                    app.hover_started = None;
                } else {
                    timeout_ms = (450 - elapsed).max(10);
                }
            }
        }

        let mut fds = [
            PollFd { fd: x_fd, events: POLLIN, revents: 0 },
            PollFd { fd: wake_read_fd, events: POLLIN, revents: 0 },
        ];
        let nfds = if wake_read_fd >= 0 { 2 } else { 1 };
        unsafe {
            let _ = poll(fds.as_mut_ptr(), nfds, timeout_ms);
            if wake_read_fd >= 0 && (fds[1].revents & POLLIN) != 0 {
                let mut drain = [0u8; 64];
                while read(wake_read_fd, drain.as_mut_ptr() as *mut c_void, drain.len()) > 0 {}
            }
        }
    }

    // Clean shutdown
    app.stop_clicker();
    app.cancel_active_rebind();
    app.apply_global_hotkey(0);
    app.sync_bounds();
    app.save_current_settings();

    unsafe {
        if app.pick_cursor != 0 {
            XFreeCursor(app.ui.dpy, app.pick_cursor);
        }
        WAKE_WRITE_FD.store(-1, std::sync::atomic::Ordering::Release);
        for fd in pipe_fds {
            if fd >= 0 {
                let _ = close(fd);
            }
        }
    }
}
