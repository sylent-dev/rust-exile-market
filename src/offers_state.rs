//! The offers of the trade site for one item, or one currency of the market: its search, asked by
//! a click or by the price-check hotkey, and what its answer gave. They are remembered with it, and
//! the answer comes to it even once the player went to another one; the orders and the waiting time
//! before the next search, which apply to all of them, are in [`crate::search_gate`].

use std::time::SystemTime;

use crate::filters::Property;
use crate::item::{Catalyst, Item};
use crate::trade::offers::ItemOffer;
use crate::trade::search::{Failure, Outcome, Rest, Search, WaitCause};

/// What the offers block shows for an item.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum OffersState {
    /// No search shown for this item: none asked; or the item came back after a search that
    /// failed or was held back by a wait ([`OffersState::back`]); or the league changed since.
    #[default]
    Idle,
    /// Its search is asked, and its answer awaited.
    Searching(Box<Search>),
    /// The search was answered with its offers, maybe none.
    Found(ItemOffers),
    /// The search failed, for this reason.
    Failed(Failure),
    /// Nothing is sent before the end of a wait, for this reason.
    Limited(WaitCause),
    /// Searched at this time, its offers no longer kept with the estimate they gave: another
    /// league was shown since.
    Forgotten(SystemTime),
}

impl OffersState {
    /// The offers of an item that keeps none: the time of the search that gave its estimate, when
    /// it has one ([`Self::Forgotten`]).
    #[must_use]
    pub fn without_offers(searched: Option<SystemTime>) -> Self {
        searched.map_or(Self::Idle, Self::Forgotten)
    }

    /// What the block shows after `outcome`, the answer at `now` to `search`; as before any search
    /// for next offers, which don't answer one.
    fn after_search(search: Box<Search>, outcome: Outcome, now: SystemTime) -> Self {
        match outcome {
            Outcome::Found {
                offers,
                total,
                rest,
            } => Self::Found(ItemOffers {
                first_page: offers.len(),
                offers,
                total,
                rest,
                next: NextOffers::NotAwaited,
                search,
                searched: now,
            }),
            Outcome::Failed(failure) => Self::Failed(failure),
            Outcome::Limited { cause, .. } => Self::Limited(cause),
            Outcome::More { .. } => {
                log::warn!("Trade site: next offers answered a search");
                Self::Idle
            }
        }
    }

    /// An order of this item waits for its answer: its search, or its next offers.
    #[must_use]
    pub fn awaits_an_answer(&self) -> bool {
        match self {
            Self::Searching(_) => true,
            Self::Found(items) => items.next == NextOffers::Loading,
            Self::Idle | Self::Failed(_) | Self::Limited(_) | Self::Forgotten(_) => false,
        }
    }

    /// When the search whose estimate is known was sent, its offers kept or not.
    #[must_use]
    pub fn searched(&self) -> Option<SystemTime> {
        match self {
            Self::Found(items) => Some(items.searched),
            Self::Forgotten(searched) => Some(*searched),
            Self::Idle | Self::Searching(_) | Self::Failed(_) | Self::Limited(_) => None,
        }
    }

    /// The offers left of the search, to ask the next ones, which are awaited from then on; none
    /// without any left. For the [gate](crate::search_gate) alone, which lets one order be awaited
    /// at a time.
    pub fn ask_next(&mut self) -> Option<Rest> {
        match self {
            Self::Found(items) if !items.rest.is_empty() => {
                items.next = NextOffers::Loading;
                Some(items.rest.clone())
            }
            Self::Found(_)
            | Self::Idle
            | Self::Searching(_)
            | Self::Failed(_)
            | Self::Limited(_)
            | Self::Forgotten(_) => None,
        }
    }

    /// Takes in `outcome`, the answer received at `now` to the order these offers await. For the
    /// [gate](crate::search_gate) alone, which gives it to the offers that asked: those of an item
    /// it isn't given would await it for good.
    pub fn take_in(&mut self, outcome: Outcome, now: SystemTime) {
        *self = match std::mem::take(self) {
            Self::Searching(search) => Self::after_search(search, outcome, now),
            Self::Found(mut items) => {
                items.take_next(outcome);
                Self::Found(items)
            }
            unasked @ (Self::Idle | Self::Failed(_) | Self::Limited(_) | Self::Forgotten(_)) => {
                log::warn!("Trade site: an answer to an item that asked nothing");
                unasked
            }
        };
    }

    /// These offers as their item shows them when it comes back: a failure or a wait belongs to
    /// the moment it was told, but the offers found stay, and an answer still awaited too.
    #[must_use]
    pub fn back(self) -> Self {
        match self {
            Self::Found(mut items) => {
                if items.next.failure().is_some() {
                    items.next = NextOffers::NotAwaited;
                }
                Self::Found(items)
            }
            Self::Failed(_) | Self::Limited(_) => Self::Idle,
            Self::Idle | Self::Searching(_) | Self::Forgotten(_) => self,
        }
    }

    /// The search that found the offers shown, which Check on trade of the tooltip of
    /// an offer opens narrowed to its seller.
    #[must_use]
    pub fn found_by(&self) -> Option<&Search> {
        match self {
            Self::Found(items) => Some(&items.search),
            Self::Idle
            | Self::Searching(_)
            | Self::Failed(_)
            | Self::Limited(_)
            | Self::Forgotten(_) => None,
        }
    }

    /// The kind of the quality of a catalyst of `item`, the item shown, when its offers shown
    /// were searched with its quality: the trade site searches a quality of any kind, so the
    /// offers of another kind aren't counted.
    #[must_use]
    pub fn searched_catalyst(&self, item: &Item) -> Option<Catalyst> {
        let Self::Found(items) = self else {
            return None;
        };
        if !items.search.query.searches(Property::Quality) {
            return None;
        }
        item.quality_kind()?.catalyst
    }

    /// The offers shown are those of a search of items that compared the stats of the item, not
    /// only its base: without, they are any items of its base, and give no estimate of a rare
    /// or magic item.
    #[must_use]
    pub fn compared_stats(&self) -> bool {
        matches!(self, Self::Found(items) if items.search.query.compares_stats())
    }
}

/// The offers of a search, the cheapest first.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemOffers {
    pub offers: Vec<ItemOffer>,
    pub total: u64,
    /// How many offers of `offers`, the first ones, came in the answer to the search: fewer
    /// than a page when some were gone since the search, or left out for their currency.
    pub first_page: usize,
    /// The offers left to fetch, of this search.
    pub rest: Rest,
    pub next: NextOffers,
    /// The search that found the offers, which Check on trade of the tooltip of an offer opens
    /// narrowed to its seller, whatever the player changed since. Boxed: the state of the
    /// offers stays small.
    pub search: Box<Search>,
    pub searched: SystemTime,
}

impl ItemOffers {
    /// Takes in `outcome`, the answer to the next offers asked: the offers shown stay
    /// whatever it is, to ask the next ones again.
    fn take_next(&mut self, outcome: Outcome) {
        self.next = match outcome {
            Outcome::More { offers, rest } => {
                self.offers.extend(offers);
                self.rest = rest;
                NextOffers::NotAwaited
            }
            Outcome::Failed(failure) => NextOffers::Failed(failure),
            // Refused by the limits of the trade site, which the waiting block tells.
            Outcome::Limited { .. } => NextOffers::NotAwaited,
            Outcome::Found { .. } => {
                log::warn!("Trade site: the offers of a search answered the next offers");
                NextOffers::NotAwaited
            }
        };
    }
}

/// What became of the next offers of a search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextOffers {
    /// None is asked: not yet, or those asked came, or were refused by the limits of the trade
    /// site, which the waiting block tells already.
    NotAwaited,
    /// They are asked, and their answer awaited.
    Loading,
    /// They couldn't come, for this reason.
    Failed(Failure),
}

impl NextOffers {
    /// Why the next offers couldn't come, if they couldn't.
    #[must_use]
    pub fn failure(self) -> Option<Failure> {
        match self {
            Self::Failed(failure) => Some(failure),
            Self::NotAwaited | Self::Loading => None,
        }
    }
}

#[cfg(test)]
pub mod fixtures;
#[cfg(test)]
mod tests;
