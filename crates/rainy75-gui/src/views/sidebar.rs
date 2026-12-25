use iced::widget::{button, column, container, row, scrollable, text, Space};
use iced::{Alignment, Color, Element, Length};
use rainy75_core::{ChargeState, ConnectionKind};

use crate::icons::{battery_icon, icon, Icon};
use crate::state::{Message, NavTab, RainyApp};
use crate::theme::{
    battery_card_style, brand_badge_style, chip_button_style, icon_badge_style, nav_button_style,
    outlined_pill_style, palette, sidebar_style, signal_card_style, topbar_style,
};

fn tab_icon(tab: NavTab) -> Icon {
    match tab {
        NavTab::Keymap => Icon::Keyboard,
        NavTab::AdvancedKeys => Icon::SlidersHorizontal,
        NavTab::Lighting => Icon::Lightbulb,
        NavTab::Macros => Icon::ListOrdered,
        NavTab::KeyTester => Icon::Activity,
        NavTab::Profiles => Icon::FolderOpen,
        NavTab::Settings => Icon::Settings,
    }
}

fn connection_icon(connection: ConnectionKind) -> Icon {
    match connection {
        ConnectionKind::Usb => Icon::Usb,
        ConnectionKind::Receiver24G => Icon::Radio,
    }
}

pub fn view_sidebar(app: &RainyApp) -> Element<'_, Message> {
    let dark = app.prefs.dark_mode;
    let p = palette(dark);

    let brand = row![
        container(icon(Icon::Keyboard, 22.0))
            .center_x(40)
            .center_y(40)
            .style(brand_badge_style(dark)),
        column![
            text("Rainy75-RS").size(17).color(p.text_primary),
            text("Rainy75 V2").size(11).color(p.text_muted),
        ]
        .spacing(2),
    ]
    .align_y(Alignment::Center)
    .spacing(10);

    let mut nav = column![].spacing(4);
    for tab in NavTab::ALL {
        nav = nav.push(
            button(
                row![icon(tab_icon(tab), 16.0), text(tab.label_zh()).size(14)]
                    .align_y(Alignment::Center)
                    .spacing(10),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(nav_button_style(dark, app.active_tab == tab))
            .on_press(Message::SelectTab(tab)),
        );
    }

    let (signal_icon, connection, signal_detail) = match &app.snapshot {
        Some(snap) => (
            connection_icon(snap.connection),
            snap.connection.label_zh(),
            format!(
                "方案 {} · 固件 {}",
                usize::from(snap.active_profile) + 1,
                snap.firmware.main_version_string(),
            ),
        ),
        None => (Icon::Unplug, "未连接设备", "USB 有线 / 2.4G 接收器".into()),
    };
    let signal_card = container(
        row![
            icon(signal_icon, 20.0),
            column![text(connection).size(14), text(signal_detail).size(11)].spacing(3),
        ]
        .align_y(Alignment::Center)
        .spacing(9),
    )
    .width(Length::Fill)
    .padding([9, 11])
    .style(signal_card_style(dark));

    let (battery_glyph, battery_label) = match app.snapshot.as_ref().and_then(|snap| snap.battery) {
        Some(battery) => (
            battery_icon(
                battery.percent,
                battery.charge_state == ChargeState::Charging,
            ),
            format!("{}% · {}", battery.percent, battery.charge_state.label_zh()),
        ),
        None => (Icon::Battery, "暂无电量数据".into()),
    };
    let battery_card = container(
        row![
            icon(battery_glyph, 20.0),
            column![text("电池电量").size(11), text(battery_label).size(14)].spacing(3),
        ]
        .align_y(Alignment::Center)
        .spacing(9),
    )
    .width(Length::Fill)
    .padding([9, 11])
    .style(battery_card_style(dark));

    let actions = row![
        button(
            row![icon(Icon::RotateCw, 12.0), text("重连").size(12)]
                .spacing(5)
                .align_y(Alignment::Center)
        )
        .width(Length::Fill)
        .padding([7, 9])
        .style(chip_button_style(dark, false))
        .on_press(Message::Reconnect),
        button(
            row![icon(Icon::RefreshCw, 12.0), text("刷新").size(12)]
                .spacing(5)
                .align_y(Alignment::Center)
        )
        .width(Length::Fill)
        .padding([7, 9])
        .style(chip_button_style(dark, false))
        .on_press(Message::RefreshDevice),
    ]
    .spacing(7);

    container(
        column![
            brand,
            scrollable(nav).height(Length::Fill),
            signal_card,
            battery_card,
            actions,
        ]
        .spacing(10),
    )
    .width(218)
    .height(Length::Fill)
    .padding(12)
    .style(sidebar_style(dark))
    .into()
}

pub fn view_top_banner(app: &RainyApp) -> Element<'_, Message> {
    let dark = app.prefs.dark_mode;
    let p = palette(dark);
    let title = column![
        text(app.active_tab.label_zh())
            .size(19)
            .color(p.text_primary),
        text(
            app.snapshot
                .as_ref()
                .map_or("Rainy75 V2", |snap| snap.product_name.as_str())
        )
        .size(11)
        .color(p.text_muted),
    ]
    .spacing(2);
    let mut header = row![
        container(icon(tab_icon(app.active_tab), 19.0))
            .center_x(36)
            .center_y(36)
            .style(icon_badge_style(p.accent_soft, p.accent)),
        title,
        Space::with_width(Length::Fill),
    ]
    .spacing(9)
    .align_y(Alignment::Center);

    if app.available_devices.len() > 1 {
        let mut devices = row![].spacing(5);
        for dev in &app.available_devices {
            let active = app.active_device_path.as_deref() == Some(dev.path.as_str());
            devices = devices.push(
                button(
                    row![
                        icon(connection_icon(dev.kind), 13.0),
                        text(format!("{} ({:04X})", dev.kind.label_zh(), dev.product_id)).size(11),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([5, 9])
                .style(chip_button_style(dark, active))
                .on_press(Message::SelectDevice(dev.path.clone())),
            );
        }
        header = header.push(
            scrollable(devices).direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(3).scroller_width(3),
            )),
        );
    }

    if let Some(snap) = &app.snapshot {
        header = header.push(
            container(
                text(format!(
                    "{} Hz · {}",
                    snap.system.polling_rate.hz(),
                    if snap.system.mac_mode { "Mac" } else { "Win" }
                ))
                .size(12),
            )
            .padding([5, 9])
            .style(outlined_pill_style(p.bg_soft, p.border, p.text_muted)),
        );
    }

    let mut body = column![header].spacing(8);
    let status_is_visible =
        app.snapshot.is_none() && !matches!(app.active_tab, NavTab::KeyTester | NavTab::Settings);
    if let Some(toast) = app
        .toast
        .as_ref()
        .filter(|toast| !status_is_visible || toast.text != app.status_text)
    {
        let (glyph, fg) = if toast.is_error {
            (Icon::CircleAlert, p.danger)
        } else {
            (Icon::Check, p.success)
        };
        let bg = Color::from_rgba(fg.r, fg.g, fg.b, 0.12);
        body = body.push(
            container(
                row![
                    icon(glyph, 15.0),
                    text(&toast.text).size(12).width(Length::Fill),
                    button(icon(Icon::X, 14.0))
                        .padding(4)
                        .style(nav_button_style(dark, false))
                        .on_press(Message::DismissToast),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([5, 9])
            .style(outlined_pill_style(bg, p.border, fg)),
        );
    }

    container(body)
        .width(Length::Fill)
        .padding([9, 13])
        .style(topbar_style(dark))
        .into()
}
