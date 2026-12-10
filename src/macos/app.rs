use std::cell::RefCell;
use std::sync::Arc;

use super::cg::{
    dispatch_to_main, is_accessibility_trusted, prompt_accessibility_permission, NSBeep,
};
use super::objc::{AutoreleasePool, Id};
use super::ui::*;
use crate::clicker::*;
use crate::hotkeys::*;
use crate::keys::VK_ESCAPE;
use crate::msg_send;
use crate::settings::*;
use crate::ui::*;
use crate::updater::{self, UpdateInfo, UpdateStatus};

thread_local! {
    static APP_STATE: RefCell<Option<MacApp>> = const { RefCell::new(None) };
}

#[derive(Clone)]
pub struct ButtonVisualState {
    pub title: String,
    pub enabled: bool,
    pub hovered: bool,
    pub pressed: bool,
}

impl ButtonVisualState {
    fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            enabled: true,
            hovered: false,
            pressed: false,
        }
    }
}

pub struct MacApp {
    pub state: AppState,
    pub controls: MacControls,
    pub last_saved_settings: Option<AppSettings>,
    btn_start: ButtonVisualState,
    btn_hotkeys: ButtonVisualState,
    btn_key_target: ButtonVisualState,
    btn_pick_pos: ButtonVisualState,
}

impl MacApp {
    pub fn button_visual_state(&self, ctl_id: usize) -> Option<&ButtonVisualState> {
        match ctl_id {
            ID_BTN_START => Some(&self.btn_start),
            ID_BTN_HOTKEYS => Some(&self.btn_hotkeys),
            ID_BTN_KEY_TARGET => Some(&self.btn_key_target),
            ID_BTN_PICK_POS => Some(&self.btn_pick_pos),
            _ => None,
        }
    }

    fn button_visual_state_mut(&mut self, ctl_id: usize) -> Option<(Id, &mut ButtonVisualState)> {
        match ctl_id {
            ID_BTN_START => Some((self.controls.btn_start, &mut self.btn_start)),
            ID_BTN_HOTKEYS => Some((self.controls.btn_hotkeys, &mut self.btn_hotkeys)),
            ID_BTN_KEY_TARGET => Some((self.controls.btn_key_target, &mut self.btn_key_target)),
            ID_BTN_PICK_POS => Some((self.controls.btn_pick_pos, &mut self.btn_pick_pos)),
            _ => None,
        }
    }

    fn set_button_text(&mut self, ctl_id: usize, text: &str) {
        if let Some((view, st)) = self.button_visual_state_mut(ctl_id) {
            st.title.clear();
            st.title.push_str(text);
            redraw_button(view);
        }
    }

    fn set_button_enabled(&mut self, ctl_id: usize, enabled: bool) {
        if let Some((view, st)) = self.button_visual_state_mut(ctl_id) {
            st.enabled = enabled;
            if !enabled {
                st.hovered = false;
                st.pressed = false;
            }
            redraw_button(view);
        }
    }
}

pub fn with_app_ref<F: FnOnce(&MacApp)>(f: F) {
    APP_STATE.with(|cell| {
        if let Ok(borrow) = cell.try_borrow() {
            if let Some(app) = borrow.as_ref() {
                f(app);
            }
        }
    });
}

fn with_app_mut<F: FnOnce(&mut MacApp)>(f: F) {
    APP_STATE.with(|cell| {
        if let Ok(mut borrow) = cell.try_borrow_mut() {
            if let Some(app) = borrow.as_mut() {
                f(app);
            }
        }
    });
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

fn non_empty_or(s: String, default: &str) -> String {
    if s.is_empty() { default.to_string() } else { s }
}

fn spawn_small_thread<F>(f: F)
where
    F: FnOnce() + Send + 'static,
{
    let _ = std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(f);
}

fn save_current_settings(app: &mut MacApp) {
    let timing_mode = app.state.timing_mode;
    let input_mode = app.state.input_mode;
    let location_mode = app.state.location_mode;
    let trigger_mode = combobox_get_cursel(app.controls.combo_trigger_mode) as u32;

    let rate_unit = combobox_get_cursel(app.controls.combo_rate_unit);
    let mouse_btn = combobox_get_cursel(app.controls.combo_mouse_btn);
    let click_type = get_click_type_from_combo(app.controls.combo_click_type, input_mode);

    let hr = non_empty_or(get_control_text(app.controls.edit_hr), "0");
    let min = non_empty_or(get_control_text(app.controls.edit_min), "0");
    let sec = non_empty_or(get_control_text(app.controls.edit_sec), "0");
    let ms = non_empty_or(get_control_text(app.controls.edit_ms), "100");
    let rate = non_empty_or(get_control_text(app.controls.edit_rate), "50");
    let click_amount = non_empty_or(get_control_text(app.controls.edit_amount), "0");

    let target_x = parse_i32_or_0(&get_control_text(app.controls.edit_loc_x));
    let target_y = parse_i32_or_0(&get_control_text(app.controls.edit_loc_y));

    let (pos_x, pos_y) = window_top_left_cg(app.controls.window);
    app.state.pos_x = pos_x;
    app.state.pos_y = pos_y;

    let mut settings = AppSettings {
        hotkey: app.state.hotkey,
        target_key: app.state.target_key,
        trigger_mode,
        timing_mode,
        hr,
        min,
        sec,
        ms,
        rate,
        rate_unit,
        input_mode,
        mouse_btn,
        click_type,
        location_mode,
        target_x,
        target_y,
        click_amount,
        pos_x,
        pos_y,
    };

    clamp_settings_limits(&mut settings);

    if app.last_saved_settings.as_ref() == Some(&settings) {
        return;
    }

    save_settings(&settings);
    app.last_saved_settings = Some(settings);
}

fn start_clicker(app: &mut MacApp) {
    if app.state.is_running {
        return;
    }

    if !is_accessibility_trusted() {
        show_accessibility_alert();
        return;
    }

    ensure_event_tap_installed();

    let timing_mode = if app.state.timing_mode == 0 {
        TimingMode::Interval
    } else {
        TimingMode::Rate
    };

    let hr = parse_u64_or_0(&get_control_text(app.controls.edit_hr));
    let min = parse_u64_or_0(&get_control_text(app.controls.edit_min));
    let sec = parse_u64_or_0(&get_control_text(app.controls.edit_sec));
    let mut ms = parse_u64_or_default(&get_control_text(app.controls.edit_ms), 100);

    if timing_mode == TimingMode::Interval && hr == 0 && min == 0 && sec == 0 && ms < 10 {
        ms = 10;
        set_control_text(app.controls.edit_ms, "10");
    }

    let rate_unit = RateUnit::from_index(combobox_get_cursel(app.controls.combo_rate_unit));
    let raw_rate = parse_f64_or_default(&get_control_text(app.controls.edit_rate), 50.0);
    let max_rate_for_unit = rate_unit.max_safe_rate();
    let rate = if raw_rate > max_rate_for_unit {
        set_control_text(app.controls.edit_rate, &format!("{}", max_rate_for_unit as u64));
        max_rate_for_unit
    } else {
        raw_rate
    };

    let interval = calculate_interval(timing_mode, hr, min, sec, ms, rate, rate_unit);

    let trigger_mode = match combobox_get_cursel(app.controls.combo_trigger_mode) {
        1 => TriggerMode::Hold,
        2 => TriggerMode::HoldMouse,
        _ => TriggerMode::Toggle,
    };

    let click_type_idx = get_click_type_from_combo(app.controls.combo_click_type, app.state.input_mode);
    let click_type = match click_type_idx {
        1 => ClickType::Double,
        2 => ClickType::Hold,
        _ => ClickType::Single,
    };

    let click_target = if app.state.input_mode == 0 {
        let btn = match combobox_get_cursel(app.controls.combo_mouse_btn) {
            1 => MouseButton::Right,
            2 => MouseButton::Middle,
            _ => MouseButton::Left,
        };
        ClickTarget::Mouse(btn, click_type)
    } else {
        ClickTarget::Keyboard(app.state.target_key, click_type)
    };

    app.state.current_target = Some(click_target);

    let location = if app.state.input_mode == 0 && app.state.location_mode == 1 {
        let x = parse_i32_or_0(&get_control_text(app.controls.edit_loc_x));
        let y = parse_i32_or_0(&get_control_text(app.controls.edit_loc_y));
        MouseLocation::Specific(x, y)
    } else {
        MouseLocation::Current
    };

    let amount = parse_u64_or_0(&get_control_text(app.controls.edit_amount));

    let config = ClickerConfig {
        target: click_target,
        location,
        trigger_mode,
        hotkey: app.state.hotkey,
        interval,
        amount,
    };

    let signal = Arc::new(WorkerSignal::new());
    app.state.worker_signal = Some(signal.clone());
    app.state.is_running = true;

    if trigger_mode == TriggerMode::HoldMouse {
        let btn_to_monitor = if app.state.input_mode == 0 {
            combobox_get_cursel(app.controls.combo_mouse_btn) as u32
        } else {
            0
        };
        start_mouse_hold_monitor(btn_to_monitor, signal.clone());
    }

    save_current_settings(app);

    let hotkey_name = vk_to_string(app.state.hotkey);
    app.set_button_text(ID_BTN_START, &format!("STOP ({})", hotkey_name));
    app.set_button_enabled(ID_BTN_HOTKEYS, false);
    app.set_button_enabled(ID_BTN_KEY_TARGET, false);
    app.set_button_enabled(ID_BTN_PICK_POS, false);
    set_controls_enabled(
        &app.controls,
        false,
        app.state.input_mode,
        app.state.location_mode,
    );

    let win_raw = app.controls.window as isize;
    spawn_small_thread(move || {
        run_worker_loop(win_raw, signal, config);
    });
}

fn stop_clicker(app: &mut MacApp) {
    if !app.state.is_running {
        return;
    }

    stop_mouse_hold_monitor();
    app.state.is_running = false;

    if let Some(signal) = app.state.worker_signal.take() {
        signal.stop();
    }

    app.state.current_target = None;

    let hotkey_name = vk_to_string(app.state.hotkey);
    app.set_button_text(ID_BTN_START, &format!("START ({})", hotkey_name));
    app.set_button_enabled(ID_BTN_HOTKEYS, true);
    app.set_button_enabled(ID_BTN_KEY_TARGET, true);
    app.set_button_enabled(ID_BTN_PICK_POS, app.state.input_mode == 0);
    set_controls_enabled(
        &app.controls,
        true,
        app.state.input_mode,
        app.state.location_mode,
    );
}

fn toggle_clicker(app: &mut MacApp) {
    if app.state.is_running {
        stop_clicker(app);
    } else {
        start_clicker(app);
    }
}

fn cancel_active_rebind(app: &mut MacApp) {
    if app.state.rebind_target == RebindTarget::None {
        return;
    }
    stop_rebind();
    match app.state.rebind_target {
        RebindTarget::Hotkey => app.set_button_text(ID_BTN_HOTKEYS, "Set Hotkey"),
        RebindTarget::TargetKey => {
            let name = vk_to_string(app.state.target_key as u32);
            app.set_button_text(ID_BTN_KEY_TARGET, &format!("Key: {}", name));
        }
        RebindTarget::PickLocation => app.set_button_text(ID_BTN_PICK_POS, "Pick"),
        RebindTarget::None => {}
    }
    app.state.rebind_target = RebindTarget::None;
}

fn toggle_rebind_mode(app: &mut MacApp, target: RebindTarget) {
    if !is_accessibility_trusted() {
        show_accessibility_alert();
        return;
    }

    if app.state.rebind_target == target {
        cancel_active_rebind(app);
        return;
    }
    cancel_active_rebind(app);
    app.state.rebind_target = target;
    match target {
        RebindTarget::Hotkey => {
            app.set_button_text(ID_BTN_HOTKEYS, "Press key...");
            start_rebind(RebindTarget::Hotkey);
        }
        RebindTarget::TargetKey => {
            app.set_button_text(ID_BTN_KEY_TARGET, "Press key...");
            start_rebind(RebindTarget::TargetKey);
        }
        RebindTarget::PickLocation => {
            app.set_button_text(ID_BTN_PICK_POS, "Click...");
            start_pick_location();
        }
        RebindTarget::None => {}
    }
}

fn set_timing_mode(app: &mut MacApp, mode: u32) {
    if app.state.is_running || app.state.timing_mode == mode {
        return;
    }
    app.state.timing_mode = mode;
    button_set_checked(app.controls.radio_interval, mode == 0);
    button_set_checked(app.controls.radio_rate, mode == 1);
    update_timing_visibility(&app.controls, mode);
    save_current_settings(app);
}

fn set_input_mode(app: &mut MacApp, mode: u32) {
    if app.state.is_running || app.state.input_mode == mode {
        return;
    }
    let current_type = get_click_type_from_combo(app.controls.combo_click_type, app.state.input_mode);
    let current_trigger = combobox_get_cursel(app.controls.combo_trigger_mode);
    app.state.input_mode = mode;
    button_set_checked(app.controls.radio_mouse, mode == 0);
    button_set_checked(app.controls.radio_keyboard, mode == 1);
    update_input_visibility(&app.controls, mode);
    update_click_type_options(app.controls.combo_click_type, mode, current_type);
    update_trigger_mode_options(app.controls.combo_trigger_mode, mode, current_trigger);
    app.state.trigger_mode = combobox_get_cursel(app.controls.combo_trigger_mode) as u32;
    app.set_button_enabled(ID_BTN_PICK_POS, mode == 0);
    update_location_state(&app.controls, mode, app.state.location_mode, app.state.is_running);
    let label = if mode == 0 {
        "Click Amount (0 = forever):"
    } else {
        "Press Amount (0 = forever):"
    };
    set_control_text(app.controls.lbl_amount, label);
    save_current_settings(app);
}

fn set_location_mode(app: &mut MacApp, mode: u32) {
    if app.state.is_running || app.state.input_mode != 0 || app.state.location_mode == mode {
        return;
    }
    app.state.location_mode = mode;
    button_set_checked(app.controls.radio_loc_current, mode == 0);
    button_set_checked(app.controls.radio_loc_specific, mode == 1);
    update_location_state(&app.controls, app.state.input_mode, mode, app.state.is_running);
    save_current_settings(app);
}

fn spawn_update_check(is_manual: bool, delay_ms: u64) {
    spawn_small_thread(move || {
        if delay_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(delay_ms));
        }
        let res = updater::check_for_updates();
        dispatch_to_main(move || match res {
            Ok(Some(info)) => handle_update_available(info),
            Ok(None) => handle_update_not_found(is_manual),
            Err(e) => handle_update_check_failed(is_manual, e),
        });
    });
}

fn trigger_update_check(app: &mut MacApp, is_manual: bool) {
    if matches!(
        app.state.update_status,
        UpdateStatus::Checking | UpdateStatus::Downloading
    ) {
        return;
    }
    app.state.update_status = UpdateStatus::Checking;
    spawn_update_check(is_manual, 0);
}

fn start_download_and_install(app: &mut MacApp, download_url: String) {
    save_current_settings(app);
    app.state.update_status = UpdateStatus::Downloading;
    spawn_small_thread(move || {
        let result = updater::download_update(&download_url)
            .and_then(|zip_path| updater::apply_update(&zip_path));
        dispatch_to_main(move || match result {
            Ok(()) => unsafe {
                let app_inst: Id = msg_send!(super::objc::cls(b"NSApplication\0"), super::objc::sel(b"sharedApplication\0") => Id);
                msg_send!(app_inst, super::objc::sel(b"terminate:\0"), super::objc::NIL => Id => ());
            },
            Err(e) => {
                with_app_mut(|a| {
                    a.state.update_status = UpdateStatus::Failed(e.clone());
                });
                show_info_alert("Update Error", &format!("Failed to install update:\n\n{}", e), true);
            }
        });
    });
}

fn handle_update_available(info: UpdateInfo) {
    let tag = info.tag.clone();
    let download_url = info.download_url.clone();
    with_app_mut(|app| {
        app.state.update_status = UpdateStatus::Available(Box::new(info));
    });

    let msg = format!(
        "A new version of Clickr is available!\n\nCurrent version: v{}\nLatest version: {}\n\nWould you like to download and install the update now?",
        updater::CURRENT_VERSION,
        tag
    );
    if show_update_prompt("Clickr Update Available", &msg) {
        with_app_mut(|app| {
            start_download_and_install(app, download_url);
        });
    }
}

fn handle_update_not_found(is_manual: bool) {
    with_app_mut(|app| {
        app.state.update_status = UpdateStatus::UpToDate;
    });
    if is_manual {
        let msg = format!(
            "You are already using the latest version of Clickr (v{}).",
            updater::CURRENT_VERSION
        );
        show_info_alert("Up to Date", &msg, false);
    }
}

fn handle_update_check_failed(is_manual: bool, err: String) {
    with_app_mut(|app| {
        app.state.update_status = UpdateStatus::Failed(err.clone());
    });
    if is_manual {
        show_info_alert(
            "Update Check Failed",
            &format!("Failed to check for updates:\n\n{}", err),
            true,
        );
    }
}

// ---------- Event Handlers Called from UI & EventTap ----------

pub fn set_button_hovered(ctl_id: usize, hovered: bool) {
    with_app_mut(|app| {
        if let Some((view, st)) = app.button_visual_state_mut(ctl_id) {
            if st.enabled && st.hovered != hovered {
                st.hovered = hovered;
                redraw_button(view);
            }
        }
    });
}

pub fn set_button_pressed(ctl_id: usize, pressed: bool) {
    with_app_mut(|app| {
        if let Some((view, st)) = app.button_visual_state_mut(ctl_id) {
            if st.enabled && st.pressed != pressed {
                st.pressed = pressed;
                redraw_button(view);
            }
        }
    });
}

pub fn handle_button_click(ctl_id: usize) {
    with_app_mut(|app| {
        let enabled = app
            .button_visual_state(ctl_id)
            .map(|s| s.enabled)
            .unwrap_or(false);
        if !enabled {
            return;
        }
        match ctl_id {
            ID_BTN_START => toggle_clicker(app),
            ID_BTN_HOTKEYS => toggle_rebind_mode(app, RebindTarget::Hotkey),
            ID_BTN_KEY_TARGET => toggle_rebind_mode(app, RebindTarget::TargetKey),
            ID_BTN_PICK_POS => toggle_rebind_mode(app, RebindTarget::PickLocation),
            _ => {}
        }
    });
}

pub fn handle_label_click(tag: usize) {
    with_app_mut(|app| match tag {
        ID_LBL_RADIO_RATE => set_timing_mode(app, 1),
        ID_LBL_RADIO_INTERVAL => set_timing_mode(app, 0),
        ID_LBL_RADIO_MOUSE => set_input_mode(app, 0),
        ID_LBL_RADIO_KEYBOARD => set_input_mode(app, 1),
        ID_LBL_RADIO_LOC_CURRENT => set_location_mode(app, 0),
        ID_LBL_RADIO_LOC_SPECIFIC => set_location_mode(app, 1),
        _ => {}
    });
}

pub fn handle_timing_radio(tag: usize) {
    with_app_mut(|app| match tag {
        ID_RADIO_RATE => set_timing_mode(app, 1),
        ID_RADIO_INTERVAL => set_timing_mode(app, 0),
        _ => {}
    });
}

pub fn handle_input_radio(tag: usize) {
    with_app_mut(|app| match tag {
        ID_RADIO_MOUSE => set_input_mode(app, 0),
        ID_RADIO_KEYBOARD => set_input_mode(app, 1),
        _ => {}
    });
}

pub fn handle_location_radio(tag: usize) {
    with_app_mut(|app| match tag {
        ID_RADIO_LOC_CURRENT => set_location_mode(app, 0),
        ID_RADIO_LOC_SPECIFIC => set_location_mode(app, 1),
        _ => {}
    });
}

pub fn handle_combo_changed(_tag: usize) {
    with_app_mut(|app| {
        app.state.trigger_mode = combobox_get_cursel(app.controls.combo_trigger_mode) as u32;
        save_current_settings(app);
    });
}

pub fn handle_edit_end() {
    with_app_mut(|app| {
        save_current_settings(app);
    });
}

pub fn handle_window_moved() {
    with_app_mut(|app| {
        sync_window_bounds(app.controls.window);
        let (x, y) = window_top_left_cg(app.controls.window);
        app.state.pos_x = x;
        app.state.pos_y = y;
    });
}

pub fn handle_window_resign_key() {
    with_app_mut(|app| {
        if matches!(
            app.state.rebind_target,
            RebindTarget::Hotkey | RebindTarget::TargetKey
        ) {
            cancel_active_rebind(app);
        }
    });
}

pub fn handle_will_terminate() {
    with_app_mut(|app| {
        if app.state.is_running {
            stop_clicker(app);
        }
        save_current_settings(app);
        stop_rebind();
        unregister_start_stop_hotkey();
        teardown_event_tap();
    });
}

pub fn handle_manual_update_check() {
    with_app_mut(|app| {
        trigger_update_check(app, true);
    });
}

pub fn handle_global_hotkey() {
    with_app_mut(|app| {
        let trigger_mode = combobox_get_cursel(app.controls.combo_trigger_mode);
        if trigger_mode == 1 {
            if !app.state.is_running {
                start_clicker(app);
            }
        } else {
            toggle_clicker(app);
        }
    });
}

pub fn handle_worker_stopped() {
    with_app_mut(|app| {
        stop_clicker(app);
    });
}

pub fn handle_key_captured(target_code: u32, vk: u32) {
    with_app_mut(|app| {
        stop_rebind();
        app.state.rebind_target = RebindTarget::None;

        if target_code == RebindTarget::Hotkey as u32 {
            if vk != VK_ESCAPE as u32 {
                if vk == app.state.target_key as u32 {
                    unsafe {
                        NSBeep();
                    }
                    app.set_button_text(ID_BTN_HOTKEYS, "Key in use!");
                    app.state.rebind_target = RebindTarget::Hotkey;
                    start_rebind(RebindTarget::Hotkey);
                    return;
                }

                unregister_start_stop_hotkey();
                register_start_stop_hotkey(vk);
                app.state.hotkey = vk;

                let hotkey_name = vk_to_string(vk);
                let start_label = if app.state.is_running {
                    format!("STOP ({})", hotkey_name)
                } else {
                    format!("START ({})", hotkey_name)
                };
                app.set_button_text(ID_BTN_START, &start_label);
                save_current_settings(app);
            }
            app.set_button_text(ID_BTN_HOTKEYS, "Set Hotkey");
        } else if target_code == RebindTarget::TargetKey as u32 {
            if vk != VK_ESCAPE as u32 {
                if vk == app.state.hotkey {
                    unsafe {
                        NSBeep();
                    }
                    app.set_button_text(ID_BTN_KEY_TARGET, "Key in use!");
                    app.state.rebind_target = RebindTarget::TargetKey;
                    start_rebind(RebindTarget::TargetKey);
                    return;
                }

                app.state.target_key = vk as u16;
                save_current_settings(app);
            }
            let key_name = vk_to_string(app.state.target_key as u32);
            app.set_button_text(ID_BTN_KEY_TARGET, &format!("Key: {}", key_name));
        } else if target_code == RebindTarget::PickLocation as u32 {
            app.set_button_text(ID_BTN_PICK_POS, "Pick");
        }
    });
}

pub fn handle_location_captured(x: i32, y: i32) {
    with_app_mut(|app| {
        stop_rebind();
        app.state.rebind_target = RebindTarget::None;
        app.set_button_text(ID_BTN_PICK_POS, "Pick");

        app.state.target_x = x;
        app.state.target_y = y;
        set_control_text(app.controls.edit_loc_x, &x.to_string());
        set_control_text(app.controls.edit_loc_y, &y.to_string());

        app.state.location_mode = 1;
        button_set_checked(app.controls.radio_loc_current, false);
        button_set_checked(app.controls.radio_loc_specific, true);
        update_location_state(&app.controls, app.state.input_mode, 1, app.state.is_running);

        save_current_settings(app);
    });
}

pub fn run() {
    updater::cleanup_old_version();

    let settings = load_settings();
    let controls = create_macos_ui(settings.pos_x, settings.pos_y);

    // Apply loaded settings to controls
    button_set_checked(controls.radio_interval, settings.timing_mode == 0);
    button_set_checked(controls.radio_rate, settings.timing_mode != 0);
    set_control_text(controls.edit_hr, &settings.hr);
    set_control_text(controls.edit_min, &settings.min);
    set_control_text(controls.edit_sec, &settings.sec);
    set_control_text(controls.edit_ms, &settings.ms);
    set_control_text(controls.edit_rate, &settings.rate);
    combobox_set_cursel(controls.combo_rate_unit, settings.rate_unit);

    button_set_checked(controls.radio_mouse, settings.input_mode == 0);
    button_set_checked(controls.radio_keyboard, settings.input_mode != 0);
    combobox_set_cursel(controls.combo_mouse_btn, settings.mouse_btn);
    update_click_type_options(controls.combo_click_type, settings.input_mode, settings.click_type);

    button_set_checked(controls.radio_loc_current, settings.location_mode == 0);
    button_set_checked(controls.radio_loc_specific, settings.location_mode != 0);
    set_control_text(controls.edit_loc_x, &settings.target_x.to_string());
    set_control_text(controls.edit_loc_y, &settings.target_y.to_string());

    set_control_text(controls.edit_amount, &settings.click_amount);
    let amount_label = if settings.input_mode == 0 {
        "Click Amount (0 = forever):"
    } else {
        "Press Amount (0 = forever):"
    };
    set_control_text(controls.lbl_amount, amount_label);

    update_trigger_mode_options(
        controls.combo_trigger_mode,
        settings.input_mode,
        settings.trigger_mode as usize,
    );
    update_timing_visibility(&controls, settings.timing_mode);
    update_input_visibility(&controls, settings.input_mode);
    update_location_state(&controls, settings.input_mode, settings.location_mode, false);

    let hotkey_name = vk_to_string(settings.hotkey);
    let key_name = vk_to_string(settings.target_key as u32);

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

    let mut btn_pick = ButtonVisualState::new("Pick");
    btn_pick.enabled = settings.input_mode == 0;

    let app_controller = MacApp {
        state,
        controls,
        last_saved_settings: Some(settings.clone()),
        btn_start: ButtonVisualState::new(&format!("START ({})", hotkey_name)),
        btn_hotkeys: ButtonVisualState::new("Set Hotkey"),
        btn_key_target: ButtonVisualState::new(&format!("Key: {}", key_name)),
        btn_pick_pos: btn_pick,
    };

    let ns_app = app_controller.controls.app;
    let ns_win = app_controller.controls.window;

    APP_STATE.with(|cell| {
        *cell.borrow_mut() = Some(app_controller);
    });

    // Show window and activate app
    unsafe {
        let _pool = AutoreleasePool::new();
        msg_send!(ns_win, super::objc::sel(b"makeKeyAndOrderFront:\0"), super::objc::NIL => Id => ());
        msg_send!(ns_app, super::objc::sel(b"activateIgnoringOtherApps:\0"), super::objc::YES => super::objc::Bool => ());
    }
    sync_window_bounds(ns_win);

    // Check Accessibility permission on launch (prompts macOS dialog once if missing) and arm global hotkey
    if !is_accessibility_trusted() {
        let _ = prompt_accessibility_permission();
    }
    register_start_stop_hotkey(settings.hotkey);

    // Background update check on startup (non-blocking)
    spawn_update_check(false, 800);

    // Enter native Cocoa event loop (0.0% idle CPU & GPU)
    unsafe {
        msg_send!(ns_app, super::objc::sel(b"run\0") => ());
    }
}
