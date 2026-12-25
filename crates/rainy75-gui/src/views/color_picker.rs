//! Interactive 2D HSV Color Spectrum + Rainbow Hue Capsule Bar (WOBHub RainyRT style).
//! Caches the spectrum independently of the drag markers.

use std::cell::Cell;

use iced::mouse;
use iced::widget::canvas::{
    self, event::Status as CanvasStatus, gradient, Canvas, Frame, Geometry, Path, Stroke,
};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use crate::state::Message;
use crate::theme::{hsv_to_rgb, palette};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorPickerTarget {
    /// Main backlight HSV (`v` clamped to Rainy75 hardware max `240`).
    Backlight,
    /// Per-key static RGB paint brush (`v` full `0..=255`).
    PerKeyBrush,
}

struct HsvColorPicker {
    hue: u8,
    saturation: u8,
    value: u8,
    target: ColorPickerTarget,
    dark_mode: bool,
}

#[derive(Default)]
struct HsvPickerState {
    dragging: Option<DragZone>,
    spectrum: canvas::Cache,
    spectrum_key: Cell<Option<(u8, ColorPickerTarget, bool)>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragZone {
    SatVal,
    Hue,
}

const HUE_BAR_HEIGHT: f32 = 14.0;
const GAP_SV_HUE: f32 = 16.0;
const PAD: f32 = 12.0;

fn picker_rects(size: Size) -> (Rectangle, Rectangle) {
    let w = (size.width - PAD * 2.0).max(1.0);
    let hue_y = (size.height - PAD - HUE_BAR_HEIGHT).max(PAD + GAP_SV_HUE + 1.0);
    let sv_h = hue_y - GAP_SV_HUE - PAD;
    let sv_rect = Rectangle {
        x: PAD,
        y: PAD,
        width: w,
        height: sv_h,
    };
    let hue_rect = Rectangle {
        x: PAD,
        y: hue_y,
        width: w,
        height: HUE_BAR_HEIGHT,
    };
    (sv_rect, hue_rect)
}

fn rounded_rect_path(r: Rectangle, radius: f32) -> Path {
    let rad = radius.min(r.width * 0.5).min(r.height * 0.5);
    let x = r.x;
    let y = r.y;
    let w = r.width;
    let h = r.height;
    Path::new(|b| {
        b.move_to(Point::new(x + rad, y));
        b.line_to(Point::new(x + w - rad, y));
        b.quadratic_curve_to(Point::new(x + w, y), Point::new(x + w, y + rad));
        b.line_to(Point::new(x + w, y + h - rad));
        b.quadratic_curve_to(Point::new(x + w, y + h), Point::new(x + w - rad, y + h));
        b.line_to(Point::new(x + rad, y + h));
        b.quadratic_curve_to(Point::new(x, y + h), Point::new(x, y + h - rad));
        b.line_to(Point::new(x, y + rad));
        b.quadratic_curve_to(Point::new(x, y), Point::new(x + rad, y));
        b.close();
    })
}

impl HsvColorPicker {
    fn max_value(&self) -> u8 {
        match self.target {
            ColorPickerTarget::Backlight => 240,
            ColorPickerTarget::PerKeyBrush => 255,
        }
    }

    fn emit_from_pos(&self, zone: DragZone, pos: Point, size: Size) -> Message {
        let (sv_rect, hue_rect) = picker_rects(size);
        let (h, s, v) = match zone {
            DragZone::SatVal => {
                let nx = ((pos.x - sv_rect.x) / sv_rect.width).clamp(0.0, 1.0);
                let ny = ((pos.y - sv_rect.y) / sv_rect.height).clamp(0.0, 1.0);
                let new_s = (nx * 255.0).round() as u8;
                let new_v = ((1.0 - ny) * f32::from(self.max_value())).round() as u8;
                (self.hue, new_s, new_v)
            }
            DragZone::Hue => {
                let nx = ((pos.x - hue_rect.x) / hue_rect.width).clamp(0.0, 1.0);
                let new_h = (nx * 255.0).round() as u8;
                (new_h, self.saturation, self.value)
            }
        };
        match self.target {
            ColorPickerTarget::Backlight => Message::LightingPickHsv { h, s, v },
            ColorPickerTarget::PerKeyBrush => Message::PerKeyPickHsv { h, s, v },
        }
    }
}

impl canvas::Program<Message> for HsvColorPicker {
    type State = HsvPickerState;

    fn update(
        &self,
        state: &mut Self::State,
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (CanvasStatus, Option<Message>) {
        let (sv_rect, hue_rect) = picker_rects(bounds.size());
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(pos) = cursor.position_in(bounds) {
                    let hue_hit = Rectangle {
                        y: hue_rect.y - 6.0,
                        height: hue_rect.height + 12.0,
                        ..hue_rect
                    };
                    if sv_rect.contains(pos) {
                        state.dragging = Some(DragZone::SatVal);
                        return (
                            CanvasStatus::Captured,
                            Some(self.emit_from_pos(DragZone::SatVal, pos, bounds.size())),
                        );
                    } else if hue_hit.contains(pos) {
                        state.dragging = Some(DragZone::Hue);
                        return (
                            CanvasStatus::Captured,
                            Some(self.emit_from_pos(DragZone::Hue, pos, bounds.size())),
                        );
                    }
                }
                (CanvasStatus::Ignored, None)
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some(zone) = state.dragging {
                    let local = Point::new(position.x - bounds.x, position.y - bounds.y);
                    return (
                        CanvasStatus::Captured,
                        Some(self.emit_from_pos(zone, local, bounds.size())),
                    );
                }
                (CanvasStatus::Ignored, None)
            }
            canvas::Event::Mouse(
                mouse::Event::ButtonReleased(mouse::Button::Left) | mouse::Event::CursorLeft,
            ) => {
                if state.dragging.take().is_some() {
                    return (CanvasStatus::Captured, None);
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
        let (sv_rect, hue_rect) = picker_rects(bounds.size());
        let max_v = self.max_value();
        let spectrum_key = Some((self.hue, self.target, self.dark_mode));
        if state.spectrum_key.replace(spectrum_key) != spectrum_key {
            state.spectrum.clear();
        }

        // Cached static background: 2D SxV square + 7-stop Rainbow Hue bar.
        let bg_geo = state.spectrum.draw(renderer, bounds.size(), |frame| {
            let [hr, hg, hb] = hsv_to_rgb(self.hue, 255, max_v);
            let pure_hue = Color::from_rgb8(hr, hg, hb);

            let sv_path = rounded_rect_path(sv_rect, 10.0);
            // Layer 1: Horizontal White -> Pure Hue (Saturation 0..1)
            let sat_grad = gradient::Linear::new(
                Point::new(sv_rect.x, sv_rect.y),
                Point::new(sv_rect.x + sv_rect.width, sv_rect.y),
            )
            .add_stop(0.0, Color::from_rgb8(max_v, max_v, max_v))
            .add_stop(1.0, pure_hue);
            frame.fill(&sv_path, sat_grad);

            // Layer 2: Vertical Transparent -> Black (Value 1..0)
            let val_grad = gradient::Linear::new(
                Point::new(sv_rect.x, sv_rect.y),
                Point::new(sv_rect.x, sv_rect.y + sv_rect.height),
            )
            .add_stop(0.0, Color::from_rgba(0.0, 0.0, 0.0, 0.0))
            .add_stop(1.0, Color::BLACK);
            frame.fill(&sv_path, val_grad);

            frame.stroke(
                &sv_path,
                Stroke::default().with_color(p.border).with_width(1.0),
            );

            // Rainbow Hue capsule bar (7 stops spanning 0..360 deg)
            let hue_path = rounded_rect_path(hue_rect, hue_rect.height * 0.5);
            let hue_grad = gradient::Linear::new(
                Point::new(hue_rect.x, hue_rect.y),
                Point::new(hue_rect.x + hue_rect.width, hue_rect.y),
            )
            .add_stop(0.0 / 6.0, Color::from_rgb8(255, 0, 0))
            .add_stop(1.0 / 6.0, Color::from_rgb8(255, 255, 0))
            .add_stop(2.0 / 6.0, Color::from_rgb8(0, 255, 0))
            .add_stop(3.0 / 6.0, Color::from_rgb8(0, 255, 255))
            .add_stop(4.0 / 6.0, Color::from_rgb8(0, 0, 255))
            .add_stop(5.0 / 6.0, Color::from_rgb8(255, 0, 255))
            .add_stop(1.0, Color::from_rgb8(255, 0, 0));
            frame.fill(&hue_path, hue_grad);
            frame.stroke(
                &hue_path,
                Stroke::default().with_color(p.border).with_width(1.0),
            );
        });

        // Uncached lightweight pointer overlay (2 circles)
        let mut fg = Frame::new(renderer, bounds.size());

        let sx = sv_rect.x + (self.saturation as f32 / 255.0) * sv_rect.width;
        let value = self.value.min(max_v);
        let vy = sv_rect.y + (1.0 - f32::from(value) / f32::from(max_v)) * sv_rect.height;
        let sv_center = Point::new(sx, vy);

        let [cr, cg, cb] = hsv_to_rgb(self.hue, self.saturation, value);
        let sv_dot = Path::circle(sv_center, 7.0);
        fg.fill(&sv_dot, Color::from_rgb8(cr, cg, cb));
        fg.stroke(
            &sv_dot,
            Stroke::default().with_color(Color::WHITE).with_width(2.5),
        );
        fg.stroke(
            &Path::circle(sv_center, 8.2),
            Stroke::default()
                .with_color(Color::from_rgba(0.0, 0.0, 0.0, 0.45))
                .with_width(1.0),
        );

        let hx = hue_rect.x + (self.hue as f32 / 255.0) * hue_rect.width;
        let hy = hue_rect.y + hue_rect.height * 0.5;
        let hue_center = Point::new(hx, hy);
        let [hr, hg, hb] = hsv_to_rgb(self.hue, 255, 255);
        let hue_dot = Path::circle(hue_center, 8.5);
        fg.fill(&hue_dot, Color::from_rgb8(hr, hg, hb));
        fg.stroke(
            &hue_dot,
            Stroke::default().with_color(Color::WHITE).with_width(3.0),
        );
        fg.stroke(
            &Path::circle(hue_center, 9.8),
            Stroke::default()
                .with_color(Color::from_rgba(0.0, 0.0, 0.0, 0.35))
                .with_width(1.0),
        );

        vec![bg_geo, fg.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.dragging.is_some() {
            return mouse::Interaction::Grabbing;
        }
        if let Some(pos) = cursor.position_in(bounds) {
            let (sv_rect, hue_rect) = picker_rects(bounds.size());
            let hue_hit = Rectangle {
                y: hue_rect.y - 6.0,
                height: hue_rect.height + 12.0,
                ..hue_rect
            };
            if sv_rect.contains(pos) || hue_hit.contains(pos) {
                return mouse::Interaction::Crosshair;
            }
        }
        mouse::Interaction::default()
    }
}

pub fn view_hsv_picker(
    (hue, saturation, value): (u8, u8, u8),
    target: ColorPickerTarget,
    dark_mode: bool,
    height: f32,
) -> Element<'static, Message> {
    Canvas::new(HsvColorPicker {
        hue,
        saturation,
        value,
        target,
        dark_mode,
    })
    .width(Length::Fill)
    .height(Length::Fixed(height))
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picker(target: ColorPickerTarget) -> HsvColorPicker {
        HsvColorPicker {
            hue: 42,
            saturation: 73,
            value: 180,
            target,
            dark_mode: false,
        }
    }

    #[test]
    fn spectrum_clamps_drag_to_each_targets_value_range() {
        let size = Size::new(240.0, 150.0);
        let (sv, _) = picker_rects(size);
        let top_right = Point::new(sv.x + sv.width + 15.0, sv.y - 15.0);
        let bottom_left = Point::new(sv.x - 15.0, sv.y + sv.height + 15.0);

        assert!(matches!(
            picker(ColorPickerTarget::Backlight).emit_from_pos(DragZone::SatVal, top_right, size),
            Message::LightingPickHsv {
                h: 42,
                s: 255,
                v: 240
            }
        ));
        assert!(matches!(
            picker(ColorPickerTarget::PerKeyBrush).emit_from_pos(DragZone::SatVal, top_right, size),
            Message::PerKeyPickHsv {
                h: 42,
                s: 255,
                v: 255
            }
        ));
        assert!(matches!(
            picker(ColorPickerTarget::Backlight).emit_from_pos(DragZone::SatVal, bottom_left, size),
            Message::LightingPickHsv { h: 42, s: 0, v: 0 }
        ));
    }

    #[test]
    fn hue_drag_preserves_saturation_and_value() {
        let size = Size::new(240.0, 150.0);
        let (_, hue) = picker_rects(size);
        let center = Point::new(hue.x + hue.width / 2.0, hue.y);
        assert!(matches!(
            picker(ColorPickerTarget::PerKeyBrush).emit_from_pos(DragZone::Hue, center, size),
            Message::PerKeyPickHsv {
                h: 128,
                s: 73,
                v: 180
            }
        ));
    }
}
