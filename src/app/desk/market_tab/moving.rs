//! What a click on a title of the market sets in motion ([`SectionMotion`]): where the list scrolls
//! to while the title goes to its place, and the rows of the section left.

use super::currency_rows::OpenCurrency;
use super::sections::titles_height;
use crate::exchange_currencies::ExchangeCurrency;
use crate::ui::SectionMotion;
use crate::ui::list::Fold;

/// A title on its way: to the top of the list for a section that opens, back to where it was clicked
/// for one that folds.
#[derive(Debug)]
pub(super) struct Moving {
    /// When it was clicked, in seconds of `egui::InputState::time`.
    pub(super) clicked_at: f64,
    /// Its place among the titles.
    pub(super) place: usize,
    /// How far under the top of the list it was, and where it goes.
    pub(super) from: f32,
    pub(super) to: f32,
    /// The section that was open, which folds; the one of the title itself, or another.
    pub(super) left: Option<LeftSection>,
}

/// The section that was open at the click, whose rows fold as they were then.
#[derive(Debug)]
pub(super) struct LeftSection {
    pub(super) rows: OpenRows,
    pub(super) currencies: Vec<&'static ExchangeCurrency>,
    pub(super) open_currency: Option<OpenCurrency>,
}

/// The rows of the open section, as the list shows them.
#[derive(Debug, Clone, Copy)]
pub(super) struct OpenRows {
    /// The place of their section among the titles.
    pub(super) place: usize,
    /// What shows of them, what is under the list left out.
    pub(super) fold: Fold,
}

impl Moving {
    /// The moment of the motion at `now`.
    pub(super) fn motion(&self, now: f64) -> SectionMotion {
        #[expect(clippy::cast_possible_truncation, reason = "seconds since a click")]
        let since = (now - self.clicked_at) as f32;
        SectionMotion::new(since)
    }

    /// The section left, when its title is at `place` among the titles.
    pub(super) fn left_at(&self, place: usize) -> Option<&LeftSection> {
        self.left.as_ref().filter(|left| left.rows.place == place)
    }

    /// Where the list scrolls to at this moment of the `motion`, in points from its top.
    pub(super) fn scroll_to(&self, motion: SectionMotion) -> f32 {
        let folded_over = self
            .left
            .as_ref()
            .filter(|left| left.rows.place < self.place)
            .map_or(0.0, |left| motion.folded(left.rows.fold.height));
        let place = titles_height(self.place) + folded_over;
        (place - motion.title(self.from, self.to)).max(0.0)
    }
}
