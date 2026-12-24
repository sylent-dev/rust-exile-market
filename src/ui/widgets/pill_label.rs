//! The label of a pill that chooses ([`super::segmented()`], [`super::pill_row()`]): a text, or
//! two texts joined by an arrow drawn between them.

use std::sync::Arc;

use egui::{Color32, Galley, Painter, Pos2, Ui, Vec2, pos2, vec2};

use super::text_line;
use crate::ui::icons;
use crate::ui::theme::text;

/// What a pill writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillLabel<'a> {
    Text(&'a str),
    /// Two texts joined by an arrow drawn from the first to the second: the tiers "T1" to "T3",
    /// which a dash would let read as T1 and T3.
    Span {
        from: &'a str,
        to: &'a str,
    },
}

/// The space between the arrow of a [`PillLabel::Span`] and each of its texts (mock-up section
/// "Rare lines checked from a tier (20d)", 11).
const ARROW_GAP: f32 = 3.0;
/// The height of the capitals of Manrope, as a share of the size of its font (its `capHeight`,
/// 1440 of 2000 units): the arrow is drawn on their middle.
const CAPITALS: f32 = 0.72;

/// The label of a pill laid out on one line, in the font of the pills that choose.
pub(super) struct LaidLabel {
    text: Arc<Galley>,
    /// The text after the arrow of a span.
    after_arrow: Option<Arc<Galley>>,
}

impl LaidLabel {
    /// `label` laid out by `ui`.
    pub(super) fn new(ui: &Ui, label: PillLabel<'_>) -> Self {
        let line = |text: &str| text_line(ui, text, text::small_strong());
        match label {
            PillLabel::Text(text) => Self {
                text: line(text),
                after_arrow: None,
            },
            PillLabel::Span { from, to } => Self {
                text: line(from),
                after_arrow: Some(line(to)),
            },
        }
    }

    /// Its size: its text, and for a span the arrow between its gaps and the text after it.
    pub(super) fn size(&self) -> Vec2 {
        let text = self.text.size();
        self.after_arrow.as_ref().map_or(text, |after| {
            let arrow = icons::ARROW_SIZE.x + 2.0 * ARROW_GAP;
            vec2(text.x + arrow + after.size().x, text.y.max(after.size().y))
        })
    }

    /// Paints it in `tint` from `min`, its top left corner: the arrow of a span in the color of
    /// its texts, on the middle of their capitals.
    pub(super) fn paint(self, painter: &Painter, min: Pos2, tint: Color32) {
        let arrow_left = min.x + self.text.size().x + ARROW_GAP;
        let capitals_middle = baseline(&self.text) - CAPITALS * text::small_strong().size / 2.0;
        painter.galley(min, self.text, tint);
        if let Some(after) = self.after_arrow {
            let center = pos2(
                arrow_left + icons::ARROW_SIZE.x / 2.0,
                min.y + capitals_middle,
            );
            icons::arrow_right(painter, center, tint);
            let after_left = arrow_left + icons::ARROW_SIZE.x + ARROW_GAP;
            painter.galley(pos2(after_left, min.y), after, tint);
        }
    }
}

/// How far under the top of `galley` the baseline of its first row is; its bottom for an
/// empty text.
fn baseline(galley: &Galley) -> f32 {
    galley
        .rows
        .first()
        .and_then(|row| row.glyphs.first())
        .map_or(galley.size().y, |glyph| glyph.pos.y)
}
