use iced::widget::{button, column, container, row, scrollable, slider, text, toggler, Space};
use iced::{Alignment, Background, Border, Color, Element, Length};
use rainy75_core::{
    AudioPalette, ConnectionKind, DeviceSnapshot, RealtimeFxMode, TopRightModule,
    KEY_LIGHTING_EFFECTS, MATRIX_LIGHTING_EFFECTS,
};

use crate::state::{LightingSubTab, Message, RainyApp};
use crate::theme::{card_style, chip_button_style, danger_button_style, hsv_to_rgb, palette};
use crate::views::keyboard::{
    view_keyboard, KeyboardSelectionMode, KeyboardViewProps, KeyboardVisualMode,
};

const SWATCHES: [([u8; 3], &str); 12] = [
    ([255, 255, 255], "纯白"),
    ([56, 189, 248], "天青"),
    ([99, 102, 241], "靛蓝"),
    ([168, 85, 247], "紫罗兰"),
    ([236, 72, 153], "洋红"),
    ([239, 68, 68], "烈焰红"),
    ([249, 115, 22], "活力橙"),
    ([250, 204, 21], "明黄"),
    ([34, 197, 94], "翡翠绿"),
    ([20, 184, 166], "薄荷青"),
    ([255, 192, 203], "樱花粉"),
    ([0, 0, 0], "关灯"),
];

pub fn view_lighting<'a>(app: &'a RainyApp, snap: &'a DeviceSnapshot) -> Element<'a, Message> {
    let has_matrix = snap.system.top_right_module == TopRightModule::LedMatrix7x7;

    // Sub-tabs + live preview toggle
    let mut top_bar = row![
        button(text("主背光灯效 (34 种)").size(13))
            .padding([7, 14])
            .style(chip_button_style(
                app.prefs.dark_mode,
                app.lighting_tab == LightingSubTab::Effects
            ))
            .on_press(Message::SelectLightingSubTab(LightingSubTab::Effects)),
        button(text("单键自定义 RGB").size(13))
            .padding([7, 14])
            .style(chip_button_style(
                app.prefs.dark_mode,
                app.lighting_tab == LightingSubTab::PerKey
            ))
            .on_press(Message::SelectLightingSubTab(LightingSubTab::PerKey)),
        button(
            text(if app.fx_config.mode.is_active() {
                "实时氛围灯 (运行中)"
            } else {
                "实时氛围灯 (USB)"
            })
            .size(13)
        )
        .padding([7, 14])
        .style(chip_button_style(
            app.prefs.dark_mode,
            app.lighting_tab == LightingSubTab::RealtimeFx
        ))
        .on_press(Message::SelectLightingSubTab(LightingSubTab::RealtimeFx)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if has_matrix {
        top_bar = top_bar.push(
            button(text("7×7 点阵灯板").size(13))
                .padding([7, 14])
                .style(chip_button_style(
                    app.prefs.dark_mode,
                    app.lighting_tab == LightingSubTab::Matrix,
                ))
                .on_press(Message::SelectLightingSubTab(LightingSubTab::Matrix)),
        );
    }

    top_bar = top_bar.push(Space::with_width(Length::Fill));
    top_bar = top_bar.push(
        toggler(app.live_preview)
            .label("实时硬件灯效预览 (0x3F)")
            .on_toggle(Message::ToggleLivePreview)
            .text_size(12),
    );

    let visual_mode = if app.live_preview || app.fx_config.mode.is_active() {
        KeyboardVisualMode::LivePreview
    } else if app.lighting_tab == LightingSubTab::PerKey {
        KeyboardVisualMode::PerKeyRgb
    } else {
        KeyboardVisualMode::LivePreview
    };
    let selection_mode = if app.lighting_tab == LightingSubTab::PerKey {
        KeyboardSelectionMode::MultiKey
    } else if app.lighting_tab == LightingSubTab::RealtimeFx {
        KeyboardSelectionMode::ReadOnly
    } else {
        KeyboardSelectionMode::SingleKey
    };

    let board = container(view_keyboard(KeyboardViewProps {
        cache: &app.keyboard_cache,
        snapshot: Some(snap),
        layer: 0,
        selected_key: app.selected_key,
        secondary_key: None,
        multi_selection: &app.per_key_selection,
        mode: visual_mode,
        selection_mode,
        realtime_leds: app.realtime_leds.as_deref(),
        tester_held: None,
        tester_tested: None,
        tester_counts: None,
        dark_mode: app.prefs.dark_mode,
        height: 315.0,
    }))
    .padding(10)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    let body: Element<'a, Message> = match app.lighting_tab {
        LightingSubTab::Effects => view_effects_panel(app),
        LightingSubTab::PerKey => view_per_key_panel(app, snap),
        LightingSubTab::RealtimeFx => view_realtime_fx_panel(app, snap),
        LightingSubTab::Matrix => view_matrix_panel(app, snap),
    };

    scrollable(column![top_bar, board, body].spacing(12))
        .height(Length::Fill)
        .into()
}

fn view_effects_panel(app: &RainyApp) -> Element<'_, Message> {
    let p = palette(app.prefs.dark_mode);
    let cfg = app.draft_lighting;
    let [r, g, b] = hsv_to_rgb(cfg.hue, cfg.saturation, cfg.brightness);
    let preview_color = Color::from_rgb8(r, g, b);

    let controls = container(
        column![
            row![
                text("主背光参数").size(15).color(p.text_primary),
                Space::with_width(Length::Fill),
                toggler(cfg.enabled)
                    .label(if cfg.enabled {
                        "背光已开启"
                    } else {
                        "背光已关闭"
                    })
                    .on_toggle(Message::LightingTogglePower)
                    .text_size(13),
            ]
            .align_y(Alignment::Center),
            row![
                text("色彩模式：").size(13).color(p.text_muted),
                button(text("自定义单色 HSV").size(12))
                    .padding([5, 12])
                    .style(chip_button_style(app.prefs.dark_mode, cfg.color_mode == 0))
                    .on_press(Message::LightingColorModeChanged(0)),
                button(text("多彩 / 彩虹").size(12))
                    .padding([5, 12])
                    .style(chip_button_style(app.prefs.dark_mode, cfg.color_mode == 1))
                    .on_press(Message::LightingColorModeChanged(1)),
                Space::with_width(Length::Fixed(16.0)),
                text("流动方向：").size(13).color(p.text_muted),
                button(text("正向").size(12))
                    .padding([5, 10])
                    .style(chip_button_style(app.prefs.dark_mode, cfg.direction == 1))
                    .on_press(Message::LightingDirectionChanged(1)),
                button(text("反向").size(12))
                    .padding([5, 10])
                    .style(chip_button_style(app.prefs.dark_mode, cfg.direction == 0))
                    .on_press(Message::LightingDirectionChanged(0)),
                Space::with_width(Length::Fill),
                container(Space::new(28.0, 20.0)).style(move |_| container::Style {
                    background: Some(Background::Color(preview_color)),
                    border: Border {
                        color: p.border,
                        width: 1.0,
                        radius: 6.0.into(),
                    },
                    ..Default::default()
                }),
                button(text("应用参数到键盘").size(13))
                    .padding([7, 16])
                    .style(chip_button_style(app.prefs.dark_mode, true))
                    .on_press(Message::ApplyKeyLighting),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                column![
                    text(format!(
                        "亮度：{}% ({}/240)",
                        (cfg.brightness as u32 * 100) / 240,
                        cfg.brightness
                    ))
                    .size(12)
                    .color(p.text_muted),
                    slider(0..=240u8, cfg.brightness, Message::LightingBriChanged),
                ]
                .spacing(4)
                .width(Length::Fill),
                column![
                    text(format!("速度：{}", cfg.speed))
                        .size(12)
                        .color(p.text_muted),
                    slider(0..=255u8, cfg.speed, Message::LightingSpeedChanged),
                ]
                .spacing(4)
                .width(Length::Fill),
                column![
                    text(format!("色相 Hue：{}°", (cfg.hue as u32 * 360) / 255))
                        .size(12)
                        .color(p.text_muted),
                    slider(0..=255u8, cfg.hue, Message::LightingHueChanged),
                ]
                .spacing(4)
                .width(Length::Fill),
                column![
                    text(format!(
                        "饱和度 Sat：{}%",
                        (cfg.saturation as u32 * 100) / 255
                    ))
                    .size(12)
                    .color(p.text_muted),
                    slider(0..=255u8, cfg.saturation, Message::LightingSatChanged),
                ]
                .spacing(4)
                .width(Length::Fill),
            ]
            .spacing(16),
        ]
        .spacing(12),
    )
    .padding(14)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    let mut fx_grid = column![text("内置 34 种灯效（点击立即切换）")
        .size(14)
        .color(p.text_primary)]
    .spacing(8);

    for chunk in KEY_LIGHTING_EFFECTS.chunks(6) {
        let mut r = row![].spacing(8);
        for fx in chunk {
            let active = cfg.mode == fx.id;
            r = r.push(
                button(
                    column![
                        text(format!("#{} {}", fx.id, fx.name_zh)).size(12),
                        text(fx.family_zh).size(10).color(if active {
                            Color::from_rgb(0.05, 0.08, 0.12)
                        } else {
                            p.text_muted
                        }),
                    ]
                    .spacing(2),
                )
                .width(Length::Fill)
                .padding([8, 10])
                .style(chip_button_style(app.prefs.dark_mode, active))
                .on_press(Message::LightingSelectEffect(fx.id)),
            );
        }
        for _ in chunk.len()..6 {
            r = r.push(Space::with_width(Length::Fill));
        }
        fx_grid = fx_grid.push(r);
    }

    let fx_card = container(fx_grid)
        .padding(14)
        .width(Length::Fill)
        .style(card_style(app.prefs.dark_mode));

    column![controls, fx_card].spacing(12).into()
}

fn view_per_key_panel<'a>(app: &'a RainyApp, snap: &'a DeviceSnapshot) -> Element<'a, Message> {
    let p = palette(app.prefs.dark_mode);
    let [r, g, b] = app.paint_rgb;
    let swatch_col = Color::from_rgb8(r, g, b);
    let static_count = snap.key_static_flags.iter().filter(|&&f| f).count();

    let quick_row = row![
        text(format!(
            "已选 {} 个键（点击上方键盘可多选；当前静态键灯 {}/82）",
            app.per_key_selection.len(),
            static_count
        ))
        .size(13)
        .color(p.text_primary),
        Space::with_width(Length::Fill),
        button(text("全选").size(12))
            .padding([5, 10])
            .style(chip_button_style(app.prefs.dark_mode, false))
            .on_press(Message::PerKeyQuickSelect("all")),
        button(text("WASD").size(12))
            .padding([5, 10])
            .style(chip_button_style(app.prefs.dark_mode, false))
            .on_press(Message::PerKeyQuickSelect("wasd")),
        button(text("数字 1-0").size(12))
            .padding([5, 10])
            .style(chip_button_style(app.prefs.dark_mode, false))
            .on_press(Message::PerKeyQuickSelect("digits")),
        button(text("方向键").size(12))
            .padding([5, 10])
            .style(chip_button_style(app.prefs.dark_mode, false))
            .on_press(Message::PerKeyQuickSelect("arrows")),
        button(text("清空选区").size(12))
            .padding([5, 10])
            .style(chip_button_style(app.prefs.dark_mode, false))
            .on_press(Message::PerKeyQuickSelect("none")),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let mut swatches_row = row![text("快捷色板：").size(12).color(p.text_muted)]
        .spacing(6)
        .align_y(Alignment::Center);
    for (rgb, name) in SWATCHES {
        let c = Color::from_rgb8(rgb[0], rgb[1], rgb[2]);
        swatches_row = swatches_row.push(
            button(
                row![
                    container(Space::new(12.0, 12.0)).style(move |_| container::Style {
                        background: Some(Background::Color(c)),
                        border: Border {
                            color: p.border,
                            width: 1.0,
                            radius: 3.0.into(),
                        },
                        ..Default::default()
                    }),
                    text(name).size(11),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([4, 8])
            .style(chip_button_style(app.prefs.dark_mode, app.paint_rgb == rgb))
            .on_press(Message::PerKeyPickSwatch(rgb)),
        );
    }

    let rgb_sliders = row![
        container(Space::new(42.0, 42.0)).style(move |_| container::Style {
            background: Some(Background::Color(swatch_col)),
            border: Border {
                color: p.border,
                width: 1.5,
                radius: 8.0.into(),
            },
            ..Default::default()
        }),
        column![
            text(format!("R: {r}")).size(12).color(p.text_muted),
            slider(0..=255u8, r, Message::PerKeyColorR),
        ]
        .width(Length::Fill),
        column![
            text(format!("G: {g}")).size(12).color(p.text_muted),
            slider(0..=255u8, g, Message::PerKeyColorG),
        ]
        .width(Length::Fill),
        column![
            text(format!("B: {b}")).size(12).color(p.text_muted),
            slider(0..=255u8, b, Message::PerKeyColorB),
        ]
        .width(Length::Fill),
    ]
    .spacing(14)
    .align_y(Alignment::Center);

    let actions = row![
        button(text("应用静态颜色到已选键").size(13))
            .padding([8, 16])
            .style(chip_button_style(app.prefs.dark_mode, true))
            .on_press(Message::ApplyPerKeyStatic),
        button(text("已选键恢复动态灯效").size(13))
            .padding([8, 14])
            .style(chip_button_style(app.prefs.dark_mode, false))
            .on_press(Message::ClearSelectedPerKeyStatic),
        Space::with_width(Length::Fill),
        button(text("全部键恢复动态灯效").size(13))
            .padding([8, 14])
            .style(danger_button_style(app.prefs.dark_mode))
            .on_press(Message::ClearAllPerKeyStatic),
    ]
    .spacing(10);

    container(
        column![
            quick_row,
            scrollable(swatches_row).direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(4).scroller_width(4)
            )),
            rgb_sliders,
            actions,
            text("提示：修改 Caps 键静态灯光时会自动同步 Caps 双指示灯（LED #45 与 #46）。")
                .size(11)
                .color(p.text_muted),
        ]
        .spacing(14),
    )
    .padding(16)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode))
    .into()
}

fn view_realtime_fx_panel<'a>(app: &'a RainyApp, snap: &'a DeviceSnapshot) -> Element<'a, Message> {
    let p = palette(app.prefs.dark_mode);
    let cfg = app.fx_config;
    let is_usb = snap.connection == ConnectionKind::Usb;

    let mut mode_row = row![].spacing(8);
    for mode in RealtimeFxMode::ALL {
        let active = cfg.mode == mode;
        let mut btn = button(text(mode.label_zh()).size(12))
            .padding([8, 14])
            .style(chip_button_style(app.prefs.dark_mode, active));
        if is_usb || mode == RealtimeFxMode::Off {
            btn = btn.on_press(Message::FxModeChanged(mode));
        }
        mode_row = mode_row.push(btn);
    }

    let mut panel = column![
        row![
            text("USB 实时氛围灯引擎（0x0C 内存流 · ~30 FPS）")
                .size(15)
                .color(p.text_primary),
            Space::with_width(Length::Fill),
            text(if cfg.mode.is_active() {
                "正在向键盘推送实时 RGB565 帧"
            } else {
                "已关闭"
            })
            .size(12)
            .color(if cfg.mode.is_active() {
                p.success
            } else {
                p.text_muted
            }),
        ]
        .align_y(Alignment::Center),
        mode_row,
    ]
    .spacing(12);

    if !is_usb {
        panel = panel.push(
            text("当前处于 2.4G 无线模式：Rainy75 V2 实时灯效指令（0x0C）仅支持 USB 有线直连，插入 USB 数据线后即可启用。")
                .size(12)
                .color(p.warning),
        );
    }

    if cfg.mode.is_audio() || cfg.mode == RealtimeFxMode::Off {
        let mut pal_row = row![text("律动配色方案：").size(12).color(p.text_muted)]
            .spacing(8)
            .align_y(Alignment::Center);
        for pal in AudioPalette::ALL {
            pal_row = pal_row.push(
                button(text(pal.label_zh()).size(12))
                    .padding([6, 12])
                    .style(chip_button_style(app.prefs.dark_mode, cfg.palette == pal))
                    .on_press(Message::FxPaletteChanged(pal)),
            );
        }
        panel = panel.push(pal_row);
    }

    let sens_label = if cfg.mode == RealtimeFxMode::ScreenAmbilight {
        format!("色彩饱和增益：{:.1}x", cfg.sensitivity)
    } else {
        format!("音频灵敏度：{:.1}x", cfg.sensitivity)
    };

    panel = panel.push(
        row![
            column![
                text(sens_label).size(12).color(p.text_muted),
                slider(0.2..=5.0f32, cfg.sensitivity, Message::FxSensitivityChanged).step(0.1_f32),
            ]
            .spacing(4)
            .width(Length::Fill),
            column![
                text(format!(
                    "帧间平滑阻尼：{}%",
                    (cfg.smoothing * 100.0).round() as u32
                ))
                .size(12)
                .color(p.text_muted),
                slider(0.0..=0.95f32, cfg.smoothing, Message::FxSmoothingChanged).step(0.05_f32),
            ]
            .spacing(4)
            .width(Length::Fill),
            column![
                text(format!(
                    "输出亮度：{}% ({}/240)",
                    (cfg.brightness as u32 * 100) / 240,
                    cfg.brightness
                ))
                .size(12)
                .color(p.text_muted),
                slider(0..=240u8, cfg.brightness, Message::FxBrightnessChanged),
            ]
            .spacing(4)
            .width(Length::Fill),
        ]
        .spacing(16),
    );

    panel = panel.push(
        text("硬件安全说明：0x0C 实时流仅写入键盘易失性 RAM，零 Flash 擦写损耗；关闭或退出约 1.2 秒后固件自动恢复原有板载灯效。最小化到系统托盘后仍可在后台继续律动。")
            .size(11)
            .color(p.text_muted),
    );

    container(panel)
        .padding(16)
        .width(Length::Fill)
        .style(card_style(app.prefs.dark_mode))
        .into()
}

fn view_matrix_panel<'a>(app: &'a RainyApp, snap: &'a DeviceSnapshot) -> Element<'a, Message> {
    let p = palette(app.prefs.dark_mode);
    let cfg = app.draft_matrix_lighting;

    let mut fx_row = row![].spacing(6);
    for fx in &MATRIX_LIGHTING_EFFECTS {
        fx_row = fx_row.push(
            button(text(format!("#{} {}", fx.id, fx.name_zh)).size(12))
                .padding([6, 10])
                .style(chip_button_style(app.prefs.dark_mode, cfg.mode == fx.id))
                .on_press(Message::MatrixSelectEffect(fx.id)),
        );
    }

    let mut grid = column![].spacing(6);
    for y in 0..7usize {
        let mut r = row![].spacing(6);
        for x in 0..7usize {
            let idx = y * 7 + x;
            let is_static = snap.matrix_static_flags.get(idx).copied().unwrap_or(false);
            let rgb = snap
                .matrix_custom_rgb
                .get(idx)
                .copied()
                .unwrap_or([60, 70, 90]);
            let col = if is_static {
                Color::from_rgb8(rgb[0], rgb[1], rgb[2])
            } else {
                p.bg_elevated
            };
            r = r.push(
                button(Space::new(26.0, 26.0))
                    .padding(0)
                    .style(move |_, _| button::Style {
                        background: Some(Background::Color(col)),
                        border: Border {
                            color: p.border,
                            width: 1.0,
                            radius: 5.0.into(),
                        },
                        ..Default::default()
                    })
                    .on_press(Message::MatrixPaintPixel(idx)),
            );
        }
        grid = grid.push(r);
    }

    container(
        column![
            row![
                text("7×7 点阵灯板控制").size(15).color(p.text_primary),
                Space::with_width(Length::Fill),
                toggler(cfg.enabled)
                    .label("点阵开关")
                    .on_toggle(Message::MatrixTogglePower)
                    .text_size(12),
                button(text("应用点阵灯效").size(12))
                    .padding([6, 12])
                    .style(chip_button_style(app.prefs.dark_mode, true))
                    .on_press(Message::ApplyMatrixLighting),
                button(text("全部恢复动态").size(12))
                    .padding([6, 12])
                    .style(danger_button_style(app.prefs.dark_mode))
                    .on_press(Message::ClearAllMatrixStatic),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            scrollable(fx_row).direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(4).scroller_width(4)
            )),
            row![
                column![
                    text(format!("点阵亮度：{}/240", cfg.brightness))
                        .size(12)
                        .color(p.text_muted),
                    slider(0..=240u8, cfg.brightness, Message::MatrixBriChanged),
                ]
                .width(Length::Fill),
                column![
                    text(format!("点阵速度：{}", cfg.speed))
                        .size(12)
                        .color(p.text_muted),
                    slider(0..=255u8, cfg.speed, Message::MatrixSpeedChanged),
                ]
                .width(Length::Fill),
            ]
            .spacing(16),
            text("点击下方像素格即可涂绘当前单键画笔颜色：")
                .size(12)
                .color(p.text_muted),
            grid,
        ]
        .spacing(12),
    )
    .padding(16)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode))
    .into()
}
