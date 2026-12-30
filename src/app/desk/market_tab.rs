//! The market as the main window draws it, in its own tab: the titles of Popular and of the
//! categories, the currencies of the open one under its own, a row each.

use egui::Ui;

use super::Desk;
use crate::exchange_currencies::{self, ExchangeCurrency};
use crate::i18n::{self, Translator};
use crate::price::Orb;
use crate::ui::{
    CATEGORY_TITLE_HEIGHT, CategoryTitle, MARKET_ROW_HEIGHT, MarketRow, MarketSection,
    MissingPrices, RowState, list,
};
use rows::MarketRows;

mod rows;

/// The currencies of **Popular**, in its order: those every price is in.
const POPULAR: [Orb; 3] = Orb::ALL;

/// What the market keeps from one frame to the next.
#[derive(Debug)]
pub(super) struct Market {
    rows: MarketRows,
    /// The one whose currencies are shown, Popular at the launch.
    open: Option<MarketSection>,
    /// How far under the top of the list the title of the open one was when it was clicked.
    clicked_at: f32,
    /// Where the list scrolls to at the next frame.
    scroll_to: Option<f32>,
}

impl Default for Market {
    fn default() -> Self {
        Self {
            rows: MarketRows::default(),
            open: Some(MarketSection::Popular),
            clicked_at: 0.0,
            scroll_to: None,
        }
    }
}

/// A title clicked in the list.
#[derive(Debug, Clone, Copy)]
struct ClickedTitle {
    section: MarketSection,
    /// Its place among the titles, from 0, and their number.
    place: usize,
    count: usize,
    /// How far under the top of the list it was.
    in_view: f32,
    /// The height of the list.
    view: f32,
}

impl Market {
    /// The currencies of `section`, in the order of their rows.
    fn currencies(&self, section: MarketSection) -> Vec<&'static ExchangeCurrency> {
        match section {
            MarketSection::Popular => POPULAR
                .into_iter()
                .filter_map(|orb| exchange_currencies::currency(orb.id()))
                .collect(),
            MarketSection::Of(category) => self.rows.of(category),
        }
    }

    /// Opens the section of the title `clicked`, which goes up to the top of the list, wherever it
    /// was, or folds it: its title goes back to where it was clicked.
    fn toggle(&mut self, clicked: ClickedTitle) {
        // One section is open at a time: those over it are folded, or about to be.
        let top = titles_height(clicked.place);
        let scroll_to = if self.open == Some(clicked.section) {
            self.open = None;
            // Without its rows, the list may end before: egui would bounce back from there.
            let last = titles_height(clicked.count) - clicked.view;
            (top - self.clicked_at).min(last)
        } else {
            self.open = Some(clicked.section);
            self.clicked_at = clicked.in_view;
            self.rows.renew();
            top
        };
        self.scroll_to = Some(scroll_to.max(0.0));
    }
}

/// The height of `count` titles, all folded.
fn titles_height(count: usize) -> f32 {
    let count = u8::try_from(count).expect("the titles of Popular and of the categories");
    f32::from(count) * CATEGORY_TITLE_HEIGHT
}

impl Desk {
    /// Draws the market, and opens or folds the section whose title is clicked; or what takes its
    /// place without the prices of the league, `missing`.
    pub(in crate::app) fn show_market(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        missing: Option<MissingPrices<'_>>,
    ) {
        if let Some(missing) = missing {
            missing.show(ui, i18n);
            return;
        }
        if let Some(prices) = self.session.complete_prices() {
            self.market.rows.follow(prices);
        }
        let scroll_to = self.market.scroll_to.take();
        let (clicked, _) = list::show(ui, scroll_to, |ui| self.sections(ui, i18n));
        if let Some(clicked) = clicked {
            self.market.toggle(clicked);
            ui.ctx().request_repaint();
        }
    }

    /// Draws the titles, the currencies of the open one under its own; the title clicked.
    fn sections(&self, ui: &mut Ui, i18n: &Translator) -> Option<ClickedTitle> {
        let view = ui.clip_rect();
        let categories = i18n::categories(i18n.language()).iter();
        let sections: Vec<MarketSection> = std::iter::once(MarketSection::Popular)
            .chain(categories.map(|named| MarketSection::Of(named.category)))
            .collect();
        let mut clicked = None;
        let mut open_top = None;
        for (place, &section) in sections.iter().enumerate() {
            let currencies = self.market.currencies(section);
            let mut rect = list::allocate_row(ui, CATEGORY_TITLE_HEIGHT);
            let mut state = RowState::Folded {
                is_even: place % 2 == 0,
            };
            if self.market.open == Some(section) {
                state = RowState::Open;
                open_top = Some(rect.top());
                list::under_title(ui, CATEGORY_TITLE_HEIGHT, |ui| {
                    self.currency_rows(ui, &currencies, i18n);
                });
                let gap = list::allocate_row(ui, list::GAP);
                rect = list::held_title(rect, view.top(), gap.bottom());
            }
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let title = CategoryTitle {
                section,
                count: currencies.len(),
                i18n,
            };
            if ui.push_id(section, |ui| title.show(ui, rect, state)).inner {
                clicked = Some(ClickedTitle {
                    section,
                    place,
                    count: sections.len(),
                    in_view: rect.top() - view.top(),
                    view: view.height(),
                });
            }
        }
        // Under the last title, the room the open one needs to go up to the top too.
        if let Some(top) = open_top {
            let drawn = ui.cursor().top() - top;
            ui.add_space((view.height() - drawn).max(0.0));
        }
        clicked
    }

    /// Draws a row for each of `currencies` in view.
    fn currency_rows(
        &self,
        ui: &mut Ui,
        currencies: &[&'static ExchangeCurrency],
        i18n: &Translator,
    ) {
        for (place, &currency) in currencies.iter().enumerate() {
            let rect = list::allocate_row(ui, MARKET_ROW_HEIGHT);
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let row = MarketRow {
                currency,
                snapshot: self.session.currency_snapshot(&currency.id),
                i18n,
            };
            let state = RowState::Folded {
                is_even: place % 2 == 0,
            };
            ui.push_id(&currency.id, |ui| row.show(ui, rect, state));
        }
    }
}

#[cfg(test)]
mod tests;
