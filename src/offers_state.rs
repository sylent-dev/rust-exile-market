//! The offers of the trade site for the item shown: the searches the player asks, by a click
//! or by the price-check hotkey, their answers, and the waiting time before the next search,
//! which applies to every item and to both ways of asking. The offers of an item left are
//! given to be remembered with it, and shown again when it comes back.
//!
//! One order at a time: no order is sent while the answer of the previous one hasn't come,
//! so that each answer is known to answer the last order, and to belong to the item shown or
//! to an item copied before it.

use std::time::{Duration, Instant, SystemTime};

use crate::filters::Property;
use crate::item::{Catalyst, Item};
use crate::trade::UnreadLimits;
use crate::trade::offers::{ExchangeOffer, ItemOffer};
use crate::trade::query::SearchKind;
use crate::trade::search::{
    Answer, Failure, NextSearch, Order, Outcome, Rest, Search, WaitCause, WaitsAtLaunch,
};

/// The offers shown at once, and added by each click on the double chevron.
pub const PAGE: usize = 10;
/// A wait before the next search longer than this is told, whatever asks it: the limits of
/// the trade site or one of its refusals, beyond the usual interval between two searches.
const LONG_WAIT: Duration = Duration::from_mins(1);

/// Whether `wait`, before the next search, is long enough to be told: more than a minute.
#[must_use]
pub fn is_long_wait(wait: Duration) -> bool {
    wait > LONG_WAIT
}

/// What the offers block shows for the item shown.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum OffersState {
    /// No search shown for this item: none asked; or the item was left while its search ran,
    /// had failed or was held back by a wait, and came back ([`Offers::swap`]); or the league
    /// changed since ([`Offers::clear`]).
    #[default]
    Idle,
    Searching,
    Items(ItemOffers),
    /// The offers of the currency exchange, all of them, the first `shown` shown.
    Exchange {
        offers: Vec<ExchangeOffer>,
        total: u64,
        shown: usize,
        searched: SystemTime,
    },
    /// The search failed, for this reason.
    Failed(Failure),
    /// Nothing is sent before the end of a wait, for this reason.
    Limited(WaitCause),
}

impl OffersState {
    /// What the block shows after `outcome`, the answer at `now` to `search`; nothing new for
    /// next offers, which don't answer a search.
    fn after_search(search: Search, outcome: Outcome, now: SystemTime) -> Option<Self> {
        Some(match outcome {
            Outcome::Items {
                offers,
                total,
                rest,
            } => Self::Items(ItemOffers {
                first_page: offers.len(),
                offers,
                total,
                rest,
                next: NextOffers::NotAwaited,
                search: Box::new(search),
                searched: now,
            }),
            Outcome::Exchange { offers, total } => Self::Exchange {
                shown: offers.len().min(PAGE),
                offers,
                total,
                searched: now,
            },
            Outcome::Failed(failure) => Self::Failed(failure),
            Outcome::Limited { cause, .. } => Self::Limited(cause),
            Outcome::More { .. } => {
                log::warn!("Trade site: next offers answered a search");
                return None;
            }
        })
    }
}

/// The offers of a search of items, the cheapest first.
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
            Outcome::Items { .. } | Outcome::Exchange { .. } => {
                log::warn!("Trade site: the offers of a search answered the next offers");
                NextOffers::NotAwaited
            }
        };
    }
}

/// What became of the next offers of a search of items.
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

/// The kinds of orders.
#[derive(Debug, Clone, PartialEq)]
enum PendingOrder {
    Search(Search),
    More,
}

/// The order waiting for its answer.
#[derive(Debug, Clone, PartialEq)]
struct Pending {
    order: PendingOrder,
    /// Asked for the item shown: no item was copied since.
    shown: bool,
}

/// The offers of the item shown, and the searches.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Offers {
    state: OffersState,
    pending: Option<Pending>,
    /// When the next search of each kind may be sent, as the thread of the searches told it:
    /// at its start, then with each answer; any time until it tells.
    next_search: Option<NextSearch>,
    /// When the last search was answered with its offers.
    last_search: Option<SystemTime>,
    /// What the trade site told of its limits that couldn't be read, as the last answer
    /// knew it; nothing before the first answer.
    unread_limits: UnreadLimits,
    /// The thread of the searches is gone: no answer will come, and no order is sent.
    lost: bool,
    /// The last request the searches sent to the trade site failed or was refused, or the
    /// wait of a refusal kept from the last launch still ran at this one: until the trade
    /// site answers a search or a fetch again, even with no offer, each search is left to a
    /// click ([`Self::search_by_hotkey`]). Not for a refusal met during the session by the
    /// download of the item names or by another Exile Market (`specs.md`, The first search
    /// started by the hotkey).
    left_to_a_click: bool,
}

impl Offers {
    /// What the trade site told of its limits that the searches couldn't read, since the
    /// launch: for the bug report.
    #[must_use]
    pub fn unread_limits(&self) -> &UnreadLimits {
        &self.unread_limits
    }

    /// What the offers block shows.
    #[must_use]
    pub fn state(&self) -> &OffersState {
        &self.state
    }

    /// The search that found the offers of items shown, which Check on trade of the tooltip of
    /// an offer opens narrowed to its seller.
    #[must_use]
    pub fn found_by(&self) -> Option<&Search> {
        match &self.state {
            OffersState::Items(items) => Some(&items.search),
            OffersState::Idle
            | OffersState::Searching
            | OffersState::Exchange { .. }
            | OffersState::Failed(_)
            | OffersState::Limited(_) => None,
        }
    }

    /// The kind of the quality of a catalyst of `item`, the item shown, when its offers shown
    /// were searched with its quality: the trade site searches a quality of any kind, so the
    /// offers of another kind aren't counted.
    #[must_use]
    pub fn searched_catalyst(&self, item: &Item) -> Option<Catalyst> {
        let OffersState::Items(items) = &self.state else {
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
        matches!(&self.state, OffersState::Items(items) if items.search.query.compares_stats())
    }

    /// When the last search was answered with its offers, for any item.
    #[must_use]
    pub fn last_search(&self) -> Option<SystemTime> {
        self.last_search
    }

    /// The offers shown were searched in another league: none until the next search, and the
    /// answer of an order asked before will change nothing.
    pub fn clear(&mut self) {
        let _ = self.swap(OffersState::Idle);
    }

    /// Another item is shown, with `back`, the offers it had when it was left, or none: the
    /// offers of the item left, to show again when it comes back. The answer of an order of the
    /// item left will change nothing, so that a search or more offers asked for it come back as
    /// never asked.
    #[must_use]
    pub fn swap(&mut self, back: OffersState) -> OffersState {
        if let Some(pending) = &mut self.pending {
            pending.shown = false;
        }
        match std::mem::replace(&mut self.state, back) {
            OffersState::Items(items) => OffersState::Items(ItemOffers {
                next: NextOffers::NotAwaited,
                ..items
            }),
            exchange @ OffersState::Exchange { .. } => exchange,
            // A failure belongs to the moment it was told.
            OffersState::Idle
            | OffersState::Searching
            | OffersState::Failed(_)
            | OffersState::Limited(_) => OffersState::Idle,
        }
    }

    /// No order may be sent: the answer of the last one hasn't come, or the thread of the
    /// searches is gone.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.pending.is_some() || self.lost
    }

    /// How long to wait at `now` before the limits allow a search of `kind`, once the
    /// offers are no longer [busy](Self::busy).
    #[must_use]
    pub fn wait(&self, kind: SearchKind, now: Instant) -> Duration {
        self.next_search.map_or(Duration::ZERO, |next| {
            next.of(kind).saturating_duration_since(now)
        })
    }

    /// Asks `search` at `now`: the order to send, or `None` when it isn't allowed yet.
    #[must_use]
    pub fn search(&mut self, search: Search, now: Instant) -> Option<Order> {
        let kind = search.query.kind();
        if self.busy() || !self.wait(kind, now).is_zero() {
            return None;
        }
        self.pending = Some(Pending {
            order: PendingOrder::Search(search.clone()),
            shown: true,
        });
        self.state = OffersState::Searching;
        Some(Order::Search(search))
    }

    /// Asks `search` at `now` for the price-check hotkey, which no click asked: as
    /// [`Self::search`], and never from a failure or a refusal of the trade site until it
    /// answers a search or a fetch again, whatever the item copied. The hotkey then sends
    /// nothing by itself to a trade site that may be turning the application down: a click
    /// searches.
    #[must_use]
    pub fn search_by_hotkey(&mut self, search: Search, now: Instant) -> Option<Order> {
        if self.left_to_a_click {
            return None;
        }
        self.search(search, now)
    }

    /// Each search is left to a click: the last request the searches sent to the trade site
    /// failed or was refused, or a refusal of the last launch still held at this one
    /// ([`Self::search_by_hotkey`]).
    #[must_use]
    pub fn left_to_a_click(&self) -> bool {
        self.left_to_a_click
    }

    /// Shows [`PAGE`] more offers: those of the currency exchange are all known, those of a
    /// search of items are fetched with the order returned.
    #[must_use]
    pub fn more(&mut self) -> Option<Order> {
        let busy = self.busy();
        match &mut self.state {
            OffersState::Exchange { offers, shown, .. } => {
                *shown = (*shown + PAGE).min(offers.len());
                None
            }
            OffersState::Items(items) if !busy && !items.rest.is_empty() => {
                items.next = NextOffers::Loading;
                self.pending = Some(Pending {
                    order: PendingOrder::More,
                    shown: true,
                });
                Some(Order::More(items.rest.clone()))
            }
            OffersState::Items(_)
            | OffersState::Idle
            | OffersState::Searching
            | OffersState::Failed(_)
            | OffersState::Limited(_) => None,
        }
    }

    /// The thread of the searches is gone: the order waiting for its answer won't get one,
    /// and no order is sent any more.
    pub fn thread_lost(&mut self) {
        self.lost = true;
        if self.pending.take().is_some_and(|pending| pending.shown) {
            self.state = OffersState::Failed(Failure::Unreachable);
        }
    }

    /// Holds the searches of each kind back until `next_search` at least: nothing the thread
    /// of the searches tells shortens a wait told before.
    fn hold_until(&mut self, next_search: NextSearch) {
        self.next_search = Some(match self.next_search {
            Some(known) => NextSearch {
                items: known.items.max(next_search.items),
                exchange: known.exchange.max(next_search.exchange),
            },
            None => next_search,
        });
    }

    /// Takes in the waiting time told by `answer` to the `pending` order.
    fn wait_after(&mut self, answer: &Answer, pending: Option<&Pending>) {
        let mut next_search = answer.next_search;
        if let Outcome::Limited { until, .. } = &answer.outcome {
            // Nothing is sent before the end of the wait, whatever the limits known: for the
            // kind of the search refused, for both when the order is unknown. The limits of the
            // fetch of more offers are already in those of the searches of items.
            let (items, exchange) = match pending.map(|pending| &pending.order) {
                Some(PendingOrder::Search(search)) => match search.query.kind() {
                    SearchKind::Items | SearchKind::Currency => (true, false),
                    SearchKind::Exchange => (false, true),
                },
                Some(PendingOrder::More) => (false, false),
                None => (true, true),
            };
            if items {
                next_search.items = next_search.items.max(*until);
            }
            if exchange {
                next_search.exchange = next_search.exchange.max(*until);
            }
        }
        self.hold_until(next_search);
    }

    /// Whether each search is left to a click once the searches answered `outcome`: from a
    /// failure or a refusal of the trade site, until it answers a search or a fetch again, even
    /// with no offer.
    fn left_to_a_click_after(&self, outcome: &Outcome) -> bool {
        match outcome {
            Outcome::Items { .. } | Outcome::Exchange { .. } | Outcome::More { .. } => false,
            Outcome::Failed(_) => true,
            Outcome::Limited { cause, .. } => match cause {
                WaitCause::TooManyRequests | WaitCause::Forbidden => true,
                // The searches sent nothing: a wait they knew, or the wait of a refusal met
                // elsewhere during the session (the download of the item names, another Exile
                // Market), which their answer doesn't tell apart. The second one leaves the
                // hotkey free: a risk the owner accepted (`docs/trade-site-usage.md`,
                // Guardrails).
                WaitCause::Limits => self.left_to_a_click,
            },
        }
    }

    /// Takes in the waits the last launch left, which the thread of the searches tells at
    /// its start: the block shows them from the first item copied, and a refusal whose wait
    /// still runs leaves each search to a click, as one of this launch does. The order
    /// awaited, if one was asked before the thread told them, keeps its answer to come.
    pub fn apply_waits_at_launch(&mut self, waits: WaitsAtLaunch) {
        self.hold_until(waits.next_search);
        self.left_to_a_click |= waits.refusal_wait_runs;
    }

    /// Takes in the answer of the last order, received at `now`.
    pub fn apply(&mut self, answer: Answer, now: SystemTime) {
        let pending = self.pending.take();
        // The waiting time first, whatever the order: it keeps the account of the player safe.
        self.wait_after(&answer, pending.as_ref());
        // Whatever the order too: the answer tells all of it since the launch.
        self.unread_limits = answer.unread_limits;
        // And whatever the item the order was for: it tells how the trade site answers.
        self.left_to_a_click = self.left_to_a_click_after(&answer.outcome);
        if matches!(
            answer.outcome,
            Outcome::Items { .. } | Outcome::Exchange { .. }
        ) {
            self.last_search = Some(now);
        }
        let Some(pending) = pending else {
            log::warn!("Trade site: an answer without an order");
            return;
        };
        if !pending.shown {
            return;
        }
        match pending.order {
            PendingOrder::Search(search) => {
                if let Some(state) = OffersState::after_search(search, answer.outcome, now) {
                    self.state = state;
                }
            }
            PendingOrder::More => {
                // The offers of items are shown while their next ones are asked.
                let OffersState::Items(items) = &mut self.state else {
                    log::warn!(
                        "Trade site: next offers answered while no offers of items are shown"
                    );
                    return;
                };
                items.take_next(answer.outcome);
            }
        }
    }
}

#[cfg(test)]
pub mod fixtures;
#[cfg(test)]
mod tests;
