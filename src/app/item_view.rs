//! The blocks of the item shown, one under the other, and what they are drawn from: the
//! filters of its search, its estimated price and the reference of its suspicious offers.

use std::time::Duration;

use egui::{OpenUrl, Ui};

use crate::filters::{Filter, FilterKey, Filters};
use crate::i18n::Translator;
use crate::item::Item;
use crate::item_history::HistoryItem;
use crate::league::League;
use crate::offers_state::OffersState;
use crate::price::estimate::{self, Estimate, NoEstimate, Reference, Worth};
use crate::price::fixed::{FixedPrice, FoundUnique, NoFixedPrice};
use crate::price::{CurrencyPrice, Rates};
use crate::search_gate::SearchGate;
use crate::session::{ItemTrade, PricesState, Session, ShownItem};
use crate::settings::FilterSettings;
use crate::trade::query::{SearchFilters, Sellers};
use crate::trade::stat_checks::StatChecks;
use crate::trade::stat_filters::LineStats;
use crate::ui::{
    CurrencyBlock, ItemBlock, ItemBlockAction, LineFacts, OffersAction, OffersBlock, PriceBlock,
    SearchHelp, ShownLeague, Stats,
};

/// The filters of the search of the item of `trade`, the item `shown`: as the player set
/// them, or else by default, shaped by the `settings`.
pub(super) fn search_filters(
    trade: &ItemTrade,
    shown: &ShownItem,
    filters: &Filters,
    settings: FilterSettings,
) -> SearchFilters {
    let stats = shown_stats(trade, shown, settings);
    let (_, search) = every_filter(&stats, shown.line_stats(), filters);
    search
}

/// Whether the first search of the item shown by `session` is asked for
/// ([`ShownPrice::asks_first_search`]), with its filters as they are in the item history
/// (`entry`), shaped by the `settings`: an item whose offers block shows no search yet and that
/// its search would estimate. The price-check hotkey searches by itself there, and nowhere else.
pub(super) fn shown_item_asks_first_search(
    session: &Session,
    entry: &HistoryItem,
    settings: FilterSettings,
) -> bool {
    let Some(shown) = session.item() else {
        return false;
    };
    let Ok(item) = shown.parsed() else {
        return false;
    };
    let searched = search_filters(&session.trade(item), shown, &entry.filters, settings);
    ShownPrice::of(session, item, &entry.offers).asks_first_search(searched.compares_stats())
}

/// The stats of the item of `trade`, the item `shown`, its filters shaped by the `settings`:
/// built once a frame, for the item block and for the search alike.
fn shown_stats<'a>(
    trade: &ItemTrade<'a>,
    shown: &ShownItem,
    settings: FilterSettings,
) -> Stats<'a> {
    let facts = LineFacts {
        copied_lines: shown.lines(),
        line_stats: shown.line_stats(),
        tier_rolls: shown.tiers(),
    };
    Stats::new(trade.item(), facts, trade.filtered_base_type(), settings)
}

/// Every filter of the `stats` of an item, checked or not, as the player set them or else by
/// default, and the filters of its search they make with the `line_stats` of its lines
/// ([`search_filters`]).
fn every_filter(
    stats: &Stats<'_>,
    line_stats: &LineStats,
    filters: &Filters,
) -> (Vec<(FilterKey, Filter)>, SearchFilters) {
    let all = stats.filters(filters);
    let search = SearchFilters {
        states: filters.lit_states_of(stats.item()).collect(),
        ..line_stats.search_filters(&all)
    };
    (all, search)
}

/// The blocks of the item shown, one under the other: the item with its filters and its price, or
/// the block of a currency, then its offers when it can be searched.
pub(super) struct ItemView<'a> {
    pub(super) session: &'a Session,
    pub(super) shown: &'a ShownItem,
    pub(super) item: &'a Item,
    pub(super) offers: &'a OffersState,
    pub(super) gate: &'a SearchGate,
    pub(super) filters: &'a mut Filters,
    pub(super) stats_open: bool,
    pub(super) filter_settings: FilterSettings,
    /// The sellers whose offers the link of Check on trade asks for.
    pub(super) sellers: Sellers,
    /// The price-check hotkey starts by itself the first search of the items it copies.
    pub(super) hotkey_searches: bool,
    pub(super) prices: PricesState,
    /// The window has the bug report, which the hint of a failed search opens: the main
    /// window only.
    pub(super) has_bug_report: bool,
    /// How long ago the item was copied.
    pub(super) since_copy: Duration,
    pub(super) i18n: &'a Translator,
}

impl<'a> ItemView<'a> {
    /// Draws the blocks; what the player did in the item block and in the offers block. The
    /// Check on trade pill opens its link here.
    pub(super) fn show(mut self, ui: &mut Ui) -> (Option<ItemBlockAction>, Option<OffersAction>) {
        let trade = self.session.trade(self.item);
        let price = ShownPrice::of(self.session, self.item, self.offers);
        // Without a fixed price, the estimate tells the suspicious offers.
        let reference = reference(&price.fixed, self.session.worth())
            .or_else(|| Some(price.estimate.ok()?.reference(price.estimate_worth?)));
        let (action, help, asks_first_search) = match Priced::of(&trade, &price.fixed) {
            Priced::Currency {
                id,
                price: currency,
            } => {
                self.currency_block(id, currency).show(ui);
                // Its price never comes from its offers.
                (None, SearchHelp::Nothing, false)
            }
            Priced::Item(unique) => {
                let (action, searched) = self.show_item_block(ui, &trade);
                self.price_block(unique, price.estimate, searched.checks)
                    .show(ui);
                let asks_first_search = price.asks_first_search(searched.compares_stats);
                (action, searched.help, asks_first_search)
            }
        };
        if trade.search_kind().is_none() {
            if trade.must_identify() {
                OffersBlock::identify(ui, self.i18n);
            }
            return (action, None);
        }
        let offers_action = OffersBlock {
            offers: self.offers,
            gate: self.gate,
            help,
            reference,
            estimate_worth: price.estimate_worth,
            item: self.item,
            lines: self.shown.lines(),
            has_bug_report: self.has_bug_report,
            first_search_asked_since_copy: asks_first_search.then_some(self.since_copy),
            hotkey_searches: self.hotkey_searches,
            i18n: self.i18n,
        }
        .show(ui);
        (action, offers_action)
    }

    /// Draws the block of an item that isn't a currency; what the player did in it, and what the
    /// filters, as they were just left, search.
    fn show_item_block(
        &mut self,
        ui: &mut Ui,
        trade: &ItemTrade<'a>,
    ) -> (Option<ItemBlockAction>, BlockSearch) {
        let stats = shown_stats(trade, self.shown, self.filter_settings);
        let action = ItemBlock::new(&stats, self.filters, self.i18n)
            // The pill shows only when its link can be opened: the league and the search known.
            .tradable(trade.is_tradable())
            .stats_open(self.stats_open)
            .show(ui);
        // With the filters as the player just left them.
        let line_stats = self.shown.line_stats();
        let (all, searched) = every_filter(&stats, line_stats, self.filters);
        let block_search = BlockSearch {
            checks: StatChecks::of(&searched, line_stats, &all),
            compares_stats: searched.compares_stats(),
            // The tag of a state is a filter too.
            help: if all.is_empty() && self.item.states().is_empty() {
                SearchHelp::Link
            } else {
                SearchHelp::FiltersAndLink
            },
        };
        if action == Some(ItemBlockAction::CheckOnTrade)
            && let Some(url) = trade.url(searched, self.sellers)
        {
            ui.ctx().open_url(OpenUrl::new_tab(url));
        }
        (action, block_search)
    }

    /// The price block of an item that isn't a currency: the price of a `unique`, or the
    /// `estimate` of another item, whose filters compare its stats or not (`checks`).
    fn price_block(
        &self,
        unique: Result<(FoundUnique<'a>, Rates), NoFixedPrice>,
        estimate: Result<Estimate, NoEstimate>,
        checks: StatChecks,
    ) -> PriceBlock<'a> {
        PriceBlock {
            item: self.item,
            price: unique,
            estimate,
            checks,
            league: self.league(),
            i18n: self.i18n,
        }
    }

    /// The block of the currency `id` of the exchange, with its `price` or why it has none.
    fn currency_block(
        &self,
        id: &'a str,
        price: Result<&CurrencyPrice, NoFixedPrice>,
    ) -> CurrencyBlock<'a> {
        let snapshot = |currency| {
            let snapshot = self.session.snapshot(currency);
            snapshot.ok_or(NoFixedPrice::PricesUnknown)
        };
        CurrencyBlock {
            item: self.item,
            id,
            price: price.and_then(snapshot),
            league: self.league(),
            since_copy: self.since_copy,
            i18n: self.i18n,
        }
    }

    /// The league shown, with the state of its prices.
    fn league(&self) -> ShownLeague<'a> {
        ShownLeague {
            name: self.session.league().map(League::name),
            prices: self.prices,
        }
    }
}

/// What the item block makes of the search of its item.
struct BlockSearch {
    /// What its filters check of the stats of the item.
    checks: StatChecks,
    /// It compares some of these stats.
    compares_stats: bool,
    /// What the block has to change it, or to see its offers elsewhere.
    help: SearchHelp,
}

/// The fixed price of the item shown, by the block that shows it.
#[derive(Debug, PartialEq)]
enum Priced<'a> {
    /// An item of the currency exchange, by its id there, with its price or why it has none.
    Currency {
        id: &'a str,
        price: Result<&'a CurrencyPrice, NoFixedPrice>,
    },
    /// Another item: the price of a unique, or why it has none.
    Item(Result<(FoundUnique<'a>, Rates), NoFixedPrice>),
}

impl<'a> Priced<'a> {
    /// The `fixed` price of the item of `trade`. A lineage gem, which the trade site no longer
    /// lists on its exchange, is told by its price alone.
    fn of(trade: &ItemTrade<'a>, fixed: &Result<(FixedPrice<'a>, Rates), NoFixedPrice>) -> Self {
        match fixed {
            &Ok((FixedPrice::Currency(currency), _)) => Self::Currency {
                id: &currency.exchange_id,
                price: Ok(currency),
            },
            Ok((FixedPrice::Unique(unique), rates)) => Self::Item(Ok((unique.clone(), *rates))),
            &Err(no_price) => match trade.exchange_id() {
                Some(id) => Self::Currency {
                    id,
                    price: Err(no_price),
                },
                None => Self::Item(Err(no_price)),
            },
        }
    }
}

/// The price of the item shown, as its block shows it: fixed, or else estimated from its offers.
struct ShownPrice<'a> {
    item: &'a Item,
    /// Its fixed price with the rates of its prices, or why it has none.
    fixed: Result<(FixedPrice<'a>, Rates), NoFixedPrice>,
    /// What the currencies are worth to its estimate, when it is priced by its offers.
    estimate_worth: Option<Worth<'a>>,
    /// Its estimate from its offers, or why it has none.
    estimate: Result<Estimate, NoEstimate>,
    /// Its offers block shows no search of it ([`shows_no_search`]).
    shows_no_search: bool,
}

impl<'a> ShownPrice<'a> {
    /// The price of `item`, the item shown, with the prices of the league of `session` and its
    /// `offers`.
    fn of(session: &'a Session, item: &'a Item, offers: &OffersState) -> Self {
        let fixed = session.fixed_price(item);
        let estimate_worth = estimate_worth(offers, item, &fixed, session.worth());
        let estimate = shown_estimate(offers, item, estimate_worth);
        Self {
            item,
            fixed,
            estimate_worth,
            estimate,
            shows_no_search: shows_no_search(offers),
        }
    }

    /// Whether the first search of the item is asked for: its offers block shows no search of
    /// it, and its search, which `compares_stats` or not, would estimate it
    /// ([`estimate::is_estimated_by_search`]), as the line under the dashes of its price block
    /// asks. The search block beats there, and the price-check hotkey searches by itself there
    /// ([`shown_item_asks_first_search`]).
    fn asks_first_search(&self, compares_stats: bool) -> bool {
        let Err(no_price) = self.fixed else {
            return false;
        };
        self.shows_no_search
            && estimate::is_estimated_by_search(self.item, no_price, compares_stats)
    }
}

/// Whether the offers block shows no search of the item of `offers` ([`OffersState::Idle`]).
/// Once a search is shown, the search block of a failure or of a wait beats no more, nor the
/// refresh block of its offers.
fn shows_no_search(offers: &OffersState) -> bool {
    match offers {
        OffersState::Idle => true,
        OffersState::Searching(_)
        | OffersState::Found(_)
        | OffersState::Failed(_)
        | OffersState::Limited(_) => false,
    }
}

/// The price of one item that tells a suspicious offer: the price of a fixed-name item, with
/// the `worth` of the currencies of its prices; none for a price of low reliability, a unique
/// on too few offers or an item of the currency exchange on too few units exchanged, which would
/// tell honest offers. Both come from the prices of the league shown: the rates beside the fixed
/// price are those of `worth`, which also prices the other currencies.
fn reference<'a>(
    fixed_price: &Result<(FixedPrice, Rates), NoFixedPrice>,
    worth: Option<Worth<'a>>,
) -> Option<Reference<'a>> {
    let exalted = match fixed_price {
        Ok((FixedPrice::Currency(currency), _)) => currency.trusted_exalted()?,
        Ok((FixedPrice::Unique(FoundUnique::Known(unique)), _)) => unique.trusted_exalted()?,
        Ok((FixedPrice::Unique(FoundUnique::OneOf(_)), _)) | Err(_) => return None,
    };
    Some(Reference {
        exalted,
        worth: worth?,
    })
}

/// The `worth` of the currencies with the prices of the league, when `item`, the item shown, is
/// priced by its `offers`: when the search they answer estimates it
/// ([`estimate::is_estimated_by_search`]); none otherwise.
fn estimate_worth<'a>(
    offers: &OffersState,
    item: &Item,
    fixed_price: &Result<(FixedPrice, Rates), NoFixedPrice>,
    worth: Option<Worth<'a>>,
) -> Option<Worth<'a>> {
    let Err(no_price) = fixed_price else {
        return None;
    };
    if !estimate::is_estimated_by_search(item, *no_price, offers.compared_stats()) {
        return None;
    }
    worth
}

/// The estimated price of `item`, the item shown, from the first page of the `offers` of its
/// search, with the `estimate_worth` of the currencies when it is priced by its offers; or why
/// it has none, a search under way first, whatever it will find.
fn shown_estimate(
    offers: &OffersState,
    item: &Item,
    estimate_worth: Option<Worth>,
) -> Result<Estimate, NoEstimate> {
    let items = match offers {
        OffersState::Found(items) => items,
        OffersState::Searching(_) => return Err(NoEstimate::Searching),
        OffersState::Idle | OffersState::Failed(_) | OffersState::Limited(_) => {
            return Err(NoEstimate::NotSearched);
        }
    };
    let Some(worth) = estimate_worth else {
        return Err(NoEstimate::NotSearched);
    };
    let searched_catalyst = offers.searched_catalyst(item);
    // The next offers loaded don't move it.
    let first_page = items.offers.get(..items.first_page).unwrap_or_default();
    Estimate::of(first_page, items.total, worth, searched_catalyst)
        .ok_or_else(|| estimate::no_estimate_reason(first_page, worth, searched_catalyst))
}

#[cfg(test)]
mod tests;
