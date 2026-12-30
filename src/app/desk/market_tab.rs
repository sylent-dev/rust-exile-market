//! The market as the main window draws it, in its own tab: its search, then the titles of Popular and
//! of the categories, the currencies of the open one under its own, a row each, or what the search
//! finds in their place.

use egui::Ui;

use super::Desk;
use crate::exchange_currencies::{self, ExchangeCurrency};
use crate::i18n::{self, Translator};
use crate::language::Language;
use crate::price::currency_search::Found;
use crate::price::{Orb, PriceList};
use crate::session::Session;
use crate::ui::{
    CATEGORY_TITLE_HEIGHT, CategoryTitle, MARKET_ROW_HEIGHT, MarketRow, MarketSection,
    MissingPrices, RowState, SearchField, list,
};
use rows::MarketRows;
use search::Search;

mod rows;
mod search;

/// The currencies of **Popular**, in its order: those every price is in.
const POPULAR: [Orb; 3] = Orb::ALL;

/// What the market keeps from one frame to the next.
#[derive(Debug)]
pub(super) struct Market {
    rows: MarketRows,
    search: Search,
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
            search: Search::default(),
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

/// The titles of the list, in its order for a player who reads `language`.
fn sections(language: Language) -> impl Iterator<Item = MarketSection> {
    let categories = i18n::categories(language).iter();
    std::iter::once(MarketSection::Popular)
        .chain(categories.map(|named| MarketSection::Of(named.category)))
}

impl Market {
    /// Reads the text the player just changed in the search: its results start from the first one,
    /// and the list comes back, without a text, on its open title, for a player who reads
    /// `language`.
    fn search_typed(&mut self, language: Language) {
        if !self.search.read_typed() {
            return;
        }
        self.rows.renew();
        let open = self.open.filter(|_| !self.search.is_on());
        let place = open.and_then(|open| sections(language).position(|section| section == open));
        self.scroll_to = Some(titles_height(place.unwrap_or(0)));
    }

    /// Follows the `prices` of the league: the rows and what the search finds keep their place while
    /// they refresh, for a player who reads `language`.
    fn follow(&mut self, prices: &PriceList, language: Language) {
        if self.rows.follow(prices) {
            self.search.renew();
        }
        self.search.find(self.rows.all(), language);
    }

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
    /// Draws the market under its search, and opens or folds the section whose title is clicked; or
    /// what takes its place without the prices of the league, `missing`.
    pub(in crate::app) fn show_market(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        missing: Option<MissingPrices<'_>>,
    ) {
        let search = SearchField { i18n };
        if search.show(ui, &mut self.market.search.typed) {
            self.market.search_typed(i18n.language());
        }
        if let Some(missing) = missing {
            missing.show(ui, i18n);
            return;
        }
        if let Some(prices) = self.session.complete_prices() {
            self.market.follow(prices, i18n.language());
        }
        let scroll_to = self.market.scroll_to.take();
        let (clicked, _) = list::show(ui, scroll_to, |ui| {
            if let Some(found) = self.market.search.found() {
                self.results(ui, found, i18n);
                return None;
            }
            self.sections(ui, i18n)
        });
        if let Some(clicked) = clicked {
            self.market.toggle(clicked);
            ui.ctx().request_repaint();
        }
    }

    /// Draws the currencies `found`: those of the names, then those of each category, under its name.
    fn results(&self, ui: &mut Ui, found: &Found, i18n: &Translator) {
        if found.is_empty() {
            let text = self.market.search.typed.trim();
            list::message(ui, &i18n.no_currency_found(text));
            return;
        }
        let mut rows = self.currency_rows(i18n);
        for listed in &found.by_name {
            rows.show(ui, listed.currency);
        }
        for (category, others) in &found.by_category {
            list::found_category(ui, &i18n.category(*category));
            for listed in others {
                rows.show(ui, listed.currency);
            }
        }
    }

    /// Draws the titles, the currencies of the open one under its own; the title clicked.
    fn sections(&self, ui: &mut Ui, i18n: &Translator) -> Option<ClickedTitle> {
        let view = ui.clip_rect();
        let sections: Vec<MarketSection> = sections(i18n.language()).collect();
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
                    let mut rows = self.currency_rows(i18n);
                    for &currency in &currencies {
                        rows.show(ui, currency);
                    }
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

    /// Rows of currencies, none drawn yet.
    fn currency_rows<'a>(&'a self, i18n: &'a Translator) -> CurrencyRows<'a> {
        CurrencyRows {
            session: &self.session,
            i18n,
            drawn: 0,
        }
    }
}

/// Rows of currencies drawn one after the other, one gray out of two.
struct CurrencyRows<'a> {
    session: &'a Session,
    i18n: &'a Translator,
    /// How many were, those out of view among them.
    drawn: usize,
}

impl CurrencyRows<'_> {
    /// Draws the row of `currency`, if it is in view.
    fn show(&mut self, ui: &mut Ui, currency: &'static ExchangeCurrency) {
        let state = RowState::Folded {
            is_even: self.drawn.is_multiple_of(2),
        };
        self.drawn += 1;
        let rect = list::allocate_row(ui, MARKET_ROW_HEIGHT);
        if !ui.is_rect_visible(rect) {
            return;
        }
        let row = MarketRow {
            currency,
            snapshot: self.session.currency_snapshot(&currency.id),
            i18n: self.i18n,
        };
        ui.push_id(&currency.id, |ui| row.show(ui, rect, state));
    }
}

#[cfg(test)]
mod tests;
