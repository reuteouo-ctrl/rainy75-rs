use iced::widget::{button, column, container, horizontal_rule, row, text, Space};
use iced::{Alignment, Color, Element, Length};
use rainy75_core::ConnectionKind;

use crate::state::{Message, NavTab, RainyApp};
use crate::theme::{chip_button_style, nav_button_style, palette, pill_style, sidebar_style};

pub fn view_sidebar(app: &RainyApp) -> Element<'_, Message> {
    let p = palette(app.prefs.dark_mode);

    let brand = column![
        text("RAINY75-RS").size(20).color(p.accent),
        text("WOB Rainy75 V2 原生驱动").size(12).color(p.text_muted),
    ]
    .spacing(3);

    let mut nav_col = column![].spacing(6);
    for tab in NavTab::ALL {
        let active = app.active_tab == tab;
        let btn = button(text(tab.label_zh()).size(14))
            .width(Length::Fill)
            .padding([10, 14])
            .style(nav_button_style(app.prefs.dark_mode, active))
            .on_press(Message::SelectTab(tab));
        nav_col = nav_col.push(btn);
    }

    let device_card: Element<'_, Message> = if let Some(snap) = &app.snapshot {
        let conn_color = match snap.connection {
            ConnectionKind::Usb => p.accent,
            ConnectionKind::Receiver24G => p.success,
        };
        let bat_text = if let Some(b) = snap.battery {
            format!("电量 {}% · {}", b.percent, b.charge_state.label_zh())
        } else {
            "电量读取中".to_string()
        };
        let fw_text = if let Some(rv) = snap.firmware.receiver_version_string() {
            format!(
                "主控 {} · 接收器 {}",
                snap.firmware.main_version_string(),
                rv
            )
        } else {
            format!("主控固件 {}", snap.firmware.main_version_string())
        };

        container(
            column![
                row![
                    container(text(snap.connection.label_zh()).size(11))
                        .padding([3, 8])
                        .style(pill_style(
                            Color::from_rgba(conn_color.r, conn_color.g, conn_color.b, 0.18),
                            conn_color
                        )),
                    Space::with_width(Length::Fill),
                    text(format!("P{}", (snap.active_profile as usize) + 1))
                        .size(12)
                        .color(p.accent),
                ]
                .align_y(Alignment::Center),
                text(&snap.product_name).size(14).color(p.text_primary),
                text(bat_text).size(12).color(p.success),
                text(fw_text).size(11).color(p.text_muted),
            ]
            .spacing(5),
        )
        .padding(12)
        .width(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(iced::Background::Color(p.bg_elevated)),
            border: iced::Border {
                color: p.border,
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        })
        .into()
    } else {
        container(
            column![
                text("未连接设备").size(14).color(p.warning),
                text(&app.status_text).size(11).color(p.text_muted),
            ]
            .spacing(4),
        )
        .padding(12)
        .width(Length::Fill)
        .style(move |_| iced::widget::container::Style {
            background: Some(iced::Background::Color(p.bg_elevated)),
            border: iced::Border {
                color: p.border,
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        })
        .into()
    };

    let footer_actions = row![
        button(text("重连").size(12))
            .width(Length::Fill)
            .padding([7, 10])
            .style(chip_button_style(app.prefs.dark_mode, false))
            .on_press(Message::Reconnect),
        button(text("刷新").size(12))
            .width(Length::Fill)
            .padding([7, 10])
            .style(chip_button_style(app.prefs.dark_mode, false))
            .on_press(Message::RefreshDevice),
    ]
    .spacing(8);

    container(
        column![
            brand,
            horizontal_rule(1),
            nav_col,
            Space::with_height(Length::Fill),
            device_card,
            footer_actions,
        ]
        .spacing(14),
    )
    .width(Length::Fixed(215.0))
    .height(Length::Fill)
    .padding(16)
    .style(sidebar_style(app.prefs.dark_mode))
    .into()
}

pub fn view_top_banner(app: &RainyApp) -> Element<'_, Message> {
    let p = palette(app.prefs.dark_mode);

    let mut header = row![
        text(app.active_tab.label_zh())
            .size(20)
            .color(p.text_primary),
        Space::with_width(Length::Fill),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    // Quick device switcher if multiple endpoints (e.g. both USB & 2.4G receiver plugged in)
    if app.available_devices.len() > 1 {
        for dev in &app.available_devices {
            let active = app.active_device_path.as_deref() == Some(dev.path.as_str());
            header = header.push(
                button(text(format!("{} ({:04X})", dev.kind.label_zh(), dev.product_id)).size(12))
                    .padding([5, 10])
                    .style(chip_button_style(app.prefs.dark_mode, active))
                    .on_press(Message::SelectDevice(dev.path.clone())),
            );
        }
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
            .padding([4, 10])
            .style(pill_style(p.bg_elevated, p.text_muted)),
        );
    }

    let mut col = column![header].spacing(8);

    if let Some(toast) = &app.toast {
        let fg = if toast.is_error { p.danger } else { p.success };
        let bg = Color::from_rgba(fg.r, fg.g, fg.b, 0.14);
        col = col.push(
            container(
                row![
                    text(&toast.text).size(13).color(fg),
                    Space::with_width(Length::Fill),
                    button(text("关闭").size(11))
                        .padding([2, 8])
                        .style(chip_button_style(app.prefs.dark_mode, false))
                        .on_press(Message::DismissToast),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(move |_| iced::widget::container::Style {
                background: Some(iced::Background::Color(bg)),
                border: iced::Border {
                    color: fg,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                ..Default::default()
            }),
        );
    }

    col.into()
}
