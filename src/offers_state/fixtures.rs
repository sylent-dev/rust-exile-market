//! The searches and the answers the tests build, and one item searched, read by the tests of the
//! offers, of the gate of the searches, of the item history and of the interface.

use std::time::{Duration, Instant, SystemTime};

use super::{ItemOffer, OffersState, Search};
use crate::language::Language;
use crate::league::League;
use crate::price::offers_floor::OffersFloor;
use crate::search_gate::SearchGate;
use crate::trade::UnreadLimits;
use crate::trade::offers::fixtures::item_offer;
use crate::trade::query::{CurrencyQuery, ItemQuery, Query, SearchedBase, Sellers, StateFilters};
use crate::trade::search::{Answer, Order, Outcome, Rest, WaitsAtLaunch};

/// One item searched: its offers, and the gate its orders go through.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SearchedItem {
    pub gate: SearchGate,
    pub offers: OffersState,
}

impl SearchedItem {
    /// Asks `search` at `now`, as a click does.
    pub fn search(&mut self, search: Search, now: Instant) -> Option<Order> {
        self.gate.search(&mut self.offers, search, now)
    }

    /// Asks `search` at `now`, as the price-check hotkey does.
    pub fn search_by_hotkey(&mut self, search: Search, now: Instant) -> Option<Order> {
        self.gate.search_by_hotkey(&mut self.offers, search, now)
    }

    /// Asks the next offers.
    pub fn more(&mut self) -> Option<Order> {
        self.gate.more(&mut self.offers)
    }

    /// Takes in `answer`, received at `now`.
    pub fn apply(&mut self, answer: Answer, now: SystemTime) {
        self.gate.apply(answer, now, [&mut self.offers]);
    }

    /// The thread of the searches ends.
    pub fn thread_lost(&mut self) {
        self.gate
            .thread_lost(SystemTime::UNIX_EPOCH, [&mut self.offers]);
    }

    /// The ids of its offers, once some are found.
    pub fn ids(&self) -> Vec<&str> {
        match &self.offers {
            OffersState::Found(items) => items.offers.iter().map(|offer| &*offer.id).collect(),
            state => panic!("no offers of items: {state:?}"),
        }
    }

    /// Its offers are forgotten, as at a change of league.
    pub fn forget_offers(&mut self) {
        self.offers = OffersState::Idle;
    }
}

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

/// An offer of the item `id` for one Divine Orb.
pub fn offer(id: &str) -> ItemOffer {
    ItemOffer {
        id: id.to_owned(),
        ..item_offer(1.0, "divine")
    }
}

/// The offers `ids` of a search, of 13 found, with one left to fetch or none.
pub fn found(ids: &[&str], more: bool) -> Outcome {
    Outcome::Found {
        offers: ids.iter().map(|id| offer(id)).collect(),
        total: 13,
        rest: rest(more),
    }
}

/// The offers left of the search: one, or none.
pub fn rest(more: bool) -> Rest {
    let left: &[&str] = if more { &["k"] } else { &[] };
    Rest::new(Language::English, "Q1", left)
}

/// The next offers `ids` of a search, the last ones.
pub fn last_ones(ids: &[&str]) -> Outcome {
    Outcome::More {
        offers: ids.iter().map(|id| offer(id)).collect(),
        rest: rest(false),
    }
}
