//! The search for a copied item on the trade site: what it looks for, and its query, sent
//! by the application within the limits of the trade site API, or opened in the browser as a
//! link, in the league shown and on the trade site of the language of the item, among the
//! sellers of the setting Sellers. The browser makes the search of a link: the links are
//! outside those limits.

use serde_json::{Value, json};

use super::host;
use super::query::{
    CURRENCY_SELLERS, ItemQuery, Query, RarityFilter, SearchFilters, SearchedBase, Sellers,
    StateFilters,
};
use super::search::Search;
use crate::exchange_currencies;
use crate::game_data;
use crate::http;
use crate::item::{self, Item, ItemState, Rarity};
use crate::item_names::ItemNames;
use crate::language::Language;
use crate::league::League;
use crate::price::PriceList;

/// What a link opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TradeTarget<'a> {
    /// An item of the currency exchange, by its id there, on its exchange page.
    Exchange { id: &'a str },
    /// Another item, searched among the items.
    Items(ItemTarget<'a>),
}

/// What a search of items looks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemTarget<'a> {
    /// A unique, by its name and base type.
    Unique { name: &'a str, base_type: &'a str },
    /// An unidentified unique, by its base type.
    UnidentifiedUnique { base_type: &'a str },
    /// Another item, by its base type and its filters.
    Base { base_type: &'a str },
}

/// What the link of `item` opens; `names` and `prices` give the id of an item of the
/// currency exchange ([`exchange_id`]), and `names` the base type of a magic item. `None` for a
/// magic item whose base type isn't known.
#[must_use]
pub fn target<'a>(
    item: &'a Item,
    names: Option<&'a ItemNames>,
    prices: Option<&'a PriceList>,
) -> Option<TradeTarget<'a>> {
    let language = item.language();
    let base_type = item.base_type();
    Some(TradeTarget::Items(match item.rarity() {
        Rarity::Unique => match item.name() {
            Some(name) => ItemTarget::Unique { name, base_type },
            None => ItemTarget::UnidentifiedUnique { base_type },
        },
        // Never on the exchange: priced from its similar offers ([`Item::is_skill_gem`]).
        Rarity::Gem if item.is_skill_gem() => ItemTarget::Base { base_type },
        Rarity::Currency | Rarity::Gem => match exchange_id(language, base_type, names, prices) {
            Some(id) => return Some(TradeTarget::Exchange { id }),
            // A gem without level missing from the exchange, or another item missing from it.
            None => ItemTarget::Base { base_type },
        },
        Rarity::Magic => ItemTarget::Base {
            base_type: names?.magic_base_type(language, base_type)?,
        },
        Rarity::Normal | Rarity::Rare => ItemTarget::Base { base_type },
    }))
}

/// The id on the currency exchange of the item named `name` in `language`: that of the `names` of
/// the trade site, from which a lineage gem is missing since Path of Exile 2 1.0, even priced.
/// Until they are downloaded, that of the names embedded with the icons, then of the `prices`, in
/// English only, for an item added since: copied in French, or before its price is downloaded,
/// nothing tells it from an item missing from the exchange, and it is searched as one.
fn exchange_id<'a>(
    language: Language,
    name: &str,
    names: Option<&'a ItemNames>,
    prices: Option<&'a PriceList>,
) -> Option<&'a str> {
    if let Some(names) = names {
        return names.exchange_id(language, name);
    }
    match exchange_currencies::named(language, name) {
        Some(currency) => (!currency.is_gone).then_some(currency.id.as_str()),
        None => Some(prices?.currency_named(name)?.exchange_id.as_str()),
    }
}

impl<'a> TradeTarget<'a> {
    /// The base type the search of another item looks for, among its filters; none for a
    /// unique, searched by its name, and an item of the currency exchange.
    #[must_use]
    pub fn base_type(&self) -> Option<&'a str> {
        match self {
            Self::Items(target) => target.base_type(),
            Self::Exchange { .. } => None,
        }
    }
}

impl<'a> ItemTarget<'a> {
    /// The base type looked for among the filters; none for a unique, searched by its name.
    #[must_use]
    pub fn base_type(&self) -> Option<&'a str> {
        match *self {
            Self::Base { base_type } => Some(base_type),
            Self::Unique { .. } | Self::UnidentifiedUnique { .. } => None,
        }
    }

    /// The search of the target, without filters, among `sellers`.
    fn query(&self, sellers: Sellers) -> ItemQuery {
        let (name, base_type, rarity) = match *self {
            Self::Unique { name, base_type } => (Some(name), base_type, None),
            Self::UnidentifiedUnique { base_type } => (None, base_type, Some(RarityFilter::Unique)),
            Self::Base { base_type } => (None, base_type, Some(RarityFilter::NotUnique)),
        };
        ItemQuery {
            name: name.map(str::to_owned),
            base: SearchedBase::Type(base_type.to_owned()),
            rarity,
            states: StateFilters::default(),
            properties: Vec::new(),
            stats: Vec::new(),
            sellers,
            seller_account: None,
        }
    }
}

/// The search of `item` for `target` among `sellers`: its states as [`states`] says, a unique
/// with the stats of its `filters` the player checked, the other items with all their filters,
/// in place of their base type the base [`searched_base`] gives; among the rarity of a normal,
/// magic or rare item when its filter is checked, and else among any rarity that isn't unique.
#[must_use]
pub fn query(
    item: &Item,
    target: &ItemTarget,
    filters: SearchFilters,
    sellers: Sellers,
) -> ItemQuery {
    let mut query = target.query(sellers);
    query.states = states(item, &filters.states);
    match *target {
        ItemTarget::Unique { .. } => query.stats = filters.stats,
        ItemTarget::Base { base_type } => {
            if let Some(base) = searched_base(item, base_type, &filters) {
                query.base = base;
            }
            if filters.searches_rarity {
                query.rarity = RarityFilter::of(item.rarity()).or(query.rarity);
            }
            query.properties = filters.properties;
            query.stats = filters.stats;
        }
        ItemTarget::UnidentifiedUnique { .. } => {}
    }
    query
}

/// The base searched in place of `base_type`, the base type of `item` its search looks for, as
/// its `filters` tell: the category of the base type when the player unchecked it (a bow among
/// all the bows), and always for a waystone searched by its tier ([`searched_tier`]), which has
/// no filter of its base: its tier narrows its category, which finds as many offers as its base
/// type did (checked on the trade site on 2026-11-18). Any base for a base the game data
/// doesn't know, when another filter narrows the search (never a search of every item of the
/// league, which the rarity alone doesn't narrow); none to keep the base type.
fn searched_base(item: &Item, base_type: &str, filters: &SearchFilters) -> Option<SearchedBase> {
    if !filters.any_base && searched_tier(item, base_type).is_none() {
        return None;
    }
    if let Some(category) = searched_category(item, base_type) {
        return Some(SearchedBase::Category(category));
    }
    if filters.narrows() {
        log::info!("No trade site category for the base type {base_type}: searched among any base");
        Some(SearchedBase::Any)
    } else {
        log::info!(
            "No trade site category for the base type {base_type}, \
             and nothing else narrows the search: searched by its base type"
        );
        None
    }
}

/// The states searched for `item`, whose state tags the player lit (`lit_tags`): a lit tag,
/// the offers of that state only; a tag left gray, the offers with or without it. A clean item
/// is compared with offers that aren't corrupted, and a clean normal, magic or rare item, which
/// can still be crafted, with offers neither sanctified nor mirrored either, like Exiled
/// Exchange 2.
fn states(item: &Item, lit_tags: &[ItemState]) -> StateFilters {
    let only = |state| (item.has_state(state) && lit_tags.contains(&state)).then_some(true);
    let crafted = item.can_be_crafted().then_some(false);
    StateFilters {
        corrupted: only(ItemState::Corrupted).or((!item.is_corrupted()).then_some(false)),
        twice_corrupted: only(ItemState::TwiceCorrupted),
        sanctified: only(ItemState::Sanctified).or(crafted),
        fractured: only(ItemState::Fractured),
        mirrored: only(ItemState::Mirrored).or(crafted),
    }
}

/// The category of the trade site searched in place of `base_type`, the base type of `item`
/// its search looks for, when the player unchecks it (`weapon.bow`): a bow among all the bows;
/// none for a base the game data doesn't know (see [`query()`] for its search).
#[must_use]
pub fn searched_category(item: &Item, base_type: &str) -> Option<&'static str> {
    game_data::trade_category(item.language(), base_type)
}

/// The tier `item` is searched by in place of its `base_type`: a waystone whose base type
/// holds its tier ("Waystone (Tier 12)"); none for another item, or a waystone whose tier
/// can't be read, searched by its base type.
#[must_use]
pub fn searched_tier(item: &Item, base_type: &str) -> Option<u32> {
    if !item.is_waystone() {
        return None;
    }
    item::base_and_tier(item.language(), base_type).map(|(_, tier)| tier)
}

/// The link of the search `query` in `league`, on the trade site of `language`.
#[must_use]
pub fn url(language: Language, league: &League, query: &Query) -> String {
    page_url(language, "search", league, &query.to_json())
}

/// The link of the page of the currency exchange of its item `id` in `league`, on the trade
/// site of `language`: its offers paid in Exalted Orbs, or in Divine Orbs for the Exalted Orb
/// itself.
#[must_use]
pub fn exchange_url(language: Language, league: &League, id: &str) -> String {
    let have = if id == "exalted" { "divine" } else { "exalted" };
    let exchange = json!({ "status": CURRENCY_SELLERS.status(), "have": [have], "want": [id] });
    page_url(
        language,
        "exchange",
        league,
        &json!({ "exchange": exchange }),
    )
}

/// The link of `page` of the trade site of `language` in `league`, which opens on `query`.
fn page_url(language: Language, page: &str, league: &League, query: &Value) -> String {
    format!(
        "{}/trade2/{page}/poe2/{}?q={}",
        host(language),
        http::encode(league.id()),
        http::encode(&query.to_string())
    )
}

/// The link of an offer found by `search`, which the trade site can't open alone: `search`
/// narrowed to the offers of the account of its seller (`seller_account`), which most often
/// holds this offer alone (a Headhunter of 3,743, measured on 2026-11-28); `search` itself
/// when the trade site didn't give the account. None for an offer of a currency, which opens
/// nothing.
#[must_use]
pub fn offer_url(search: &Search, seller_account: Option<&str>) -> Option<String> {
    let query = match &search.query {
        Query::Items(items) => Query::Items(ItemQuery {
            seller_account: seller_account.map(str::to_owned),
            ..items.clone()
        }),
        Query::Currency(_) => return None,
    };
    Some(url(search.language, &search.league, &query))
}

#[cfg(test)]
mod tests;
