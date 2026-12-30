//! The rows of the currencies of the market, drawn one after the other, what the open one unfolds
//! under its own.

use std::time::{Instant, SystemTime};

use egui::{Rect, Ui};

use crate::app::item_view::shown_league;
use crate::exchange_currencies::ExchangeCurrency;
use crate::i18n::Translator;
use crate::price::fixed::NoFixedPrice;
use crate::session::Session;
use crate::ui::{
    self, MARKET_ROW_HEIGHT, MarketRow, RowState, ShownLeague, UnfoldedCurrency, list,
};

/// The currency unfolded, one at a time.
#[derive(Debug, Clone, Copy)]
pub(super) struct OpenCurrency {
    pub(super) currency: &'static ExchangeCurrency,
    /// When it unfolded: its bars rise from then.
    pub(super) since: Instant,
}

impl OpenCurrency {
    /// Whether it is `currency`.
    pub(super) fn is(self, currency: &ExchangeCurrency) -> bool {
        self.currency.id == currency.id
    }
}

/// A row clicked, to unfold its currency or fold it.
#[derive(Debug, Clone, Copy)]
pub(super) struct ClickedRow {
    pub(super) currency: &'static ExchangeCurrency,
    /// Where the list scrolls so that the row stays under the pointer, the currency that was open
    /// folded.
    pub(super) scroll_to: f32,
}

/// The rows of a list, one gray out of two, drawn one after the other.
pub(super) struct CurrencyRows<'a> {
    session: &'a Session,
    league: ShownLeague<'a>,
    open: Option<OpenCurrency>,
    i18n: &'a Translator,
    /// The top of the list, which scrolls, and what is in view of it.
    list_top: f32,
    view: Rect,
    /// How many were drawn, those out of view among them.
    drawn: usize,
    /// The height of what is unfolded over the next one.
    unfolded: f32,
    clicked: Option<ClickedRow>,
}

impl<'a> CurrencyRows<'a> {
    /// Rows of a list whose top is that of `ui`, none drawn yet, with the prices of `session`; the
    /// currency `open` among them unfolds.
    pub(super) fn new(
        ui: &Ui,
        session: &'a Session,
        open: Option<OpenCurrency>,
        i18n: &'a Translator,
    ) -> Self {
        Self {
            session,
            league: shown_league(session, session.prices_state(SystemTime::now())),
            open,
            i18n,
            list_top: ui.cursor().top(),
            view: ui.clip_rect(),
            drawn: 0,
            unfolded: 0.0,
            clicked: None,
        }
    }

    /// Draws the row of `currency`, if it is in view, and what it unfolds when it is the one open.
    pub(super) fn show(&mut self, ui: &mut Ui, currency: &'static ExchangeCurrency) {
        let mut state = RowState::Folded {
            is_even: self.drawn.is_multiple_of(2),
        };
        self.drawn += 1;
        let mut row = list::allocate_row(ui, MARKET_ROW_HEIGHT);
        let open = self.open.filter(|open| open.is(currency));
        if open.is_none() && !ui.is_rect_visible(row) {
            return;
        }
        // Its place once the currency open is folded.
        let place = row.top() - self.list_top - self.unfolded;
        let snapshot = self.session.currency_snapshot(&currency.id);
        if let Some(open) = open {
            state = RowState::Open;
            let unfolded = UnfoldedCurrency {
                // The list is drawn with every price of the league.
                price: snapshot.as_ref().ok_or(NoFixedPrice::NotPriced),
                stack: None,
                league: self.league,
                since_shown: open.since.elapsed(),
                i18n: self.i18n,
            };
            row = self.unfold(ui, row, &unfolded);
        }
        let market_row = MarketRow {
            currency,
            snapshot,
            i18n: self.i18n,
        };
        let show = |ui: &mut Ui| market_row.show(ui, row, state);
        if ui.push_id(&currency.id, show).inner {
            self.clicked = Some(ClickedRow {
                currency,
                scroll_to: place - (row.top() - self.view.top()),
            });
        }
    }

    /// Draws what is `unfolded` under its `row`; where that row is held while it scrolls, under the
    /// title of its category if it has one.
    fn unfold(&mut self, ui: &mut Ui, row: Rect, unfolded: &UnfoldedCurrency<'_>) -> Rect {
        let top = ui.clip_rect().top();
        list::under_title(ui, MARKET_ROW_HEIGHT, |ui| unfolded.show(ui));
        let gap = list::allocate_row(ui, list::GAP);
        ui::fill_gap(ui, gap);
        self.unfolded = gap.bottom() - row.bottom();
        list::held_title(row, top, gap.bottom())
    }

    /// The row clicked, if any, once the list is drawn down to `bottom`; `title_top`, the top of the
    /// title the rows are under, which has the room to go up to the top of the list.
    pub(super) fn clicked(self, title_top: f32, bottom: f32) -> Option<ClickedRow> {
        let mut clicked = self.clicked?;
        if self.open.is_some_and(|open| open.is(clicked.currency)) {
            // Folded, the list may end before: egui would bounce back from there.
            let end = bottom - self.unfolded - self.view.height();
            clicked.scroll_to = clicked.scroll_to.min(end.max(title_top) - self.list_top);
        }
        clicked.scroll_to = clicked.scroll_to.max(0.0);
        Some(clicked)
    }
}
