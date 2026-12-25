use iced::widget::{button, column, container, row, scrollable, text, Space};
use iced::{Alignment, Element, Length};
use rainy75_core::{key_position_name, KEY_COUNT_PHYSICAL};

use crate::icons::{icon, Icon};
use crate::state::{Message, RainyApp};
use crate::theme::{card_style, danger_button_style, palette, soft_panel_style};
use crate::views::keyboard::{
    view_keyboard, KeyboardSelectionMode, KeyboardViewProps, KeyboardVisualMode,
};

pub fn view_tester(app: &RainyApp) -> Element<'_, Message> {
    let dark = app.prefs.dark_mode;
    let p = palette(dark);

    let tested_cnt = app.tester_tested.len();
    let held_names: String = if app.tester_held.is_empty() {
        "无".to_string()
    } else {
        app.tester_held
            .iter()
            .map(|&idx| key_position_name(idx))
            .collect::<Vec<_>>()
            .join(" + ")
    };

    let mut counters = row![].spacing(8);
    for (label, value, color) in [
        (
            "已测键位",
            format!("{tested_cnt} / {KEY_COUNT_PHYSICAL}"),
            p.success,
        ),
        ("同时按键峰值", app.tester_nkro_peak.to_string(), p.accent),
        (
            "累计触发次数",
            app.tester_total_presses.to_string(),
            p.text_primary,
        ),
    ] {
        counters = counters.push(
            container(
                column![
                    text(label).size(11).color(p.text_muted),
                    text(value).size(18).color(color)
                ]
                .spacing(3),
            )
            .padding([6, 10])
            .width(Length::Fill)
            .style(soft_panel_style(dark)),
        );
    }

    let stats_bar = container(
        column![
            row![
                icon(Icon::Activity, 17.0),
                text("实时触发 · 离线可用").size(15),
                Space::with_width(Length::Fill),
                button(
                    row![icon(Icon::RotateCcw, 13.0), text("清空记录").size(12)]
                        .spacing(6)
                        .align_y(Alignment::Center)
                )
                .padding([6, 12])
                .style(danger_button_style(dark))
                .on_press(Message::TesterReset),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
            counters,
        ]
        .spacing(8),
    )
    .padding(14)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    let board = container(view_keyboard(KeyboardViewProps {
        cache: &app.keyboard_cache,
        snapshot: app.snapshot.as_ref(),
        layer: 0,
        selected_key: 0,
        secondary_key: None,
        multi_selection: &app.per_key_selection,
        mode: KeyboardVisualMode::KeyTester,
        selection_mode: KeyboardSelectionMode::ReadOnly,
        realtime_leds: None,
        tester_held: Some(&app.tester_held),
        tester_tested: Some(&app.tester_tested),
        tester_counts: Some(&app.tester_counts),
        dark_mode: app.prefs.dark_mode,
        height: 330.0,
    }))
    .padding(10)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    let held_card = container(
        column![
            text(format!("当前按住 · {} 键", app.tester_held.len()))
                .size(13)
                .color(p.text_muted),
            text(held_names).size(14).color(p.accent),
            text("蓝色表示按住，绿色表示已触发。Fn 键由键盘固件处理。")
                .size(11)
                .color(p.text_muted),
        ]
        .spacing(8),
    )
    .padding(12)
    .width(Length::FillPortion(2))
    .style(card_style(app.prefs.dark_mode));

    let mut log_col = column![].spacing(4);
    if app.tester_recent.is_empty() {
        log_col = log_col.push(
            text("直接敲击键盘任意按键即可实时查看按下/抬起状态与连击计数。")
                .size(12)
                .color(p.text_muted),
        );
    } else {
        for entry in app.tester_recent.iter().rev() {
            log_col = log_col.push(text(entry).size(12).color(p.text_primary));
        }
    }

    let log_card = container(
        column![
            text("最近按键事件").size(14).color(p.text_primary),
            scrollable(log_col).spacing(5).height(Length::Fixed(140.0)),
        ]
        .spacing(8),
    )
    .padding(14)
    .width(Length::FillPortion(3))
    .style(card_style(app.prefs.dark_mode));

    scrollable(column![stats_bar, board, row![held_card, log_card].spacing(12)].spacing(12))
        .spacing(5)
        .height(Length::Fill)
        .into()
}
