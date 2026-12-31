//! The blocks of the item shown, one under the other, and what they are drawn from: the
//! filters of its search, its estimated price and the reference of its suspicious offers.

use std::time::{Duration, SystemTime};

use egui::{OpenUrl, Ui, Vec2};

use crate::filters::{Filter, FilterKey, Filters};
use crate::i18n::Translator;
use crate::item::Item;
use crate::item_history::HistoryItem;
use crate::league::League;
use crate::offers_state::OffersState;
use crate::price::Rates;
use crate::price::currency_snapshot::CurrencySnapshot;
use crate::price::estimate::{self, Estimate, NoEstimate, Reference, Worth};
use crate::price::fixed::{Candidate, FixedPrice, FoundUnique, NoFixedPrice};
use crate::price::item_price::{ItemPrice, UniqueSnapshot};
use crate::search_gate::SearchGate;
use crate::session::{ItemTrade, PricesState, ReadItem, Session};
use crate::settings::FilterSettings;
use crate::trade::query::{SearchFilters, Sellers};
use crate::trade::stat_checks::StatChecks;
use crate::trade::stat_filters::LineStats;
use crate::ui::{
    BlockPrice, ComparedItem, CurrencyBlock, HistoryRow, ItemBlock, ItemBlockAction, LineFacts,
    OffersAction, OffersBlock, PriceBlock, RowPrice, SearchHelp, ShownLeague, Stats, TitlePlace,
};

/// The filters of the search of the item of `trade`, as `read`: as the player set
/// them, or else by default, shaped by the `settings`.
pub(super) fn search_filters(
    trade: &ItemTrade,
    read: &ReadItem,
    filters: &Filters,
    settings: FilterSettings,
) -> SearchFilters {
    let stats = item_stats(trade, read, settings);
    let (_, search) = every_filter(&stats, read.line_stats(), filters);
    search
}

/// Whether the first search of the item `entry` is asked for ([`LivePrice::asks_first_search`]),
/// with its filters as the player left them, shaped by the `settings`: an item whose offers block
/// shows no search yet and that its search would estimate. The price-check hotkey searches by
/// itself there, and nowhere else.
pub(super) fn asks_first_search(
    session: &Session,
    entry: &HistoryItem,
    settings: FilterSettings,
) -> bool {
    let item = entry.item();
    let trade = session.trade(item);
    let searched = search_filters(&trade, entry.read(), &entry.filters, settings);
    LivePrice::of(session, item, &entry.offers).asks_first_search(searched.compares_stats())
}

/// What `item` is worth with what `session` knows now, or from its `offers`; none while neither
/// gives a price, and for an unidentified unique, which several may be.
pub(super) fn known_price(
    session: &Session,
    item: &Item,
    offers: &OffersState,
) -> Option<ItemPrice> {
    match LivePrice::of(session, item, offers).to_show(session) {
        PriceToShow::Priced(price) => Some(price),
        PriceToShow::OneOf { .. } | PriceToShow::Missing { .. } => None,
    }
}

/// The row of the item `entry` in the item history, at `now`, with what `session` knows.
pub(super) fn history_row<'a>(
    session: &'a Session,
    entry: &'a HistoryItem,
    now: SystemTime,
    i18n: &'a Translator,
) -> HistoryRow<'a> {
    let item = entry.item();
    let (exchange_id, price) = match entry.price() {
        // A lineage gem, which the trade site no longer lists on its exchange, is told by its price
        // alone.
        Some(price @ ItemPrice::Currency { id, .. }) => (Some(id.as_str()), RowPrice::Known(price)),
        price => {
            let trade = session.trade(item);
            let without_price = || missing_price(session, &trade, &entry.offers);
            let price = price.map_or_else(without_price, RowPrice::Known);
            (trade.exchange_id(), price)
        }
    };
    HistoryRow {
        item,
        exchange_id,
        price,
        age: now.duration_since(entry.copied_at()).unwrap_or_default(),
        i18n,
    }
}

/// Why the item of `trade` has no price on its row: an item its `offers` would price, when the trade
/// site can search it, by where its search stands, whatever its filters.
fn missing_price<'a>(
    session: &Session,
    trade: &ItemTrade<'_>,
    offers: &OffersState,
) -> RowPrice<'a> {
    let item = trade.item();
    let no_price = match session.fixed_price(item) {
        Ok((FixedPrice::Unique(FoundUnique::OneOf(candidates)), _)) => {
            return RowPrice::OneOf(candidates.len());
        }
        // Not kept yet: the next event of the prices keeps it.
        Ok((FixedPrice::Unique(FoundUnique::Known(_)) | FixedPrice::Currency(_), _)) => {
            return RowPrice::NoPriceYet;
        }
        Err(no_price) => no_price,
    };
    let may_be_estimated = estimate::is_estimated_by_search(item, no_price, true);
    if !may_be_estimated || trade.search_kind().is_none() {
        return RowPrice::NoPriceYet;
    }
    match offers {
        OffersState::Searching(_) => RowPrice::Searching,
        OffersState::Found(_) => RowPrice::NoEstimate,
        OffersState::Idle
        | OffersState::Failed(_)
        | OffersState::Limited(_)
        | OffersState::Forgotten(_) => RowPrice::NotSearched,
    }
}

/// The stats of the item of `trade`, as `read`, its filters shaped by the `settings`: built once a
/// frame, for the item block and for the search alike.
fn item_stats<'a>(trade: &ItemTrade<'a>, read: &ReadItem, settings: FilterSettings) -> Stats<'a> {
    let facts = LineFacts {
        copied_lines: read.lines(),
        line_stats: read.line_stats(),
        tier_rolls: read.tiers(),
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
    pub(super) read: &'a ReadItem,
    /// Its price at its copy, which its blocks show; none while it isn't known.
    pub(super) kept_price: Option<ItemPrice>,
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
    /// How long ago the item showed in the window.
    pub(super) since_shown: Duration,
    pub(super) title_place: TitlePlace,
    pub(super) i18n: &'a Translator,
}

impl<'a> ItemView<'a> {
    /// Draws the blocks, which touch each other; what the player did in the item block and in the
    /// offers block. The Check on trade pill opens its link here.
    pub(super) fn show(mut self, ui: &mut Ui) -> (Option<ItemBlockAction>, Option<OffersAction>) {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let item = self.read.item();
        let trade = self.session.trade(item);
        let live = LivePrice::of(self.session, item, self.offers);
        // The offers are of now: compared with the price of now, whatever that of the copy.
        // Without a fixed price, the estimate tells the suspicious ones.
        let reference = reference(&live.fixed, self.session.worth())
            .or_else(|| Some(live.estimate.ok()?.reference(live.estimate_worth?)));
        let price = match self.kept_price.take() {
            Some(price) => PriceToShow::Priced(price),
            None => live.to_show(self.session),
        };
        let (action, help, asks_first_search) = match Priced::of(&trade, price) {
            Priced::Currency { id, price } => {
                self.currency_block(&id, price).show(ui);
                // Its price never comes from its offers.
                (None, SearchHelp::Nothing, false)
            }
            Priced::Item(price) => {
                let (action, searched) = self.show_item_block(ui, &trade);
                self.price_block(price, searched.checks).show(ui);
                let asks_first_search = live.asks_first_search(searched.compares_stats);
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
            compared: Some(ComparedItem {
                item,
                lines: self.read.lines(),
                reference,
                estimate_worth: live.estimate_worth,
            }),
            has_bug_report: self.has_bug_report,
            first_search_asked_since_shown: asks_first_search.then_some(self.since_shown),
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
        let stats = item_stats(trade, self.read, self.filter_settings);
        let action = ItemBlock::new(&stats, self.filters, self.i18n)
            // The pill shows only when its link can be opened: the league and the search known.
            .tradable(trade.is_tradable())
            .stats_open(self.stats_open)
            .title_place(self.title_place)
            .show(ui);
        // With the filters as the player just left them.
        let line_stats = self.read.line_stats();
        let (all, searched) = every_filter(&stats, line_stats, self.filters);
        let block_search = BlockSearch {
            checks: StatChecks::of(&searched, line_stats, &all),
            compares_stats: searched.compares_stats(),
            // The tag of a state is a filter too.
            help: if all.is_empty() && self.read.item().states().is_empty() {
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

    /// The price block of an item that isn't a currency, at `price`, whose filters compare its
    /// stats or not (`checks`).
    fn price_block(&self, price: BlockPrice<'a>, checks: StatChecks) -> PriceBlock<'a> {
        PriceBlock {
            item: self.read.item(),
            price,
            checks,
            league: self.league(),
            i18n: self.i18n,
        }
    }

    /// The block of the currency `id` of the exchange, with its `price` or why it has none.
    fn currency_block<'b>(
        &'b self,
        id: &'b str,
        price: Result<Box<CurrencySnapshot>, NoFixedPrice>,
    ) -> CurrencyBlock<'b> {
        CurrencyBlock {
            item: self.read.item(),
            id,
            price: price.map(|snapshot| *snapshot),
            league: self.league(),
            since_shown: self.since_shown,
            title_place: self.title_place,
            i18n: self.i18n,
        }
    }

    /// The league shown, with the state of its prices.
    fn league(&self) -> ShownLeague<'a> {
        shown_league(self.session, self.prices)
    }
}

/// The league shown by `session`, with the state of its `prices`.
pub(super) fn shown_league(session: &Session, prices: PricesState) -> ShownLeague<'_> {
    ShownLeague {
        name: session.league().map(League::name),
        prices,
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

/// The price of an item its blocks show, or why it has none.
#[derive(Debug, PartialEq)]
enum PriceToShow<'a> {
    Priced(ItemPrice),
    /// An unidentified unique: each of those it can be, with the rates of their prices.
    OneOf {
        candidates: Vec<Candidate<'a>>,
        rates: Rates,
    },
    /// Neither a fixed price nor an estimate, for these reasons.
    Missing {
        no_price: NoFixedPrice,
        no_estimate: NoEstimate,
    },
}

/// The price of the item shown, by the block that shows it.
#[derive(Debug, PartialEq)]
enum Priced<'a> {
    /// An item of the currency exchange, by its id there, with its price or why it has none.
    Currency {
        id: String,
        price: Result<Box<CurrencySnapshot>, NoFixedPrice>,
    },
    /// Another item.
    Item(BlockPrice<'a>),
}

impl<'a> Priced<'a> {
    /// The `price` of the item of `trade`. A lineage gem, which the trade site no longer lists on
    /// its exchange, is told by its price alone.
    fn of(trade: &ItemTrade, price: PriceToShow<'a>) -> Self {
        match price {
            PriceToShow::Priced(ItemPrice::Currency { id, snapshot }) => Self::Currency {
                id,
                price: Ok(snapshot),
            },
            PriceToShow::Priced(ItemPrice::Unique(unique)) => {
                Self::Item(BlockPrice::Unique(unique))
            }
            PriceToShow::Priced(ItemPrice::Estimated(estimate)) => {
                Self::Item(BlockPrice::Estimated(estimate))
            }
            PriceToShow::OneOf { candidates, rates } => {
                Self::Item(BlockPrice::Candidates { candidates, rates })
            }
            PriceToShow::Missing {
                no_price,
                no_estimate,
            } => match trade.exchange_id() {
                Some(id) => Self::Currency {
                    id: id.to_owned(),
                    price: Err(no_price),
                },
                None => Self::Item(BlockPrice::Missing {
                    no_price,
                    no_estimate,
                }),
            },
        }
    }
}

/// The price of an item with what is known now: fixed, or else estimated from its offers.
struct LivePrice<'a> {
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

impl<'a> LivePrice<'a> {
    /// The price of `item` with the prices of the league of `session` and its `offers`.
    fn of(session: &'a Session, item: &'a Item, offers: &OffersState) -> Self {
        let fixed = session.fixed_price(item);
        let estimate_worth = estimate_worth(offers, item, &fixed, session.worth());
        let estimate = offers_estimate(offers, item, estimate_worth);
        Self {
            item,
            fixed,
            estimate_worth,
            estimate,
            shows_no_search: shows_no_search(offers),
        }
    }

    /// What the blocks show of it when none is kept, `session` giving the days of a currency.
    fn to_show(&self, session: &Session) -> PriceToShow<'a> {
        let missing = |no_price, no_estimate| PriceToShow::Missing {
            no_price,
            no_estimate,
        };
        match &self.fixed {
            Ok((FixedPrice::Currency(currency), _)) => match session.snapshot(currency) {
                Some(snapshot) => PriceToShow::Priced(ItemPrice::Currency {
                    id: currency.exchange_id.clone(),
                    snapshot: Box::new(snapshot),
                }),
                None => missing(NoFixedPrice::PricesUnknown, NoEstimate::NotSearched),
            },
            Ok((FixedPrice::Unique(FoundUnique::Known(unique)), rates)) => {
                PriceToShow::Priced(ItemPrice::Unique(UniqueSnapshot::of(unique, *rates)))
            }
            Ok((FixedPrice::Unique(FoundUnique::OneOf(candidates)), rates)) => PriceToShow::OneOf {
                candidates: candidates.clone(),
                rates: *rates,
            },
            &Err(no_price) => match self.estimate {
                Ok(estimate) => PriceToShow::Priced(ItemPrice::Estimated(estimate)),
                Err(no_estimate) => missing(no_price, no_estimate),
            },
        }
    }

    /// Whether the first search of the item is asked for: its offers block shows no search of
    /// it, and its search, which `compares_stats` or not, would estimate it
    /// ([`estimate::is_estimated_by_search`]), as the line under the dashes of its price block
    /// asks. The search block beats there, and the price-check hotkey searches by itself there
    /// ([`asks_first_search`]).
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
        | OffersState::Limited(_)
        | OffersState::Forgotten(_) => false,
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

/// The `worth` of the currencies with the prices of the league, when `item` is priced by its
/// `offers`: when the search they answer estimates it ([`estimate::is_estimated_by_search`]);
/// none otherwise.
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

/// The estimated price of `item` from the first page of the `offers` of its search, with the
/// `estimate_worth` of the currencies when it is priced by its offers; or why it has none, a
/// search under way first, whatever it will find.
fn offers_estimate(
    offers: &OffersState,
    item: &Item,
    estimate_worth: Option<Worth>,
) -> Result<Estimate, NoEstimate> {
    let items = match offers {
        OffersState::Found(items) => items,
        OffersState::Searching(_) => return Err(NoEstimate::Searching),
        OffersState::Idle
        | OffersState::Failed(_)
        | OffersState::Limited(_)
        | OffersState::Forgotten(_) => {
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
