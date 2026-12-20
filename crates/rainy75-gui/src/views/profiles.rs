use iced::widget::{button, column, container, row, scrollable, text, toggler, Space};
use iced::{Element, Length};
use rainy75_core::DeviceSnapshot;

use crate::state::{Message, RainyApp};
use crate::theme::{card_style, chip_button_style, palette};

pub fn view_profiles<'a>(app: &'a RainyApp, snap: &'a DeviceSnapshot) -> Element<'a, Message> {
    let p = palette(app.prefs.dark_mode);

    let mut cards = row![].spacing(12);
    for slot in 0..4u8 {
        let is_active = snap.active_profile == slot;
        let is_enabled = match slot {
            0 | 1 => true,
            2 => snap.extra_profiles_enabled[0],
            _ => snap.extra_profiles_enabled[1],
        };

        let status_label = if is_active {
            "当前生效中"
        } else if is_enabled {
            "已启用"
        } else {
            "未启用（扩展槽位）"
        };

        let mut card_col = column![
            text(format!("板载配置 {}", slot + 1))
                .size(16)
                .color(if is_active { p.accent } else { p.text_primary }),
            text(status_label)
                .size(12)
                .color(if is_active { p.success } else { p.text_muted }),
            Space::with_height(Length::Fixed(8.0)),
        ]
        .spacing(4);

        if slot == 2 {
            card_col = card_col.push(
                toggler(snap.extra_profiles_enabled[0])
                    .label("启用配置 3")
                    .on_toggle(Message::ToggleExtraProfile2)
                    .text_size(12),
            );
        } else if slot == 3 {
            card_col = card_col.push(
                toggler(snap.extra_profiles_enabled[1])
                    .label("启用配置 4")
                    .on_toggle(Message::ToggleExtraProfile3)
                    .text_size(12),
            );
        }

        card_col = card_col.push(Space::with_height(Length::Fixed(8.0)));
        let mut switch_btn = button(
            text(if is_active {
                "当前配置"
            } else if is_enabled {
                "切换至此配置"
            } else {
                "请先启用槽位"
            })
            .size(13),
        )
        .width(Length::Fill)
        .padding([8, 12])
        .style(chip_button_style(app.prefs.dark_mode, is_active));
        if is_enabled && !is_active {
            switch_btn = switch_btn.on_press(Message::SwitchProfile(slot));
        }
        card_col = card_col.push(switch_btn);

        cards = cards.push(
            container(card_col)
                .padding(16)
                .width(Length::Fill)
                .style(card_style(app.prefs.dark_mode)),
        );
    }

    let io_card = container(
        column![
            text("配置文件导入与导出（JSON）").size(15).color(p.text_primary),
            text("可备份当前生效配置的 6 层键位映射、高级键、宏绑定、主背光与单键静态 RGB，或从本地 JSON 恢复。")
                .size(12)
                .color(p.text_muted),
            row![
                button(text("导出当前配置为 JSON").size(13))
                    .padding([9, 18])
                    .style(chip_button_style(app.prefs.dark_mode, true))
                    .on_press(Message::ExportProfileJson),
                button(text("从 JSON 导入并写入键盘").size(13))
                    .padding([9, 18])
                    .style(chip_button_style(app.prefs.dark_mode, false))
                    .on_press(Message::ImportProfileJson),
            ]
            .spacing(12),
        ]
        .spacing(12),
    )
    .padding(18)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    let note_card = container(
        column![
            text("板载配置说明").size(14).color(p.text_primary),
            text("• 配置 1 与配置 2 默认开启；配置 3 与配置 4 需先启用扩展槽位后即可通过驱动或快捷键切换。")
                .size(12)
                .color(p.text_muted),
            text("• 系统托盘右键菜单也支持一键快速切换 4 组板载配置。")
                .size(12)
                .color(p.text_muted),
        ]
        .spacing(6),
    )
    .padding(16)
    .width(Length::Fill)
    .style(card_style(app.prefs.dark_mode));

    scrollable(column![cards, io_card, note_card].spacing(14))
        .height(Length::Fill)
        .into()
}
