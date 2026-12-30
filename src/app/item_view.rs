//! The blocks of the item shown, one under the other, and what they are drawn from: the
//! filters of its search, its estimated price and the reference of its suspicious offers.

use std::time::Duration;

use egui::{OpenUrl, Ui};

use crate::filters::{Filter, FilterKey, Filters};
use crate::i18n::Translator;
use crate::item::Item;
use crate::league::League;
use crate::offers_state::OffersState;
use crate::price::Rates;
use crate::price::estimate::{self, Estimate, NoEstimate, Reference, Worth};
use crate::price::fixed::{FixedPrice, NoFixedPrice};
use crate::recent_items::ShownSearch;
use crate::search_gate::SearchGate;
use crate::session::{ItemTrade, PricesState, Session, ShownItem};
use crate::settings::FilterSettings;
use crate::trade::query::{SearchFilters, SearchKind, Sellers};
use crate::trade::stat_checks::StatChecks;
use crate::trade::stat_filters::LineStats;
use crate::ui::{
    ItemBlock, ItemBlockAction, LineFacts, OffersAction, OffersBlock, PriceBlock, ShownLeague,
    Stats,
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
/// ([`ShownPrice::asks_first_search`]), with the filters of `search` as they are, shaped by the
/// `settings`: an item whose offers block shows no search yet and that its search would
/// estimate. The price-check hotkey searches by itself there, and nowhere else.
pub(super) fn shown_item_asks_first_search(
    session: &Session,
    search: &ShownSearch,
    settings: FilterSettings,
) -> bool {
    let Some(shown) = session.item() else {
        return false;
    };
    let Ok(item) = shown.parsed() else {
        return false;
    };
    let searched = search_filters(&session.trade(item), shown, &search.filters, settings);
    ShownPrice::of(session, item, &search.offers).asks_first_search(searched.compares_stats())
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

/// The blocks of the item shown, one under the other: the item with its filters, its price,
/// and its offers when it can be searched (`kind`).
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
    pub(super) kind: Option<SearchKind>,
    /// The window has the bug report, which the hint of a failed search opens: the main
    /// window only.
    pub(super) has_bug_report: bool,
    /// How long ago the item was copied.
    pub(super) since_copy: Duration,
    pub(super) i18n: &'a Translator,
}

impl ItemView<'_> {
    /// Draws the blocks; what the player did in the item block and in the offers block. The
    /// Check on trade pill opens its link here.
    pub(super) fn show(self, ui: &mut Ui) -> (Option<ItemBlockAction>, Option<OffersAction>) {
        let Self {
            session,
            shown,
            item,
            offers,
            gate,
            filters,
            stats_open,
            filter_settings,
            sellers,
            hotkey_searches,
            prices,
            kind,
            has_bug_report,
            since_copy,
            i18n,
        } = self;
        let trade = session.trade(item);
        let price = ShownPrice::of(session, item, offers);
        // Without a fixed price, the estimate tells the suspicious offers.
        let reference = reference(&price.fixed, session.worth())
            .or(price.estimate.ok().map(|estimate| estimate.reference));
        let stats = shown_stats(&trade, shown, filter_settings);
        let action = ItemBlock::new(&stats, filters, i18n)
            // The pill shows only when its link can be opened: the league and the search known.
            .tradable(trade.is_tradable())
            .stats_open(stats_open)
            .show(ui);
        // With the filters as the player just left them.
        let (all, searched) = every_filter(&stats, shown.line_stats(), filters);
        let checks = StatChecks::of(&searched, shown.line_stats(), &all);
        let asks_first_search = price.asks_first_search(searched.compares_stats());
        if action == Some(ItemBlockAction::CheckOnTrade)
            && let Some(url) = trade.url(searched, sellers)
        {
            ui.ctx().open_url(OpenUrl::new_tab(url));
        }
        PriceBlock {
            item,
            price: price.fixed,
            estimate: price.estimate,
            checks,
            league: ShownLeague {
                name: session.league().map(League::name),
                prices,
            },
            i18n,
        }
        .show(ui);
        let offers_action = if let Some(kind) = kind {
            OffersBlock {
                offers,
                gate,
                kind,
                reference,
                estimate_worth: price.estimate_worth,
                item,
                lines: shown.lines(),
                has_bug_report,
                first_search_asked_since_copy: asks_first_search.then_some(since_copy),
                hotkey_searches,
                i18n,
            }
            .show(ui)
        } else {
            if trade.must_identify() {
                OffersBlock::identify(ui, i18n);
            }
            None
        };
        (action, offers_action)
    }
}

/// The price of the item shown, as its price block shows it: fixed, or else estimated from its
/// offers.
struct ShownPrice<'a> {
    item: &'a Item,
    /// Its fixed price with the rates of its prices, or why it has none.
    fixed: Result<(FixedPrice<'a>, Rates), NoFixedPrice>,
    /// What the currencies are worth to its estimate, when it is priced by its offers.
    estimate_worth: Option<Worth<'a>>,
    /// Its estimate from its offers, or why it has none.
    estimate: Result<Estimate<'a>, NoEstimate>,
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
/// on too few offers or an item of the currency exchange on too few trades, which would tell
/// honest offers. Both come from the prices of the league shown: the rates beside the fixed
/// price are those of `worth`, which also prices the other currencies.
fn reference<'a>(
    fixed_price: &Result<(FixedPrice, Rates), NoFixedPrice>,
    worth: Option<Worth<'a>>,
) -> Option<Reference<'a>> {
    let exalted = match fixed_price {
        Ok((FixedPrice::Currency(currency), _)) => currency.trusted_exalted()?,
        Ok((FixedPrice::Unique(unique), _)) => unique.trusted_exalted()?,
        Ok((FixedPrice::Uniques(_), _)) | Err(_) => return None,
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
fn shown_estimate<'a>(
    offers: &OffersState,
    item: &Item,
    estimate_worth: Option<Worth<'a>>,
) -> Result<Estimate<'a>, NoEstimate> {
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
