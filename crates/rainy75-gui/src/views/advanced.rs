use std::fmt;

use iced::widget::{
    button, checkbox, column, container, pick_list, row, scrollable, slider, text, Space,
};
use iced::{Alignment, Element, Length};
use rainy75_core::{
    is_valid_advanced_output, key_position_name, keycode_display_name, AdvancedKeyRecord,
    DeviceSnapshot, SocdMode, KEYCODE_CATALOG, KEY_COUNT_TOTAL, MODIFIER_BITS,
};

use crate::icons::{icon, Icon};
use crate::state::{AdvModeChoice, AdvPickTarget, Message, RainyApp};
use crate::theme::{
    card_style, chip_button_style, danger_button_style, palette, segment_button_style,
    segmented_track_style, soft_panel_style, wob_pick_list_style, wob_slider_style,
};
use crate::views::keyboard::{
    view_keyboard, KeyboardSelectionMode, KeyboardViewProps, KeyboardVisualMode,
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct KeyPick(u8);

impl fmt::Display for KeyPick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{} {}", self.0, key_position_name(self.0 as usize))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OutputCodePick(i16);

impl fmt::Display for OutputCodePick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", keycode_display_name(self.0), self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SocdPick(SocdMode);

impl fmt::Display for SocdPick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.label_zh())
    }
}

pub fn view_advanced<'a>(app: &'a RainyApp, snap: &'a DeviceSnapshot) -> Element<'a, Message> {
    let p = palette(app.prefs.dark_mode);

    // Left: Configured slots list (0..39)
    let mut slot_list = column![].spacing(6);
    for (slot_idx, rec) in snap.advanced_keys.iter().enumerate() {
        let is_knob_reserved = slot_idx == 0;
        let summary = match *rec {
            AdvancedKeyRecord::Disabled => "空闲槽位".to_string(),
            AdvancedKeyRecord::ModTap {
                layer,
                key1,
                output_keycode,
                hold_10ms,
            } => format!(
                "L{} {} → 长按 {} ({}ms)",
                layer,
                key_position_name(key1 as usize),
                keycode_display_name(output_keycode),
                hold_10ms as u16 * 10
            ),
            AdvancedKeyRecord::ToggleHold {
                layer,
                key1,
                output_keycode,
                hold_10ms,
            } => format!(
                "L{} {} → 切换 {} ({}ms)",
                layer,
                key_position_name(key1 as usize),
                keycode_display_name(output_keycode),
                hold_10ms as u16 * 10
            ),
            AdvancedKeyRecord::Socd {
                layer,
                key1,
                key2,
                socd_mode,
            } => format!(
                "L{} {} ↔ {} · {}",
                layer,
                key_position_name(key1 as usize),
                key_position_name(key2 as usize),
                socd_mode.label_zh()
            ),
            AdvancedKeyRecord::KeyOverride {
                layer,
                key1,
                output_keycode,
                ..
            } => format!(
                "L{} {} → 覆写 {}",
                layer,
                key_position_name(key1 as usize),
                keycode_display_name(output_keycode)
            ),
        };

        let is_active = !matches!(rec, AdvancedKeyRecord::Disabled);
        let selected = app.adv_slot == slot_idx;

        if is_knob_reserved {
            slot_list = slot_list.push(
                container(
                    column![
                        text("槽位 #0（固件旋钮长按保留）")
                            .size(12)
                            .color(p.warning),
                        text(summary).size(11).color(p.text_muted),
                    ]
                    .spacing(2),
                )
                .padding(8)
                .width(Length::Fill)
                .style(card_style(app.prefs.dark_mode)),
            );
            continue;
        }

        let item = row![
            button(
                column![
                    text(format!("槽位 #{slot_idx} · {}", rec.mode_label_zh())).size(12),
                    text(summary).size(11).color(if selected {
                        iced::Color::WHITE
                    } else {
                        p.text_muted
                    }),
                ]
                .spacing(2)
            )
            .width(Length::Fill)
            .padding([7, 10])
            .style(chip_button_style(app.prefs.dark_mode, selected))
            .on_press(Message::SelectAdvSlot(slot_idx)),
            if is_active {
                Element::from(
                    button(text("清除").size(11))
                        .padding([6, 8])
                        .style(danger_button_style(app.prefs.dark_mode))
                        .on_press(Message::ClearAdvSlot(slot_idx)),
                )
            } else {
                Element::from(Space::with_width(0.0))
            }
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        slot_list = slot_list.push(item);
    }

    let left_panel = container(
        column![
            row![icon(Icon::Layers, 16.0), text("高级键槽位").size(15)]
                .spacing(8)
                .align_y(Alignment::Center),
            scrollable(slot_list).spacing(5).height(Length::Fill),
        ]
        .spacing(10),
    )
    .width(Length::Fixed(224.0))
    .height(Length::Fill)
    .padding(14)
    .style(card_style(app.prefs.dark_mode));

    // Right: Slot editor form
    let mut mode_row = row![].spacing(3);
    for m in AdvModeChoice::ALL {
        mode_row = mode_row.push(
            button(text(m.label_zh()).size(12))
                .padding([6, 8])
                .style(segment_button_style(app.prefs.dark_mode, app.adv_mode == m))
                .on_press(Message::SelectAdvMode(m)),
        );
    }

    let mut layer_row = row![text("生效层：").size(13).color(p.text_muted)]
        .spacing(6)
        .align_y(Alignment::Center);
    for l in 0..6u8 {
        layer_row = layer_row.push(
            button(text(format!("L{l}")).size(12))
                .padding([5, 10])
                .style(chip_button_style(app.prefs.dark_mode, app.adv_layer == l))
                .on_press(Message::AdvLayerChanged(l)),
        );
    }

    let all_keys: Vec<KeyPick> = (0..KEY_COUNT_TOTAL as u8).map(KeyPick).collect();
    let allow_fn = app.adv_mode == AdvModeChoice::ToggleHold;
    let valid_outputs: Vec<OutputCodePick> = KEYCODE_CATALOG
        .iter()
        .filter(|k| is_valid_advanced_output(k.code, allow_fn))
        .map(|k| OutputCodePick(k.code))
        .collect();

    let key1_picker = row![
        text("触发按键 1：").size(13).color(p.text_muted),
        pick_list(all_keys.clone(), Some(KeyPick(app.adv_key1)), |k| {
            Message::AdvKey1Changed(k.0)
        })
        .style(wob_pick_list_style(app.prefs.dark_mode))
        .width(Length::Fixed(220.0)),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let mode_specific: Element<'a, Message> = match app.adv_mode {
        AdvModeChoice::ModTap | AdvModeChoice::ToggleHold => column![
            row![
                text("长按/切换输出：").size(13).color(p.text_muted),
                pick_list(valid_outputs, Some(OutputCodePick(app.adv_output)), |c| {
                    Message::AdvOutputChanged(c.0)
                })
                .style(wob_pick_list_style(app.prefs.dark_mode))
                .width(Length::Fixed(260.0)),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            row![
                text(format!(
                    "长按触发阈值：{} ms",
                    app.adv_hold_10ms as u16 * 10
                ))
                .size(13)
                .color(p.text_primary),
                slider(1..=255u8, app.adv_hold_10ms, Message::AdvHoldMsChanged)
                    .style(wob_slider_style(app.prefs.dark_mode))
                    .width(Length::Fixed(260.0)),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ]
        .spacing(14)
        .into(),
        AdvModeChoice::Socd => {
            let socd_opts: Vec<SocdPick> = SocdMode::ALL.into_iter().map(SocdPick).collect();
            column![
                row![
                    text("配对按键 2：").size(13).color(p.text_muted),
                    pick_list(all_keys, Some(KeyPick(app.adv_key2)), |k| {
                        Message::AdvKey2Changed(k.0)
                    })
                    .style(wob_pick_list_style(app.prefs.dark_mode))
                    .width(Length::Fixed(220.0)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                row![
                    text("冲突优先级：").size(13).color(p.text_muted),
                    pick_list(socd_opts, Some(SocdPick(app.adv_socd)), |s| {
                        Message::AdvSocdModeChanged(s.0)
                    })
                    .style(wob_pick_list_style(app.prefs.dark_mode))
                    .width(Length::Fixed(260.0)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                text("常用于 FPS 游戏急停（如 A + D 后按优先）")
                    .size(12)
                    .color(p.text_muted),
            ]
            .spacing(14)
            .into()
        }
        AdvModeChoice::KeyOverride => {
            let mut in_row = row![].spacing(10);
            let mut out_row = row![].spacing(10);
            for (mask, _, label) in MODIFIER_BITS {
                in_row = in_row.push(
                    checkbox(label, (app.adv_in_mods & mask) != 0)
                        .on_toggle(move |_| Message::AdvToggleInputMod(mask))
                        .size(16)
                        .text_size(12),
                );
                out_row = out_row.push(
                    checkbox(label, (app.adv_out_mods & mask) != 0)
                        .on_toggle(move |_| Message::AdvToggleOutputMod(mask))
                        .size(16)
                        .text_size(12),
                );
            }
            column![
                text("触发时按住的修饰键（Input Modifiers）：")
                    .size(12)
                    .color(p.text_muted),
                in_row.wrap(),
                text("替换为输出的修饰键（Output Modifiers）：")
                    .size(12)
                    .color(p.text_muted),
                out_row.wrap(),
                row![
                    text("替换输出键码：").size(13).color(p.text_muted),
                    pick_list(valid_outputs, Some(OutputCodePick(app.adv_output)), |c| {
                        Message::AdvOutputChanged(c.0)
                    })
                    .style(wob_pick_list_style(app.prefs.dark_mode))
                    .width(Length::Fixed(260.0)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            ]
            .spacing(12)
            .into()
        }
    };

    let is_socd = app.adv_mode == AdvModeChoice::Socd;
    let mut pick_bar = row![
        text("画布点选目标：").size(12).color(p.text_muted),
        button(
            text(format!(
                "按键 1 · {}",
                key_position_name(app.adv_key1 as usize)
            ))
            .size(12)
        )
        .padding([5, 10])
        .style(chip_button_style(
            app.prefs.dark_mode,
            app.adv_pick_target == AdvPickTarget::Key1
        ))
        .on_press(Message::AdvSelectPickTarget(AdvPickTarget::Key1)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if is_socd {
        pick_bar = pick_bar.push(
            button(
                text(format!(
                    "配对键 2 · {}",
                    key_position_name(app.adv_key2 as usize)
                ))
                .size(12),
            )
            .padding([5, 10])
            .style(chip_button_style(
                app.prefs.dark_mode,
                app.adv_pick_target == AdvPickTarget::Key2,
            ))
            .on_press(Message::AdvSelectPickTarget(AdvPickTarget::Key2)),
        );
    }

    let pick_canvas = container(view_keyboard(KeyboardViewProps {
        cache: &app.keyboard_cache,
        snapshot: Some(snap),
        layer: app.adv_layer,
        selected_key: app.adv_key1 as usize,
        secondary_key: is_socd.then_some(app.adv_key2 as usize),
        multi_selection: &app.per_key_selection,
        mode: KeyboardVisualMode::PickKeys,
        selection_mode: KeyboardSelectionMode::AdvPick,
        realtime_leds: None,
        tester_held: None,
        tester_tested: None,
        tester_counts: None,
        dark_mode: app.prefs.dark_mode,
        height: 215.0,
    }))
    .padding(6)
    .width(Length::Fill)
    .style(soft_panel_style(app.prefs.dark_mode));

    let right_panel = container(
        column![
            text(format!("编辑槽位 #{}", app.adv_slot))
                .size(16)
                .color(p.text_primary),
            scrollable(
                column![
                    container(mode_row.wrap())
                        .padding(4)
                        .style(segmented_track_style(app.prefs.dark_mode)),
                    layer_row,
                    pick_bar,
                    pick_canvas,
                    key1_picker,
                    mode_specific,
                ]
                .spacing(12)
            )
            .height(Length::Fill),
            row![
                button(
                    row![icon(Icon::Save, 14.0), text("写入硬件槽位").size(13)]
                        .spacing(6)
                        .align_y(Alignment::Center)
                )
                .padding([8, 12])
                .style(chip_button_style(app.prefs.dark_mode, true))
                .on_press(Message::SaveAdvSlot),
                button(text("清空此槽位").size(13))
                    .padding([8, 12])
                    .style(danger_button_style(app.prefs.dark_mode))
                    .on_press(Message::ClearAdvSlot(app.adv_slot)),
            ]
            .spacing(8),
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(16)
    .style(card_style(app.prefs.dark_mode));

    row![left_panel, right_panel]
        .spacing(14)
        .height(Length::Fill)
        .into()
}
