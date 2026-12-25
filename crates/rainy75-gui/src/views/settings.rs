use iced::widget::{button, column, container, row, scrollable, slider, text, toggler, Space};
use iced::{Alignment, Element, Length};
use rainy75_core::device::summarize_debounce;
use rainy75_core::{key_position_name, DeviceSnapshot, PollingRate, KEY_COUNT_PHYSICAL};

use crate::state::{Message, RainyApp};
use crate::theme::{card_style, chip_button_style, danger_button_style, palette};
use crate::views::keyboard::{
    view_keyboard, KeyboardSelectionMode, KeyboardViewProps, KeyboardVisualMode,
};

const DEBOUNCE_PRESETS: [u8; 6] = [0, 5, 10, 15, 20, 25];
const LIGHT_SLEEP_MINS: [u16; 7] = [0, 1, 2, 5, 10, 30, 60];
const DEEP_SLEEP_MINS: [u16; 7] = [0, 1, 3, 5, 10, 30, 60];

pub fn view_settings<'a>(
    app: &'a RainyApp,
    snap: Option<&'a DeviceSnapshot>,
) -> Element<'a, Message> {
    let p = palette(app.prefs.dark_mode);
    let mut content = column![].spacing(14);

    if let Some(snap) = snap {
        // 1. Input Performance (Polling rate + Debounce)
        let mut rate_row = row![].spacing(8);
        for rate in PollingRate::ALL {
            let active = snap.system.polling_rate == rate;
            rate_row = rate_row.push(
                button(text(rate.label()).size(12))
                    .padding([8, 14])
                    .style(chip_button_style(app.prefs.dark_mode, active))
                    .on_press(Message::SetPollingRate(rate)),
            );
        }

        let (p_min, p_max, p_uni) = summarize_debounce(&snap.system.press_debounce);
        let (r_min, r_max, r_uni) = summarize_debounce(&snap.system.release_debounce);

        let mut press_presets = row![text("按下防抖预设：").size(12).color(p.text_muted)]
            .spacing(6)
            .align_y(Alignment::Center);
        for ms in DEBOUNCE_PRESETS {
            press_presets = press_presets.push(
                button(
                    text(if ms == 0 {
                        "关闭".to_string()
                    } else {
                        format!("{ms}ms")
                    })
                    .size(11),
                )
                .padding([4, 9])
                .style(chip_button_style(
                    app.prefs.dark_mode,
                    app.draft_press_debounce == ms,
                ))
                .on_press(Message::PressDebounceChanged(ms)),
            );
        }

        let mut rel_presets = row![text("抬起防抖预设：").size(12).color(p.text_muted)]
            .spacing(6)
            .align_y(Alignment::Center);
        for ms in DEBOUNCE_PRESETS {
            rel_presets = rel_presets.push(
                button(
                    text(if ms == 0 {
                        "关闭".to_string()
                    } else {
                        format!("{ms}ms")
                    })
                    .size(11),
                )
                .padding([4, 9])
                .style(chip_button_style(
                    app.prefs.dark_mode,
                    app.draft_release_debounce == ms,
                ))
                .on_press(Message::ReleaseDebounceChanged(ms)),
            );
        }

        let input_card = container(
            column![
                text("输入性能（回报率与防抖）")
                    .size(15)
                    .color(p.text_primary),
                rate_row,
                text(format!(
                    "当前硬件防抖：按下 {} / 抬起 {}",
                    if p_uni {
                        format!("{p_min} ms")
                    } else {
                        format!("{p_min}..{p_max} ms")
                    },
                    if r_uni {
                        format!("{r_min} ms")
                    } else {
                        format!("{r_min}..{r_max} ms")
                    }
                ))
                .size(12)
                .color(p.text_muted),
                press_presets,
                row![
                    text(format!("按下防抖：{} ms", app.draft_press_debounce))
                        .size(12)
                        .width(Length::Fixed(120.0)),
                    slider(
                        0..=50u8,
                        app.draft_press_debounce,
                        Message::PressDebounceChanged
                    )
                    .width(Length::Fixed(260.0)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                rel_presets,
                row![
                    text(format!("抬起防抖：{} ms", app.draft_release_debounce))
                        .size(12)
                        .width(Length::Fixed(120.0)),
                    slider(
                        0..=50u8,
                        app.draft_release_debounce,
                        Message::ReleaseDebounceChanged
                    )
                    .width(Length::Fixed(260.0)),
                    Space::with_width(Length::Fill),
                    button(text("应用防抖到全键").size(12))
                        .padding([7, 14])
                        .style(chip_button_style(app.prefs.dark_mode, true))
                        .on_press(Message::ApplyDebounce),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            ]
            .spacing(10),
        )
        .padding(16)
        .width(Length::Fill)
        .style(card_style(app.prefs.dark_mode));

        // 1b. Per-key independent debounce fine-tuning (0x41 / 0x42)
        let sel_idx = app.debounce_key.min(KEY_COUNT_PHYSICAL - 1);
        let hw_p = snap
            .system
            .press_debounce
            .get(sel_idx)
            .copied()
            .unwrap_or(5);
        let hw_r = snap
            .system
            .release_debounce
            .get(sel_idx)
            .copied()
            .unwrap_or(5);

        let mut per_key_col = column![
            row![
                text("单键独立防抖微调（0x41 / 0x42）")
                    .size(15)
                    .color(p.text_primary),
                Space::with_width(Length::Fill),
                button(
                    text(if app.show_debounce_canvas {
                        "收起键盘画布"
                    } else {
                        "展开键盘画布点选"
                    })
                    .size(12)
                )
                .padding([5, 12])
                .style(chip_button_style(
                    app.prefs.dark_mode,
                    app.show_debounce_canvas
                ))
                .on_press(Message::DebounceToggleCanvas(!app.show_debounce_canvas)),
            ]
            .align_y(Alignment::Center),
            text(format!(
                "当前选中：{} (#{sel_idx}) · 硬件读数：按下 {hw_p} ms / 抬起 {hw_r} ms",
                key_position_name(sel_idx)
            ))
            .size(12)
            .color(p.accent),
        ]
        .spacing(10);

        if app.show_debounce_canvas {
            per_key_col = per_key_col.push(view_keyboard(KeyboardViewProps {
                cache: &app.keyboard_cache,
                snapshot: Some(snap),
                layer: 0,
                selected_key: sel_idx,
                secondary_key: None,
                multi_selection: &app.per_key_selection,
                mode: KeyboardVisualMode::PickKeys,
                selection_mode: KeyboardSelectionMode::DebounceKeyPick,
                realtime_leds: None,
                tester_held: None,
                tester_tested: None,
                tester_counts: None,
                dark_mode: app.prefs.dark_mode,
                height: 215.0,
            }));
        }

        per_key_col = per_key_col.push(
            row![
                text(format!("此键按下：{} ms", app.draft_key_press_debounce))
                    .size(12)
                    .width(Length::Fixed(115.0)),
                slider(
                    0..=50u8,
                    app.draft_key_press_debounce,
                    Message::DebounceKeyPressChanged
                )
                .width(Length::Fixed(185.0)),
                Space::with_width(Length::Fixed(12.0)),
                text(format!("此键抬起：{} ms", app.draft_key_release_debounce))
                    .size(12)
                    .width(Length::Fixed(115.0)),
                slider(
                    0..=50u8,
                    app.draft_key_release_debounce,
                    Message::DebounceKeyReleaseChanged
                )
                .width(Length::Fixed(185.0)),
                Space::with_width(Length::Fill),
                button(text("仅写入此键").size(12))
                    .padding([7, 14])
                    .style(chip_button_style(app.prefs.dark_mode, true))
                    .on_press(Message::ApplyDebounceKey),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );

        let per_key_debounce_card = container(per_key_col)
            .padding(16)
            .width(Length::Fill)
            .style(card_style(app.prefs.dark_mode));

        // 2. Power, Battery & Sleep timers
        let cur_light_secs = snap.system.light_sleep_secs;
        let cur_deep_secs = snap.system.deep_sleep_secs;

        let mut light_row = row![text("浅休眠（熄灯）：").size(12).color(p.text_muted)]
            .spacing(6)
            .align_y(Alignment::Center);
        for m in LIGHT_SLEEP_MINS {
            light_row = light_row.push(
                button(
                    text(if m == 0 {
                        "永不".to_string()
                    } else {
                        format!("{m} 分钟")
                    })
                    .size(12),
                )
                .padding([5, 10])
                .style(chip_button_style(
                    app.prefs.dark_mode,
                    cur_light_secs == m * 60,
                ))
                .on_press(Message::SelectLightSleepMins(m)),
            );
        }

        let mut deep_row = row![text("深休眠（断连）：").size(12).color(p.text_muted)]
            .spacing(6)
            .align_y(Alignment::Center);
        for m in DEEP_SLEEP_MINS {
            deep_row = deep_row.push(
                button(
                    text(if m == 0 {
                        "永不".to_string()
                    } else {
                        format!("{m} 分钟")
                    })
                    .size(12),
                )
                .padding([5, 10])
                .style(chip_button_style(
                    app.prefs.dark_mode,
                    cur_deep_secs == m * 60,
                ))
                .on_press(Message::SelectDeepSleepMins(m)),
            );
        }

        let bat_detail = match snap.battery {
            Some(b) => format!(
                "{}% ({}){}",
                b.percent,
                b.charge_state.label_zh(),
                b.voltage_mv
                    .map(|v| format!(" · 电压 {v} mV"))
                    .unwrap_or_default()
            ),
            None => "暂未获取".to_string(),
        };
        let hrs = snap.system.total_runtime_secs / 3600;
        let mins = (snap.system.total_runtime_secs % 3600) / 60;

        let power_card = container(
            column![
                text("电源、无线休眠与硬件统计")
                    .size(15)
                    .color(p.text_primary),
                row![
                    text(format!("电池状态：{bat_detail}"))
                        .size(13)
                        .color(p.success),
                    Space::with_width(Length::Fixed(24.0)),
                    text(format!("累计按键：{} 次", snap.system.total_key_presses))
                        .size(13)
                        .color(p.text_muted),
                    Space::with_width(Length::Fixed(24.0)),
                    text(format!("累计运行：{hrs} 小时 {mins} 分钟"))
                        .size(13)
                        .color(p.text_muted),
                ]
                .align_y(Alignment::Center),
                light_row,
                deep_row,
                text(format!(
                    "副区模块：{} · 低电告警阈值：{}%",
                    snap.system.top_right_module.label_zh(),
                    snap.system.low_battery_threshold
                ))
                .size(12)
                .color(p.text_muted),
            ]
            .spacing(10),
        )
        .padding(16)
        .width(Length::Fill)
        .style(card_style(app.prefs.dark_mode));

        // 3. Mode & Maintenance
        let reset_area: Element<'a, Message> = if app.confirm_factory_reset {
            row![
                text("确认恢复出厂设置？所有键位、灯效和宏将被清空并重启键盘！")
                    .size(12)
                    .color(p.danger),
                button(text("确认重置").size(12))
                    .padding([6, 12])
                    .style(danger_button_style(app.prefs.dark_mode))
                    .on_press(Message::ConfirmFactoryReset),
                button(text("取消").size(12))
                    .padding([6, 12])
                    .style(chip_button_style(app.prefs.dark_mode, false))
                    .on_press(Message::CancelFactoryReset),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .into()
        } else {
            button(text("恢复键盘出厂设置").size(12))
                .padding([7, 14])
                .style(danger_button_style(app.prefs.dark_mode))
                .on_press(Message::RequestFactoryReset)
                .into()
        };

        let mode_card = container(
            column![
                text("系统模式与设备维护").size(15).color(p.text_primary),
                row![
                    toggler(snap.system.win_locked)
                        .label("锁 Win 键（游戏防误触）")
                        .on_toggle(Message::ToggleWinLock)
                        .text_size(13),
                    Space::with_width(Length::Fixed(28.0)),
                    toggler(snap.system.mac_mode)
                        .label("Mac 键位模式（切换后会重启键盘）")
                        .on_toggle(Message::ToggleMacMode)
                        .text_size(13),
                ]
                .align_y(Alignment::Center),
                row![
                    text(format!(
                        "主控固件：{}{}{}",
                        snap.firmware.main_version_string(),
                        snap.firmware
                            .receiver_version_string()
                            .map(|v| format!(" · 接收器：{v}"))
                            .unwrap_or_default(),
                        snap.firmware
                            .ips_version_string()
                            .map(|v| format!(" · IPS：{v}"))
                            .unwrap_or_default(),
                    ))
                    .size(12)
                    .color(p.text_muted),
                    Space::with_width(Length::Fill),
                    reset_area,
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(12),
        )
        .padding(16)
        .width(Length::Fill)
        .style(card_style(app.prefs.dark_mode));

        content = content
            .push(input_card)
            .push(per_key_debounce_card)
            .push(power_card)
            .push(mode_card);
    }

    // 4. Desktop client & Tray preferences (always available even when disconnected)
    let app_card = container(
        column![
            text("桌面端与系统托盘设置（Rainy75-RS）")
                .size(15)
                .color(p.text_primary),
            row![
                toggler(app.prefs.dark_mode)
                    .label("深色主题")
                    .on_toggle(Message::ToggleDarkMode)
                    .text_size(13),
                Space::with_width(Length::Fixed(24.0)),
                toggler(app.prefs.close_to_tray)
                    .label("点击关闭按钮时最小化到系统托盘")
                    .on_toggle(Message::ToggleCloseToTray)
                    .text_size(13),
            ]
            .align_y(Alignment::Center),
            row![
                toggler(app.prefs.autostart)
                    .label("Windows 开机自动启动")
                    .on_toggle(Message::ToggleAutostart)
                    .text_size(13),
                Space::with_width(Length::Fixed(24.0)),
                toggler(app.prefs.start_minimized)
                    .label("开机自启时静默最小化到托盘")
                    .on_toggle(Message::ToggleStartMinimized)
                    .text_size(13),
            ]
            .align_y(Alignment::Center),
            text("纯 Rust 原生编译（iced + Windows 原生 HID + 系统托盘），无 Chromium / WebView 运行时开销。")
                .size(12)
                .color(p.text_muted),
        ]
        .spacing(12),
    )
    .padding(16)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    content = content.push(app_card);

    scrollable(content).height(Length::Fill).into()
}
