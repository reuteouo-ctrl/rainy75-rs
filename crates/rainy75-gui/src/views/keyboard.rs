use std::collections::BTreeSet;

use iced::alignment::{Horizontal, Vertical};
use iced::mouse;
use iced::widget::canvas::{
    self, event::Status as CanvasStatus, gradient, Canvas, Frame, Geometry, Path, Stroke, Text,
};
use iced::{Color, Element, Font, Length, Point, Rectangle, Renderer, Size, Theme};
use rainy75_core::{
    default_keycode, is_firmware_reserved, keycode_short_label, AdvancedKeyRecord, DeviceSnapshot,
    BOARD_UNITS_H, BOARD_UNITS_W, KEY_COUNT_PHYSICAL, RAINY75_KEYS,
};

use crate::state::Message;
use crate::theme::palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardVisualMode {
    Keymap,
    PerKeyRgb,
    LivePreview,
    PickKeys,
    KeyTester,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardSelectionMode {
    SingleKey,
    MultiKey,
    AdvPick,
    MacroBindPick,
    DebounceKeyPick,
    ReadOnly,
}

pub struct KeyboardCanvas<'a> {
    pub cache: &'a canvas::Cache,
    pub snapshot: Option<&'a DeviceSnapshot>,
    pub layer: u8,
    pub selected_key: usize,
    pub secondary_key: Option<usize>,
    pub multi_selection: &'a BTreeSet<usize>,
    pub mode: KeyboardVisualMode,
    pub selection_mode: KeyboardSelectionMode,
    pub realtime_leds: Option<&'a [[u8; 3]]>,
    pub tester_held: Option<&'a BTreeSet<usize>>,
    pub tester_tested: Option<&'a BTreeSet<usize>>,
    pub tester_counts: Option<&'a [u32; KEY_COUNT_PHYSICAL]>,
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
    let pad = 12.0;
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
        if self.selection_mode == KeyboardSelectionMode::ReadOnly {
            if state.hovered_key.take().is_some() {
                return (CanvasStatus::Captured, None);
            }
            return (CanvasStatus::Ignored, None);
        }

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
                            KeyboardSelectionMode::AdvPick => Message::AdvCanvasKeyClicked(idx),
                            KeyboardSelectionMode::MacroBindPick => {
                                Message::MacroBindCanvasKeyClicked(idx)
                            }
                            KeyboardSelectionMode::DebounceKeyPick => {
                                Message::DebounceSelectKey(idx)
                            }
                            KeyboardSelectionMode::ReadOnly => {
                                return (CanvasStatus::Ignored, None)
                            }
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
        let (ox, oy, unit) = board_metrics(bounds.size());
        let gap = (unit * 0.08).clamp(2.0, 5.0);

        // Cached static 81-key board geometry — rebuilt only when `keyboard_cache.clear()` is called.
        let base_geo = self.cache.draw(renderer, bounds.size(), |frame| {
            // Outer CNC aluminum chassis frame
            let pad_frame = 9.0;
            let chassis = rounded_rect(
                ox - pad_frame,
                oy - pad_frame,
                BOARD_UNITS_W * unit + pad_frame * 2.0,
                BOARD_UNITS_H * unit + pad_frame * 2.0,
                14.0,
            );
            frame.fill(&chassis, p.tray_bg);
            frame.stroke(
                &chassis,
                Stroke::default().with_color(p.tray_border).with_width(1.5),
            );

            let fw_rev = self
                .snapshot
                .map(|s| s.firmware.main_revision())
                .unwrap_or(89);
            let mac_mode = self.snapshot.map(|s| s.system.mac_mode).unwrap_or(false);
            let layer_codes = self
                .snapshot
                .and_then(|s| s.keymap.get(self.layer as usize))
                .map(|v| v.as_slice())
                .unwrap_or(&[]);

            let font = Font::with_name("Microsoft YaHei UI");
            let secondary_accent = Color::from_rgb8(244, 114, 182); // Rose-pink for SOCD Key 2

            for k in &RAINY75_KEYS {
                let idx = k.index as usize;
                let led = k.led_index as usize;
                let x = ox + k.x * unit + gap * 0.5;
                let y = oy + k.y * unit + gap * 0.5;
                let w = k.w * unit - gap;
                let h = k.h * unit - gap;

                let is_selected = match self.selection_mode {
                    KeyboardSelectionMode::MultiKey => self.multi_selection.contains(&idx),
                    KeyboardSelectionMode::ReadOnly => false,
                    _ => self.selected_key == idx,
                };
                let is_secondary = self.secondary_key == Some(idx);

                let reserved = self.mode == KeyboardVisualMode::Keymap
                    && is_firmware_reserved(self.layer, idx, fw_rev);
                let current_code = layer_codes.get(idx).copied().unwrap_or(1000);
                let def_code = default_keycode(self.layer, idx, mac_mode);
                let is_modified = self.snapshot.is_some() && current_code != def_code;

                let has_adv = self.mode == KeyboardVisualMode::Keymap
                    && self
                        .snapshot
                        .map(|snap| {
                            snap.advanced_keys.iter().skip(1).any(|r| match *r {
                                AdvancedKeyRecord::ModTap { layer, key1, .. }
                                | AdvancedKeyRecord::ToggleHold { layer, key1, .. }
                                | AdvancedKeyRecord::KeyOverride { layer, key1, .. } => {
                                    layer == self.layer && key1 as usize == idx
                                }
                                AdvancedKeyRecord::Socd {
                                    layer, key1, key2, ..
                                } => {
                                    layer == self.layer
                                        && (key1 as usize == idx || key2 as usize == idx)
                                }
                                AdvancedKeyRecord::Disabled => false,
                            })
                        })
                        .unwrap_or(false);

                // Determine LED color if showing lighting
                let led_rgb: Option<[u8; 3]> = match self.mode {
                    KeyboardVisualMode::LivePreview => self
                        .realtime_leds
                        .and_then(|arr| arr.get(led).copied())
                        .or_else(|| {
                            self.snapshot.and_then(|snap| {
                                if snap.key_static_flags.get(led).copied().unwrap_or(false) {
                                    snap.key_custom_rgb.get(led).copied()
                                } else {
                                    None
                                }
                            })
                        }),
                    KeyboardVisualMode::PerKeyRgb => self.snapshot.and_then(|snap| {
                        if snap.key_static_flags.get(led).copied().unwrap_or(false) {
                            snap.key_custom_rgb.get(led).copied()
                        } else {
                            None
                        }
                    }),
                    _ => None,
                };

                let is_held = self.mode == KeyboardVisualMode::KeyTester
                    && self.tester_held.is_some_and(|s| s.contains(&idx));
                let is_tested = self.mode == KeyboardVisualMode::KeyTester
                    && self.tester_tested.is_some_and(|s| s.contains(&idx));

                let lift = (unit * 0.055).clamp(1.5, 3.0);
                let base = rounded_rect(x, y, w, h, 7.0);
                let face = rounded_rect(x + 0.7, y + 0.5, w - 1.4, h - lift, 6.0);
                let lit = led_rgb.is_some_and(|rgb| rgb != [0, 0, 0]);
                let highlight = is_selected || is_secondary || is_held;
                let tint = if self.mode == KeyboardVisualMode::KeyTester {
                    if is_held {
                        Color::from_rgba(p.accent.r, p.accent.g, p.accent.b, 0.42)
                    } else if is_tested {
                        Color::from_rgba(p.success.r, p.success.g, p.success.b, 0.22)
                    } else {
                        Color::TRANSPARENT
                    }
                } else if let Some([r, g, b]) = led_rgb.filter(|_| lit) {
                    Color::from_rgba8(r, g, b, if self.dark_mode { 0.29 } else { 0.25 })
                } else if is_selected {
                    Color {
                        a: 0.70,
                        ..p.keycap_selected
                    }
                } else if is_secondary {
                    Color::from_rgba(
                        secondary_accent.r,
                        secondary_accent.g,
                        secondary_accent.b,
                        0.22,
                    )
                } else if is_modified && self.mode == KeyboardVisualMode::Keymap {
                    Color::from_rgba(p.accent.r, p.accent.g, p.accent.b, 0.11)
                } else {
                    Color::TRANSPARENT
                };

                let border_color = if self.mode == KeyboardVisualMode::KeyTester {
                    if is_held {
                        p.accent
                    } else if is_tested {
                        p.success
                    } else {
                        p.keycap_border
                    }
                } else if is_selected {
                    p.accent
                } else if is_secondary {
                    secondary_accent
                } else if let Some([r, g, b]) = led_rgb.filter(|_| lit) {
                    Color::from_rgb8(r, g, b)
                } else if reserved {
                    Color::from_rgba(p.warning.r, p.warning.g, p.warning.b, 0.55)
                } else {
                    p.keycap_border
                };

                if highlight || lit {
                    for (width, alpha) in [(gap + 2.0, 0.09), (gap, 0.22)] {
                        frame.stroke(
                            &base,
                            Stroke::default()
                                .with_color(Color {
                                    a: alpha,
                                    ..border_color
                                })
                                .with_width(width),
                        );
                    }
                }
                frame.fill(&base, p.keycap_base);
                frame.fill(
                    &face,
                    gradient::Linear::new(Point::new(x, y), Point::new(x, y + h - lift))
                        .add_stop(0.0, p.keycap_top_hi)
                        .add_stop(1.0, p.keycap_top),
                );
                if tint.a > 0.0 {
                    frame.fill(&face, tint);
                }
                frame.stroke(
                    &Path::line(
                        Point::new(x + 6.0, y + 1.4),
                        Point::new(x + w - 6.0, y + 1.4),
                    ),
                    Stroke::default()
                        .with_color(p.keycap_highlight)
                        .with_width(1.0),
                );
                frame.stroke(
                    &base,
                    Stroke::default()
                        .with_color(border_color)
                        .with_width(if highlight { 1.7 } else { 0.9 }),
                );

                // Top-left physical legend (small muted) when remapped
                let mapped_label = keycode_short_label(current_code);
                let show_sub = self.mode == KeyboardVisualMode::Keymap
                    && self.snapshot.is_some()
                    && mapped_label != k.legend
                    && unit >= 42.0;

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

                // KeyTester press count badge
                if self.mode == KeyboardVisualMode::KeyTester && unit >= 36.0 {
                    if let Some(cnt) = self.tester_counts.and_then(|c| c.get(idx)).copied() {
                        if cnt > 0 {
                            frame.fill_text(Text {
                                content: cnt.to_string(),
                                position: Point::new(x + w - 4.0, y + 3.0),
                                color: if is_held { p.accent } else { p.success },
                                size: (unit * 0.17).clamp(8.0, 10.0).into(),
                                font,
                                horizontal_alignment: Horizontal::Right,
                                vertical_alignment: Vertical::Top,
                                ..Text::default()
                            });
                        }
                    }
                }

                // PickKeys role tag (K1 / K2) when compact/SOCD
                if self.mode == KeyboardVisualMode::PickKeys && unit >= 32.0 {
                    if is_selected {
                        frame.fill_text(Text {
                            content: "K1".to_string(),
                            position: Point::new(x + w - 4.0, y + 2.0),
                            color: p.accent,
                            size: 8.5.into(),
                            font,
                            horizontal_alignment: Horizontal::Right,
                            vertical_alignment: Vertical::Top,
                            ..Text::default()
                        });
                    } else if is_secondary {
                        frame.fill_text(Text {
                            content: "K2".to_string(),
                            position: Point::new(x + w - 4.0, y + 2.0),
                            color: secondary_accent,
                            size: 8.5.into(),
                            font,
                            horizontal_alignment: Horizontal::Right,
                            vertical_alignment: Vertical::Top,
                            ..Text::default()
                        });
                    }
                }

                let center_text =
                    if self.mode == KeyboardVisualMode::Keymap && self.snapshot.is_some() {
                        mapped_label
                    } else {
                        k.legend.to_string()
                    };
                let font_sz = if center_text.chars().count() >= 5 {
                    (unit * 0.21).clamp(8.5, 12.0)
                } else {
                    (unit * 0.25).clamp(9.5, 14.0)
                };

                let text_col = if is_held || is_selected {
                    p.accent
                } else if is_secondary {
                    secondary_accent
                } else {
                    p.keycap_text
                };

                frame.fill_text(Text {
                    content: center_text,
                    position: Point::new(x + w * 0.5, y + h * (if show_sub { 0.60 } else { 0.52 })),
                    color: text_col,
                    size: font_sz.into(),
                    font,
                    horizontal_alignment: Horizontal::Center,
                    vertical_alignment: Vertical::Center,
                    ..Text::default()
                });

                // Status dots: advanced key (green) / reserved (amber)
                if has_adv {
                    let dot = Path::circle(Point::new(x + w - 6.0, y + 6.0), 3.0);
                    frame.fill(&dot, p.success);
                } else if reserved {
                    let dot = Path::circle(Point::new(x + w - 6.0, y + 6.0), 2.5);
                    frame.fill(&dot, p.warning);
                }
            }
        });

        // Lightweight uncached hover ring (draws only 1 key, leaving base_geo cached!).
        if let Some(hidx) = state.hovered_key {
            if let Some(k) = RAINY75_KEYS.get(hidx) {
                let mut overlay = Frame::new(renderer, bounds.size());
                let x = ox + k.x * unit + gap * 0.5;
                let y = oy + k.y * unit + gap * 0.5;
                let w = k.w * unit - gap;
                let h = k.h * unit - gap;
                let key_path = rounded_rect(x, y, w, h, 7.0);
                overlay.fill(
                    &key_path,
                    Color::from_rgba(p.accent.r, p.accent.g, p.accent.b, 0.12),
                );
                overlay.stroke(
                    &key_path,
                    Stroke::default().with_color(p.accent).with_width(1.8),
                );
                return vec![base_geo, overlay.into_geometry()];
            }
        }

        vec![base_geo]
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if self.selection_mode != KeyboardSelectionMode::ReadOnly && state.hovered_key.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

pub struct KeyboardViewProps<'a> {
    pub cache: &'a canvas::Cache,
    pub snapshot: Option<&'a DeviceSnapshot>,
    pub layer: u8,
    pub selected_key: usize,
    pub secondary_key: Option<usize>,
    pub multi_selection: &'a BTreeSet<usize>,
    pub mode: KeyboardVisualMode,
    pub selection_mode: KeyboardSelectionMode,
    pub realtime_leds: Option<&'a [[u8; 3]]>,
    pub tester_held: Option<&'a BTreeSet<usize>>,
    pub tester_tested: Option<&'a BTreeSet<usize>>,
    pub tester_counts: Option<&'a [u32; KEY_COUNT_PHYSICAL]>,
    pub dark_mode: bool,
    pub height: f32,
}

pub fn view_keyboard<'a>(props: KeyboardViewProps<'a>) -> Element<'a, Message> {
    Canvas::new(KeyboardCanvas {
        cache: props.cache,
        snapshot: props.snapshot,
        layer: props.layer,
        selected_key: props.selected_key,
        secondary_key: props.secondary_key,
        multi_selection: props.multi_selection,
        mode: props.mode,
        selection_mode: props.selection_mode,
        realtime_leds: props.realtime_leds,
        tester_held: props.tester_held,
        tester_tested: props.tester_tested,
        tester_counts: props.tester_counts,
        dark_mode: props.dark_mode,
    })
    .width(Length::Fill)
    .height(Length::Fixed(props.height))
    .into()
}
