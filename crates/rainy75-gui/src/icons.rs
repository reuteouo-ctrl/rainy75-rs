//! Open-source Lucide icon font helpers (embedded via `lucide_icons::LUCIDE_FONT_BYTES`).

use iced::widget::text;
use iced::{Color, Font};
pub use lucide_icons::{Icon, LUCIDE_FONT_BYTES};

pub const LUCIDE_FONT: Font = Font::with_name("lucide");

pub fn icon<'a>(ic: Icon, size: f32) -> text::Text<'a> {
    text(char::from(ic).to_string())
        .font(LUCIDE_FONT)
        .size(size)
}

pub fn icon_colored<'a>(ic: Icon, size: f32, color: Color) -> text::Text<'a> {
    text(char::from(ic).to_string())
        .font(LUCIDE_FONT)
        .size(size)
        .color(color)
}

pub fn battery_icon(percent: u8, charging: bool) -> Icon {
    if charging {
        Icon::BatteryCharging
    } else if percent >= 75 {
        Icon::BatteryFull
    } else if percent >= 30 {
        Icon::BatteryMedium
    } else {
        Icon::BatteryLow
    }
}
