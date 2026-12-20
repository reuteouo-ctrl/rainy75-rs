use iced::border::Radius;
use iced::widget::{button, container};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub bg_canvas: Color,
    pub bg_sidebar: Color,
    pub bg_card: Color,
    pub bg_elevated: Color,
    pub border: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub keycap_bg: Color,
    pub keycap_border: Color,
    pub keycap_text: Color,
}

pub const DARK_PALETTE: Palette = Palette {
    bg_canvas: Color::from_rgb(0.059, 0.067, 0.090),
    bg_sidebar: Color::from_rgb(0.078, 0.090, 0.122),
    bg_card: Color::from_rgb(0.102, 0.118, 0.157),
    bg_elevated: Color::from_rgb(0.145, 0.165, 0.220),
    border: Color::from_rgb(0.200, 0.227, 0.298),
    text_primary: Color::from_rgb(0.933, 0.949, 0.976),
    text_muted: Color::from_rgb(0.580, 0.635, 0.722),
    accent: Color::from_rgb(0.220, 0.741, 0.973),
    accent_soft: Color::from_rgba(0.220, 0.741, 0.973, 0.18),
    success: Color::from_rgb(0.063, 0.725, 0.506),
    warning: Color::from_rgb(0.961, 0.620, 0.043),
    danger: Color::from_rgb(0.937, 0.267, 0.267),
    keycap_bg: Color::from_rgb(0.133, 0.153, 0.204),
    keycap_border: Color::from_rgb(0.243, 0.278, 0.365),
    keycap_text: Color::from_rgb(0.910, 0.933, 0.969),
};

pub const LIGHT_PALETTE: Palette = Palette {
    bg_canvas: Color::from_rgb(0.953, 0.961, 0.976),
    bg_sidebar: Color::from_rgb(1.0, 1.0, 1.0),
    bg_card: Color::from_rgb(1.0, 1.0, 1.0),
    bg_elevated: Color::from_rgb(0.922, 0.937, 0.961),
    border: Color::from_rgb(0.835, 0.863, 0.902),
    text_primary: Color::from_rgb(0.098, 0.122, 0.169),
    text_muted: Color::from_rgb(0.392, 0.455, 0.545),
    accent: Color::from_rgb(0.008, 0.518, 0.780),
    accent_soft: Color::from_rgba(0.008, 0.518, 0.780, 0.14),
    success: Color::from_rgb(0.020, 0.588, 0.412),
    warning: Color::from_rgb(0.851, 0.467, 0.024),
    danger: Color::from_rgb(0.863, 0.149, 0.149),
    keycap_bg: Color::from_rgb(0.965, 0.973, 0.984),
    keycap_border: Color::from_rgb(0.776, 0.812, 0.867),
    keycap_text: Color::from_rgb(0.118, 0.145, 0.200),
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
    Theme::custom(
        if dark {
            "Rainy75 Dark".to_string()
        } else {
            "Rainy75 Light".to_string()
        },
        iced::theme::Palette {
            background: p.bg_canvas,
            text: p.text_primary,
            primary: p.accent,
            success: p.success,
            danger: p.danger,
        },
    )
}

pub fn card_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_card)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: Radius::from(12.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if dark { 0.24 } else { 0.06 }),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 10.0,
        },
    }
}

pub fn sidebar_style(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.bg_sidebar)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: Radius::from(0.0),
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

pub fn nav_button_style(
    dark: bool,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_theme, status| {
        let bg = if active {
            p.accent_soft
        } else if matches!(status, button::Status::Hovered) {
            p.bg_elevated
        } else {
            Color::TRANSPARENT
        };
        let border_color = if active { p.accent } else { Color::TRANSPARENT };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active { p.accent } else { p.text_primary },
            border: Border {
                color: border_color,
                width: if active { 1.0 } else { 0.0 },
                radius: Radius::from(8.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn chip_button_style(
    dark: bool,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_theme, status| {
        let bg = if active {
            p.accent
        } else if matches!(status, button::Status::Hovered) {
            p.bg_elevated
        } else {
            p.bg_card
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active {
                Color::from_rgb(0.03, 0.05, 0.08)
            } else {
                p.text_primary
            },
            border: Border {
                color: if active { p.accent } else { p.border },
                width: 1.0,
                radius: Radius::from(8.0),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn danger_button_style(dark: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_theme, status| {
        let bg = if matches!(status, button::Status::Hovered) {
            Color::from_rgba(p.danger.r, p.danger.g, p.danger.b, 0.28)
        } else {
            Color::from_rgba(p.danger.r, p.danger.g, p.danger.b, 0.16)
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.danger,
            border: Border {
                color: p.danger,
                width: 1.0,
                radius: Radius::from(8.0),
            },
            shadow: Shadow::default(),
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
