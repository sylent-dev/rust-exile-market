//! The searches and the answers the tests build, read by the tests of the offers and of the
//! recent items.

use std::time::{Duration, Instant};

use super::{Answer, Search};
use crate::language::Language;
use crate::league::League;
use crate::price::offers_floor::OffersFloor;
use crate::trade::UnreadLimits;
use crate::trade::query::{CurrencyQuery, ItemQuery, Query, SearchedBase, Sellers, StateFilters};
use crate::trade::search::{Outcome, WaitsAtLaunch};

/// A search of the unique Andvarius, a Gold Ring not corrupted, on the English trade site of
/// Standard.
pub fn item_search() -> Search {
    item_search_among(Sellers::default())
}

/// The search of [`item_search`], among `sellers`.
pub fn item_search_among(sellers: Sellers) -> Search {
    Search {
        language: Language::English,
        league: League::new("Standard"),
        query: Query::Items(ItemQuery {
            name: Some("Andvarius".to_owned()),
            base: SearchedBase::Type("Gold Ring".to_owned()),
            properties: Vec::new(),
            rarity: None,
            states: StateFilters {
                corrupted: Some(false),
                ..StateFilters::default()
            },
            stats: Vec::new(),
            sellers,
            seller_account: None,
        }),
    }
}

/// A search of the Divine Orb at any price, on the English trade site of Standard.
pub fn currency_search() -> Search {
    currency_search_from(None)
}

/// The same search, from `floor`.
pub fn currency_search_from(floor: Option<OffersFloor>) -> Search {
    Search {
        language: Language::English,
        league: League::new("Standard"),
        query: Query::Currency(CurrencyQuery {
            name: "Divine Orb".to_owned(),
            floor,
        }),
    }
}

/// The next search, `seconds` after `now`.
pub fn after(now: Instant, seconds: u64) -> Instant {
    now + Duration::from_secs(seconds)
}

/// What the thread of the searches tells at its start when the wait of a refusal kept from
/// the last launch runs until `until`, for every search.
pub fn refusal_kept_until(until: Instant) -> WaitsAtLaunch {
    WaitsAtLaunch {
        next_search: until,
        refusal_wait_runs: true,
    }
}

/// The answer of a search that gave `outcome`, the next one at `next_search`, every limit
/// read.
pub fn answer(outcome: Outcome, next_search: Instant) -> Answer {
    Answer {
        outcome,
        next_search,
        unread_limits: UnreadLimits::default(),
    }
}
