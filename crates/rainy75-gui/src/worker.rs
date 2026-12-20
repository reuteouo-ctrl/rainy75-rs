use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rainy75_core::{
    AdvancedKeyRecord, BatteryInfo, DeviceEvent, DeviceSnapshot, HidDeviceInfo, LightingConfig,
    MacroBinding, MacroSlot, PollingRate, Rainy75Client, RainyError,
};
use tokio::sync::mpsc as async_mpsc;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum WorkerCommand {
    ScanAndConnect {
        preferred_path: Option<String>,
    },
    Disconnect,
    RefreshSnapshot,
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

pub fn spawn_device_worker() -> (DeviceWorkerHandle, async_mpsc::Receiver<WorkerEvent>) {
    let (cmd_tx, cmd_rx) = mpsc::channel::<WorkerCommand>();
    // Bounded event channel prevents unbounded memory growth if UI is paused.
    let (ev_tx, ev_rx) = async_mpsc::channel::<WorkerEvent>(64);

    let join = thread::spawn(move || {
        let mut client: Option<Rainy75Client> = None;
        let mut live_preview = false;
        let mut last_battery_poll = Instant::now();
        let mut last_preview_poll = Instant::now();

        loop {
            let wait_ms = if live_preview && client.is_some() {
                40
            } else {
                120
            };
            match cmd_rx.recv_timeout(Duration::from_millis(wait_ms)) {
                Ok(WorkerCommand::Shutdown) => break,
                Ok(cmd) => {
                    handle_command(cmd, &mut client, &mut live_preview, &ev_tx);
                    let mut should_exit = false;
                    while let Ok(next_cmd) = cmd_rx.try_recv() {
                        if matches!(next_cmd, WorkerCommand::Shutdown) {
                            should_exit = true;
                            break;
                        }
                        handle_command(next_cmd, &mut client, &mut live_preview, &ev_tx);
                    }
                    if should_exit {
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }

            let mut fatal_disconnect: Option<String> = None;
            if let Some(c) = client.as_mut() {
                match c.poll_events(5) {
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

                // Live 0x3F RGB preview stream (~12 FPS on USB, ~4 FPS on 2.4G).
                let preview_interval = if c.is_wireless() { 250 } else { 85 };
                if fatal_disconnect.is_none()
                    && live_preview
                    && last_preview_poll.elapsed() >= Duration::from_millis(preview_interval)
                {
                    last_preview_poll = Instant::now();
                    match c.read_realtime_rgb() {
                        Ok(leds) => {
                            // Non-blocking try_send coalesces/drops frames if UI is saturated.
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

            if let Some(reason) = fatal_disconnect {
                client = None;
                live_preview = false;
                let _ = ev_tx.blocking_send(WorkerEvent::Disconnected(reason));
            }
        }
        // Dropping `client` cleanly ends any active 2.4G session before thread exit.
        drop(client);
    });

    (
        DeviceWorkerHandle {
            tx: cmd_tx,
            join: Some(join),
        },
        ev_rx,
    )
}

fn send_important(ev_tx: &async_mpsc::Sender<WorkerEvent>, ev: WorkerEvent) {
    let _ = ev_tx.blocking_send(ev);
}

fn handle_command(
    cmd: WorkerCommand,
    client: &mut Option<Rainy75Client>,
    live_preview: &mut bool,
    ev_tx: &async_mpsc::Sender<WorkerEvent>,
) {
    match cmd {
        WorkerCommand::Shutdown => {}
        WorkerCommand::ScanAndConnect { preferred_path } => {
            *client = None;
            *live_preview = false;
            match Rainy75Client::list_devices() {
                Ok(list) => {
                    send_important(ev_tx, WorkerEvent::DevicesListed(list.clone()));
                    let chosen = preferred_path
                        .as_deref()
                        .and_then(|p| list.iter().find(|d| d.path == p).cloned())
                        .or_else(|| list.into_iter().next());
                    match chosen {
                        Some(dev) => {
                            let dev_path = dev.path.clone();
                            match Rainy75Client::open(dev) {
                                Ok(mut c) => match c.read_snapshot() {
                                    Ok(snap) => {
                                        let msg = format!(
                                            "已连接 {}（{} / 固件 {}）",
                                            snap.product_name,
                                            snap.connection.label_zh(),
                                            snap.firmware.main_version_string()
                                        );
                                        *client = Some(c);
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
                                        send_important(
                                            ev_tx,
                                            WorkerEvent::Disconnected(format!(
                                                "读取设备配置失败：{e}"
                                            )),
                                        );
                                    }
                                },
                                Err(e) => {
                                    send_important(ev_tx, WorkerEvent::Disconnected(e.to_string()));
                                }
                            }
                        }
                        None => {
                            send_important(
                                ev_tx,
                                WorkerEvent::Disconnected(
                                    "未检测到 Rainy75 V2（请插入 USB 线或 2.4G 接收器）"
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
            *client = None;
            *live_preview = false;
            send_important(
                ev_tx,
                WorkerEvent::Disconnected("已主动断开连接".to_string()),
            );
        }
        WorkerCommand::SetLivePreview(enabled) => {
            *live_preview = enabled;
        }
        other => {
            let Some(c) = client.as_mut() else {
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
                            "防抖已设为 按下 {press_ms}ms / 抬起 {release_ms}ms"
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
                                "系统模式已切换，键盘正在重启，请稍候重新连接".into()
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
                        *client = None;
                        *live_preview = false;
                        send_important(
                            ev_tx,
                            WorkerEvent::Disconnected(
                                "键盘正在重启，请等待 2 秒后点击“重新连接”".to_string(),
                            ),
                        );
                    } else if reload {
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
                                e @ (RainyError::Disconnected(_) | RainyError::TransportBarrier(_)),
                            ) => {
                                *client = None;
                                *live_preview = false;
                                send_important(ev_tx, WorkerEvent::Disconnected(e.to_string()));
                            }
                            Err(e) => {
                                send_important(ev_tx, WorkerEvent::ToastErr(e.to_string()));
                            }
                        }
                    }
                }
                Err(e @ (RainyError::Disconnected(_) | RainyError::TransportBarrier(_))) => {
                    *client = None;
                    *live_preview = false;
                    send_important(ev_tx, WorkerEvent::Disconnected(e.to_string()));
                }
                Err(e) => {
                    send_important(ev_tx, WorkerEvent::ToastErr(e.to_string()));
                }
            }
        }
    }
}
