#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod state;
mod theme;
mod tray;
mod views;
mod worker;

use std::collections::BTreeSet;
use std::sync::{Mutex, OnceLock};

use iced::futures::stream;
use iced::widget::{button, column, container, row, text, Space};
use iced::{window, Alignment, Element, Font, Length, Size, Subscription, Task, Theme};
use rainy75_core::{
    default_keycode, is_valid_advanced_output, set_autostart_enabled, AdvancedKeyRecord,
    KeycodeCategory, LightingConfig, MacroAction, MacroBinding, MacroSlot, MacroStopType,
    Rainy75Client, SocdMode, TopRightModule, ARROW_KEY_INDICES, DIGIT_KEY_INDICES,
    KEY_COUNT_PHYSICAL, MACRO_SLOTS, WASD_KEY_INDICES,
};
use tokio::sync::mpsc as async_mpsc;

use state::{
    AdvModeChoice, AppPreferences, LightingSubTab, Message, NavTab, RainyApp, ToastMessage,
};
use theme::{app_theme, card_style, chip_button_style, palette};
use tray::{generate_app_icon_rgba, TrayAction, TrayController};
use worker::{spawn_device_worker, WorkerCommand, WorkerEvent};

static WORKER_RX: OnceLock<Mutex<Option<async_mpsc::Receiver<WorkerEvent>>>> = OnceLock::new();
static TRAY_RX: OnceLock<Mutex<Option<async_mpsc::UnboundedReceiver<TrayAction>>>> =
    OnceLock::new();

fn worker_event_stream() -> impl iced::futures::Stream<Item = Message> {
    let rx = WORKER_RX
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|mut g| g.take());
    stream::unfold(rx, |mut opt_rx| async move {
        let rx = opt_rx.as_mut()?;
        let ev = rx.recv().await?;
        Some((Message::Worker(ev), opt_rx))
    })
}

fn tray_action_stream() -> impl iced::futures::Stream<Item = Message> {
    let rx = TRAY_RX
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|mut g| g.take());
    stream::unfold(rx, |mut opt_rx| async move {
        let rx = opt_rx.as_mut()?;
        let act = rx.recv().await?;
        Some((Message::Tray(act), opt_rx))
    })
}

fn main() -> iced::Result {
    env_logger::init();
    let cli_minimized = std::env::args().any(|a| a == "--minimized");

    // Initialize event-driven tray BEFORE creating window so we never spawn an invisible zombie if tray init fails.
    let (tray_tx, tray_rx) = async_mpsc::unbounded_channel::<TrayAction>();
    let _ = TRAY_RX.set(Mutex::new(Some(tray_rx)));
    let tray = TrayController::new(tray_tx).ok();
    let start_hidden = cli_minimized && tray.is_some();

    let (worker, worker_rx) = spawn_device_worker();
    let _ = WORKER_RX.set(Mutex::new(Some(worker_rx)));
    let _ = worker.tx.send(WorkerCommand::ScanAndConnect {
        preferred_path: None,
    });

    let (rgba, w, h) = generate_app_icon_rgba();
    let win_icon = window::icon::from_rgba(rgba, w, h).ok();

    let boot_holder = Mutex::new(Some((worker, tray)));

    iced::application("Rainy75-RS · WOB Rainy75 V2 原生驱动", update, view)
        .subscription(subscription)
        .theme(theme_fn)
        .default_font(Font::with_name("Microsoft YaHei UI"))
        .window(window::Settings {
            size: Size::new(1240.0, 820.0),
            min_size: Some(Size::new(1020.0, 680.0)),
            exit_on_close_request: false,
            visible: !start_hidden,
            icon: win_icon,
            ..Default::default()
        })
        .run_with(move || {
            let (worker, tray) = boot_holder
                .lock()
                .expect("boot lock")
                .take()
                .expect("boot once");
            boot(worker, tray, start_hidden)
        })
}

fn boot(
    worker: worker::DeviceWorkerHandle,
    tray: Option<TrayController>,
    start_hidden: bool,
) -> (RainyApp, Task<Message>) {
    let prefs = AppPreferences::load();

    let app = RainyApp {
        worker,
        tray,
        main_window_id: None,
        window_hidden: start_hidden,
        prefs,
        active_tab: NavTab::Keymap,
        available_devices: Vec::new(),
        active_device_path: None,
        snapshot: None,
        status_text: "正在扫描 Rainy75 V2 设备...".to_string(),
        toast: None,
        active_layer: 0,
        selected_key: 0,
        keycode_category: KeycodeCategory::Basic,
        keycode_search: String::new(),
        adv_slot: 1,
        adv_mode: AdvModeChoice::ModTap,
        adv_layer: 0,
        adv_key1: 45,
        adv_key2: 48,
        adv_output: -8,
        adv_hold_10ms: 30,
        adv_socd: SocdMode::LastInput,
        adv_in_mods: 0,
        adv_out_mods: 0,
        lighting_tab: LightingSubTab::Effects,
        draft_lighting: LightingConfig::default(),
        lighting_dirty: false,
        draft_matrix_lighting: LightingConfig {
            mode: 1,
            ..LightingConfig::default()
        },
        live_preview: false,
        realtime_leds: None,
        per_key_selection: BTreeSet::new(),
        paint_rgb: [56, 189, 248],
        draft_macros: vec![MacroSlot::default(); MACRO_SLOTS],
        macros_dirty: false,
        selected_macro: 0,
        macro_new_key: 4, // 'A'
        macro_new_delay: "20".to_string(),
        bind_key: 13, // Home
        bind_layer: 0,
        bind_stop_type: MacroStopType::Once,
        bind_repeat: "3".to_string(),
        draft_press_debounce: 5,
        draft_release_debounce: 5,
        confirm_factory_reset: false,
    };

    let task = if start_hidden {
        window::get_oldest().map(Message::HideMainWindow)
    } else {
        Task::none()
    };
    (app, task)
}

fn theme_fn(app: &RainyApp) -> Theme {
    app_theme(app.prefs.dark_mode)
}

/// 100% Event-driven subscription: ZERO timer polling and ZERO idle redraws!
fn subscription(_app: &RainyApp) -> Subscription<Message> {
    Subscription::batch([
        Subscription::run(worker_event_stream),
        Subscription::run(tray_action_stream),
        window::open_events().map(Message::WindowOpened),
        window::close_requests().map(Message::WindowCloseRequested),
    ])
}

fn sync_tray_tooltip(app: &RainyApp) {
    let Some(tray) = &app.tray else {
        return;
    };
    if let Some(snap) = &app.snapshot {
        let bat = snap
            .battery
            .map(|b| format!("{}% ({})", b.percent, b.charge_state.label_zh()))
            .unwrap_or_else(|| "未知电量".into());
        tray.set_tooltip(&format!(
            "Rainy75-RS | {} | 配置 {} | {}",
            snap.connection.label_zh(),
            (snap.active_profile as usize) + 1,
            bat
        ));
    } else {
        tray.set_tooltip("Rainy75-RS | 未连接设备");
    }
}

fn stop_live_preview(app: &mut RainyApp) {
    if app.live_preview {
        app.live_preview = false;
        app.realtime_leds = None;
        let _ = app.worker.tx.send(WorkerCommand::SetLivePreview(false));
    }
}

fn shutdown_and_exit(app: &mut RainyApp) -> Task<Message> {
    stop_live_preview(app);
    app.worker.shutdown();
    iced::exit()
}

fn update(app: &mut RainyApp, message: Message) -> Task<Message> {
    match message {
        Message::Worker(ev) => {
            match ev {
                WorkerEvent::DevicesListed(list) => {
                    app.available_devices = list;
                }
                WorkerEvent::SnapshotLoaded {
                    snapshot: snap,
                    device_path,
                } => {
                    let profile_changed = app
                        .snapshot
                        .as_ref()
                        .map(|old| old.active_profile != snap.active_profile)
                        .unwrap_or(true);
                    let device_changed =
                        app.active_device_path.as_deref() != Some(device_path.as_str());

                    if profile_changed || device_changed || !app.lighting_dirty {
                        app.draft_lighting = snap.key_lighting;
                        app.lighting_dirty = false;
                    }
                    app.draft_matrix_lighting = snap.matrix_lighting;
                    if device_changed || !app.macros_dirty {
                        app.draft_macros = snap.macros.clone();
                        app.macros_dirty = false;
                    }
                    app.draft_press_debounce =
                        snap.system.press_debounce.first().copied().unwrap_or(5);
                    app.draft_release_debounce =
                        snap.system.release_debounce.first().copied().unwrap_or(5);
                    if snap.system.top_right_module != TopRightModule::LedMatrix7x7
                        && app.lighting_tab == LightingSubTab::Matrix
                    {
                        app.lighting_tab = LightingSubTab::Effects;
                    }

                    app.active_device_path = Some(device_path);
                    app.status_text = format!("已连接 {}", snap.product_name);
                    app.snapshot = Some(*snap);
                    if profile_changed || device_changed {
                        app.load_adv_slot_into_form(app.adv_slot);
                    }
                    sync_tray_tooltip(app);
                }
                WorkerEvent::Disconnected(reason) => {
                    app.snapshot = None;
                    app.active_device_path = None;
                    app.live_preview = false;
                    app.realtime_leds = None;
                    app.confirm_factory_reset = false;
                    app.status_text = reason.clone();
                    app.toast = Some(ToastMessage {
                        text: reason,
                        is_error: true,
                    });
                    sync_tray_tooltip(app);
                }
                WorkerEvent::BatteryUpdated(bat) => {
                    if let Some(snap) = app.snapshot.as_mut() {
                        snap.battery = Some(bat);
                    }
                    sync_tray_tooltip(app);
                }
                WorkerEvent::ProfileSwitched(prof) => {
                    if let Some(snap) = app.snapshot.as_mut() {
                        snap.active_profile = prof;
                    }
                    sync_tray_tooltip(app);
                }
                WorkerEvent::RealtimeRgb(leds) => {
                    if app.live_preview && !app.window_hidden {
                        app.realtime_leds = Some(leds);
                    }
                }
                WorkerEvent::MacrosSaved => {
                    app.macros_dirty = false;
                }
                WorkerEvent::LightingSaved => {
                    app.lighting_dirty = false;
                }
                WorkerEvent::ToastOk(text) => {
                    app.toast = Some(ToastMessage {
                        text,
                        is_error: false,
                    });
                }
                WorkerEvent::ToastErr(text) => {
                    app.toast = Some(ToastMessage {
                        text,
                        is_error: true,
                    });
                }
            }
            Task::none()
        }
        Message::Tray(action) => match action {
            TrayAction::ShowWindow => {
                if let Some(id) = app.main_window_id {
                    update(app, Message::ShowMainWindow(Some(id)))
                } else {
                    window::get_oldest().map(Message::ShowMainWindow)
                }
            }
            TrayAction::Refresh => {
                if app.snapshot.is_some() {
                    let _ = app.worker.tx.send(WorkerCommand::RefreshSnapshot);
                } else {
                    let _ = app.worker.tx.send(WorkerCommand::ScanAndConnect {
                        preferred_path: None,
                    });
                }
                Task::none()
            }
            TrayAction::SwitchProfile(p) => {
                let _ = app.worker.tx.send(WorkerCommand::SwitchProfile(p));
                Task::none()
            }
            TrayAction::Quit => shutdown_and_exit(app),
        },
        Message::WindowOpened(id) => {
            app.main_window_id = Some(id);
            if app.window_hidden {
                window::change_mode(id, window::Mode::Hidden)
            } else {
                Task::none()
            }
        }
        Message::WindowCloseRequested(id) => {
            app.main_window_id = Some(id);
            if app.prefs.close_to_tray && app.tray.is_some() {
                app.window_hidden = true;
                stop_live_preview(app);
                window::change_mode(id, window::Mode::Hidden)
            } else {
                shutdown_and_exit(app)
            }
        }
        Message::ShowMainWindow(Some(id)) => {
            app.main_window_id = Some(id);
            app.window_hidden = false;
            Task::batch([
                window::change_mode(id, window::Mode::Windowed),
                window::minimize(id, false),
                window::gain_focus(id),
            ])
        }
        Message::HideMainWindow(Some(id)) => {
            app.main_window_id = Some(id);
            app.window_hidden = true;
            stop_live_preview(app);
            window::change_mode(id, window::Mode::Hidden)
        }
        Message::ShowMainWindow(None) | Message::HideMainWindow(None) => Task::none(),
        Message::QuitApp => shutdown_and_exit(app),

        Message::SelectTab(tab) => {
            app.active_tab = tab;
            app.confirm_factory_reset = false;
            if tab != NavTab::Lighting {
                stop_live_preview(app);
            }
            Task::none()
        }
        Message::Reconnect => {
            app.status_text = "正在重新扫描设备...".to_string();
            let _ = app.worker.tx.send(WorkerCommand::ScanAndConnect {
                preferred_path: None,
            });
            Task::none()
        }
        Message::SelectDevice(path) => {
            app.status_text = "正在切换设备接口...".to_string();
            let _ = app.worker.tx.send(WorkerCommand::ScanAndConnect {
                preferred_path: Some(path),
            });
            Task::none()
        }
        Message::RefreshDevice => {
            if app.snapshot.is_some() {
                let _ = app.worker.tx.send(WorkerCommand::RefreshSnapshot);
            } else {
                let _ = app.worker.tx.send(WorkerCommand::ScanAndConnect {
                    preferred_path: None,
                });
            }
            Task::none()
        }
        Message::DismissToast => {
            app.toast = None;
            Task::none()
        }

        // ==================== KEYMAP ====================
        Message::SelectLayer(l) => {
            app.active_layer = l.min(5);
            Task::none()
        }
        Message::SelectKey(idx) => {
            app.selected_key = idx;
            Task::none()
        }
        Message::SelectKeycodeCategory(cat) => {
            app.keycode_category = cat;
            app.keycode_search.clear();
            Task::none()
        }
        Message::KeycodeSearchChanged(q) => {
            app.keycode_search = q;
            Task::none()
        }
        Message::AssignKeycode(code) => {
            if let Some(snap) = &app.snapshot {
                let _ = app.worker.tx.send(WorkerCommand::SetKey {
                    layer: app.active_layer,
                    key_index: app.selected_key,
                    keycode: code,
                    main_fw_rev: snap.firmware.main_revision(),
                    mac_mode: snap.system.mac_mode,
                });
            }
            Task::none()
        }
        Message::RestoreSelectedKeyDefault => {
            if let Some(snap) = &app.snapshot {
                let def = default_keycode(app.active_layer, app.selected_key, snap.system.mac_mode);
                let _ = app.worker.tx.send(WorkerCommand::SetKey {
                    layer: app.active_layer,
                    key_index: app.selected_key,
                    keycode: def,
                    main_fw_rev: snap.firmware.main_revision(),
                    mac_mode: snap.system.mac_mode,
                });
            }
            Task::none()
        }
        Message::RestoreCurrentLayerDefaults => {
            if let Some(snap) = &app.snapshot {
                let _ = app.worker.tx.send(WorkerCommand::RestoreLayerDefaults {
                    layer: app.active_layer,
                    mac_mode: snap.system.mac_mode,
                    main_fw_rev: snap.firmware.main_revision(),
                });
            }
            Task::none()
        }

        // ==================== ADVANCED KEYS ====================
        Message::SelectAdvSlot(slot) => {
            app.load_adv_slot_into_form(slot);
            Task::none()
        }
        Message::SelectAdvMode(mode) => {
            app.adv_mode = mode;
            let allow_fn = mode == AdvModeChoice::ToggleHold;
            if !is_valid_advanced_output(app.adv_output, allow_fn) {
                app.adv_output = -8; // LCtrl safe fallback
            }
            Task::none()
        }
        Message::AdvLayerChanged(l) => {
            app.adv_layer = l.min(5);
            Task::none()
        }
        Message::AdvKey1Changed(k) => {
            app.adv_key1 = k;
            Task::none()
        }
        Message::AdvKey2Changed(k) => {
            app.adv_key2 = k;
            Task::none()
        }
        Message::AdvOutputChanged(c) => {
            app.adv_output = c;
            Task::none()
        }
        Message::AdvHoldMsChanged(v) => {
            app.adv_hold_10ms = v.max(1);
            Task::none()
        }
        Message::AdvSocdModeChanged(s) => {
            app.adv_socd = s;
            Task::none()
        }
        Message::AdvToggleInputMod(mask) => {
            app.adv_in_mods ^= mask;
            Task::none()
        }
        Message::AdvToggleOutputMod(mask) => {
            app.adv_out_mods ^= mask;
            Task::none()
        }
        Message::SaveAdvSlot => {
            let record = match app.adv_mode {
                AdvModeChoice::ModTap => AdvancedKeyRecord::ModTap {
                    layer: app.adv_layer,
                    key1: app.adv_key1,
                    output_keycode: app.adv_output,
                    hold_10ms: app.adv_hold_10ms,
                },
                AdvModeChoice::ToggleHold => AdvancedKeyRecord::ToggleHold {
                    layer: app.adv_layer,
                    key1: app.adv_key1,
                    output_keycode: app.adv_output,
                    hold_10ms: app.adv_hold_10ms,
                },
                AdvModeChoice::Socd => AdvancedKeyRecord::Socd {
                    layer: app.adv_layer,
                    key1: app.adv_key1,
                    key2: app.adv_key2,
                    socd_mode: app.adv_socd,
                },
                AdvModeChoice::KeyOverride => AdvancedKeyRecord::KeyOverride {
                    layer: app.adv_layer,
                    key1: app.adv_key1,
                    input_modifiers: app.adv_in_mods,
                    output_modifiers: app.adv_out_mods,
                    output_keycode: app.adv_output,
                },
            };
            let _ = app.worker.tx.send(WorkerCommand::SetAdvancedKey {
                slot: app.adv_slot,
                record,
            });
            Task::none()
        }
        Message::ClearAdvSlot(slot) => {
            let _ = app.worker.tx.send(WorkerCommand::SetAdvancedKey {
                slot,
                record: AdvancedKeyRecord::Disabled,
            });
            Task::none()
        }

        // ==================== LIGHTING ====================
        Message::SelectLightingSubTab(t) => {
            app.lighting_tab = t;
            Task::none()
        }
        Message::LightingTogglePower(on) => {
            app.draft_lighting.enabled = on;
            app.lighting_dirty = true;
            let _ = app
                .worker
                .tx
                .send(WorkerCommand::SetKeyLighting(app.draft_lighting));
            Task::none()
        }
        Message::LightingSelectEffect(id) => {
            app.draft_lighting.mode = id;
            app.draft_lighting.enabled = true;
            app.lighting_dirty = true;
            let _ = app
                .worker
                .tx
                .send(WorkerCommand::SetKeyLighting(app.draft_lighting));
            Task::none()
        }
        Message::LightingHueChanged(h) => {
            app.draft_lighting.hue = h;
            app.draft_lighting.color_mode = 0;
            app.lighting_dirty = true;
            Task::none()
        }
        Message::LightingSatChanged(s) => {
            app.draft_lighting.saturation = s;
            app.draft_lighting.color_mode = 0;
            app.lighting_dirty = true;
            Task::none()
        }
        Message::LightingBriChanged(v) => {
            app.draft_lighting.brightness = v.min(240);
            app.lighting_dirty = true;
            Task::none()
        }
        Message::LightingSpeedChanged(sp) => {
            app.draft_lighting.speed = sp;
            app.lighting_dirty = true;
            Task::none()
        }
        Message::LightingDirectionChanged(dir) => {
            app.draft_lighting.direction = dir & 1;
            app.lighting_dirty = true;
            let _ = app
                .worker
                .tx
                .send(WorkerCommand::SetKeyLighting(app.draft_lighting));
            Task::none()
        }
        Message::LightingColorModeChanged(cm) => {
            app.draft_lighting.color_mode = cm & 1;
            app.lighting_dirty = true;
            let _ = app
                .worker
                .tx
                .send(WorkerCommand::SetKeyLighting(app.draft_lighting));
            Task::none()
        }
        Message::ApplyKeyLighting => {
            let _ = app
                .worker
                .tx
                .send(WorkerCommand::SetKeyLighting(app.draft_lighting));
            Task::none()
        }
        Message::ToggleLivePreview(on) => {
            app.live_preview = on;
            if !on {
                app.realtime_leds = None;
            }
            let _ = app.worker.tx.send(WorkerCommand::SetLivePreview(on));
            Task::none()
        }
        Message::PerKeyToggleSelect(idx) => {
            if !app.per_key_selection.remove(&idx) {
                app.per_key_selection.insert(idx);
            }
            Task::none()
        }
        Message::PerKeyQuickSelect(preset) => {
            app.per_key_selection.clear();
            match preset {
                "all" => app.per_key_selection.extend(0..KEY_COUNT_PHYSICAL),
                "wasd" => app.per_key_selection.extend(WASD_KEY_INDICES),
                "digits" => app.per_key_selection.extend(DIGIT_KEY_INDICES),
                "arrows" => app.per_key_selection.extend(ARROW_KEY_INDICES),
                _ => {}
            }
            Task::none()
        }
        Message::PerKeyColorR(r) => {
            app.paint_rgb[0] = r;
            Task::none()
        }
        Message::PerKeyColorG(g) => {
            app.paint_rgb[1] = g;
            Task::none()
        }
        Message::PerKeyColorB(b) => {
            app.paint_rgb[2] = b;
            Task::none()
        }
        Message::PerKeyPickSwatch(rgb) => {
            app.paint_rgb = rgb;
            Task::none()
        }
        Message::ApplyPerKeyStatic => {
            if app.per_key_selection.is_empty() {
                app.toast = Some(ToastMessage {
                    text: "请先点击上方键盘选择至少一个按键".into(),
                    is_error: true,
                });
            } else {
                let keys: Vec<usize> = app.per_key_selection.iter().copied().collect();
                let _ = app.worker.tx.send(WorkerCommand::SetPerKeyRgb {
                    keys,
                    rgb: app.paint_rgb,
                    static_enabled: true,
                });
            }
            Task::none()
        }
        Message::ClearSelectedPerKeyStatic => {
            if !app.per_key_selection.is_empty() {
                let keys: Vec<usize> = app.per_key_selection.iter().copied().collect();
                let _ = app.worker.tx.send(WorkerCommand::SetPerKeyRgb {
                    keys,
                    rgb: [0, 0, 0],
                    static_enabled: false,
                });
            }
            Task::none()
        }
        Message::ClearAllPerKeyStatic => {
            let _ = app.worker.tx.send(WorkerCommand::ClearAllPerKeyStatic);
            Task::none()
        }
        Message::MatrixTogglePower(on) => {
            app.draft_matrix_lighting.enabled = on;
            let _ = app
                .worker
                .tx
                .send(WorkerCommand::SetMatrixLighting(app.draft_matrix_lighting));
            Task::none()
        }
        Message::MatrixSelectEffect(id) => {
            app.draft_matrix_lighting.mode = id;
            app.draft_matrix_lighting.enabled = true;
            let _ = app
                .worker
                .tx
                .send(WorkerCommand::SetMatrixLighting(app.draft_matrix_lighting));
            Task::none()
        }
        Message::MatrixBriChanged(v) => {
            app.draft_matrix_lighting.brightness = v.min(240);
            Task::none()
        }
        Message::MatrixSpeedChanged(s) => {
            app.draft_matrix_lighting.speed = s;
            Task::none()
        }
        Message::ApplyMatrixLighting => {
            let _ = app
                .worker
                .tx
                .send(WorkerCommand::SetMatrixLighting(app.draft_matrix_lighting));
            Task::none()
        }
        Message::MatrixPaintPixel(index) => {
            let _ = app.worker.tx.send(WorkerCommand::SetMatrixPixel {
                index,
                rgb: app.paint_rgb,
                static_enabled: true,
            });
            Task::none()
        }
        Message::ClearAllMatrixStatic => {
            let _ = app.worker.tx.send(WorkerCommand::ClearAllMatrixStatic);
            Task::none()
        }

        // ==================== MACROS ====================
        Message::SelectMacroSlot(idx) => {
            app.selected_macro = idx.min(MACRO_SLOTS - 1);
            Task::none()
        }
        Message::MacroToggleEnabled(on) => {
            if let Some(m) = app.draft_macros.get_mut(app.selected_macro) {
                m.enabled = on;
                app.macros_dirty = true;
            }
            Task::none()
        }
        Message::MacroNewActionKey(k) => {
            app.macro_new_key = k;
            Task::none()
        }
        Message::MacroNewActionDelay(s) => {
            app.macro_new_delay = s.chars().filter(|c| c.is_ascii_digit()).take(5).collect();
            Task::none()
        }
        Message::MacroAddTapAction => {
            match app.macro_new_delay.trim().parse::<u16>() {
                Ok(delay) => {
                    let k = app.macro_new_key;
                    app.push_macro_action(MacroAction {
                        keycode: k,
                        pressed: true,
                        delay_ms: delay,
                    });
                    app.push_macro_action(MacroAction {
                        keycode: k,
                        pressed: false,
                        delay_ms: delay,
                    });
                }
                Err(_) => {
                    app.toast = Some(ToastMessage {
                        text: "延迟时间必须为 0 ~ 65535 之间的整数（毫秒）".into(),
                        is_error: true,
                    });
                }
            }
            Task::none()
        }
        Message::MacroAddSingleAction(pressed) => {
            match app.macro_new_delay.trim().parse::<u16>() {
                Ok(delay) => {
                    app.push_macro_action(MacroAction {
                        keycode: app.macro_new_key,
                        pressed,
                        delay_ms: delay,
                    });
                }
                Err(_) => {
                    app.toast = Some(ToastMessage {
                        text: "延迟时间必须为 0 ~ 65535 之间的整数（毫秒）".into(),
                        is_error: true,
                    });
                }
            }
            Task::none()
        }
        Message::MacroDeleteAction(i) => {
            if let Some(m) = app.draft_macros.get_mut(app.selected_macro) {
                if i < m.actions.len() {
                    m.actions.remove(i);
                    app.macros_dirty = true;
                }
            }
            Task::none()
        }
        Message::MacroMoveActionUp(i) => {
            if let Some(m) = app.draft_macros.get_mut(app.selected_macro) {
                if i > 0 && i < m.actions.len() {
                    m.actions.swap(i - 1, i);
                    app.macros_dirty = true;
                }
            }
            Task::none()
        }
        Message::MacroMoveActionDown(i) => {
            if let Some(m) = app.draft_macros.get_mut(app.selected_macro) {
                if i + 1 < m.actions.len() {
                    m.actions.swap(i, i + 1);
                    app.macros_dirty = true;
                }
            }
            Task::none()
        }
        Message::MacroClearActions => {
            if let Some(m) = app.draft_macros.get_mut(app.selected_macro) {
                m.actions.clear();
                m.enabled = false;
                app.macros_dirty = true;
            }
            Task::none()
        }
        Message::SaveAllMacros => {
            let _ = app
                .worker
                .tx
                .send(WorkerCommand::SaveMacros(app.draft_macros.clone()));
            Task::none()
        }
        Message::BindKeyChanged(k) => {
            app.bind_key = k;
            Task::none()
        }
        Message::BindLayerChanged(l) => {
            app.bind_layer = l.min(5);
            Task::none()
        }
        Message::BindStopTypeChanged(st) => {
            app.bind_stop_type = st;
            Task::none()
        }
        Message::BindRepeatChanged(r) => {
            app.bind_repeat = r.chars().filter(|c| c.is_ascii_digit()).take(9).collect();
            Task::none()
        }
        Message::CreateMacroBinding => {
            if let Some(snap) = &app.snapshot {
                let repeat = if app.bind_stop_type == MacroStopType::RepeatCount {
                    match app.bind_repeat.trim().parse::<u32>() {
                        Ok(v) if v >= 1 => v,
                        _ => {
                            app.toast = Some(ToastMessage {
                                text: "重复次数必须为大于等于 1 的正整数".into(),
                                is_error: true,
                            });
                            return Task::none();
                        }
                    }
                } else {
                    0
                };
                let target_slot = snap
                    .macro_bindings
                    .iter()
                    .position(|b| b.key == app.bind_key && b.layer == app.bind_layer)
                    .or_else(|| snap.macro_bindings.iter().position(|b| b.is_empty()));
                match target_slot {
                    Some(slot) => {
                        let binding = MacroBinding {
                            key: app.bind_key,
                            layer: app.bind_layer,
                            stop_type: app.bind_stop_type,
                            macro_index: app.selected_macro as u8,
                            repeat_count: repeat,
                        };
                        let _ = app
                            .worker
                            .tx
                            .send(WorkerCommand::SetMacroBinding { slot, binding });
                    }
                    None => {
                        app.toast = Some(ToastMessage {
                            text: "40 个宏绑定槽位已满，请先解绑不需要的项".into(),
                            is_error: true,
                        });
                    }
                }
            }
            Task::none()
        }
        Message::ClearMacroBinding(slot) => {
            let _ = app
                .worker
                .tx
                .send(WorkerCommand::ClearMacroBinding { slot });
            Task::none()
        }

        // ==================== PROFILES ====================
        Message::SwitchProfile(p) => {
            let _ = app.worker.tx.send(WorkerCommand::SwitchProfile(p));
            Task::none()
        }
        Message::ToggleExtraProfile2(on) => {
            if let Some(snap) = &app.snapshot {
                let _ = app.worker.tx.send(WorkerCommand::SetExtraProfiles {
                    p2: on,
                    p3: snap.extra_profiles_enabled[1],
                });
            }
            Task::none()
        }
        Message::ToggleExtraProfile3(on) => {
            if let Some(snap) = &app.snapshot {
                let _ = app.worker.tx.send(WorkerCommand::SetExtraProfiles {
                    p2: snap.extra_profiles_enabled[0],
                    p3: on,
                });
            }
            Task::none()
        }
        Message::ExportProfileJson => {
            if let Some(snap) = &app.snapshot {
                match Rainy75Client::export_profile_json(snap) {
                    Ok(json) => {
                        let suggested = format!(
                            "rainy75v2-profile-{}.json",
                            (snap.active_profile as usize) + 1
                        );
                        return Task::perform(
                            async move {
                                let handle = rfd::AsyncFileDialog::new()
                                    .set_file_name(suggested)
                                    .add_filter("JSON 配置文件", &["json"])
                                    .save_file()
                                    .await;
                                match handle {
                                    Some(file) => {
                                        let path = file.path().to_path_buf();
                                        tokio::task::spawn_blocking(move || {
                                            std::fs::write(&path, json)
                                                .map(|()| Some(path.display().to_string()))
                                                .map_err(|e| format!("写入文件失败：{e}"))
                                        })
                                        .await
                                        .unwrap_or_else(|e| Err(e.to_string()))
                                    }
                                    None => Ok(None),
                                }
                            },
                            Message::ExportProfileFinished,
                        );
                    }
                    Err(e) => {
                        app.toast = Some(ToastMessage {
                            text: format!("序列化失败：{e}"),
                            is_error: true,
                        });
                    }
                }
            }
            Task::none()
        }
        Message::ExportProfileFinished(res) => {
            match res {
                Ok(Some(path)) => {
                    app.toast = Some(ToastMessage {
                        text: format!("配置已导出到 {path}"),
                        is_error: false,
                    });
                }
                Ok(None) => {}
                Err(e) => {
                    app.toast = Some(ToastMessage {
                        text: e,
                        is_error: true,
                    });
                }
            }
            Task::none()
        }
        Message::ImportProfileJson => {
            if app.snapshot.is_some() {
                return Task::perform(
                    async move {
                        let handle = rfd::AsyncFileDialog::new()
                            .add_filter("JSON 配置文件", &["json"])
                            .pick_file()
                            .await;
                        match handle {
                            Some(file) => {
                                let path = file.path().to_path_buf();
                                tokio::task::spawn_blocking(move || {
                                    std::fs::read_to_string(&path)
                                        .map(Some)
                                        .map_err(|e| format!("读取文件失败：{e}"))
                                })
                                .await
                                .unwrap_or_else(|e| Err(e.to_string()))
                            }
                            None => Ok(None),
                        }
                    },
                    Message::ImportProfilePicked,
                );
            }
            Task::none()
        }
        Message::ImportProfilePicked(res) => {
            match res {
                Ok(Some(json)) => {
                    if let Some(snap) = &app.snapshot {
                        let _ = app.worker.tx.send(WorkerCommand::ImportProfileJson {
                            json,
                            main_fw_rev: snap.firmware.main_revision(),
                        });
                    }
                }
                Ok(None) => {}
                Err(e) => {
                    app.toast = Some(ToastMessage {
                        text: e,
                        is_error: true,
                    });
                }
            }
            Task::none()
        }

        // ==================== SETTINGS ====================
        Message::SetPollingRate(rate) => {
            let _ = app.worker.tx.send(WorkerCommand::SetPollingRate(rate));
            Task::none()
        }
        Message::SelectLightSleepMins(mins) => {
            if let Some(snap) = &app.snapshot {
                let light = mins.saturating_mul(60);
                let mut deep = snap.system.deep_sleep_secs;
                if light > 0 && deep > 0 && light > deep {
                    deep = light;
                }
                let _ = app.worker.tx.send(WorkerCommand::SetSleepTimers {
                    light_secs: light,
                    deep_secs: deep,
                });
            }
            Task::none()
        }
        Message::SelectDeepSleepMins(mins) => {
            if let Some(snap) = &app.snapshot {
                let deep = mins.saturating_mul(60);
                let mut light = snap.system.light_sleep_secs;
                if light > 0 && deep > 0 && light > deep {
                    light = deep;
                }
                let _ = app.worker.tx.send(WorkerCommand::SetSleepTimers {
                    light_secs: light,
                    deep_secs: deep,
                });
            }
            Task::none()
        }
        Message::PressDebounceChanged(ms) => {
            app.draft_press_debounce = ms;
            Task::none()
        }
        Message::ReleaseDebounceChanged(ms) => {
            app.draft_release_debounce = ms;
            Task::none()
        }
        Message::ApplyDebounce => {
            let _ = app.worker.tx.send(WorkerCommand::SetDebounceAll {
                press_ms: app.draft_press_debounce,
                release_ms: app.draft_release_debounce,
            });
            Task::none()
        }
        Message::ToggleWinLock(on) => {
            if let Some(snap) = &app.snapshot {
                let _ = app.worker.tx.send(WorkerCommand::SetMacAndWinlock {
                    mac_mode: snap.system.mac_mode,
                    win_locked: on,
                    mac_changed: false,
                });
            }
            Task::none()
        }
        Message::ToggleMacMode(on) => {
            if let Some(snap) = &app.snapshot {
                let _ = app.worker.tx.send(WorkerCommand::SetMacAndWinlock {
                    mac_mode: on,
                    win_locked: snap.system.win_locked,
                    mac_changed: true,
                });
            }
            Task::none()
        }
        Message::RequestFactoryReset => {
            app.confirm_factory_reset = true;
            Task::none()
        }
        Message::CancelFactoryReset => {
            app.confirm_factory_reset = false;
            Task::none()
        }
        Message::ConfirmFactoryReset => {
            app.confirm_factory_reset = false;
            let _ = app.worker.tx.send(WorkerCommand::FactoryReset);
            Task::none()
        }

        // ==================== APP PREFS ====================
        Message::ToggleDarkMode(on) => {
            app.prefs.dark_mode = on;
            app.prefs.save();
            Task::none()
        }
        Message::ToggleCloseToTray(on) => {
            app.prefs.close_to_tray = on;
            app.prefs.save();
            Task::none()
        }
        Message::ToggleAutostart(on) => {
            match set_autostart_enabled(on, app.prefs.start_minimized) {
                Ok(()) => {
                    app.prefs.autostart = on;
                    app.prefs.save();
                    app.toast = Some(ToastMessage {
                        text: format!("已{}开机自启", if on { "开启" } else { "关闭" }),
                        is_error: false,
                    });
                }
                Err(e) => {
                    app.toast = Some(ToastMessage {
                        text: e.to_string(),
                        is_error: true,
                    });
                }
            }
            Task::none()
        }
        Message::ToggleStartMinimized(on) => {
            app.prefs.start_minimized = on;
            app.prefs.save();
            if app.prefs.autostart {
                if let Err(e) = set_autostart_enabled(true, on) {
                    app.toast = Some(ToastMessage {
                        text: e.to_string(),
                        is_error: true,
                    });
                }
            }
            Task::none()
        }
    }
}

fn view(app: &RainyApp) -> Element<'_, Message> {
    let p = palette(app.prefs.dark_mode);
    let sidebar = views::sidebar::view_sidebar(app);
    let top_banner = views::sidebar::view_top_banner(app);

    let main_body: Element<'_, Message> = match app.active_tab {
        NavTab::Settings => views::settings::view_settings(app, app.snapshot.as_ref()),
        _ => match &app.snapshot {
            Some(snap) => match app.active_tab {
                NavTab::Keymap => views::keymap::view_keymap(app, snap),
                NavTab::AdvancedKeys => views::advanced::view_advanced(app, snap),
                NavTab::Lighting => views::lighting::view_lighting(app, snap),
                NavTab::Macros => views::macros::view_macros(app, snap),
                NavTab::Profiles => views::profiles::view_profiles(app, snap),
                NavTab::Settings => unreachable!(),
            },
            None => container(
                column![
                    text("等待连接 WOB Rainy75 V2").size(22).color(p.text_primary),
                    text(&app.status_text).size(13).color(p.text_muted),
                    text("支持 USB 有线模式（PID 0x3075）与 2.4G 无线接收器（PID 0x3071）。请确认官方 WOBHub 未独占设备。")
                        .size(12)
                        .color(p.text_muted),
                    Space::with_height(Length::Fixed(8.0)),
                    button(text("立即扫描并连接").size(14))
                        .padding([10, 22])
                        .style(chip_button_style(app.prefs.dark_mode, true))
                        .on_press(Message::Reconnect),
                ]
                .spacing(10)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(card_style(app.prefs.dark_mode))
            .into(),
        },
    };

    let content = container(column![top_banner, main_body].spacing(12))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(16);

    row![sidebar, content]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
