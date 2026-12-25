//! RainyRT-inspired visual styles for the native Rainy75-RS interface:
//! - Light Mode: Ice-Blue Aurora Frosted Glass (`#EDF3FB` + `#C3CFFC` / `#E0CFF7` / `#C4E8EF`)
//! - Dark Mode: Deep-Sea Navy Aurora Glass (`#0B1020` / `#121C31` / `#1C2942` / `#9DB9FF`)
//! - Signature WOB Cobalt-Violet Gradient Capsule controls (`#244CCA -> #3365DB -> #5852E5`)
//! - Warm Amber Battery Card & Cool Blue Signal Status Card

use iced::border::Radius;
use iced::gradient;
use iced::theme::palette::{Extended, Pair};
use iced::widget::{button, container, pick_list, slider, text_input, toggler};
use iced::{Background, Border, Color, Gradient, Radians, Shadow, Theme, Vector};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub bg_page: Color,
    pub bg_glass: Color,
    pub bg_glass_strong: Color,
    pub bg_soft: Color,
    pub bg_selected: Color,
    pub bg_hover: Color,
    pub border: Color,
    pub border_glass: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub text_faint: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub grad_start: Color,
    pub grad_mid: Color,
    pub grad_end: Color,
    pub success: Color,
    pub success_soft: Color,
    pub warning: Color,
    pub warning_soft: Color,
    pub danger: Color,
    pub danger_soft: Color,
    pub purple: Color,
    pub purple_soft: Color,
    pub online_dot: Color,
    // 3D Keycap & CNC Tray tokens
    pub tray_bg: Color,
    pub tray_border: Color,
    pub keycap_base: Color,
    pub keycap_top: Color,
    pub keycap_top_hi: Color,
    pub keycap_selected: Color,
    pub keycap_border: Color,
    pub keycap_highlight: Color,
    pub keycap_text: Color,
    // Status cards (Warm Amber Battery + Cool Blue Signal)
    pub battery_fill: Color,
    pub battery_border: Color,
    pub battery_ink: Color,
    pub signal_fill: Color,
    pub signal_border: Color,
    pub signal_ink: Color,
}

const fn hex(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

const fn hexa(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}

/// Dark Mode — Deep-Sea Navy Aurora Glass (`--wob-dark-*` & `html[data-theme=dark] .rainyrt`)
pub const DARK_PALETTE: Palette = Palette {
    bg_page: hex(0x0B, 0x10, 0x20),
    bg_glass: hexa(0x12, 0x1C, 0x31, 0.84),
    bg_glass_strong: hexa(0x16, 0x22, 0x3B, 0.92),
    bg_soft: hex(0x1C, 0x29, 0x42),
    bg_selected: hex(0x25, 0x3B, 0x63),
    bg_hover: hex(0x25, 0x35, 0x52),
    border: hex(0x30, 0x3E, 0x58),
    border_glass: hexa(0xA9, 0xC2, 0xF0, 0.22),
    text_primary: hex(0xED, 0xF1, 0xFF),
    text_muted: hex(0xA8, 0xB5, 0xCD),
    text_faint: hex(0x8D, 0x9B, 0xB5),
    accent: hex(0x9D, 0xB9, 0xFF),
    accent_soft: hexa(0x46, 0x67, 0xA4, 0.42),
    grad_start: hex(0x29, 0x54, 0xDA),
    grad_mid: hex(0x3E, 0x6B, 0xEA),
    grad_end: hex(0x63, 0x54, 0xE6),
    success: hex(0x65, 0xDB, 0xB1),
    success_soft: hex(0x16, 0x39, 0x36),
    warning: hex(0xF5, 0xD1, 0x8A),
    warning_soft: hex(0x3B, 0x30, 0x22),
    danger: hex(0xFF, 0x9D, 0xA6),
    danger_soft: hex(0x3B, 0x24, 0x32),
    purple: hex(0xC1, 0x9D, 0xFF),
    purple_soft: hex(0x30, 0x23, 0x4B),
    online_dot: hex(0x10, 0xEB, 0x94),
    tray_bg: hexa(0x17, 0x24, 0x3D, 0.86),
    tray_border: hexa(0x70, 0x8C, 0xC4, 0.34),
    keycap_base: hex(0x15, 0x1F, 0x33),
    keycap_top: hex(0x26, 0x34, 0x4E),
    keycap_top_hi: hex(0x31, 0x42, 0x62),
    keycap_selected: hex(0x30, 0x4A, 0x75),
    keycap_border: hex(0x3A, 0x4B, 0x6C),
    keycap_highlight: hexa(0x9D, 0xB9, 0xFF, 0.28),
    keycap_text: hex(0xED, 0xF1, 0xFF),
    battery_fill: hex(0x44, 0x34, 0x1F),
    battery_border: hex(0xA5, 0x81, 0x4C),
    battery_ink: hex(0xFF, 0xDA, 0x9B),
    signal_fill: hex(0x27, 0x3B, 0x65),
    signal_border: hex(0x73, 0x97, 0xE1),
    signal_ink: hex(0xD8, 0xE5, 0xFF),
};

/// Light Mode — Ice-Blue Aurora Frosted Glass (`.rainyrt[data-rainyrt-glass]`)
pub const LIGHT_PALETTE: Palette = Palette {
    bg_page: hex(0xED, 0xF3, 0xFB),
    bg_glass: hexa(0xFF, 0xFF, 0xFF, 0.78),
    bg_glass_strong: hexa(0xFF, 0xFF, 0xFF, 0.90),
    bg_soft: hexa(0xF1, 0xF5, 0xFD, 0.88),
    bg_selected: hex(0xED, 0xF1, 0xFF),
    bg_hover: hex(0xE2, 0xE9, 0xFF),
    border: hex(0xDC, 0xE3, 0xF2),
    border_glass: hexa(0xFF, 0xFF, 0xFF, 0.92),
    text_primary: hex(0x1F, 0x24, 0x30),
    text_muted: hex(0x57, 0x61, 0x7A),
    text_faint: hex(0x7D, 0x87, 0xA0),
    accent: hex(0x2D, 0x60, 0xFF),
    accent_soft: hexa(0x2D, 0x60, 0xFF, 0.12),
    grad_start: hex(0x24, 0x4C, 0xCA),
    grad_mid: hex(0x33, 0x65, 0xDB),
    grad_end: hex(0x5B, 0x52, 0xE6),
    success: hex(0x17, 0x76, 0x48),
    success_soft: hex(0xE3, 0xF7, 0xED),
    warning: hex(0xB4, 0x69, 0x0E),
    warning_soft: hex(0xFF, 0xF4, 0xDE),
    danger: hex(0xC9, 0x35, 0x45),
    danger_soft: hex(0xFD, 0xEB, 0xEF),
    purple: hex(0x6D, 0x4A, 0xE6),
    purple_soft: hex(0xF0, 0xE9, 0xFF),
    online_dot: hex(0x12, 0xB8, 0x76),
    tray_bg: hexa(0xD7, 0xE1, 0xF7, 0.76),
    tray_border: hexa(0x6B, 0x85, 0xC0, 0.28),
    keycap_base: hex(0xCC, 0xD7, 0xEB),
    keycap_top: hex(0xFC, 0xFD, 0xFF),
    keycap_top_hi: hex(0xFF, 0xFF, 0xFF),
    keycap_selected: hex(0xDC, 0xE7, 0xFF),
    keycap_border: hexa(0x6B, 0x85, 0xC0, 0.30),
    keycap_highlight: hexa(0xFF, 0xFF, 0xFF, 0.95),
    keycap_text: hex(0x20, 0x26, 0x34),
    battery_fill: hex(0xFF, 0xF0, 0xCF),
    battery_border: hex(0xD6, 0xAC, 0x62),
    battery_ink: hex(0x6B, 0x42, 0x13),
    signal_fill: hex(0xD7, 0xE3, 0xFF),
    signal_border: hex(0x7D, 0x9B, 0xE3),
    signal_ink: hex(0x20, 0x3F, 0x9B),
};

pub fn palette(dark: bool) -> Palette {
    if dark {
        DARK_PALETTE
    } else {
        LIGHT_PALETTE
    }
}

pub fn app_theme(dark: bool) -> Theme {
    let p = palette(dark);
    Theme::custom_with_fn(
        if dark {
            "Rainy75 Deep-Sea Dark".to_string()
        } else {
            "Rainy75 Ice-Aurora Light".to_string()
        },
        iced::theme::Palette {
            background: p.bg_page,
            text: p.text_primary,
            primary: p.accent,
            success: p.success,
            danger: p.danger,
        },
        |base| {
            let mut extended = Extended::generate(base);
            extended.background.weak = Pair::new(
                Color {
                    a: 1.0,
                    ..p.bg_soft
                },
                p.text_primary,
            );
            extended.background.strong = Pair::new(p.border, p.text_primary);
            extended.primary.strong = Pair::new(p.grad_mid, Color::WHITE);
            extended
        },
    )
}

/// Signature WOB blue-violet gradient (`linear-gradient(127deg, #244cca, #3365db, #5b52e6)`).
pub fn wob_gradient(dark: bool) -> Background {
    let p = palette(dark);
    Background::Gradient(Gradient::Linear(
        gradient::Linear::new(Radians(2.22))
            .add_stop(0.0, p.grad_start)
            .add_stop(0.55, p.grad_mid)
            .add_stop(1.0, p.grad_end),
    ))
}

/// Root window aurora backdrop matching WOBHub's ice-blue aurora (light) & deep-sea aurora (dark).
pub fn aurora_backdrop_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| {
        let bg = if dark {
            Background::Gradient(Gradient::Linear(
                gradient::Linear::new(Radians(2.35))
                    .add_stop(0.0, hex(0x18, 0x2B, 0x54))
                    .add_stop(0.38, hex(0x0E, 0x17, 0x29))
                    .add_stop(0.72, hex(0x18, 0x19, 0x36))
                    .add_stop(1.0, hex(0x0E, 0x28, 0x3A)),
            ))
        } else {
            Background::Gradient(Gradient::Linear(
                gradient::Linear::new(Radians(2.30))
                    .add_stop(0.0, hex(0xCA, 0xD7, 0xFD))
                    .add_stop(0.36, hex(0xED, 0xF3, 0xFB))
                    .add_stop(0.70, hex(0xE6, 0xDC, 0xFA))
                    .add_stop(1.0, hex(0xCB, 0xEB, 0xF2)),
            ))
        };
        container::Style {
            background: Some(bg),
            text_color: Some(p.text_primary),
            ..Default::default()
        }
    }
}

/// Frosted glass card matching `.rainyrt[data-rainyrt-glass]` panels (`radius: 20px`).
pub fn card_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_glass)),
        text_color: Some(p.text_primary),
        border: Border {
            color: if dark { p.border_glass } else { p.border },
            width: 1.0,
            radius: Radius::from(20.0),
        },
        shadow: Shadow {
            color: if dark {
                Color::from_rgba(0.0, 0.02, 0.08, 0.34)
            } else {
                Color::from_rgba(0.15, 0.22, 0.45, 0.08)
            },
            offset: Vector::new(0.0, 5.0),
            blur_radius: 18.0,
        },
    }
}

/// Inner nested soft surface (`--rt-soft`, `radius: 14px`).
pub fn soft_panel_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_soft)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: Radius::from(14.0),
        },
        shadow: Shadow::default(),
    }
}

/// Floating frosted glass left navigation rail.
pub fn sidebar_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_glass_strong)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border_glass,
            width: 1.0,
            radius: Radius::from(22.0),
        },
        shadow: Shadow {
            color: if dark {
                Color::from_rgba(0.0, 0.02, 0.08, 0.42)
            } else {
                Color::from_rgba(0.16, 0.24, 0.48, 0.10)
            },
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
    }
}

/// Floating frosted glass top header bar.
pub fn topbar_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_glass_strong)),
        text_color: Some(p.text_primary),
        border: Border {
            color: if dark { p.border_glass } else { p.border },
            width: 1.0,
            radius: Radius::from(18.0),
        },
        shadow: Shadow {
            color: if dark {
                Color::from_rgba(0.0, 0.02, 0.08, 0.28)
            } else {
                Color::from_rgba(0.16, 0.24, 0.48, 0.07)
            },
            offset: Vector::new(0.0, 4.0),
            blur_radius: 14.0,
        },
    }
}

/// WOB `[data-rainyrt-segmented]` outer pill track.
pub fn segmented_track_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_soft)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: Radius::from(15.0),
        },
        shadow: Shadow::default(),
    }
}

/// Warm Amber Battery Status Card (`[data-rainyrt-status-card=battery]`).
pub fn battery_card_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.battery_fill)),
        text_color: Some(p.battery_ink),
        border: Border {
            color: p.battery_border,
            width: 1.0,
            radius: Radius::from(16.0),
        },
        shadow: Shadow {
            color: if dark {
                Color::from_rgba(0.0, 0.0, 0.0, 0.22)
            } else {
                Color::from_rgba(0.65, 0.44, 0.12, 0.12)
            },
            offset: Vector::new(0.0, 3.0),
            blur_radius: 10.0,
        },
    }
}

/// Cool Blue Signal/Connection Status Card (`[data-rainyrt-status-card=signal]`).
pub fn signal_card_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.signal_fill)),
        text_color: Some(p.signal_ink),
        border: Border {
            color: p.signal_border,
            width: 1.0,
            radius: Radius::from(16.0),
        },
        shadow: Shadow {
            color: if dark {
                Color::from_rgba(0.0, 0.02, 0.10, 0.24)
            } else {
                Color::from_rgba(0.18, 0.34, 0.78, 0.12)
            },
            offset: Vector::new(0.0, 3.0),
            blur_radius: 10.0,
        },
    }
}

/// Original geometric app emblem badge (no official logo assets).
pub fn brand_badge_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(wob_gradient(dark)),
        text_color: Some(Color::WHITE),
        border: Border {
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.22),
            width: 1.0,
            radius: Radius::from(12.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.18, 0.36, 0.88, 0.34),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 12.0,
        },
    }
}

/// 36×36 rounded icon badge matching `.rainyrt-system-icon`.
pub fn icon_badge_style(bg: Color, fg: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(fg),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::from(11.0),
        },
        shadow: Shadow::default(),
    }
}

pub fn pill_style(bg: Color, text: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(text),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::from(999.0),
        },
        shadow: Shadow::default(),
    }
}

pub fn outlined_pill_style(
    bg: Color,
    border_col: Color,
    text: Color,
) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(text),
        border: Border {
            color: border_col,
            width: 1.0,
            radius: Radius::from(999.0),
        },
        shadow: Shadow::default(),
    }
}

/// Sidebar navigation pill: WOB cobalt-violet gradient when active, soft glass highlight on hover.
pub fn nav_button_style(
    dark: bool,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_theme, status| {
        if active {
            button::Style {
                background: Some(wob_gradient(dark)),
                text_color: Color::WHITE,
                border: Border {
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.18),
                    width: 1.0,
                    radius: Radius::from(13.0),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.18, 0.36, 0.88, if dark { 0.40 } else { 0.28 }),
                    offset: Vector::new(0.0, 4.0),
                    blur_radius: 12.0,
                },
            }
        } else {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(Background::Color(if hovered {
                    p.bg_hover
                } else {
                    Color::TRANSPARENT
                })),
                text_color: if hovered { p.accent } else { p.text_primary },
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: Radius::from(13.0),
                },
                shadow: Shadow::default(),
            }
        }
    }
}

/// Primary WOB gradient capsule button (active) OR frosted glass pill button (inactive).
pub fn chip_button_style(
    dark: bool,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_theme, status| {
        if matches!(status, button::Status::Disabled) && !active {
            button::Style {
                background: Some(p.bg_soft.into()),
                text_color: p.text_faint,
                border: Border {
                    color: p.border,
                    width: 1.0,
                    radius: Radius::from(12.0),
                },
                ..Default::default()
            }
        } else if active {
            button::Style {
                background: Some(wob_gradient(dark)),
                text_color: Color::WHITE,
                border: Border {
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.16),
                    width: 1.0,
                    radius: Radius::from(12.0),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.18, 0.36, 0.88, if dark { 0.35 } else { 0.24 }),
                    offset: Vector::new(0.0, 3.0),
                    blur_radius: 10.0,
                },
            }
        } else {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(Background::Color(if hovered {
                    p.bg_hover
                } else {
                    p.bg_glass_strong
                })),
                text_color: if hovered { p.accent } else { p.text_primary },
                border: Border {
                    color: if hovered { p.accent } else { p.border },
                    width: 1.0,
                    radius: Radius::from(12.0),
                },
                shadow: Shadow::default(),
            }
        }
    }
}

/// Seamless button inside a `segmented_track_style` capsule.
pub fn segment_button_style(
    dark: bool,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_theme, status| {
        if active {
            button::Style {
                background: Some(wob_gradient(dark)),
                text_color: Color::WHITE,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: Radius::from(11.0),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.18, 0.36, 0.88, 0.26),
                    offset: Vector::new(0.0, 2.0),
                    blur_radius: 8.0,
                },
            }
        } else {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(Background::Color(if hovered {
                    p.bg_selected
                } else {
                    Color::TRANSPARENT
                })),
                text_color: if hovered {
                    p.text_primary
                } else {
                    p.text_muted
                },
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: Radius::from(11.0),
                },
                shadow: Shadow::default(),
            }
        }
    }
}

pub fn danger_button_style(dark: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_theme, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(if hovered {
                Color::from_rgba(p.danger.r, p.danger.g, p.danger.b, 0.26)
            } else {
                p.danger_soft
            })),
            text_color: p.danger,
            border: Border {
                color: Color::from_rgba(p.danger.r, p.danger.g, p.danger.b, 0.55),
                width: 1.0,
                radius: Radius::from(12.0),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Sleek WOB-styled slider with cobalt-indigo active fill and crisp circular thumb.
pub fn wob_slider_style(dark: bool) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    let p = palette(dark);
    move |_theme, status| {
        let active_col = if matches!(status, slider::Status::Dragged | slider::Status::Hovered) {
            p.grad_end
        } else {
            p.grad_mid
        };
        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(active_col),
                    Background::Color(if dark {
                        Color::from_rgba(0.65, 0.75, 0.95, 0.18)
                    } else {
                        Color::from_rgba(0.20, 0.32, 0.62, 0.14)
                    }),
                ),
                width: 6.0,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: Radius::from(999.0),
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle { radius: 8.0 },
                background: Background::Color(Color::WHITE),
                border_width: 2.5,
                border_color: active_col,
            },
        }
    }
}

/// Sleek WOB-styled pill toggler matching `.SettingsPage_switchTrack`.
pub fn wob_toggler_style(dark: bool) -> impl Fn(&Theme, toggler::Status) -> toggler::Style {
    let p = palette(dark);
    move |_theme, status| {
        let is_on = matches!(
            status,
            toggler::Status::Active { is_toggled: true }
                | toggler::Status::Hovered { is_toggled: true }
        );
        toggler::Style {
            background: if is_on {
                p.grad_mid
            } else if dark {
                hex(0x36, 0x45, 0x61)
            } else {
                hex(0xCE, 0xD7, 0xE8)
            },
            background_border_width: 0.0,
            background_border_color: Color::TRANSPARENT,
            foreground: Color::WHITE,
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
        }
    }
}

/// Frosted glass input field with cobalt focus border.
pub fn wob_input_style(dark: bool) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    let p = palette(dark);
    move |_theme, status| {
        let focused = matches!(status, text_input::Status::Focused);
        text_input::Style {
            background: Background::Color(if focused {
                p.bg_glass_strong
            } else {
                p.bg_soft
            }),
            border: Border {
                color: if focused { p.accent } else { p.border },
                width: if focused { 1.5 } else { 1.0 },
                radius: Radius::from(11.0),
            },
            icon: p.text_muted,
            placeholder: p.text_faint,
            value: p.text_primary,
            selection: p.accent_soft,
        }
    }
}

pub fn wob_pick_list_style(dark: bool) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
    let p = palette(dark);
    move |theme, status| {
        let base = pick_list::default(theme, status);
        pick_list::Style {
            handle_color: p.accent,
            placeholder_color: p.text_muted,
            border: Border {
                radius: 10.0.into(),
                ..base.border
            },
            ..base
        }
    }
}

pub fn hsv_to_rgb(h: u8, s: u8, v: u8) -> [u8; 3] {
    let hf = (h as f32 / 255.0) * 6.0;
    let sf = s as f32 / 255.0;
    let vf = v as f32 / 255.0;
    let i = hf.floor() as i32;
    let f = hf - i as f32;
    let p = vf * (1.0 - sf);
    let q = vf * (1.0 - f * sf);
    let t = vf * (1.0 - (1.0 - f) * sf);
    let (r, g, b) = match i.rem_euclid(6) {
        0 => (vf, t, p),
        1 => (q, vf, p),
        2 => (p, vf, t),
        3 => (p, q, vf),
        4 => (t, p, vf),
        _ => (vf, p, q),
    };
    [
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    ]
}

pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;

    let h_deg = if delta <= 1e-6 {
        0.0
    } else if (max - rf).abs() <= 1e-6 {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() <= 1e-6 {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };
    let s = if max <= 1e-6 { 0.0 } else { delta / max };

    let h_u8 = ((h_deg / 360.0) * 255.0).round().clamp(0.0, 255.0) as u8;
    let s_u8 = (s * 255.0).round().clamp(0.0, 255.0) as u8;
    let v_u8 = (max * 255.0).round().clamp(0.0, 255.0) as u8;
    (h_u8, s_u8, v_u8)
}
