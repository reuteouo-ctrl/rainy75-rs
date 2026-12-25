use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rainy75_core::{
    key_position_name, AdvancedKeyRecord, AudioSpectrumAnalyzer, BatteryInfo, DeviceEvent,
    DeviceSnapshot, HidDeviceInfo, LightingConfig, MacroBinding, MacroSlot, PollingRate,
    Rainy75Client, RainyError, RealtimeFxConfig, RealtimeFxEngine, RealtimeFxMode,
};
use tokio::sync::mpsc as async_mpsc;

use crate::capture_win::{AudioLoopbackCapture, ScreenSampler};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum WorkerCommand {
    ScanAndConnect {
        preferred_path: Option<String>,
    },
    Disconnect,
    RefreshSnapshot,
    SetWindowVisible(bool),
    SetKey {
        layer: u8,
        key_index: usize,
        keycode: i16,
        main_fw_rev: u32,
        mac_mode: bool,
    },
    RestoreLayerDefaults {
        layer: u8,
        mac_mode: bool,
        main_fw_rev: u32,
    },
    SetAdvancedKey {
        slot: usize,
        record: AdvancedKeyRecord,
    },
    SetKeyLighting(LightingConfig),
    SetPerKeyRgb {
        keys: Vec<usize>,
        rgb: [u8; 3],
        static_enabled: bool,
    },
    ClearAllPerKeyStatic,
    SetMatrixLighting(LightingConfig),
    SetMatrixPixel {
        index: usize,
        rgb: [u8; 3],
        static_enabled: bool,
    },
    ClearAllMatrixStatic,
    SetLivePreview(bool),
    SetRealtimeFx(RealtimeFxConfig),
    SaveMacros(Vec<MacroSlot>),
    SetMacroBinding {
        slot: usize,
        binding: MacroBinding,
    },
    ClearMacroBinding {
        slot: usize,
    },
    SwitchProfile(u8),
    SetExtraProfiles {
        p2: bool,
        p3: bool,
    },
    SetPollingRate(PollingRate),
    SetSleepTimers {
        light_secs: u16,
        deep_secs: u16,
    },
    SetDebounceAll {
        press_ms: u8,
        release_ms: u8,
    },
    SetDebounceKey {
        key_index: usize,
        press_ms: u8,
        release_ms: u8,
    },
    SetMacAndWinlock {
        mac_mode: bool,
        win_locked: bool,
        mac_changed: bool,
    },
    FactoryReset,
    ImportProfileJson {
        json: String,
        main_fw_rev: u32,
    },
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum WorkerEvent {
    DevicesListed(Vec<HidDeviceInfo>),
    SnapshotLoaded {
        snapshot: Box<DeviceSnapshot>,
        device_path: String,
    },
    Disconnected(String),
    BatteryUpdated(BatteryInfo),
    ProfileSwitched(u8),
    RealtimeRgb(Vec<[u8; 3]>),
    RealtimeFxStopped(String),
    MacrosSaved,
    LightingSaved,
    ToastOk(String),
    ToastErr(String),
}

pub struct DeviceWorkerHandle {
    pub tx: Sender<WorkerCommand>,
    join: Option<JoinHandle<()>>,
}

impl DeviceWorkerHandle {
    pub fn shutdown(&mut self) {
        let _ = self.tx.send(WorkerCommand::Shutdown);
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
    }
}

struct WorkerState {
    client: Option<Rainy75Client>,
    auto_reconnect: bool,
    preferred_path: Option<String>,
    live_preview: bool,
    window_visible: bool,
    fx_config: RealtimeFxConfig,
    audio_cap: Option<AudioLoopbackCapture>,
    audio_analyzer: AudioSpectrumAnalyzer,
    screen_sampler: Option<ScreenSampler>,
    screen_fail_streak: u32,
    fx_engine: RealtimeFxEngine,
    pcm_buf: Vec<f32>,
    last_device_paths: Vec<String>,
    last_audio_retry: Instant,
    last_fx_tick: Instant,
    last_fx_preview_push: Instant,
}

impl WorkerState {
    fn new() -> Self {
        Self {
            client: None,
            auto_reconnect: true,
            preferred_path: None,
            live_preview: false,
            window_visible: true,
            fx_config: RealtimeFxConfig::default(),
            audio_cap: None,
            audio_analyzer: AudioSpectrumAnalyzer::new(),
            screen_sampler: None,
            screen_fail_streak: 0,
            fx_engine: RealtimeFxEngine::new(),
            pcm_buf: Vec::with_capacity(2048),
            last_device_paths: Vec::new(),
            last_audio_retry: Instant::now() - Duration::from_secs(5),
            last_fx_tick: Instant::now(),
            last_fx_preview_push: Instant::now(),
        }
    }

    fn stop_fx_captures(&mut self) {
        self.audio_cap = None;
        self.screen_sampler = None;
        self.screen_fail_streak = 0;
        self.audio_analyzer.reset();
        self.fx_engine.reset();
        self.pcm_buf.clear();
    }

    fn stop_fx_and_notify(&mut self, ev_tx: &async_mpsc::Sender<WorkerEvent>, reason: String) {
        if self.fx_config.mode.is_active() {
            self.fx_config.mode = RealtimeFxMode::Off;
            self.stop_fx_captures();
            send_important(ev_tx, WorkerEvent::RealtimeFxStopped(reason));
        }
    }

    fn publish_devices_if_changed(
        &mut self,
        list: &[HidDeviceInfo],
        ev_tx: &async_mpsc::Sender<WorkerEvent>,
        force: bool,
    ) {
        let paths: Vec<String> = list.iter().map(|d| d.path.clone()).collect();
        if force || paths != self.last_device_paths {
            self.last_device_paths = paths;
            send_important(ev_tx, WorkerEvent::DevicesListed(list.to_vec()));
        }
    }
}

pub fn spawn_device_worker() -> (DeviceWorkerHandle, async_mpsc::Receiver<WorkerEvent>) {
    let (cmd_tx, cmd_rx) = mpsc::channel::<WorkerCommand>();
    // Bounded event channel prevents unbounded memory growth if UI is paused.
    let (ev_tx, ev_rx) = async_mpsc::channel::<WorkerEvent>(64);

    let join = thread::spawn(move || {
        let mut st = WorkerState::new();
        let mut last_battery_poll = Instant::now();
        let mut last_preview_poll = Instant::now();
        let mut last_hotplug_scan = Instant::now();

        loop {
            let fx_active = st.fx_config.mode.is_active() && st.client.is_some();
            let wait_ms = if fx_active {
                20
            } else if st.live_preview && st.client.is_some() {
                40
            } else {
                120
            };

            match cmd_rx.recv_timeout(Duration::from_millis(wait_ms)) {
                Ok(WorkerCommand::Shutdown) => break,
                Ok(cmd) => {
                    handle_command(cmd, &mut st, &ev_tx);
                    let mut should_exit = false;
                    while let Ok(next_cmd) = cmd_rx.try_recv() {
                        if matches!(next_cmd, WorkerCommand::Shutdown) {
                            should_exit = true;
                            break;
                        }
                        handle_command(next_cmd, &mut st, &ev_tx);
                    }
                    if should_exit {
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }

            // 1. Hotplug auto-reconnect when disconnected (every 2s) or interface refresh (every 5s).
            if st.client.is_none() {
                if st.auto_reconnect && last_hotplug_scan.elapsed() >= Duration::from_secs(2) {
                    last_hotplug_scan = Instant::now();
                    if let Ok(list) = Rainy75Client::list_devices() {
                        st.publish_devices_if_changed(&list, &ev_tx, false);
                        let chosen = st
                            .preferred_path
                            .as_deref()
                            .and_then(|p| list.iter().find(|d| d.path == p).cloned())
                            .or_else(|| list.into_iter().next());
                        if let Some(dev) = chosen {
                            try_connect_device(dev, &mut st, &ev_tx, true);
                        }
                    }
                }
                continue;
            } else if last_hotplug_scan.elapsed() >= Duration::from_secs(5) {
                last_hotplug_scan = Instant::now();
                if let Ok(list) = Rainy75Client::list_devices() {
                    st.publish_devices_if_changed(&list, &ev_tx, false);
                }
            }

            // 2. Active device event polling, battery check, and realtime lighting streams.
            let mut fatal_disconnect: Option<String> = None;

            if let Some(c) = st.client.as_mut() {
                let poll_timeout = if st.fx_config.mode.is_active() { 1 } else { 5 };
                match c.poll_events(poll_timeout) {
                    Ok(events) => {
                        for ev in events {
                            match ev {
                                DeviceEvent::Battery(b) => {
                                    let _ = ev_tx.try_send(WorkerEvent::BatteryUpdated(b));
                                }
                                DeviceEvent::ProfileChanged(p) => {
                                    let _ = ev_tx.try_send(WorkerEvent::ProfileSwitched(p));
                                    if let Ok(snap) = c.read_snapshot() {
                                        let _ = ev_tx.try_send(WorkerEvent::SnapshotLoaded {
                                            snapshot: Box::new(snap),
                                            device_path: c.info().path.clone(),
                                        });
                                    }
                                }
                                DeviceEvent::WirelessOnline(false) => {
                                    let _ = ev_tx.try_send(WorkerEvent::ToastErr(
                                        "2.4G 键盘已休眠或离线".to_string(),
                                    ));
                                }
                                _ => {}
                            }
                        }
                    }
                    Err(e) => {
                        fatal_disconnect = Some(format!("设备断开：{e}"));
                    }
                }

                // Periodic battery poll every 15 seconds.
                if fatal_disconnect.is_none()
                    && last_battery_poll.elapsed() >= Duration::from_secs(15)
                {
                    last_battery_poll = Instant::now();
                    match c.query_battery_extended() {
                        Ok(b) => {
                            let _ = ev_tx.try_send(WorkerEvent::BatteryUpdated(b));
                        }
                        Err(
                            e @ (RainyError::Disconnected(_) | RainyError::TransportBarrier(_)),
                        ) => {
                            fatal_disconnect = Some(e.to_string());
                        }
                        Err(_) => {}
                    }
                }

                // USB-only 0x0C volatile RAM Realtime FX stream (~30 FPS).
                if fatal_disconnect.is_none() && st.fx_config.mode.is_active() {
                    if c.is_wireless() {
                        st.stop_fx_and_notify(
                            &ev_tx,
                            "实时氛围灯（0x0C）仅支持 USB 有线模式，已自动关闭".to_string(),
                        );
                    } else if st.last_fx_tick.elapsed() >= Duration::from_millis(32) {
                        let dt = st.last_fx_tick.elapsed().as_secs_f32();
                        st.last_fx_tick = Instant::now();
                        if let Some(frame) = tick_realtime_fx(&mut st, dt, &ev_tx) {
                            if let Some(client) = st.client.as_mut() {
                                match client.stream_realtime_rgb_usb(&frame) {
                                    Ok(()) => {
                                        if st.window_visible
                                            && st.last_fx_preview_push.elapsed()
                                                >= Duration::from_millis(65)
                                        {
                                            st.last_fx_preview_push = Instant::now();
                                            let _ = ev_tx
                                                .try_send(WorkerEvent::RealtimeRgb(frame.to_vec()));
                                        }
                                    }
                                    Err(
                                        e @ (RainyError::Disconnected(_)
                                        | RainyError::TransportBarrier(_)),
                                    ) => {
                                        fatal_disconnect = Some(e.to_string());
                                    }
                                    Err(e) => {
                                        st.stop_fx_and_notify(
                                            &ev_tx,
                                            format!("实时灯效流发送失败：{e}"),
                                        );
                                    }
                                }
                            }
                        }
                    }
                } else if fatal_disconnect.is_none() && st.live_preview {
                    // Live 0x3F hardware RGB preview readback (~12 FPS on USB, ~4 FPS on 2.4G).
                    let preview_interval = if c.is_wireless() { 250 } else { 85 };
                    if last_preview_poll.elapsed() >= Duration::from_millis(preview_interval) {
                        last_preview_poll = Instant::now();
                        match c.read_realtime_rgb() {
                            Ok(leds) => {
                                let _ = ev_tx.try_send(WorkerEvent::RealtimeRgb(leds));
                            }
                            Err(
                                e @ (RainyError::Disconnected(_) | RainyError::TransportBarrier(_)),
                            ) => {
                                fatal_disconnect = Some(e.to_string());
                            }
                            Err(_) => {}
                        }
                    }
                }
            }

            if let Some(reason) = fatal_disconnect {
                st.client = None;
                st.live_preview = false;
                st.stop_fx_and_notify(&ev_tx, "设备已断开，实时氛围灯已停止".to_string());
                last_hotplug_scan = Instant::now();
                send_important(&ev_tx, WorkerEvent::Disconnected(reason));
            }
        }

        // Cleanly stop captures & end any active 2.4G session before thread exit.
        st.stop_fx_captures();
        drop(st.client);
    });

    (
        DeviceWorkerHandle {
            tx: cmd_tx,
            join: Some(join),
        },
        ev_rx,
    )
}

fn tick_realtime_fx(
    st: &mut WorkerState,
    dt_secs: f32,
    ev_tx: &async_mpsc::Sender<WorkerEvent>,
) -> Option<[[u8; 3]; rainy75_core::LED_COUNT_KEYS]> {
    match st.fx_config.mode {
        RealtimeFxMode::Off => None,
        RealtimeFxMode::MusicSpectrum | RealtimeFxMode::MusicPulse => {
            if st.screen_sampler.is_some() {
                st.screen_sampler = None;
            }
            if st.audio_cap.is_none() {
                if st.last_audio_retry.elapsed() < Duration::from_secs(2) {
                    return None;
                }
                st.last_audio_retry = Instant::now();
                match AudioLoopbackCapture::open() {
                    Ok(cap) => {
                        st.audio_cap = Some(cap);
                    }
                    Err(e) => {
                        st.stop_fx_and_notify(ev_tx, format!("音频采集启动失败：{e}"));
                        return None;
                    }
                }
            }

            let sample_rate = st
                .audio_cap
                .as_ref()
                .map(|c| c.sample_rate())
                .unwrap_or(48_000);
            let read_res = st
                .audio_cap
                .as_mut()
                .map(|c| c.read_mono_samples(&mut st.pcm_buf))
                .unwrap_or(Ok(()));

            if let Err(e) = read_res {
                // Default audio device switched (e.g. plugged headphones) -> drop & reopen seamlessly.
                st.audio_cap = None;
                st.pcm_buf.clear();
                let _ = ev_tx.try_send(WorkerEvent::ToastErr(format!(
                    "{e}，正在自动重新连接音频流..."
                )));
                return None;
            }

            let bands = st.audio_analyzer.process_mono_samples(
                &st.pcm_buf,
                sample_rate,
                st.fx_config.sensitivity,
                st.fx_config.smoothing,
            );
            Some(st.fx_engine.render_audio(&st.fx_config, &bands, dt_secs))
        }
        RealtimeFxMode::ScreenAmbilight => {
            if st.audio_cap.is_some() {
                st.audio_cap = None;
            }
            if st.screen_sampler.is_none() {
                match ScreenSampler::new() {
                    Ok(s) => st.screen_sampler = Some(s),
                    Err(e) => {
                        st.stop_fx_and_notify(ev_tx, format!("屏幕拾色启动失败：{e}"));
                        return None;
                    }
                }
            }
            match st.screen_sampler.as_mut().unwrap().capture_grid() {
                Ok(grid) => {
                    st.screen_fail_streak = 0;
                    Some(st.fx_engine.render_ambilight(&st.fx_config, &grid))
                }
                Err(e) => {
                    // Tolerate transient UAC / Win+L secure desktop interruptions (~3s).
                    st.screen_fail_streak = st.screen_fail_streak.saturating_add(1);
                    if st.screen_fail_streak >= 90 {
                        st.stop_fx_and_notify(ev_tx, format!("屏幕拾色失败：{e}"));
                    }
                    None
                }
            }
        }
    }
}

fn send_important(ev_tx: &async_mpsc::Sender<WorkerEvent>, ev: WorkerEvent) {
    let _ = ev_tx.blocking_send(ev);
}

fn try_connect_device(
    dev: HidDeviceInfo,
    st: &mut WorkerState,
    ev_tx: &async_mpsc::Sender<WorkerEvent>,
    is_auto_hotplug: bool,
) {
    let dev_path = dev.path.clone();
    match Rainy75Client::open(dev) {
        Ok(mut c) => match c.read_snapshot() {
            Ok(snap) => {
                let prefix = if is_auto_hotplug {
                    "检测到设备接入，已自动连接"
                } else {
                    "已连接"
                };
                let msg = format!(
                    "{prefix} {}（{} / 固件 {}）",
                    snap.product_name,
                    snap.connection.label_zh(),
                    snap.firmware.main_version_string()
                );
                st.client = Some(c);
                send_important(
                    ev_tx,
                    WorkerEvent::SnapshotLoaded {
                        snapshot: Box::new(snap),
                        device_path: dev_path,
                    },
                );
                send_important(ev_tx, WorkerEvent::ToastOk(msg));
            }
            Err(e) => {
                if !is_auto_hotplug {
                    send_important(
                        ev_tx,
                        WorkerEvent::Disconnected(format!("读取设备配置失败：{e}")),
                    );
                }
            }
        },
        Err(e) => {
            if !is_auto_hotplug {
                send_important(ev_tx, WorkerEvent::Disconnected(e.to_string()));
            }
        }
    }
}

fn handle_command(
    cmd: WorkerCommand,
    st: &mut WorkerState,
    ev_tx: &async_mpsc::Sender<WorkerEvent>,
) {
    match cmd {
        WorkerCommand::Shutdown => {}
        WorkerCommand::SetWindowVisible(visible) => {
            st.window_visible = visible;
        }
        WorkerCommand::ScanAndConnect { preferred_path } => {
            st.client = None;
            st.live_preview = false;
            st.auto_reconnect = true;
            st.preferred_path = preferred_path.clone();
            st.stop_fx_and_notify(ev_tx, "正在重新连接设备，实时氛围灯已停止".to_string());
            match Rainy75Client::list_devices() {
                Ok(list) => {
                    st.publish_devices_if_changed(&list, ev_tx, true);
                    let chosen = preferred_path
                        .as_deref()
                        .and_then(|p| list.iter().find(|d| d.path == p).cloned())
                        .or_else(|| list.into_iter().next());
                    match chosen {
                        Some(dev) => try_connect_device(dev, st, ev_tx, false),
                        None => {
                            send_important(
                                ev_tx,
                                WorkerEvent::Disconnected(
                                    "未检测到 Rainy75 V2（插入 USB 线或 2.4G 接收器后将自动连接）"
                                        .to_string(),
                                ),
                            );
                        }
                    }
                }
                Err(e) => {
                    send_important(
                        ev_tx,
                        WorkerEvent::Disconnected(format!("枚举 HID 失败：{e}")),
                    );
                }
            }
        }
        WorkerCommand::Disconnect => {
            st.client = None;
            st.live_preview = false;
            st.auto_reconnect = false;
            st.stop_fx_and_notify(ev_tx, "已主动断开连接".to_string());
            send_important(
                ev_tx,
                WorkerEvent::Disconnected("已主动断开连接".to_string()),
            );
        }
        WorkerCommand::SetLivePreview(enabled) => {
            st.live_preview = enabled;
        }
        WorkerCommand::SetRealtimeFx(cfg) => {
            let cfg = cfg.sanitized();
            if !cfg.mode.is_active() {
                st.fx_config = cfg;
                st.stop_fx_captures();
                return;
            }
            let Some(c) = st.client.as_ref() else {
                send_important(
                    ev_tx,
                    WorkerEvent::RealtimeFxStopped("请先连接 Rainy75 V2 USB 有线模式".to_string()),
                );
                return;
            };
            if c.is_wireless() {
                send_important(
                    ev_tx,
                    WorkerEvent::RealtimeFxStopped(
                        "实时氛围灯（0x0C）仅支持 USB 有线模式，当前为 2.4G 无线".to_string(),
                    ),
                );
                return;
            }
            let mode_changed = st.fx_config.mode != cfg.mode;
            st.fx_config = cfg;
            if mode_changed {
                st.fx_engine.reset();
                st.last_fx_tick = Instant::now() - Duration::from_millis(40);
                if cfg.mode.is_audio() {
                    st.screen_sampler = None;
                } else {
                    st.audio_cap = None;
                }
            }
        }
        other => {
            let Some(c) = st.client.as_mut() else {
                send_important(
                    ev_tx,
                    WorkerEvent::ToastErr("请先连接 Rainy75 V2 设备".to_string()),
                );
                return;
            };
            let mut post_event: Option<WorkerEvent> = None;
            let res: rainy75_core::Result<(Option<String>, bool, bool)> = match other {
                WorkerCommand::RefreshSnapshot => Ok((Some("已刷新设备数据".into()), true, false)),
                WorkerCommand::SetKey {
                    layer,
                    key_index,
                    keycode,
                    main_fw_rev,
                    mac_mode,
                } => c
                    .set_key(layer, key_index, keycode, main_fw_rev, mac_mode)
                    .map(|()| (Some("按键映射已写入键盘".into()), true, false)),
                WorkerCommand::RestoreLayerDefaults {
                    layer,
                    mac_mode,
                    main_fw_rev,
                } => c
                    .restore_layer_defaults(layer, mac_mode, main_fw_rev)
                    .map(|_| (Some(format!("Layer {layer} 已恢复默认映射")), true, false)),
                WorkerCommand::SetAdvancedKey { slot, record } => c
                    .set_advanced_key(slot, record)
                    .map(|()| (Some(format!("高级键槽位 #{slot} 已更新")), true, false)),
                WorkerCommand::SetKeyLighting(cfg) => {
                    post_event = Some(WorkerEvent::LightingSaved);
                    c.set_key_lighting(cfg)
                        .map(|()| (Some("主背光灯效已更新".into()), true, false))
                }
                WorkerCommand::SetPerKeyRgb {
                    keys,
                    rgb,
                    static_enabled,
                } => c.set_per_key_rgb(&keys, rgb, static_enabled).map(|()| {
                    (
                        Some(format!("已更新 {} 个按键灯光", keys.len())),
                        true,
                        false,
                    )
                }),
                WorkerCommand::ClearAllPerKeyStatic => c
                    .clear_all_per_key_static()
                    .map(|()| (Some("所有按键已恢复动态灯效".into()), true, false)),
                WorkerCommand::SetMatrixLighting(cfg) => c
                    .set_matrix_lighting(cfg)
                    .map(|()| (Some("7×7 点阵灯效已更新".into()), true, false)),
                WorkerCommand::SetMatrixPixel {
                    index,
                    rgb,
                    static_enabled,
                } => c
                    .set_matrix_pixel_rgb(index, rgb, static_enabled)
                    .map(|()| (Some("点阵像素已更新".into()), true, false)),
                WorkerCommand::ClearAllMatrixStatic => c
                    .clear_all_matrix_static()
                    .map(|()| (Some("点阵已全部恢复动态灯效".into()), true, false)),
                WorkerCommand::SaveMacros(macros) => {
                    post_event = Some(WorkerEvent::MacrosSaved);
                    c.save_macros(&macros)
                        .map(|()| (Some("宏库已安全写入键盘".into()), true, false))
                }
                WorkerCommand::SetMacroBinding { slot, binding } => c
                    .set_macro_binding(slot, binding)
                    .map(|()| (Some("宏绑定已写入".into()), true, false)),
                WorkerCommand::ClearMacroBinding { slot } => c
                    .clear_macro_binding(slot)
                    .map(|()| (Some("宏绑定已解除".into()), true, false)),
                WorkerCommand::SwitchProfile(p) => c.switch_profile(p).map(|()| {
                    (
                        Some(format!("已切换至配置 {}", (p as usize) + 1)),
                        true,
                        false,
                    )
                }),
                WorkerCommand::SetExtraProfiles { p2, p3 } => c
                    .set_extra_profiles_enabled(p2, p3)
                    .map(|()| (Some("扩展配置槽位已更新".into()), true, false)),
                WorkerCommand::SetPollingRate(rate) => c
                    .set_polling_rate(rate)
                    .map(|()| (Some(format!("回报率已设为 {}", rate.label())), true, false)),
                WorkerCommand::SetSleepTimers {
                    light_secs,
                    deep_secs,
                } => c
                    .set_sleep_timers(light_secs, deep_secs)
                    .map(|()| (Some("休眠时间已保存".into()), true, false)),
                WorkerCommand::SetDebounceAll {
                    press_ms,
                    release_ms,
                } => c.set_debounce_all(press_ms, release_ms).map(|()| {
                    (
                        Some(format!(
                            "全键防抖已设为 按下 {press_ms}ms / 抬起 {release_ms}ms"
                        )),
                        true,
                        false,
                    )
                }),
                WorkerCommand::SetDebounceKey {
                    key_index,
                    press_ms,
                    release_ms,
                } => c
                    .set_debounce_key(key_index, press_ms, release_ms)
                    .map(|()| {
                        (
                            Some(format!(
                                "按键 {} (#{key_index}) 防抖已设为 按下 {press_ms}ms / 抬起 {release_ms}ms",
                                key_position_name(key_index)
                            )),
                            true,
                            false,
                        )
                    }),
                WorkerCommand::SetMacAndWinlock {
                    mac_mode,
                    win_locked,
                    mac_changed,
                } => c
                    .set_mac_and_winlock(mac_mode, win_locked, mac_changed)
                    .map(|()| {
                        (
                            Some(if mac_changed {
                                "系统模式已切换，键盘正在重启，即将自动重连...".into()
                            } else {
                                format!("Win 锁已{}", if win_locked { "开启" } else { "关闭" })
                            }),
                            !mac_changed,
                            mac_changed,
                        )
                    }),
                WorkerCommand::FactoryReset => c.factory_reset().map(|()| {
                    (
                        Some("已发送恢复出厂设置指令，键盘正在重启...".into()),
                        false,
                        true,
                    )
                }),
                WorkerCommand::ImportProfileJson { json, main_fw_rev } => c
                    .import_profile_json(&json, main_fw_rev)
                    .map(|()| (Some("JSON 配置已导入并写入键盘".into()), true, false)),
                WorkerCommand::ScanAndConnect { .. }
                | WorkerCommand::Disconnect
                | WorkerCommand::SetLivePreview(_)
                | WorkerCommand::SetRealtimeFx(_)
                | WorkerCommand::SetWindowVisible(_)
                | WorkerCommand::Shutdown => unreachable!(),
            };

            match res {
                Ok((toast, reload, disconnect_after)) => {
                    if let Some(ev) = post_event {
                        send_important(ev_tx, ev);
                    }
                    if let Some(msg) = toast {
                        send_important(ev_tx, WorkerEvent::ToastOk(msg));
                    }
                    if disconnect_after {
                        st.client = None;
                        st.live_preview = false;
                        st.stop_fx_and_notify(ev_tx, "键盘正在重启，实时氛围灯已停止".to_string());
                        send_important(
                            ev_tx,
                            WorkerEvent::Disconnected(
                                "键盘正在重启，约 2 秒后将自动重连...".to_string(),
                            ),
                        );
                    } else if reload {
                        if let Some(c) = st.client.as_mut() {
                            match c.read_snapshot() {
                                Ok(snap) => {
                                    send_important(
                                        ev_tx,
                                        WorkerEvent::SnapshotLoaded {
                                            snapshot: Box::new(snap),
                                            device_path: c.info().path.clone(),
                                        },
                                    );
                                }
                                Err(
                                    e @ (RainyError::Disconnected(_)
                                    | RainyError::TransportBarrier(_)),
                                ) => {
                                    st.client = None;
                                    st.live_preview = false;
                                    st.stop_fx_and_notify(ev_tx, "设备已断开".to_string());
                                    send_important(ev_tx, WorkerEvent::Disconnected(e.to_string()));
                                }
                                Err(e) => {
                                    send_important(ev_tx, WorkerEvent::ToastErr(e.to_string()));
                                }
                            }
                        }
                    }
                }
                Err(e @ (RainyError::Disconnected(_) | RainyError::TransportBarrier(_))) => {
                    st.client = None;
                    st.live_preview = false;
                    st.stop_fx_and_notify(ev_tx, "设备已断开".to_string());
                    send_important(ev_tx, WorkerEvent::Disconnected(e.to_string()));
                }
                Err(e) => {
                    send_important(ev_tx, WorkerEvent::ToastErr(e.to_string()));
                }
            }
        }
    }
}
