//! The rows of the currencies of the market, drawn one after the other, what the open one unfolds
//! under its own: its days, then its offers.

use std::time::{Instant, SystemTime};

use egui::{Rect, Ui, vec2};

use super::Clicked;
use super::moving::LeftSection;
use crate::app::desk::Desk;
use crate::app::item_view::shown_league;
use crate::exchange_currencies::ExchangeCurrency;
use crate::i18n::Translator;
use crate::price::fixed::NoFixedPrice;
use crate::ui::list::{self, Fold};
use crate::ui::{
    self, CATEGORY_TITLE_HEIGHT, MARKET_ROW_HEIGHT, MarketRow, OffersAction, OffersBlock,
    RisingRow, RowState, SearchHelp, SectionMotion, ShownLeague, UnfoldedCurrency,
};

/// The currency unfolded, one at a time.
#[derive(Debug, Clone, Copy)]
pub(super) struct OpenCurrency {
    pub(super) currency: &'static ExchangeCurrency,
    /// When it unfolded: its bars rise from then.
    pub(super) since: Instant,
    /// How far under the top of the list its row was then, where the list has the room to keep it.
    pub(super) under_top: f32,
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
    /// How far under the top of the list it was.
    pub(super) under_top: f32,
    /// Where the list scrolls so that it stays there, the currency that was open folded.
    pub(super) scroll_to: f32,
}

/// How the rows of a section that opens rise.
#[derive(Debug, Clone, Copy)]
struct Rising {
    motion: SectionMotion,
    /// How many of them the list has room for.
    rows_in_view: f32,
}

/// The rows of a list, one gray out of two, drawn one after the other.
pub(super) struct CurrencyRows<'a> {
    /// The prices and the offers.
    desk: &'a Desk,
    league: ShownLeague<'a>,
    /// The currency unfolded, in these rows or not.
    open: Option<OpenCurrency>,
    i18n: &'a Translator,
    /// The top of the list, which scrolls, and what is in view of it.
    list_top: f32,
    view: Rect,
    /// How they rise, in a section that opens.
    rising: Option<Rising>,
    /// How many were drawn, those out of view among them.
    drawn: usize,
    /// The height of what is unfolded over the next one, and of the section that folds over it.
    unfolded: f32,
    /// From where the list leaves the room of its whole view, for the row of the open currency to stay
    /// where it unfolded, however little is under it.
    room_from: Option<f32>,
    clicked: Option<Clicked>,
}

impl<'a> CurrencyRows<'a> {
    /// Rows of a list whose top is that of `ui`, none drawn yet, with what `desk` knows.
    pub(super) fn new(ui: &Ui, desk: &'a Desk, i18n: &'a Translator) -> Self {
        let session = &desk.session;
        Self {
            desk,
            league: shown_league(session, session.prices_state(SystemTime::now())),
            open: desk.market_tab.open_currency,
            i18n,
            list_top: ui.cursor().top(),
            view: ui.clip_rect(),
            rising: None,
            drawn: 0,
            unfolded: 0.0,
            room_from: None,
            clicked: None,
        }
    }

    /// Draws the row of `currency`, if it is in view, and what it unfolds when it is the one open.
    pub(super) fn show(&mut self, ui: &mut Ui, currency: &'static ExchangeCurrency) {
        let mut state = RowState::Folded {
            is_even: self.drawn.is_multiple_of(2),
        };
        let rise = self.rising.map_or(RisingRow::ARRIVED, |rising| {
            rising.motion.row(self.drawn, rising.rows_in_view)
        });
        self.drawn += 1;
        let mut row = list::allocate_row(ui, MARKET_ROW_HEIGHT);
        let open = self.open.filter(|open| open.is(currency));
        if open.is_none() && !ui.is_rect_visible(row) {
            return;
        }
        // Its place once the currency open is folded.
        let place = row.top() - self.list_top - self.unfolded;
        let snapshot = self.desk.session.currency_snapshot(&currency.id);
        if let Some(open) = open {
            state = RowState::Open;
            self.room_from = Some(row.top() - open.under_top);
            let unfolded = UnfoldedCurrency {
                // The list is drawn with every price of the league.
                price: snapshot.as_ref().ok_or(NoFixedPrice::NotPriced),
                stack: None,
                league: self.league,
                since_shown: open.since.elapsed(),
                i18n: self.i18n,
            };
            let offers_block = self.offers_block(currency);
            row = self.unfold(ui, row, |ui| {
                unfolded.show(ui);
                offers_block?.show(ui)
            });
        }
        let market_row = MarketRow {
            currency,
            snapshot,
            i18n: self.i18n,
        };
        row = row.translate(vec2(0.0, rise.under));
        let show = |ui: &mut Ui| {
            ui.multiply_opacity(rise.opacity);
            market_row.show(ui, row, state)
        };
        if ui.push_id(&currency.id, show).inner {
            let under_top = row.top() - self.view.top();
            self.clicked = Some(Clicked::Row(ClickedRow {
                currency,
                under_top,
                scroll_to: place - under_top,
            }));
        }
    }

    /// Draws the rows of the `currencies` of the open section, under its title.
    pub(super) fn show_section(&mut self, ui: &mut Ui, currencies: &[&'static ExchangeCurrency]) {
        list::under_title(ui, CATEGORY_TITLE_HEIGHT, |ui| {
            for currency in currencies {
                self.show(ui, currency);
            }
        });
        list::allocate_row(ui, list::GAP);
    }

    /// Draws the rows of the `currencies` of the section that opens, at this moment of its `motion`:
    /// the room they have so far, where each one rises to its place.
    pub(super) fn rise(
        &mut self,
        ui: &mut Ui,
        currencies: &[&'static ExchangeCurrency],
        motion: SectionMotion,
    ) {
        #[expect(clippy::cast_precision_loss, reason = "the currencies of a category")]
        let height = currencies.len() as f32 * MARKET_ROW_HEIGHT;
        let view = self.view.height();
        self.rising = Some(Rising {
            motion,
            rows_in_view: (height.min(view) / MARKET_ROW_HEIGHT).ceil(),
        });
        let fold = Fold {
            hidden: 0.0,
            height: motion.unrolled((height + list::GAP).min(view)),
        };
        list::folded(ui, fold, |ui| {
            let width = ui.available_width();
            ui::fill_dark(
                ui,
                Rect::from_min_size(ui.cursor().min, vec2(width, height)),
            );
            for currency in currencies {
                self.show(ui, currency);
            }
        });
    }

    /// Draws what shows of the section `left` at this moment of its `motion`, over the next rows or
    /// under them; a click in it does nothing any more.
    pub(super) fn fold_away(&mut self, ui: &mut Ui, left: &LeftSection, motion: SectionMotion) {
        let fold = Fold {
            height: motion.folded(left.rows.fold.height),
            ..left.rows.fold
        };
        // The section that opens may have the same currencies.
        ui.push_id("left", |ui| {
            list::folded(ui, fold, |ui| {
                let mut rows = Self::new(ui, self.desk, self.i18n);
                rows.open = left.open_currency;
                for currency in &left.currencies {
                    rows.show(ui, currency);
                }
            });
        });
        self.unfolded += fold.height;
    }

    /// The block of the offers of `currency`; none for one that can't be searched.
    fn offers_block(&self, currency: &ExchangeCurrency) -> Option<OffersBlock<'a>> {
        self.desk.session.currency_search(&currency.id)?;
        Some(OffersBlock {
            offers: self.desk.market_tab.offers.of(currency),
            gate: &self.desk.gate,
            help: SearchHelp::Nothing,
            compared: None,
            has_bug_report: true,
            // The hotkey searches the items it copies alone.
            first_search_asked_since_shown: None,
            hotkey_searches: false,
            i18n: self.i18n,
        })
    }

    /// Draws by `add` what is unfolded under its `row`, and keeps what was clicked in its offers;
    /// where that row is held while it scrolls, under the title of its category if it has one.
    fn unfold(
        &mut self,
        ui: &mut Ui,
        row: Rect,
        add: impl FnOnce(&mut Ui) -> Option<OffersAction>,
    ) -> Rect {
        let top = ui.clip_rect().top();
        // A row over this one may have been clicked.
        if let Some(action) = list::under_title(ui, MARKET_ROW_HEIGHT, add) {
            self.clicked = Some(Clicked::Offers(action));
        }
        let gap = list::allocate_row(ui, list::GAP);
        ui::fill_dark(ui, gap);
        self.unfolded = gap.bottom() - row.bottom();
        list::held_title(row, top, gap.bottom())
    }

    /// Ends the list, with the room to scroll the title the rows are under to the top, `title_top` in
    /// the window, if they have one; what was clicked, if anything.
    pub(super) fn end(self, ui: &mut Ui, title_top: Option<f32>) -> Option<Clicked> {
        let bottom = ui.cursor().top();
        let room_from = title_top.into_iter().chain(self.room_from);
        if let Some(from) = room_from.reduce(f32::max) {
            list::leave_room(ui, from, self.view);
        }
        let Clicked::Row(mut clicked) = self.clicked? else {
            return self.clicked;
        };
        if self.open.is_some_and(|open| open.is(clicked.currency)) {
            // What is left once it is folded, with the room of the title.
            let view = self.view.height();
            let rows = bottom - self.unfolded;
            let end = title_top.map_or(rows, |title_top| rows.max(title_top + view));
            clicked.scroll_to = list::reachable(clicked.scroll_to, end - self.list_top, view);
        }
        clicked.scroll_to = clicked.scroll_to.max(0.0);
        Some(Clicked::Row(clicked))
    }
}
