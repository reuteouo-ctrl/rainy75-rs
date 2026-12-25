use iced::widget::{button, column, container, row, scrollable, text, toggler, Space};
use iced::{Alignment, Element, Length};
use rainy75_core::DeviceSnapshot;

use crate::icons::{icon, Icon};
use crate::state::{Message, RainyApp};
use crate::theme::{
    card_style, chip_button_style, palette, pill_style, signal_card_style, wob_toggler_style,
};

pub fn view_profiles<'a>(app: &'a RainyApp, snap: &'a DeviceSnapshot) -> Element<'a, Message> {
    let dark = app.prefs.dark_mode;
    let p = palette(dark);

    let mut cards = column![].spacing(10).width(Length::FillPortion(5));
    let mut slot_row = row![].spacing(10);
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
            row![
                icon(if is_active { Icon::Check } else { Icon::Layers }, 16.0),
                text(format!("板载配置 {}", slot + 1)).size(16),
            ]
            .align_y(Alignment::Center)
            .spacing(6),
            container(text(status_label).size(11))
                .padding([3, 7])
                .style(pill_style(
                    if is_active { p.signal_fill } else { p.bg_soft },
                    if is_active {
                        p.signal_ink
                    } else {
                        p.text_muted
                    },
                )),
            Space::with_height(Length::Fixed(8.0)),
        ]
        .spacing(4);

        if slot == 2 {
            card_col = card_col.push(
                toggler(snap.extra_profiles_enabled[0])
                    .label("启用配置 3")
                    .on_toggle(Message::ToggleExtraProfile2)
                    .text_size(12)
                    .style(wob_toggler_style(dark)),
            );
        } else if slot == 3 {
            card_col = card_col.push(
                toggler(snap.extra_profiles_enabled[1])
                    .label("启用配置 4")
                    .on_toggle(Message::ToggleExtraProfile3)
                    .text_size(12)
                    .style(wob_toggler_style(dark)),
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

        let card = container(card_col).padding(14).width(Length::Fill);
        slot_row = slot_row.push(if is_active {
            card.style(signal_card_style(dark))
        } else {
            card.style(card_style(dark))
        });
        if slot % 2 == 1 {
            cards = cards.push(slot_row);
            slot_row = row![].spacing(10);
        }
    }

    let io_card = container(
        column![
            row![icon(Icon::FolderOpen, 16.0), text("本地配置文件").size(16)]
                .spacing(7)
                .align_y(Alignment::Center),
            text("可备份当前生效配置的 6 层键位映射、高级键、宏绑定、主背光与单键静态 RGB，或从本地 JSON 恢复。")
                .size(12)
                .color(p.text_muted),
            button(row![icon(Icon::Download, 15.0), text("导出当前配置").size(13)]
                .spacing(7).align_y(Alignment::Center))
                .width(Length::Fill)
                .padding([8, 10])
                .style(chip_button_style(dark, true))
                .on_press(Message::ExportProfileJson),
            button(row![icon(Icon::Upload, 15.0), text("导入并写入键盘").size(13)]
                .spacing(7).align_y(Alignment::Center))
                .width(Length::Fill)
                .padding([8, 10])
                .style(chip_button_style(dark, false))
                .on_press(Message::ImportProfileJson),
            text("也可通过托盘菜单切换板载配置。").size(12).color(p.text_muted),
        ]
        .spacing(12),
    )
    .padding(18)
    .width(Length::FillPortion(3))
    .style(card_style(dark));

    scrollable(row![cards, io_card].spacing(12))
        .spacing(5)
        .height(Length::Fill)
        .into()
}
