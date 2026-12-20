use std::collections::BTreeSet;

use iced::alignment::{Horizontal, Vertical};
use iced::mouse;
use iced::widget::canvas::{
    self, event::Status as CanvasStatus, Canvas, Frame, Geometry, Path, Stroke, Text,
};
use iced::{Color, Element, Font, Length, Point, Rectangle, Renderer, Size, Theme};
use rainy75_core::{
    default_keycode, is_firmware_reserved, keycode_short_label, AdvancedKeyRecord, DeviceSnapshot,
    BOARD_UNITS_H, BOARD_UNITS_W, RAINY75_KEYS,
};

use crate::state::Message;
use crate::theme::palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardVisualMode {
    Keymap,
    PerKeyRgb,
    LivePreview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardSelectionMode {
    SingleKey,
    MultiKey,
}

pub struct KeyboardCanvas<'a> {
    pub snapshot: &'a DeviceSnapshot,
    pub layer: u8,
    pub selected_key: usize,
    pub multi_selection: &'a BTreeSet<usize>,
    pub mode: KeyboardVisualMode,
    pub selection_mode: KeyboardSelectionMode,
    pub realtime_leds: Option<&'a [[u8; 3]]>,
    pub dark_mode: bool,
}

#[derive(Default)]
pub struct KeyboardCanvasState {
    hovered_key: Option<usize>,
}

fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let r = r.min(w * 0.5).min(h * 0.5);
    Path::new(|b| {
        b.move_to(Point::new(x + r, y));
        b.line_to(Point::new(x + w - r, y));
        b.quadratic_curve_to(Point::new(x + w, y), Point::new(x + w, y + r));
        b.line_to(Point::new(x + w, y + h - r));
        b.quadratic_curve_to(Point::new(x + w, y + h), Point::new(x + w - r, y + h));
        b.line_to(Point::new(x + r, y + h));
        b.quadratic_curve_to(Point::new(x, y + h), Point::new(x, y + h - r));
        b.line_to(Point::new(x, y + r));
        b.quadratic_curve_to(Point::new(x, y), Point::new(x + r, y));
        b.close();
    })
}

fn board_metrics(bounds: Size) -> (f32, f32, f32) {
    let pad = 14.0;
    let avail_w = (bounds.width - pad * 2.0).max(160.0);
    let avail_h = (bounds.height - pad * 2.0).max(80.0);
    let unit = (avail_w / BOARD_UNITS_W).min(avail_h / BOARD_UNITS_H);
    let total_w = unit * BOARD_UNITS_W;
    let total_h = unit * BOARD_UNITS_H;
    let ox = (bounds.width - total_w) * 0.5;
    let oy = (bounds.height - total_h) * 0.5;
    (ox, oy, unit)
}

fn hit_test_key(bounds: Rectangle, pos: Point) -> Option<usize> {
    let (ox, oy, unit) = board_metrics(bounds.size());
    let gap = (unit * 0.08).clamp(2.0, 5.0);
    for k in &RAINY75_KEYS {
        let x = ox + k.x * unit + gap * 0.5;
        let y = oy + k.y * unit + gap * 0.5;
        let w = k.w * unit - gap;
        let h = k.h * unit - gap;
        if pos.x >= x && pos.x <= x + w && pos.y >= y && pos.y <= y + h {
            return Some(k.index as usize);
        }
    }
    None
}

impl<'a> canvas::Program<Message> for KeyboardCanvas<'a> {
    type State = KeyboardCanvasState;

    fn update(
        &self,
        state: &mut Self::State,
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (CanvasStatus, Option<Message>) {
        match event {
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let hovered = cursor
                    .position_in(bounds)
                    .and_then(|p| hit_test_key(bounds, p));
                if hovered != state.hovered_key {
                    state.hovered_key = hovered;
                    return (CanvasStatus::Captured, None);
                }
                (CanvasStatus::Ignored, None)
            }
            canvas::Event::Mouse(mouse::Event::CursorLeft) => {
                if state.hovered_key.take().is_some() {
                    return (CanvasStatus::Captured, None);
                }
                (CanvasStatus::Ignored, None)
            }
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(pos) = cursor.position_in(bounds) {
                    if let Some(idx) = hit_test_key(bounds, pos) {
                        let msg = match self.selection_mode {
                            KeyboardSelectionMode::MultiKey => Message::PerKeyToggleSelect(idx),
                            KeyboardSelectionMode::SingleKey => Message::SelectKey(idx),
                        };
                        return (CanvasStatus::Captured, Some(msg));
                    }
                }
                (CanvasStatus::Ignored, None)
            }
            _ => (CanvasStatus::Ignored, None),
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let p = palette(self.dark_mode);
        let mut frame = Frame::new(renderer, bounds.size());
        let (ox, oy, unit) = board_metrics(bounds.size());
        let gap = (unit * 0.08).clamp(2.0, 5.0);

        // Outer CNC aluminum chassis frame
        let pad_frame = 10.0;
        let chassis = rounded_rect(
            ox - pad_frame,
            oy - pad_frame,
            BOARD_UNITS_W * unit + pad_frame * 2.0,
            BOARD_UNITS_H * unit + pad_frame * 2.0,
            14.0,
        );
        frame.fill(
            &chassis,
            if self.dark_mode {
                Color::from_rgb(0.085, 0.098, 0.130)
            } else {
                Color::from_rgb(0.878, 0.898, 0.929)
            },
        );
        frame.stroke(
            &chassis,
            Stroke::default().with_color(p.border).with_width(1.5),
        );

        let fw_rev = self.snapshot.firmware.main_revision();
        let layer_codes = self
            .snapshot
            .keymap
            .get(self.layer as usize)
            .map(|v| v.as_slice())
            .unwrap_or(&[]);

        let font = Font::with_name("Microsoft YaHei UI");

        for k in &RAINY75_KEYS {
            let idx = k.index as usize;
            let led = k.led_index as usize;
            let x = ox + k.x * unit + gap * 0.5;
            let y = oy + k.y * unit + gap * 0.5;
            let w = k.w * unit - gap;
            let h = k.h * unit - gap;

            let is_selected = match self.selection_mode {
                KeyboardSelectionMode::MultiKey => self.multi_selection.contains(&idx),
                KeyboardSelectionMode::SingleKey => self.selected_key == idx,
            };
            let is_hovered = state.hovered_key == Some(idx);
            let reserved = is_firmware_reserved(self.layer, idx, fw_rev);
            let current_code = layer_codes.get(idx).copied().unwrap_or(1000);
            let def_code = default_keycode(self.layer, idx, self.snapshot.system.mac_mode);
            let is_modified = current_code != def_code;

            let has_adv = self
                .snapshot
                .advanced_keys
                .iter()
                .skip(1)
                .any(|r| match *r {
                    AdvancedKeyRecord::ModTap { layer, key1, .. }
                    | AdvancedKeyRecord::ToggleHold { layer, key1, .. }
                    | AdvancedKeyRecord::KeyOverride { layer, key1, .. } => {
                        layer == self.layer && key1 as usize == idx
                    }
                    AdvancedKeyRecord::Socd {
                        layer, key1, key2, ..
                    } => layer == self.layer && (key1 as usize == idx || key2 as usize == idx),
                    AdvancedKeyRecord::Disabled => false,
                });

            // Determine LED color if showing lighting
            let led_rgb: Option<[u8; 3]> = match self.mode {
                KeyboardVisualMode::LivePreview => self
                    .realtime_leds
                    .and_then(|arr| arr.get(led).copied())
                    .or_else(|| {
                        if self
                            .snapshot
                            .key_static_flags
                            .get(led)
                            .copied()
                            .unwrap_or(false)
                        {
                            self.snapshot.key_custom_rgb.get(led).copied()
                        } else {
                            None
                        }
                    }),
                KeyboardVisualMode::PerKeyRgb => {
                    if self
                        .snapshot
                        .key_static_flags
                        .get(led)
                        .copied()
                        .unwrap_or(false)
                    {
                        self.snapshot.key_custom_rgb.get(led).copied()
                    } else {
                        None
                    }
                }
                KeyboardVisualMode::Keymap => None,
            };

            let key_path = rounded_rect(x, y, w, h, 7.0);

            let fill_color = if let Some([r, g, b]) = led_rgb {
                Color::from_rgba(
                    r as f32 / 255.0,
                    g as f32 / 255.0,
                    b as f32 / 255.0,
                    if self.dark_mode { 0.34 } else { 0.45 },
                )
            } else if is_selected {
                p.accent_soft
            } else if is_hovered {
                p.bg_elevated
            } else if is_modified && self.mode == KeyboardVisualMode::Keymap {
                Color::from_rgba(p.accent.r, p.accent.g, p.accent.b, 0.11)
            } else {
                p.keycap_bg
            };

            let border_color = if is_selected {
                p.accent
            } else if let Some([r, g, b]) = led_rgb {
                Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
            } else if is_hovered {
                p.accent
            } else if reserved && self.mode == KeyboardVisualMode::Keymap {
                Color::from_rgba(p.warning.r, p.warning.g, p.warning.b, 0.55)
            } else {
                p.keycap_border
            };

            frame.fill(&key_path, fill_color);
            frame.stroke(
                &key_path,
                Stroke::default()
                    .with_color(border_color)
                    .with_width(if is_selected { 2.2 } else { 1.1 }),
            );

            // Top-left physical legend (small muted) when remapped
            let mapped_label = keycode_short_label(current_code);
            let show_sub =
                self.mode == KeyboardVisualMode::Keymap && mapped_label != k.legend && unit >= 42.0;

            if show_sub {
                frame.fill_text(Text {
                    content: k.legend.to_string(),
                    position: Point::new(x + 5.0, y + 4.0),
                    color: p.text_muted,
                    size: (unit * 0.17).clamp(8.0, 10.0).into(),
                    font,
                    horizontal_alignment: Horizontal::Left,
                    vertical_alignment: Vertical::Top,
                    ..Text::default()
                });
            }

            let center_text = if self.mode == KeyboardVisualMode::Keymap {
                mapped_label
            } else {
                k.legend.to_string()
            };
            let font_sz = if center_text.chars().count() >= 5 {
                (unit * 0.21).clamp(9.0, 12.0)
            } else {
                (unit * 0.25).clamp(10.0, 14.0)
            };

            frame.fill_text(Text {
                content: center_text,
                position: Point::new(x + w * 0.5, y + h * (if show_sub { 0.60 } else { 0.50 })),
                color: if is_selected { p.accent } else { p.keycap_text },
                size: font_sz.into(),
                font,
                horizontal_alignment: Horizontal::Center,
                vertical_alignment: Vertical::Center,
                ..Text::default()
            });

            // Status dots: advanced key (green) / reserved (amber)
            if has_adv && self.mode == KeyboardVisualMode::Keymap {
                let dot = Path::circle(Point::new(x + w - 6.0, y + 6.0), 3.0);
                frame.fill(&dot, p.success);
            } else if reserved && self.mode == KeyboardVisualMode::Keymap {
                let dot = Path::circle(Point::new(x + w - 6.0, y + 6.0), 2.5);
                frame.fill(&dot, p.warning);
            }
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.hovered_key.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn view_keyboard<'a>(
    snapshot: &'a DeviceSnapshot,
    layer: u8,
    selected_key: usize,
    multi_selection: &'a BTreeSet<usize>,
    mode: KeyboardVisualMode,
    selection_mode: KeyboardSelectionMode,
    realtime_leds: Option<&'a [[u8; 3]]>,
    dark_mode: bool,
) -> Element<'a, Message> {
    Canvas::new(KeyboardCanvas {
        snapshot,
        layer,
        selected_key,
        multi_selection,
        mode,
        selection_mode,
        realtime_leds,
        dark_mode,
    })
    .width(Length::Fill)
    .height(Length::Fixed(315.0))
    .into()
}
