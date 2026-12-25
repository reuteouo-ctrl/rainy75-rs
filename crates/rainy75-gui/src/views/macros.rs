use std::fmt;

use iced::widget::{
    button, column, container, pick_list, row, scrollable, text, text_input, toggler, tooltip,
    Space,
};
use iced::{Alignment, Element, Length};
use rainy75_core::{
    is_basic_output, key_position_name, keycode_display_name, DeviceSnapshot, MacroStopType,
    KEYCODE_CATALOG, KEY_COUNT_TOTAL, MACRO_MAX_ACTIONS,
};

use crate::icons::{icon, Icon};
use crate::state::{Message, RainyApp};
use crate::theme::{
    card_style, chip_button_style, danger_button_style, palette, segment_button_style,
    segmented_track_style, soft_panel_style, wob_input_style, wob_pick_list_style,
    wob_toggler_style,
};
use crate::views::keyboard::{
    view_keyboard, KeyboardSelectionMode, KeyboardViewProps, KeyboardVisualMode,
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct BasicKeyPick(i16);

impl fmt::Display for BasicKeyPick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", keycode_display_name(self.0), self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PhysicalKeyPick(u8);

impl fmt::Display for PhysicalKeyPick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{} {}", self.0, key_position_name(self.0 as usize))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StopPick(MacroStopType);

impl fmt::Display for StopPick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.label_zh())
    }
}

pub fn view_macros<'a>(app: &'a RainyApp, snap: &'a DeviceSnapshot) -> Element<'a, Message> {
    let dark = app.prefs.dark_mode;
    let p = palette(dark);
    let total_actions: usize = app.draft_macros.iter().map(|m| m.actions.len()).sum();

    // Left panel: 20 Global Macro slots
    let mut slot_col = column![].spacing(5);
    for (idx, m) in app.draft_macros.iter().enumerate() {
        let selected = app.selected_macro == idx;
        let status = if m.actions.is_empty() {
            "空".to_string()
        } else {
            format!(
                "{} 步 · {}",
                m.actions.len(),
                if m.enabled { "启用" } else { "禁用" }
            )
        };
        slot_col = slot_col.push(
            button(
                row![
                    text(format!("宏 M{}", idx + 1)).size(13),
                    Space::with_width(Length::Fill),
                    text(status).size(11).color(if selected {
                        iced::Color::WHITE
                    } else {
                        p.text_muted
                    }),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([7, 10])
            .style(chip_button_style(app.prefs.dark_mode, selected))
            .on_press(Message::SelectMacroSlot(idx)),
        );
    }

    let left_panel = container(
        column![
            row![icon(Icon::ListOrdered, 15.0), text("全局宏库").size(15)]
                .spacing(6)
                .align_y(Alignment::Center),
            text(format!("动作池用量：{total_actions} / {MACRO_MAX_ACTIONS}"))
                .size(12)
                .color(if total_actions > MACRO_MAX_ACTIONS {
                    p.danger
                } else {
                    p.accent
                }),
            scrollable(slot_col).spacing(5).height(Length::Fill),
            button(
                row![
                    icon(Icon::Save, 13.0),
                    text(if app.macros_dirty {
                        "保存宏 *"
                    } else {
                        "保存全部宏"
                    })
                    .size(12)
                ]
                .spacing(6)
                .align_y(Alignment::Center)
            )
            .width(Length::Fill)
            .padding([9, 12])
            .style(chip_button_style(app.prefs.dark_mode, true))
            .on_press(Message::SaveAllMacros),
        ]
        .spacing(10),
    )
    .width(Length::Fixed(150.0))
    .height(Length::Fill)
    .padding(14)
    .style(card_style(app.prefs.dark_mode));

    // Center panel: Selected macro action sequence editor
    let cur_macro = app
        .draft_macros
        .get(app.selected_macro)
        .cloned()
        .unwrap_or_default();

    let basic_keys: Vec<BasicKeyPick> = KEYCODE_CATALOG
        .iter()
        .filter(|k| is_basic_output(k.code))
        .map(|k| BasicKeyPick(k.code))
        .collect();

    let record_btn = if app.macro_recording {
        button(
            row![icon(Icon::Square, 13.0), text("停止录制 (Esc)").size(12)]
                .spacing(6)
                .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .style(danger_button_style(app.prefs.dark_mode))
        .on_press(Message::MacroToggleRecord)
    } else {
        button(
            row![icon(Icon::CircleDot, 13.0), text("开始录制").size(12)]
                .spacing(6)
                .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .style(chip_button_style(app.prefs.dark_mode, true))
        .on_press(Message::MacroToggleRecord)
    };

    let mut add_bar = column![
        row![
            text(format!("编辑宏 M{}", app.selected_macro + 1))
                .size(15)
                .color(p.text_primary),
            Space::with_width(Length::Fill),
            toggler(cur_macro.enabled)
                .label("启用此宏")
                .on_toggle(Message::MacroToggleEnabled)
                .text_size(12)
                .style(wob_toggler_style(dark)),
            button(text("清空动作").size(12))
                .padding([5, 10])
                .style(danger_button_style(app.prefs.dark_mode))
                .on_press(Message::MacroClearActions),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        row![
            record_btn,
            toggler(app.macro_record_real_delay)
                .label("记录真实间隔")
                .on_toggle(Message::MacroToggleRecordRealDelay)
                .text_size(12)
                .style(wob_toggler_style(dark)),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        row![
            pick_list(basic_keys, Some(BasicKeyPick(app.macro_new_key)), |k| {
                Message::MacroNewActionKey(k.0)
            })
            .style(wob_pick_list_style(app.prefs.dark_mode))
            .width(Length::Fill),
            text("延迟 ms").size(12).color(p.text_muted),
            text_input("20", &app.macro_new_delay)
                .on_input(Message::MacroNewActionDelay)
                .style(wob_input_style(dark))
                .padding(6)
                .size(12)
                .width(Length::Fixed(54.0)),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        row![
            button(text("+ 完整点击").size(12))
                .padding([6, 10])
                .style(chip_button_style(app.prefs.dark_mode, true))
                .on_press(Message::MacroAddTapAction),
            button(text("+ 按下").size(12))
                .padding([6, 8])
                .style(chip_button_style(app.prefs.dark_mode, false))
                .on_press(Message::MacroAddSingleAction(true)),
            button(text("+ 抬起").size(12))
                .padding([6, 8])
                .style(chip_button_style(app.prefs.dark_mode, false))
                .on_press(Message::MacroAddSingleAction(false)),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    ]
    .spacing(10);

    if app.macro_recording {
        add_bar = add_bar.push(
            text(
                "● 实时录制已激活：已自动过滤长按连发重复事件，停止录制时会自动补全未抬起的按键。",
            )
            .size(11)
            .color(p.warning),
        );
    }

    let mut action_rows = column![].spacing(5);
    if cur_macro.actions.is_empty() {
        action_rows = action_rows.push(
            text("暂无动作。请在上方选择按键并点击「+ 完整点击」添加宏序列，完成后点击左下角「保存全部宏到键盘」。")
                .size(12)
                .color(p.text_muted),
        );
    } else {
        for (i, a) in cur_macro.actions.iter().enumerate() {
            let state_badge = if a.pressed { "按下" } else { "抬起" };
            let state_col = if a.pressed { p.accent } else { p.success };
            action_rows = action_rows.push(
                container(
                    row![
                        text(format!("#{}", i + 1)).size(12).color(p.text_muted),
                        text(state_badge).size(12).color(state_col),
                        text(keycode_display_name(a.keycode))
                            .size(13)
                            .color(p.text_primary)
                            .width(Length::Fill),
                        text_input("0", &a.delay_ms.to_string())
                            .on_input(move |s| Message::MacroUpdateActionDelay(i, s))
                            .style(wob_input_style(dark))
                            .padding([3, 6])
                            .size(12)
                            .width(Length::Fixed(46.0)),
                        text("ms").size(11).color(p.text_muted),
                        tooltip(
                            button(icon(Icon::ChevronUp, 13.0))
                                .padding(4)
                                .style(chip_button_style(app.prefs.dark_mode, false))
                                .on_press(Message::MacroMoveActionUp(i)),
                            "上移动作",
                            tooltip::Position::Top
                        ),
                        tooltip(
                            button(icon(Icon::ChevronDown, 13.0))
                                .padding(4)
                                .style(chip_button_style(app.prefs.dark_mode, false))
                                .on_press(Message::MacroMoveActionDown(i)),
                            "下移动作",
                            tooltip::Position::Top
                        ),
                        tooltip(
                            button(icon(Icon::Trash2, 13.0))
                                .padding(4)
                                .style(danger_button_style(app.prefs.dark_mode))
                                .on_press(Message::MacroDeleteAction(i)),
                            "删除动作",
                            tooltip::Position::Top
                        ),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([6, 10])
                .width(Length::Fill)
                .style(soft_panel_style(dark)),
            );
        }
    }

    let center_panel = container(
        column![
            add_bar,
            scrollable(action_rows).spacing(5).height(Length::Fill)
        ]
        .spacing(12),
    )
    .width(Length::FillPortion(3))
    .height(Length::Fill)
    .padding(14)
    .style(card_style(app.prefs.dark_mode));

    // Right panel: Profile Macro Bindings (40 slots)
    let all_keys: Vec<PhysicalKeyPick> = (0..KEY_COUNT_TOTAL as u8).map(PhysicalKeyPick).collect();
    let stop_opts: Vec<StopPick> = MacroStopType::ALL.into_iter().map(StopPick).collect();

    let mut layer_row = row![].spacing(2);
    for l in 0..6u8 {
        layer_row = layer_row.push(
            button(text(format!("L{l}")).size(11))
                .padding([4, 5])
                .style(segment_button_style(dark, app.bind_layer == l))
                .on_press(Message::BindLayerChanged(l)),
        );
    }

    let mut bind_list = column![].spacing(6);
    let mut active_cnt = 0usize;
    for (slot_idx, b) in snap.macro_bindings.iter().enumerate() {
        if b.is_empty() {
            continue;
        }
        active_cnt += 1;
        bind_list = bind_list.push(
            container(
                row![
                    column![
                        text(format!(
                            "L{} {} → 宏 M{}",
                            b.layer,
                            key_position_name(b.key as usize),
                            (b.macro_index as usize) + 1
                        ))
                        .size(12)
                        .color(p.text_primary),
                        text(format!(
                            "{}{}",
                            b.stop_type.label_zh(),
                            if b.stop_type == MacroStopType::RepeatCount {
                                format!(" ({} 次)", b.repeat_count)
                            } else {
                                String::new()
                            }
                        ))
                        .size(11)
                        .color(p.text_muted),
                    ]
                    .spacing(2),
                    Space::with_width(Length::Fill),
                    button(text("解绑").size(11))
                        .padding([4, 8])
                        .style(danger_button_style(app.prefs.dark_mode))
                        .on_press(Message::ClearMacroBinding(slot_idx)),
                ]
                .align_y(Alignment::Center),
            )
            .padding(8)
            .width(Length::Fill)
            .style(soft_panel_style(dark)),
        );
    }
    if active_cnt == 0 {
        bind_list = bind_list.push(
            text("当前配置下尚未绑定任何按键宏。")
                .size(12)
                .color(p.text_muted),
        );
    }

    let mut bind_form = column![
        row![
            text(format!("绑定 M{}", app.selected_macro + 1))
                .size(14)
                .color(p.text_primary),
            Space::with_width(Length::Fill),
            button(
                text(if app.macro_show_bind_canvas {
                    "收起画布"
                } else {
                    "画布点选"
                })
                .size(11)
            )
            .padding([3, 8])
            .style(chip_button_style(
                app.prefs.dark_mode,
                app.macro_show_bind_canvas
            ))
            .on_press(Message::MacroToggleBindCanvas(!app.macro_show_bind_canvas)),
        ]
        .align_y(Alignment::Center),
        container(layer_row)
            .padding(3)
            .style(segmented_track_style(dark)),
        pick_list(all_keys, Some(PhysicalKeyPick(app.bind_key)), |k| {
            Message::BindKeyChanged(k.0)
        })
        .style(wob_pick_list_style(app.prefs.dark_mode))
        .width(Length::Fill),
        pick_list(stop_opts, Some(StopPick(app.bind_stop_type)), |s| {
            Message::BindStopTypeChanged(s.0)
        })
        .style(wob_pick_list_style(app.prefs.dark_mode))
        .width(Length::Fill),
    ]
    .spacing(8);

    if app.bind_stop_type == MacroStopType::RepeatCount {
        bind_form = bind_form.push(
            row![
                text("重复次数：").size(12).color(p.text_muted),
                text_input("3", &app.bind_repeat)
                    .on_input(Message::BindRepeatChanged)
                    .style(wob_input_style(dark))
                    .padding(6)
                    .size(12)
                    .width(Length::Fixed(80.0)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }

    bind_form = bind_form.push(
        button(text("绑定到键盘").size(12))
            .width(Length::Fill)
            .padding([8, 12])
            .style(chip_button_style(app.prefs.dark_mode, true))
            .on_press(Message::CreateMacroBinding),
    );

    let right_panel = container(
        column![
            bind_form,
            text(format!("已绑定列表 ({active_cnt}/40)"))
                .size(13)
                .color(p.text_muted),
            scrollable(bind_list).spacing(5).height(Length::Fill),
        ]
        .spacing(12),
    )
    .width(Length::Fixed(208.0))
    .height(Length::Fill)
    .padding(14)
    .style(card_style(app.prefs.dark_mode));

    let main_row = row![left_panel, center_panel, right_panel]
        .spacing(12)
        .height(Length::Fill);

    if app.macro_show_bind_canvas {
        let pick_board = container(
            column![
                row![
                    text(format!(
                        "点击键盘直接选择绑定目标键：当前 L{} · {} (#{})",
                        app.bind_layer,
                        key_position_name(app.bind_key as usize),
                        app.bind_key
                    ))
                    .size(12)
                    .color(p.accent),
                    Space::with_width(Length::Fill),
                    button(text("收起画布").size(11))
                        .padding([3, 10])
                        .style(chip_button_style(app.prefs.dark_mode, false))
                        .on_press(Message::MacroToggleBindCanvas(false)),
                ]
                .align_y(Alignment::Center),
                view_keyboard(KeyboardViewProps {
                    cache: &app.keyboard_cache,
                    snapshot: Some(snap),
                    layer: app.bind_layer,
                    selected_key: app.bind_key as usize,
                    secondary_key: None,
                    multi_selection: &app.per_key_selection,
                    mode: KeyboardVisualMode::PickKeys,
                    selection_mode: KeyboardSelectionMode::MacroBindPick,
                    realtime_leds: None,
                    tester_held: None,
                    tester_tested: None,
                    tester_counts: None,
                    dark_mode: app.prefs.dark_mode,
                    height: 210.0,
                }),
            ]
            .spacing(6),
        )
        .padding(10)
        .width(Length::Fill)
        .style(card_style(app.prefs.dark_mode));

        column![pick_board, main_row]
            .spacing(10)
            .height(Length::Fill)
            .into()
    } else {
        main_row.into()
    }
}
