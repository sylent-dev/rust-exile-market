//! The bars of the days of a currency: one per day for 7 days, the older the fainter, the last
//! one, the price of the title, in the color of its change. They rise one after the other when the
//! currency is copied.

use std::time::Duration;

use egui::{Color32, Rect, Sense, Ui, pos2, vec2};

use crate::price::currency_snapshot::{CurrencySnapshot, PAST_DAYS, PastDay};
use crate::ui::theme::{color, motion};

/// The days shown, the one of the price among them.
const DAYS: u8 = 7;
const _: () = assert!(DAYS as usize == PAST_DAYS + 1);

/// The height of the graph, that of the bar of the highest price.
pub(super) const HEIGHT: f32 = 92.0;
/// The height of the bar of the lowest price.
const LOWEST: f32 = 16.0;
/// The share of the price that takes the whole height of the graph at least: a price that moves by
/// less than a tenth stays nearly flat, or 1 % would look as wild as 30 %.
const LEAST_SPAN: f64 = 0.1;

/// The space between two bars, shared by their columns, so that the pointer goes from day to day
/// without a gap.
const GAP: f32 = 5.0;

/// The height of the bar of each of the `prices`, the lowest at [`LOWEST`] and the highest at
/// [`HEIGHT`], closer to the middle for prices close to each other ([`LEAST_SPAN`]); `None` for a
/// day without a price.
fn heights(prices: [Option<f64>; DAYS as usize]) -> [Option<f32>; DAYS as usize] {
    let known = || prices.iter().flatten().copied();
    let low = known().fold(f64::INFINITY, f64::min);
    let high = known().fold(0.0, f64::max);
    let middle = f64::midpoint(low, high);
    let span = (high - low).max(LEAST_SPAN * middle);
    prices.map(|price| {
        #[expect(clippy::cast_possible_truncation, reason = "from -0.5 to 0.5")]
        let from_middle = ((price? - middle) / span) as f32;
        Some(f32::midpoint(LOWEST, HEIGHT) + (HEIGHT - LOWEST) * from_middle)
    })
}

/// How much of its height the bar in the column `column` has `since_copy`: each one starts a
/// little after the one before it, fast, then slows down.
fn risen(column: u8, since_copy: Duration) -> f32 {
    let start = f32::from(column) * motion::BAR_STEP;
    let through = ((since_copy.as_secs_f32() - start) / motion::BAR).clamp(0.0, 1.0);
    1.0 - (1.0 - through).powi(3)
}

/// The bars of the days of a currency.
pub(super) struct Bars<'a> {
    pub(super) snapshot: &'a CurrencySnapshot,
    /// The color of the last one.
    pub(super) today_tint: Color32,
    /// How long ago the currency was copied.
    pub(super) since_copy: Duration,
}

/// A bar.
struct Bar {
    /// None for a day without a price.
    height: Option<f32>,
    tint: Color32,
    /// Its day; none for the one under way.
    day: Option<PastDay>,
}

impl Bars<'_> {
    /// The bars, the oldest first.
    fn bars(&self) -> impl Iterator<Item = Bar> {
        let past_days = self.snapshot.past_days();
        let mut prices = [Some(self.snapshot.orbs()); DAYS as usize];
        for (price, day) in prices.iter_mut().zip(past_days) {
            *price = day.map(|day| day.orbs);
        }
        let tints = color::PAST_BARS.into_iter().chain([self.today_tint]);
        let days = past_days.iter().copied().chain([None]);
        let bars = heights(prices).into_iter().zip(tints).zip(days);
        bars.map(|((height, tint), day)| Bar { height, tint, day })
    }

    /// Draws the bars in `graph`; the day under the pointer, but for the one under way, which the
    /// title and the last hour tell.
    pub(super) fn show(&self, ui: &Ui, graph: Rect) -> Option<PastDay> {
        let around = graph.expand2(vec2(GAP / 2.0, 0.0));
        let response = ui.interact(around, ui.scope_id().with("bars"), Sense::hover());
        let pointer = response.hover_pos();
        let width = around.width() / f32::from(DAYS);
        let mut hovered = None;
        for (column, bar) in (0..DAYS).zip(self.bars()) {
            let Some(height) = bar.height else {
                continue;
            };
            let left = around.left() + f32::from(column) * width;
            let room = Rect::from_min_size(pos2(left, graph.top()), vec2(width, HEIGHT))
                .shrink2(vec2(GAP / 2.0, 0.0));
            let height = height * risen(column, self.since_copy);
            let mut drawn = room;
            drawn.min.y = room.bottom() - height;
            ui.painter().rect_filled(drawn, 0.0, bar.tint);
            if pointer.is_some_and(|pointer| (left..left + width).contains(&pointer.x)) {
                ui.painter().rect_filled(room, 0.0, color::BAR_LIT);
                hovered = bar.day;
            }
        }
        if risen(DAYS - 1, self.since_copy) < 1.0 {
            ui.ctx().request_repaint();
        }
        hovered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The heights of `prices`, rounded.
    fn rounded(prices: [f64; 7]) -> [f32; 7] {
        heights(prices.map(Some)).map(|height| height.expect("a price").round())
    }

    #[test]
    fn the_lowest_price_has_the_lowest_bar_and_the_highest_the_whole_height() {
        assert_eq!(
            rounded([2.0, 4.0, 3.0, 2.5, 2.0, 4.0, 3.5]),
            [16.0, 92.0, 54.0, 35.0, 16.0, 92.0, 73.0]
        );
    }

    #[test]
    fn a_price_that_moves_by_less_than_a_tenth_stays_nearly_flat() {
        // 1 % around 100: a tenth of the height a move of 10 % takes.
        assert_eq!(
            rounded([99.5, 100.5, 100.0, 100.0, 100.0, 100.0, 100.0]),
            [50.0, 58.0, 54.0, 54.0, 54.0, 54.0, 54.0]
        );
        // Alone, or always the same.
        assert_eq!(rounded([7.0; 7]), [54.0; 7]);
    }

    #[test]
    fn a_day_without_a_price_has_no_bar() {
        let mut prices = [None; 7];
        prices[6] = Some(3.0);

        assert_eq!(
            heights(prices),
            [None, None, None, None, None, None, Some(54.0)]
        );
    }

    #[test]
    fn the_bars_rise_one_after_the_other_from_the_copy() {
        let risen = |column, milliseconds| risen(column, Duration::from_millis(milliseconds));

        assert!(risen(0, 0).abs() < f32::EPSILON);
        assert!(risen(6, 200).abs() < f32::EPSILON, "not started");
        assert!(risen(0, 160) > 0.8, "most of the way early");
        assert!(risen(0, 100) > risen(1, 100));
        assert!((risen(0, 320) - 1.0).abs() < f32::EPSILON);
        assert!(risen(6, 520) < 1.0);
        assert!((risen(6, 540) - 1.0).abs() < f32::EPSILON);
    }
}
