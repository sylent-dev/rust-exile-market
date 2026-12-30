//! The queries of the trade site: a search of items, among the sellers of the setting Sellers; a
//! search of a currency among the items, or of the currency exchange, among the sellers in
//! person. The links opened in the browser and the searches of the application send the same
//! queries, but for a currency, whose link opens its page of the currency exchange.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::filters::Property;
use crate::item::{Defence, ItemState, Rarity, WaystoneProperty};
use crate::price::offers_floor::OffersFloor;

/// What a search looks for.
#[derive(Debug, Clone, PartialEq)]
pub enum Query {
    Items(ItemQuery),
    /// The offers of an item of the currency exchange, listed among the items.
    Currency(CurrencyQuery),
    /// The offers of an item of the currency exchange, by its id (`divine`).
    Exchange(String),
}

impl Query {
    /// The kind of search the query makes.
    #[must_use]
    pub fn kind(&self) -> SearchKind {
        match self {
            Self::Items(_) => SearchKind::Items,
            Self::Currency(_) => SearchKind::Currency,
            Self::Exchange(_) => SearchKind::Exchange,
        }
    }

    /// The query as the trade site reads it, the cheapest offers first.
    #[must_use]
    pub fn to_json(&self) -> Value {
        match self {
            Self::Items(query) => query.to_json(),
            Self::Currency(query) => query.to_json(),
            Self::Exchange(want) => exchange_search(want),
        }
    }

    /// Whether the query searches `property`: with a limit, since a filter without limits
    /// isn't sent.
    #[must_use]
    pub fn searches(&self, property: Property) -> bool {
        match self {
            Self::Items(query) => query
                .properties
                .iter()
                .any(|filter| filter.property == property && filter.limits_anything()),
            Self::Currency(_) | Self::Exchange(_) => false,
        }
    }

    /// The sellers whose offers the query asks for.
    #[must_use]
    pub fn sellers(&self) -> Sellers {
        match self {
            Self::Items(query) => query.sellers,
            Self::Currency(_) | Self::Exchange(_) => CURRENCY_SELLERS,
        }
    }

    /// Whether the query compares the stats of the item, more than its base: see
    /// [`SearchFilters::compares_stats`].
    #[must_use]
    pub fn compares_stats(&self) -> bool {
        match self {
            Self::Items(query) => compares_stats(&query.stats, &query.properties),
            Self::Currency(_) | Self::Exchange(_) => false,
        }
    }
}

/// The sellers whose offers a search of items asks for (`specs.md`, Settings): by default the
/// offers of instant buyout, bought at once from the trade site even while their seller is
/// offline, and those in person of a seller online or away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sellers {
    #[default]
    InstantBuyoutAndInPerson,
    InstantBuyout,
    /// The sellers in person, online or away.
    InPerson,
}

impl Sellers {
    /// Every choice, in the order of the settings panel.
    pub const ALL: [Self; 3] = [
        Self::InstantBuyoutAndInPerson,
        Self::InstantBuyout,
        Self::InPerson,
    ];

    /// Whether every seller of their offers is online or away: not an offer of instant
    /// buyout, bought from a seller offline too.
    #[must_use]
    pub fn are_online(self) -> bool {
        match self {
            Self::InPerson => true,
            Self::InstantBuyoutAndInPerson | Self::InstantBuyout => false,
        }
    }

    /// The `status` of a query, as the trade site reads it: the ids measured on 2026-11-28
    /// (`docs/trade-site-usage.md`), `available` the sum of `securable` and `online`.
    fn status(self) -> Value {
        let option = match self {
            Self::InstantBuyoutAndInPerson => "available",
            Self::InstantBuyout => "securable",
            Self::InPerson => "online",
        };
        json!({ "option": option })
    }
}

/// The sellers of the searches of an item of the currency exchange, whatever the setting: it
/// can't be listed in the tab of the instant buyout, a Merchant's Tab (FAQ of Grinding Gear
/// Games, 2025-08-25).
pub const CURRENCY_SELLERS: Sellers = Sellers::InPerson;

/// The kinds of searches, whose limits differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchKind {
    Items,
    /// Of an item of the currency exchange, among the items.
    Currency,
    Exchange,
}

/// A search of items, the cheapest first.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemQuery {
    /// The name of a unique.
    pub name: Option<String>,
    pub base: SearchedBase,
    pub rarity: Option<RarityFilter>,
    pub states: StateFilters,
    pub properties: Vec<PropertyFilter>,
    pub stats: Vec<StatFilter>,
    pub sellers: Sellers,
    /// The account of the one seller whose offers are searched (`account` of the
    /// `trade_filters`, "Seller Account"): the link of an offer, which the trade site can't
    /// open alone; none for a search.
    pub seller_account: Option<String>,
}

/// A search of the offers of an item of the currency exchange, the cheapest first.
#[derive(Debug, Clone, PartialEq)]
pub struct CurrencyQuery {
    /// Its name, in the language of the trade site searched.
    pub name: String,
    /// The orb its offers are paid in, and their least price; any price without.
    pub floor: Option<OffersFloor>,
}

/// The base of the items searched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchedBase {
    /// One base type, e.g. `Gold Ring`.
    Type(String),
    /// The id of a category of the trade site (`weapon.bow`), searched in place of the base
    /// type: a bow among all the bows.
    Category(&'static str),
    /// Any base.
    Any,
}

/// The states of the offers (`misc_filters` of the trade site): for each, the offers of that
/// state only, or the others only; either when `None`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StateFilters {
    pub corrupted: Option<bool>,
    pub twice_corrupted: Option<bool>,
    pub sanctified: Option<bool>,
    pub fractured: Option<bool>,
    pub mirrored: Option<bool>,
}

/// The filters of the search of an item, as the player left them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchFilters {
    /// The base type unchecked: the offers may have any base of its category, or any base at
    /// all for a base the game data doesn't know.
    pub any_base: bool,
    /// The filter of the rarity checked: the offers of the rarity of a normal, magic or rare
    /// item only ([`RarityFilter::of`]), or else of any rarity that isn't unique. It neither
    /// compares the item ([`Self::compares_stats`]) nor narrows a search alone
    /// ([`Self::narrows`]).
    pub searches_rarity: bool,
    /// The states the offers must have: the state tags the player lit.
    pub states: Vec<ItemState>,
    pub properties: Vec<PropertyFilter>,
    pub stats: Vec<StatFilter>,
}

impl SearchFilters {
    /// Something other than the base type narrows the search: a stat that rules out items of
    /// the league (not the count of its unrevealed modifiers nor of its open prefixes or
    /// suffixes, which any item may have), or a property with a limit. Never the rarity
    /// ([`Self::searches_rarity`]), so that a base the game data doesn't know isn't searched
    /// among every rare item of the league (`specs.md`, Normal items, sockets and quality).
    #[must_use]
    pub fn narrows(&self) -> bool {
        self.stats
            .iter()
            .any(|stat| stat.rules_out != RulesOut::Nothing)
            || self.properties.iter().any(PropertyFilter::limits_anything)
    }

    /// Something compares the stats of the item with the offers: a filter that rules out items
    /// of its base ([`RulesOut::OfTheBase`]), a property only with a limit. Without, the offers
    /// are any items of its base, whose price says nothing of its own.
    #[must_use]
    pub fn compares_stats(&self) -> bool {
        compares_stats(&self.stats, &self.properties)
    }
}

/// Whether `stats` and `properties` compare the stats of the item: see
/// [`SearchFilters::compares_stats`].
fn compares_stats(stats: &[StatFilter], properties: &[PropertyFilter]) -> bool {
    stats
        .iter()
        .any(|stat| stat.rules_out == RulesOut::OfTheBase)
        || properties
            .iter()
            .any(|filter| filter.rules_out == RulesOut::OfTheBase && filter.limits_anything())
}

/// What a filter rules out of the offers, which [`LineStats`] tells for each kind of filter: a
/// line, a pseudo total, a property.
///
/// [`LineStats`]: crate::trade::stat_filters::LineStats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RulesOut {
    /// Items of the base of the item: it compares a stat of the item, what an estimate of a
    /// rare or magic item needs.
    OfTheBase,
    /// Items of the league only: an implicit, a total its implicits reach, the DPS of its
    /// base, its item level…; it narrows a search of any base.
    OfTheLeague,
    /// No stat, and no item of the league it alone rules out: the count of the unrevealed
    /// modifiers, or of the places open for a prefix or a suffix, which any base may have.
    Nothing,
}

/// A property of the offers, with its minimum and its maximum.
#[derive(Debug, Clone, PartialEq)]
pub struct PropertyFilter {
    pub property: Property,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    /// What it rules out of the offers. Not sent.
    pub rules_out: RulesOut,
}

impl PropertyFilter {
    /// Whether it has a limit: without limits, it filters nothing and isn't sent.
    #[must_use]
    pub fn limits_anything(&self) -> bool {
        self.minimum.is_some() || self.maximum.is_some()
    }

    /// The group of the filters of the trade site the property is in, and its id there.
    fn id(&self) -> (&'static str, &'static str) {
        match self.property {
            Property::ItemLevel => ("type_filters", "ilvl"),
            Property::Sockets => ("equipment_filters", "rune_sockets"),
            Property::Quality => ("type_filters", "quality"),
            Property::RequiredLevel => ("req_filters", "lvl"),
            Property::PhysicalDps => ("equipment_filters", "pdps"),
            Property::ElementalDps => ("equipment_filters", "edps"),
            // Read in `/data/filters` on 2026-12-21 (`docs/game-data.md`).
            Property::Defence(defence) => (
                "equipment_filters",
                match defence {
                    Defence::Armour => "ar",
                    Defence::Evasion => "ev",
                    Defence::EnergyShield => "es",
                    Defence::Block => "block",
                    Defence::RunicWard => "ward",
                },
            ),
            // `minMax` in `/data/filters`, a minimum and a maximum taken together (checked on
            // 2026-11-18).
            Property::WaystoneTier => ("map_filters", "map_tier"),
            Property::GemLevel => ("misc_filters", "gem_level"),
            Property::GemSockets => ("misc_filters", "gem_sockets"),
            Property::Waystone(property) => (
                "map_filters",
                match property {
                    WaystoneProperty::Revives => "map_revives",
                    WaystoneProperty::ItemRarity => "map_iir",
                    WaystoneProperty::PackSize => "map_packsize",
                    // The trade site names `map_rare_monsters` "Monster Rarity" and
                    // `map_magic_monsters` "Monster Effectiveness" (`/data/filters`,
                    // 2026-10-31).
                    WaystoneProperty::MonsterRarity => "map_rare_monsters",
                    WaystoneProperty::MonsterEffectiveness => "map_magic_monsters",
                    WaystoneProperty::DropChance => "map_bonus",
                },
            ),
        }
    }
}

/// The rarity of the offers: the options of the filter `rarity` of the `type_filters` of the
/// trade site (`/data/filters`, read on 2026-12-14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RarityFilter {
    Normal,
    Magic,
    Rare,
    Unique,
    NotUnique,
}

impl RarityFilter {
    /// The rarity of the offers of an item of `rarity` searched among its own rarity: a
    /// normal, magic or rare item; none for the others, searched by their name, on the currency
    /// exchange, or among any rarity that isn't unique (a skill gem).
    #[must_use]
    pub fn of(rarity: Rarity) -> Option<Self> {
        match rarity {
            Rarity::Normal => Some(Self::Normal),
            Rarity::Magic => Some(Self::Magic),
            Rarity::Rare => Some(Self::Rare),
            Rarity::Unique | Rarity::Currency | Rarity::Gem => None,
        }
    }

    /// Its option, as the trade site reads it.
    fn option(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Magic => "magic",
            Self::Rare => "rare",
            Self::Unique => "unique",
            Self::NotUnique => "nonunique",
        }
    }
}

/// A stat of the offers, by its id on the trade site (`explicit.stat_3917489142`), with its
/// minimum and its maximum.
#[derive(Debug, Clone, PartialEq)]
pub struct StatFilter {
    /// One id; or a local and a global one written the same (`# to Accuracy Rating`), the
    /// offers having either of them.
    pub ids: Vec<String>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    /// What it rules out of the offers. Not sent.
    pub rules_out: RulesOut,
}

impl StatFilter {
    /// The filter of `id`, as the trade site reads it.
    fn to_json(&self, id: &str) -> Value {
        let value = limits(self.minimum, self.maximum);
        if value.is_empty() {
            json!({ "id": id })
        } else {
            json!({ "id": id, "value": value })
        }
    }
}

/// A minimum and a maximum, as the trade site reads them: an empty map without limits. One that
/// isn't finite, from a forged number of hundreds of digits, is left out: JSON writes it `null`.
fn limits(minimum: Option<f64>, maximum: Option<f64>) -> Map<String, Value> {
    [("min", minimum), ("max", maximum)]
        .into_iter()
        .filter_map(|(half, limit)| {
            let limit = limit.filter(|limit| limit.is_finite())?;
            Some((half.to_owned(), json!(limit)))
        })
        .collect()
}

impl ItemQuery {
    /// The query as the trade site reads it, at `/search` and in the links.
    #[must_use]
    pub fn to_json(&self) -> Value {
        let mut query = Map::new();
        // Each group of filters, with its filters by id.
        let mut groups: Map<String, Value> = Map::new();
        let mut add = |group: &str, id: &str, filter: Value| {
            let filters = groups
                .entry(group)
                .or_insert_with(|| json!({ "filters": {} }));
            filters["filters"][id] = filter;
        };
        query.insert("status".to_owned(), self.sellers.status());
        if let Some(name) = &self.name {
            query.insert("name".to_owned(), json!(name));
        }
        match &self.base {
            SearchedBase::Type(base_type) => {
                query.insert("type".to_owned(), json!(base_type));
            }
            SearchedBase::Category(category) => {
                add("type_filters", "category", json!({ "option": category }));
            }
            SearchedBase::Any => {}
        }
        if !self.stats.is_empty() {
            query.insert("stats".to_owned(), self.stats_json());
        }
        if let Some(rarity) = self.rarity {
            add(
                "type_filters",
                "rarity",
                json!({ "option": rarity.option() }),
            );
        }
        for property in self
            .properties
            .iter()
            .filter(|property| property.limits_anything())
        {
            let (group, id) = property.id();
            add(
                group,
                id,
                Value::Object(limits(property.minimum, property.maximum)),
            );
        }
        let states = self.states;
        for (id, state) in [
            ("corrupted", states.corrupted),
            ("twice_corrupted", states.twice_corrupted),
            ("sanctified", states.sanctified),
            ("fractured_item", states.fractured),
            ("mirrored", states.mirrored),
        ] {
            if let Some(state) = state {
                add("misc_filters", id, json!({ "option": state.to_string() }));
            }
        }
        if let Some(account) = &self.seller_account {
            add("trade_filters", "account", json!({ "input": account }));
        }
        if !groups.is_empty() {
            query.insert("filters".to_owned(), Value::Object(groups));
        }
        json!({ "query": query, "sort": { "price": "asc" } })
    }

    /// The stat groups of the query: the stats of one id together, which the offers all have;
    /// then a `count` group of minimum 1 for each stat of several ids, which finds the offers
    /// with either of them, like Exiled Exchange 2.
    fn stats_json(&self) -> Value {
        let mut and = Vec::new();
        let mut groups = Vec::new();
        for stat in &self.stats {
            match stat.ids.as_slice() {
                [] => {}
                [id] => and.push(stat.to_json(id)),
                ids => {
                    let filters: Vec<Value> = ids.iter().map(|id| stat.to_json(id)).collect();
                    groups.push(
                        json!({ "type": "count", "value": { "min": 1 }, "filters": filters }),
                    );
                }
            }
        }
        if !and.is_empty() {
            groups.insert(0, json!({ "type": "and", "filters": and }));
        }
        Value::Array(groups)
    }
}

impl CurrencyQuery {
    /// The query as the trade site reads it, at `/search`.
    #[must_use]
    pub fn to_json(&self) -> Value {
        let mut query = json!({ "status": CURRENCY_SELLERS.status(), "type": self.name });
        if let Some(OffersFloor { orb, amount }) = self.floor {
            let price = json!({ "option": orb.id(), "min": amount });
            query["filters"] = json!({ "trade_filters": { "filters": { "price": price } } });
        }
        json!({ "query": query, "sort": { "price": "asc" } })
    }
}

/// The offers of the item of the currency exchange `want`, paid in Exalted Orbs, or in
/// Divine Orbs for the Exalted Orb itself, as the links write them.
#[must_use]
pub fn exchange(want: &str) -> Value {
    let have = if want == "exalted" {
        "divine"
    } else {
        "exalted"
    };
    json!({ "status": CURRENCY_SELLERS.status(), "have": [have], "want": [want] })
}

/// The search of the currency exchange `want`, as `/exchange` reads it: the cheapest first.
#[must_use]
pub fn exchange_search(want: &str) -> Value {
    json!({ "query": exchange(want), "sort": { "have": "asc" }, "engine": "new" })
}

#[cfg(test)]
mod tests;
