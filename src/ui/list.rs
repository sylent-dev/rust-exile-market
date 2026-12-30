//! What the lists of the main window share, the item history and the market: rows one under the other,
//! the title of what is open held at the top while its content scrolls under it.

use egui::{Frame, Label, Margin, Rect, RichText, Sense, Ui, pos2, vec2};

use super::theme::{color, size, text};
use super::widgets;

/// The space that closes what an open row or title unfolds.
pub const GAP: f32 = 8.0;

/// The space around a message in place of the rows.
const MESSAGE_MARGIN: Margin = Margin::symmetric(14, 18);

/// The height of the name of a category over the rows it brings, and the space over that name, which
/// stands closer to its rows than to those before.
const FOUND_CATEGORY_HEIGHT: f32 = 32.0;
const FOUND_CATEGORY_TOP: f32 = 11.0;
const FOUND_CATEGORY_LINE: f32 = 16.0;

/// Draws the rows of a list, by `add`, in place of the content of the window, scrolled to `scroll_to`
/// when it is given. Also gives their height.
pub fn show<R>(ui: &mut Ui, scroll_to: Option<f32>, add: impl FnOnce(&mut Ui) -> R) -> (R, f32) {
    // egui would shade the title held at the top of the list, as the rows that go under it.
    let shade = std::mem::take(&mut ui.spacing_mut().scroll.fade.strength);
    let shown = super::content(ui, scroll_to, |ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        add(ui)
    });
    ui.spacing_mut().scroll.fade.strength = shade;
    shown
}

/// Writes `message`, centered, in place of the rows.
pub fn message(ui: &mut Ui, message: &str) {
    Frame::NONE.inner_margin(MESSAGE_MARGIN).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            let message = RichText::new(message).font(text::body()).color(color::WEAK);
            ui.add(Label::new(message).wrap());
        });
    });
}

/// Writes the `name` of a category over the rows it brings to a search.
pub fn found_category(ui: &mut Ui, name: &str) {
    let rect = allocate_row(ui, FOUND_CATEGORY_HEIGHT);
    ui.painter().rect_filled(rect, 0.0, color::BAND_A);
    let line = Rect::from_min_size(
        rect.min + vec2(size::BAND_PADDING, FOUND_CATEGORY_TOP),
        vec2(rect.width() - 2.0 * size::BAND_PADDING, FOUND_CATEGORY_LINE),
    );
    let name = widgets::text_line(ui, name, text::found_category());
    widgets::paint_in_line(ui, name, line, color::WEAK);
}

/// The next `height` points of a list, across its width.
pub fn allocate_row(ui: &mut Ui, height: f32) -> Rect {
    let size = vec2(ui.available_width(), height);
    ui.allocate_exact_size(size, Sense::hover()).0
}

/// Draws by `add` what is under a title `title_height` high, which takes the pointer from what goes
/// under it once held at the top.
pub fn under_title<R>(ui: &mut Ui, title_height: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        let mut room = ui.clip_rect();
        room.min.y += title_height;
        ui.set_clip_rect(room);
        add(ui)
    })
    .inner
}

/// Where the title at `row` is drawn: held at `top`, the top of what is in view, while its content
/// scrolls under it, until they end at `bottom`.
#[must_use]
pub fn held_title(row: Rect, top: f32, bottom: f32) -> Rect {
    let highest = bottom - row.height();
    let top = row.top().max(top).min(highest);
    Rect::from_min_size(pos2(row.left(), top), row.size())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_stays_at_the_top_until_its_content_ends() {
        let row = |top| Rect::from_min_size(pos2(0.0, top), vec2(420.0, 46.0));
        let title = |top, bottom| held_title(row(top), 100.0, bottom).top();
        let close = |one: f32, other: f32| (one - other).abs() < f32::EPSILON;

        // At its place, then held at the top, then pushed out by the end of its content.
        assert!(close(title(150.0, 600.0), 150.0));
        assert!(close(title(-200.0, 250.0), 100.0));
        assert!(close(title(-300.0, 120.0), 74.0));
    }
}
