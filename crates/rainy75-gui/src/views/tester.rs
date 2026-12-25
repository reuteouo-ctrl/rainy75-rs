use iced::widget::{button, column, container, row, scrollable, text, Space};
use iced::{Alignment, Element, Length};
use rainy75_core::{key_position_name, KEY_COUNT_PHYSICAL};

use crate::state::{Message, RainyApp};
use crate::theme::{card_style, chip_button_style, danger_button_style, palette, pill_style};
use crate::views::keyboard::{
    view_keyboard, KeyboardSelectionMode, KeyboardViewProps, KeyboardVisualMode,
};

pub fn view_tester(app: &RainyApp) -> Element<'_, Message> {
    let p = palette(app.prefs.dark_mode);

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

    let stats_bar = container(
        row![
            column![
                text("实时触发矩阵测试（纯本地监测 · 零 HID 写入）")
                    .size(14)
                    .color(p.text_primary),
                text("青色 = 当前按住 · 绿色 = 已通过触发检测 · 右上角数字 = 触发次数（离线也可使用）")
                    .size(12)
                    .color(p.text_muted),
            ]
            .spacing(3),
            Space::with_width(Length::Fill),
            container(
                text(format!("已测键位：{tested_cnt} / {KEY_COUNT_PHYSICAL}"))
                    .size(12)
                    .color(p.success)
            )
            .padding([5, 10])
            .style(pill_style(
                iced::Color::from_rgba(p.success.r, p.success.g, p.success.b, 0.14),
                p.success
            )),
            container(
                text(format!("全键无冲峰值：{} 键", app.tester_nkro_peak))
                    .size(12)
                    .color(p.accent)
            )
            .padding([5, 10])
            .style(pill_style(p.accent_soft, p.accent)),
            container(
                text(format!("累计触发：{} 次", app.tester_total_presses))
                    .size(12)
                    .color(p.text_primary)
            )
            .padding([5, 10])
            .style(pill_style(p.bg_elevated, p.text_primary)),
            button(text("清空记录").size(12))
                .padding([6, 12])
                .style(danger_button_style(app.prefs.dark_mode))
                .on_press(Message::TesterReset),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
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
        row![
            text(format!("当前同时按住（{} 键）：", app.tester_held.len()))
                .size(13)
                .color(p.text_muted),
            text(held_names).size(14).color(p.accent),
            Space::with_width(Length::Fill),
            text("提示：Fn 键由键盘硬件内部处理，不会向操作系统发送扫描码")
                .size(11)
                .color(p.text_muted),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding(12)
    .width(Length::Fill)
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
            row![
                text("最近按键事件日志").size(13).color(p.text_primary),
                Space::with_width(Length::Fill),
                button(text("重置测试").size(11))
                    .padding([4, 10])
                    .style(chip_button_style(app.prefs.dark_mode, false))
                    .on_press(Message::TesterReset),
            ]
            .align_y(Alignment::Center),
            scrollable(log_col).height(Length::Fixed(140.0)),
        ]
        .spacing(8),
    )
    .padding(14)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    scrollable(column![stats_bar, board, held_card, log_card].spacing(12))
        .height(Length::Fill)
        .into()
}
