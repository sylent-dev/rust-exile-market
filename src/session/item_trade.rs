//! What the trade site can do with an item in the league shown: its search, its link, and what
//! keeps it from either.

use super::LeaguePrices;
use crate::item::Item;
use crate::item_names::ItemNames;
use crate::league::League;
use crate::trade::currency_offers;
use crate::trade::link::{self, ItemTarget, TradeTarget};
use crate::trade::query::{Query, SearchFilters, SearchKind, Sellers};
use crate::trade::search::Search;

/// What the trade site can do with an item in the league shown ([`Session::trade`](super::Session::trade)).
#[derive(Debug)]
pub struct ItemTrade<'a> {
    item: &'a Item,
    /// None before the leagues arrive at the first session.
    league: Option<&'a League>,
    /// The prices of that league, complete or still downloading.
    prices: Option<&'a LeaguePrices>,
    /// What its search looks for; none for a magic item whose base type isn't known yet.
    target: Option<TradeTarget<'a>>,
}

impl<'a> ItemTrade<'a> {
    /// What the trade site can do with `item` in `league`, with the `prices` of that league and
    /// the `names` of the trade site, once known.
    pub(super) fn new(
        item: &'a Item,
        league: Option<&'a League>,
        prices: Option<&'a LeaguePrices>,
        names: Option<&'a ItemNames>,
    ) -> Self {
        Self {
            item,
            league,
            prices,
            target: link::target(item, names, prices.map(|prices| &prices.list)),
        }
    }

    /// The item asked about.
    #[must_use]
    pub fn item(&self) -> &'a Item {
        self.item
    }

    /// The base type of the item among its filters, which its search looks for unless the
    /// player unchecks it: for a rare, magic or normal item, or a jewel; none for a magic item
    /// whose base type isn't known yet.
    #[must_use]
    pub fn filtered_base_type(&self) -> Option<&'a str> {
        if !self.item.rarity().has_item_filters() {
            return None;
        }
        self.target.as_ref()?.base_type()
    }

    /// The search for the item on the trade site with its `filters`, among `sellers`, or for an
    /// item of the currency exchange, which has neither, that of its offers
    /// ([`Self::currency_search`]), which may have none; none before the league is known, and
    /// for an unidentified unique, which is identified to be searched.
    #[must_use]
    pub fn search(&self, filters: SearchFilters, sellers: Sellers) -> Option<Search> {
        let (league, target) = self.search_parts()?;
        match target {
            TradeTarget::Exchange { id } => self.currency_search(league, id),
            TradeTarget::Items(target) => Some(Search {
                language: self.item.language(),
                league: league.clone(),
                query: Query::Items(link::query(self.item, target, filters, sellers)),
            }),
        }
    }

    /// The kind of the search of the item, without its filters; none when it has no search
    /// ([`Self::search`]).
    #[must_use]
    pub fn search_kind(&self) -> Option<SearchKind> {
        let (league, target) = self.search_parts()?;
        match target {
            TradeTarget::Exchange { id } => Some(self.currency_search(league, id)?.query.kind()),
            TradeTarget::Items(_) => Some(SearchKind::Items),
        }
    }

    /// The search in `league` of the offers of the item of the currency exchange `id`
    /// ([`currency_offers::search`]): once its price is downloaded, or all the prices without
    /// one for it. Before, its cheapest offers, bait most often, would come first.
    fn currency_search(&self, league: &League, id: &str) -> Option<Search> {
        let LeaguePrices { list, downloading } = self.prices?;
        if downloading.is_some() && list.currency(id).is_none() {
            return None;
        }
        currency_offers::search(league, id, list)
    }

    /// The id of the item on the currency exchange; none for another item.
    #[must_use]
    pub fn exchange_id(&self) -> Option<&'a str> {
        match self.target.as_ref()? {
            TradeTarget::Exchange { id } => Some(id),
            TradeTarget::Items(_) => None,
        }
    }

    /// The link of the search for the item can be opened: the league and its target known. Never
    /// for an item of the currency exchange, bought at once in the game.
    #[must_use]
    pub fn is_tradable(&self) -> bool {
        self.link_parts().is_some()
    }

    /// An unidentified unique, whose offers are searched once it is identified.
    #[must_use]
    pub fn must_identify(&self) -> bool {
        matches!(
            self.target,
            Some(TradeTarget::Items(ItemTarget::UnidentifiedUnique { .. }))
        )
    }

    /// The link of the search for the item on the trade site with its `filters`, among
    /// `sellers`; none when it has no link ([`Self::is_tradable`]).
    #[must_use]
    pub fn url(&self, filters: SearchFilters, sellers: Sellers) -> Option<String> {
        let (league, target) = self.link_parts()?;
        let query = Query::Items(link::query(self.item, target, filters, sellers));
        Some(link::url(self.item.language(), league, &query))
    }

    /// The league and what the link of the item looks for, once both are known; none for an item
    /// of the currency exchange.
    fn link_parts(&self) -> Option<(&'a League, &ItemTarget<'a>)> {
        match self.target.as_ref()? {
            TradeTarget::Items(target) => Some((self.league?, target)),
            TradeTarget::Exchange { .. } => None,
        }
    }

    /// The league and the target of the search of the item, once both are known; none for an
    /// unidentified unique, which is identified to be searched.
    fn search_parts(&self) -> Option<(&'a League, &TradeTarget<'a>)> {
        if self.must_identify() {
            return None;
        }
        Some((self.league?, self.target.as_ref()?))
    }
}
