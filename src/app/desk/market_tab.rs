//! The market as the main window draws it, in its own tab: its search, then the titles of Popular and
//! of the categories, the currencies of the open one under its own, a row each, or what the search
//! finds in their place; one currency at a time unfolds its days and its offers.

use std::time::Instant;

use egui::Ui;

use super::{Desk, DeskRequest};
use crate::exchange_currencies::{self, ExchangeCurrency};
use crate::i18n::Translator;
use crate::language::Language;
use crate::offers_state::OffersState;
use crate::price::currency_search::Found;
use crate::price::{Orb, PriceList};
use crate::ui::{MarketSection, MissingPrices, OffersAction, SearchField, list};
use currency_rows::{ClickedRow, CurrencyRows, OpenCurrency};
use moving::{LeftSection, Moving};
use offers::MarketOffers;
use rows::MarketRows;
use search::Search;
use sections::{ClickedTitle, sections, titles_height};

mod currency_rows;
mod moving;
mod offers;
mod rows;
mod search;
mod sections;

/// The currencies of **Popular**, in its order: those every price is in.
const POPULAR: [Orb; 3] = Orb::ALL;

/// What the market keeps from one frame to the next.
#[derive(Debug)]
pub(super) struct MarketTab {
    rows: MarketRows,
    search: Search,
    /// The one whose currencies are shown, Popular at the launch.
    open_section: Option<MarketSection>,
    /// How far under the top of the list the title of the open one was when it was clicked.
    folds_back_to: f32,
    /// The currency unfolded among those of the open section, or among the results of the search.
    open_currency: Option<OpenCurrency>,
    offers: MarketOffers,
    /// None while the player alone scrolls the list.
    scroll: Option<Scroll>,
    /// The language the list is in the order of; none before it is first drawn.
    language: Option<Language>,
}

/// What scrolls the list.
#[derive(Debug)]
enum Scroll {
    /// At the next frame, to this place, in points from the top.
    To(f32),
    /// Until its end, the motion of the title clicked.
    With(Moving),
}

impl Default for MarketTab {
    fn default() -> Self {
        Self {
            rows: MarketRows::default(),
            search: Search::default(),
            open_section: Some(MarketSection::Popular),
            folds_back_to: 0.0,
            open_currency: None,
            offers: MarketOffers::default(),
            scroll: None,
            language: None,
        }
    }
}

/// What the player clicked in the list.
#[derive(Debug, Clone, Copy)]
enum Clicked {
    /// To open it or fold it, as a row.
    Title(ClickedTitle),
    Row(ClickedRow),
    /// In the offers of the currency unfolded.
    Offers(OffersAction),
}

impl MarketTab {
    /// The offers of every currency searched, whichever is unfolded.
    pub(super) fn offers_mut(&mut self) -> impl Iterator<Item = &mut OffersState> {
        self.offers.all_mut()
    }

    /// Another league is shown: the offers searched in the previous one are forgotten.
    pub(super) fn leave_league(&mut self) {
        self.offers = MarketOffers::default();
    }

    /// Reads the text the player just changed in the search: its results start from the first one,
    /// all folded, and the list comes back, without a text, on its open title, for a player who
    /// reads `language`.
    fn search_typed(&mut self, language: Language) {
        if !self.search.read_typed() {
            return;
        }
        self.rows.renew();
        self.open_currency = None;
        self.come_back(language);
    }

    /// Scrolls the list back to its open title, in its place for a player who reads `language`, or
    /// the results of the search to the first one.
    fn come_back(&mut self, language: Language) {
        let open = self.open_section.filter(|_| !self.search.is_on());
        let place = open.and_then(|open| sections(language).position(|section| section == open));
        self.scroll = Some(Scroll::To(titles_height(place.unwrap_or(0))));
    }

    /// The title that moves, if any.
    fn moving(&self) -> Option<&Moving> {
        match self.scroll.as_ref()? {
            Scroll::To(_) => None,
            Scroll::With(moving) => Some(moving),
        }
    }

    /// Where the list scrolls to in the frame of `now`, in points from its top; a motion that is over
    /// ends there.
    fn scroll_at(&mut self, now: f64) -> Option<f32> {
        let (place, is_last) = match self.scroll.as_ref()? {
            Scroll::To(place) => (*place, true),
            Scroll::With(moving) => {
                let motion = moving.motion(now);
                (moving.scroll_to(motion), motion.is_over())
            }
        };
        if is_last {
            self.scroll = None;
        }
        Some(place)
    }

    /// Follows the `prices` of the league: the rows and what the search finds keep their place while
    /// they refresh, for a player who reads `language`; another one gives them another order.
    fn follow(&mut self, prices: &PriceList, language: Language) {
        if self.rows.follow(prices) {
            self.search.renew();
        }
        if self.language.replace(language) != Some(language) {
            self.come_back(language);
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

    /// Unfolds the currency of the row `clicked`, in place of the one that was, or folds it.
    fn toggle_currency(&mut self, clicked: ClickedRow) {
        let is_open = |open: OpenCurrency| open.is(clicked.currency);
        self.open_currency = if self.open_currency.is_some_and(is_open) {
            None
        } else {
            self.offers.come_back(clicked.currency);
            Some(OpenCurrency {
                currency: clicked.currency,
                since: Instant::now(),
                under_top: clicked.under_top,
            })
        };
        self.scroll = Some(Scroll::To(clicked.scroll_to));
    }

    /// Opens the section of the title `clicked` at `now`, in seconds of `egui::InputState::time`: it
    /// goes up to the top of the list, wherever it was. Or folds it: its title goes back to where it
    /// was clicked.
    fn toggle_section(&mut self, clicked: ClickedTitle, now: f64) {
        let left = self.open_section.zip(clicked.open);
        let left = left.map(|(section, rows)| LeftSection {
            rows,
            currencies: self.currencies(section),
            open_currency: self.open_currency,
        });
        self.open_currency = None;
        let to = if self.open_section == Some(clicked.section) {
            self.open_section = None;
            let top = titles_height(clicked.place);
            let titles = titles_height(clicked.count);
            top - list::reachable(top - self.folds_back_to, titles, clicked.view_height)
        } else {
            self.open_section = Some(clicked.section);
            self.folds_back_to = clicked.under_top;
            self.rows.renew();
            0.0
        };
        self.scroll = Some(Scroll::With(Moving {
            clicked_at: now,
            place: clicked.place,
            from: clicked.under_top,
            to,
            left,
        }));
    }
}

impl Desk {
    /// Draws the market under its search, and opens or folds the section or the currency clicked; or
    /// what takes its place without the prices of the league, `missing`. What the offers of the
    /// currency unfolded ask of the application.
    pub(in crate::app) fn show_market(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        missing: Option<MissingPrices<'_>>,
    ) -> Option<DeskRequest> {
        let search = SearchField { i18n };
        if search.show(ui, &mut self.market_tab.search.typed) {
            self.market_tab.search_typed(i18n.language());
        }
        if let Some(missing) = missing {
            missing.show(ui, i18n);
            return None;
        }
        if let Some(prices) = self.session.complete_prices() {
            self.market_tab.follow(prices, i18n.language());
        }
        let now = ui.input(|input| input.time);
        let scroll_to = self.market_tab.scroll_at(now);
        let (clicked, _) = list::show(ui, scroll_to, |ui| match self.market_tab.search.found() {
            Some(found) => self.show_results(ui, found, i18n),
            None => self.show_sections(ui, i18n),
        });
        if clicked.is_some() || self.market_tab.moving().is_some() {
            ui.ctx().request_repaint();
        }
        let clicked = clicked?;
        match clicked {
            Clicked::Title(title) => self.market_tab.toggle_section(title, now),
            Clicked::Row(row) => self.market_tab.toggle_currency(row),
            Clicked::Offers(action) => return self.act_on_offers(action, Instant::now()),
        }
        None
    }

    /// Asks at `now` what the player clicked in the offers of the currency unfolded; what to send,
    /// when it is allowed.
    fn act_on_offers(&mut self, action: OffersAction, now: Instant) -> Option<DeskRequest> {
        let currency = self.market_tab.open_currency?.currency;
        let offers = self.market_tab.offers.of_mut(currency);
        let order = match action {
            OffersAction::Search => {
                let search = self.session.currency_search(&currency.id)?;
                self.gate.search(offers, search, now)
            }
            OffersAction::More => self.gate.more(offers),
            OffersAction::ReportBug => return Some(DeskRequest::BugReport),
        };
        order.map(DeskRequest::Search)
    }

    /// Draws the currencies `found`: those of the names, then those of each category, under its name;
    /// what was clicked.
    fn show_results(&self, ui: &mut Ui, found: &Found, i18n: &Translator) -> Option<Clicked> {
        if found.is_empty() {
            let text = self.market_tab.search.typed.trim();
            list::message(ui, &i18n.no_currency_found(text));
            return None;
        }
        let mut rows = CurrencyRows::new(ui, self, i18n);
        for listed in &found.by_name {
            rows.show(ui, listed.currency);
        }
        for (category, others) in &found.by_category {
            list::found_category(ui, &i18n.category(*category));
            for listed in others {
                rows.show(ui, listed.currency);
            }
        }
        rows.end(ui, None)
    }
}

#[cfg(test)]
mod tests;
