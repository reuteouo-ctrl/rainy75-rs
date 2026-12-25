use iced::widget::{button, column, container, row, scrollable, text, text_input, Space};
use iced::{Alignment, Element, Length};
use rainy75_core::{
    is_firmware_reserved, key_position_name, keycode_display_name, keycode_short_label,
    DeviceSnapshot, KeycodeCategory, KEYCODE_CATALOG, RAINY75_KNOBS,
};

use crate::state::{Message, RainyApp};
use crate::theme::{card_style, chip_button_style, danger_button_style, palette};
use crate::views::keyboard::{
    view_keyboard, KeyboardSelectionMode, KeyboardViewProps, KeyboardVisualMode,
};

pub fn view_keymap<'a>(app: &'a RainyApp, snap: &'a DeviceSnapshot) -> Element<'a, Message> {
    let p = palette(app.prefs.dark_mode);
    let fw_rev = snap.firmware.main_revision();

    // Layer selector + actions
    let mut layer_row = row![text("当前层：").size(13).color(p.text_muted)]
        .spacing(6)
        .align_y(Alignment::Center);
    for l in 0..6u8 {
        let label = match l {
            0 => "Layer 0 (主层)",
            1 => "Layer 1 (Fn)",
            _ => match l {
                2 => "Layer 2",
                3 => "Layer 3",
                4 => "Layer 4",
                _ => "Layer 5",
            },
        };
        layer_row = layer_row.push(
            button(text(label).size(12))
                .padding([6, 10])
                .style(chip_button_style(
                    app.prefs.dark_mode,
                    app.active_layer == l,
                ))
                .on_press(Message::SelectLayer(l)),
        );
    }
    layer_row = layer_row.push(Space::with_width(Length::Fill));
    layer_row = layer_row.push(
        button(text("恢复本层默认").size(12))
            .padding([6, 12])
            .style(danger_button_style(app.prefs.dark_mode))
            .on_press(Message::RestoreCurrentLayerDefaults),
    );

    // Visual 81-key canvas
    let board = container(view_keyboard(KeyboardViewProps {
        cache: &app.keyboard_cache,
        snapshot: Some(snap),
        layer: app.active_layer,
        selected_key: app.selected_key,
        secondary_key: None,
        multi_selection: &app.per_key_selection,
        mode: KeyboardVisualMode::Keymap,
        selection_mode: KeyboardSelectionMode::SingleKey,
        realtime_leds: None,
        tester_held: None,
        tester_tested: None,
        tester_counts: None,
        dark_mode: app.prefs.dark_mode,
        height: 315.0,
    }))
    .padding(10)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    // Selected key info + Rotary knob strip
    let current_code = snap
        .keymap
        .get(app.active_layer as usize)
        .and_then(|l| l.get(app.selected_key))
        .copied()
        .unwrap_or(1000);
    let reserved = is_firmware_reserved(app.active_layer, app.selected_key, fw_rev);

    let mut knob_row = row![text("旋钮事件：").size(12).color(p.text_muted)]
        .spacing(6)
        .align_y(Alignment::Center);
    for knob in &RAINY75_KNOBS {
        let idx = knob.index as usize;
        let code = snap
            .keymap
            .get(app.active_layer as usize)
            .and_then(|l| l.get(idx))
            .copied()
            .unwrap_or(1000);
        let label = format!("{} [{}]", knob.short_label, keycode_short_label(code));
        knob_row = knob_row.push(
            button(text(label).size(12))
                .padding([5, 10])
                .style(chip_button_style(
                    app.prefs.dark_mode,
                    app.selected_key == idx,
                ))
                .on_press(Message::SelectKey(idx)),
        );
    }

    let selected_info = container(
        row![
            column![
                text(format!(
                    "已选按键：{} (#{})",
                    key_position_name(app.selected_key),
                    app.selected_key
                ))
                .size(14)
                .color(p.text_primary),
                text(format!(
                    "当前映射：{} (键码 {}){}",
                    keycode_display_name(current_code),
                    current_code,
                    if reserved { " · 固件保留位" } else { "" }
                ))
                .size(12)
                .color(if reserved { p.warning } else { p.accent }),
            ]
            .spacing(3),
            Space::with_width(Length::Fill),
            knob_row,
            button(text("还原此键").size(12))
                .padding([6, 10])
                .style(chip_button_style(app.prefs.dark_mode, false))
                .on_press(Message::RestoreSelectedKeyDefault),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .padding(12)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    // Category tabs + search
    let mut cat_row = row![].spacing(6).align_y(Alignment::Center);
    for cat in KeycodeCategory::ALL {
        cat_row = cat_row.push(
            button(text(cat.label_zh()).size(12))
                .padding([5, 9])
                .style(chip_button_style(
                    app.prefs.dark_mode,
                    app.keycode_category == cat && app.keycode_search.is_empty(),
                ))
                .on_press(Message::SelectKeycodeCategory(cat)),
        );
    }

    let search = text_input(
        "搜索键码或中文名（如 音量 / Esc / 蓝牙 / F1）...",
        &app.keycode_search,
    )
    .on_input(Message::KeycodeSearchChanged)
    .padding(8)
    .size(13)
    .width(Length::Fixed(280.0));

    let q = app.keycode_search.trim().to_lowercase();
    let filtered: Vec<_> = KEYCODE_CATALOG
        .iter()
        .filter(|k| k.assignable)
        .filter(|k| {
            if q.is_empty() {
                k.category == app.keycode_category
            } else {
                k.short_label.to_lowercase().contains(&q)
                    || k.name_zh.to_lowercase().contains(&q)
                    || k.code.to_string() == q
            }
        })
        .collect();

    let mut grid = column![].spacing(6);
    for chunk in filtered.chunks(8) {
        let mut r = row![].spacing(6);
        for item in chunk {
            let is_cur = item.code == current_code;
            let mut btn = button(
                column![
                    text(item.short_label).size(12),
                    text(item.name_zh).size(10).color(if is_cur {
                        iced::Color::from_rgb(0.05, 0.08, 0.12)
                    } else {
                        p.text_muted
                    }),
                ]
                .spacing(2)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([7, 6])
            .style(chip_button_style(app.prefs.dark_mode, is_cur));
            if !reserved {
                btn = btn.on_press(Message::AssignKeycode(item.code));
            }
            r = r.push(btn);
        }
        // Pad incomplete final row for even columns
        for _ in chunk.len()..8 {
            r = r.push(Space::with_width(Length::Fill));
        }
        grid = grid.push(r);
    }

    let picker = container(
        column![
            row![
                scrollable(cat_row).direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(4).scroller_width(4)
                )),
                search
            ]
            .spacing(10)
            .align_y(Alignment::Center),
            scrollable(grid).height(Length::Fixed(185.0)),
        ]
        .spacing(10),
    )
    .padding(12)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    scrollable(column![layer_row, board, selected_info, picker].spacing(12))
        .height(Length::Fill)
        .into()
}
