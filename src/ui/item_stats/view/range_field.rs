//! The range field of a filter: its minimum, a dash and its maximum, in a column on the right of
//! its row, wider for four characters a side, pressed into the band.

use egui::{Align2, Frame, Id, Margin, Rect, Response, Sense, Shape, TextEdit, Ui, Vec2, vec2};

use crate::filters::{Filter, FilterKey, Half};
use crate::ui::item_stats::model::Limit;
use crate::ui::number_field::NumberField;
use crate::ui::relief::{self, Pressed};
use crate::ui::theme::{color, size, text};
use crate::ui::widgets;

/// The column on the right of a filter, for its range field: the text never runs under it.
const RANGE_COLUMN: f32 = 62.0;

/// The column of a range field of four characters a side.
const WIDE_RANGE_COLUMN: f32 = 76.0;

/// A half of a range field, for three characters, and for four.
const HALF_WIDTH: f32 = 24.0;
const WIDE_HALF_WIDTH: f32 = 31.0;

/// The space around the halves of a range field, its border included.
const RANGE_PADDING: Margin = Margin::symmetric(3, 2);

/// The line of a range field in the mock-up, transparent once pressed in, inside which its
/// shadows start.
const RANGE_BORDER: f32 = 1.0;

/// The range field raised by 3 px on the line of its checkbox: taller than the checkbox, it
/// looked too low (tuned by eye by the owner on the mock-up: 1 px in step 13h, 3 px in step
/// 13k4a, a whole pixel so that every row is the same). The row keeps its height.
const RANGE_RAISE: Margin = Margin {
    left: 0,
    right: 0,
    top: -3,
    bottom: 3,
};

/// The column of the range field of `limit`, which the text of its row never runs under.
pub(super) fn column(limit: Limit) -> f32 {
    widths(limit).0
}

/// The column of the range field of `limit` and the width of each of its halves: wider for
/// four characters a side.
fn widths(limit: Limit) -> (f32, f32) {
    if limit.is_wide() {
        (WIDE_RANGE_COLUMN, WIDE_HALF_WIDTH)
    } else {
        (RANGE_COLUMN, HALF_WIDTH)
    }
}

/// The range field of a filter, in its column: its minimum, a dash, its maximum, each half a
/// number only, brought back within the range of the stat when the player leaves it.
pub(super) fn show(ui: &mut Ui, key: FilterKey, choice: &mut Filter, limit: Limit) -> DrawnField {
    let halves = [Half::Minimum, Half::Maximum];
    let ids = halves.map(|half| ui.make_persistent_id(("stat-range", key, half)));
    let (column, half_width) = widths(limit);
    let mut edited = None;
    let dash_width = column - 2.0 * f32::from(RANGE_PADDING.left) - 2.0 * half_width;
    // Painted once the field is laid out, under its numbers.
    let background = ui.painter().add(Shape::Noop);
    let field = Frame::NONE
        .inner_margin(RANGE_PADDING)
        .outer_margin(RANGE_RAISE)
        .show(ui, |ui| {
            // The halves and the dash one line of numbers high, the dash in the middle.
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().interact_size.y = 0.0;
            let height = ui.fonts_mut(|fonts| fonts.row_height(&text::range_field()));
            for (index, (half, id)) in halves.into_iter().zip(ids).enumerate() {
                if index > 0 {
                    range_dash(ui, vec2(dash_width, height));
                }
                let mut text = NumberField {
                    text: choice.text_mut(half),
                    negative: limit.allows_minus_sign(),
                };
                if range_half(ui, id, &mut text, half_width).lost_focus() {
                    choice.settle(half);
                }
                // Read in egui, as `Context::text_edit_focused`: the window may not have the
                // keyboard of the system yet.
                if ui.memory(|memory| memory.has_focus(id)) {
                    edited = Some(half);
                }
            }
        });
    // Without the margin that raises it.
    let rect = field.response.rect - RANGE_RAISE;
    // Being typed in, on the lighter fill of the controls.
    let fill = if edited.is_some() {
        color::CONTROL
    } else {
        color::BAND_A
    };
    let pressed = Pressed {
        rect,
        radius: f32::from(size::RADIUS),
        border: RANGE_BORDER,
    };
    let painter = ui.painter();
    painter.set(background, relief::pressed_in(painter, pressed, fill));
    DrawnField { edited, rect }
}

/// A range field as it is drawn: the half the player is in, if any, and where it is.
pub(super) struct DrawnField {
    pub(super) edited: Option<Half>,
    pub(super) rect: Rect,
}

/// The dash between the halves of a range field, faint, in the middle of its `size`.
fn range_dash(ui: &mut Ui, size: Vec2) {
    let galley = widgets::text_line(ui, "–", text::range_field());
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let at = rect.center() - galley.size() / 2.0;
    ui.painter().galley(at, galley, color::FAINT);
}

/// A half of a range field, of the id `id`, `width` across, editing its number `text`.
fn range_half(ui: &mut Ui, id: Id, text: &mut NumberField, width: f32) -> Response {
    ui.add(
        TextEdit::singleline(text)
            .id(id)
            .font(text::range_field())
            .text_color(color::TEXT)
            // The caret of an empty half in its middle.
            .align(Align2::CENTER_CENTER)
            .frame(Frame::NONE)
            .desired_width(width),
    )
}

#[cfg(test)]
mod tests {
    use egui::Color32;

    use super::*;

    /// A range field drawn alone, its minimum `80`, for the filter of the base.
    struct LoneField {
        ctx: egui::Context,
        filter: Filter,
        time: f64,
    }

    /// A range field as a frame drew it: where it is, the fills of the meshes drawn, and whether a
    /// half has the focus once the frame is drawn.
    struct FieldFrame {
        rect: Rect,
        has_band_a: bool,
        has_control: bool,
        is_focused: bool,
    }

    impl LoneField {
        fn new() -> Self {
            let ctx = egui::Context::default();
            crate::ui::install(&ctx);
            let filter = Filter {
                checked: true,
                minimum: "80".to_owned(),
                maximum: String::new(),
                bounds: None,
            };
            Self {
                ctx,
                filter,
                time: 0.0,
            }
        }

        /// One frame of the field of `limit`, after `events`.
        fn frame(&mut self, limit: Limit, events: Vec<egui::Event>) -> FieldFrame {
            // Short of the longest click.
            self.time += 0.1;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(420.0, 200.0))),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let mut rect = Rect::NOTHING;
            let filter = &mut self.filter;
            let output = crate::ui::fixtures::run_frame(&self.ctx, input, |ui| {
                // In a row, as `filter_row` draws it.
                ui.horizontal(|ui| {
                    rect = show(ui, FilterKey::BaseType, filter, limit).rect;
                });
            });
            let colors: Vec<Color32> = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    Shape::Mesh(mesh) => Some(mesh.vertices.iter().map(|vertex| vertex.color)),
                    _ => None,
                })
                .flatten()
                .collect();
            FieldFrame {
                rect,
                has_band_a: colors.contains(&color::BAND_A),
                has_control: colors.contains(&color::CONTROL),
                is_focused: self.ctx.memory(|memory| memory.focused().is_some()),
            }
        }
    }

    #[test]
    fn a_range_field_keeps_its_column_and_a_line_of_numbers_high() {
        let mut field = LoneField::new();
        for (value, column) in [(52.0, RANGE_COLUMN), (2250.0, WIDE_RANGE_COLUMN)] {
            let rect = field.frame(Limit::minimum(value), vec![]).rect;
            let line = field
                .ctx
                .fonts_mut(|fonts| fonts.row_height(&text::range_field()));
            // The line of numbers rounded up to a whole pixel, as egui lays it out, then 2 points
            // above and below.
            assert_eq!(rect.size(), vec2(column, line.ceil() + 4.0));
        }
    }

    #[test]
    fn a_range_field_takes_the_fill_of_the_controls_in_the_frame_it_gets_the_keyboard() {
        let mut field = LoneField::new();
        let limit = Limit::minimum(80.0);
        let at_rest = field.frame(limit, vec![]);
        assert!(at_rest.has_band_a && !at_rest.has_control && !at_rest.is_focused);
        // In the middle of the minimum.
        let at = at_rest.rect.left_center() + vec2(RANGE_COLUMN / 4.0, 0.0);
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let frames = [
            field.frame(limit, vec![egui::Event::PointerMoved(at)]),
            field.frame(limit, vec![button(true)]),
            field.frame(limit, vec![button(false)]),
        ];
        assert!(frames.iter().any(|frame| frame.is_focused));
        for frame in frames {
            assert_eq!(
                (frame.has_control, frame.has_band_a),
                (frame.is_focused, !frame.is_focused)
            );
        }
    }
}
