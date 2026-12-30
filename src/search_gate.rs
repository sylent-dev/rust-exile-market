//! The gate of the searches on the trade site: one order at a time, the waiting time before the
//! next search, and whether the price-check hotkey may search by itself. It applies to every item,
//! to every currency of the market and to both ways of asking, a click or the hotkey; the offers
//! each search found are kept with the item or the currency that asked ([`crate::offers_state`]).
//!
//! No order is sent while the answer of the previous one hasn't come, so that one of them at most
//! awaits an answer: the next answer is its own, wherever the player went meanwhile.

use std::time::{Duration, Instant, SystemTime};

use crate::offers_state::OffersState;
use crate::trade::UnreadLimits;
use crate::trade::search::{Answer, Failure, Order, Outcome, Search, WaitCause, WaitsAtLaunch};

/// A wait before the next search longer than this is told, whatever asks it: the limits of
/// the trade site or one of its refusals, beyond the usual interval between two searches.
const LONG_WAIT: Duration = Duration::from_mins(1);

/// Whether `wait`, before the next search, is long enough to be told: more than a minute.
#[must_use]
pub fn is_long_wait(wait: Duration) -> bool {
    wait > LONG_WAIT
}

/// The kinds of orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OrderKind {
    Search,
    /// The next offers of a search.
    More,
}

/// The orders sent to the thread of the searches, and what its answers tell of the next ones.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SearchGate {
    /// The order waiting for its answer.
    awaited: Option<OrderKind>,
    /// When the next search may be sent, as the thread of the searches told it: at its start,
    /// then with each answer; any time until it tells.
    next_search: Option<Instant>,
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

impl SearchGate {
    /// What the trade site told of its limits that the searches couldn't read, since the
    /// launch: for the bug report.
    #[must_use]
    pub fn unread_limits(&self) -> &UnreadLimits {
        &self.unread_limits
    }

    /// When the last search was answered with its offers, for any item.
    #[must_use]
    pub fn last_search(&self) -> Option<SystemTime> {
        self.last_search
    }

    /// No order may be sent: the answer of the last one hasn't come, or the thread of the
    /// searches is gone.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        self.awaited.is_some() || self.lost
    }

    /// How long to wait at `now` before the limits allow a search, once no answer is awaited any
    /// more ([`Self::is_busy`]).
    #[must_use]
    pub fn wait(&self, now: Instant) -> Duration {
        self.next_search
            .map_or(Duration::ZERO, |next| next.saturating_duration_since(now))
    }

    /// Asks `search` at `now` for `offers`: the order to send, whose answer they then await, or
    /// `None` when it isn't allowed yet.
    #[must_use]
    pub fn search(
        &mut self,
        offers: &mut OffersState,
        search: Search,
        now: Instant,
    ) -> Option<Order> {
        if self.is_busy() || !self.wait(now).is_zero() {
            return None;
        }
        self.awaited = Some(OrderKind::Search);
        *offers = OffersState::Searching(Box::new(search.clone()));
        Some(Order::Search(search))
    }

    /// Asks `search` at `now` for `offers`, for the price-check hotkey, which no click asked: as
    /// [`Self::search`], and never from a failure or a refusal of the trade site until it
    /// answers a search or a fetch again, whatever the item copied. The hotkey then sends
    /// nothing by itself to a trade site that may be turning the application down: a click
    /// searches.
    #[must_use]
    pub fn search_by_hotkey(
        &mut self,
        offers: &mut OffersState,
        search: Search,
        now: Instant,
    ) -> Option<Order> {
        if self.left_to_a_click {
            return None;
        }
        self.search(offers, search, now)
    }

    /// Each search is left to a click: the last request the searches sent to the trade site
    /// failed or was refused, or a refusal of the last launch still held at this one
    /// ([`Self::search_by_hotkey`]).
    #[must_use]
    pub fn left_to_a_click(&self) -> bool {
        self.left_to_a_click
    }

    /// Asks the next offers of the search that found `offers`: the order to send, or `None` when
    /// none is left or an answer is awaited.
    #[must_use]
    pub fn more(&mut self, offers: &mut OffersState) -> Option<Order> {
        if self.is_busy() {
            return None;
        }
        let rest = offers.ask_next()?;
        self.awaited = Some(OrderKind::More);
        Some(Order::More(rest))
    }

    /// The thread of the searches is gone, known at `now`: no order is sent any more, and the one
    /// waiting for its answer, asked for one of `offers`, won't get it.
    pub fn thread_lost<'a>(
        &mut self,
        now: SystemTime,
        offers: impl IntoIterator<Item = &'a mut OffersState>,
    ) {
        self.lost = true;
        if self.awaited.take().is_some() {
            deliver(Outcome::Failed(Failure::Unreachable), now, offers);
        }
    }

    /// Holds the searches back until `next_search` at least: nothing the thread of the
    /// searches tells shortens a wait told before.
    fn hold_until(&mut self, next_search: Instant) {
        self.next_search = self.next_search.max(Some(next_search));
    }

    /// Takes in the waiting time told by `answer` to the order `awaited`.
    fn wait_after(&mut self, answer: &Answer, awaited: Option<OrderKind>) {
        let mut next_search = answer.next_search;
        // Nothing is sent before the end of the wait, whatever the limits known. The limits of
        // the fetch of more offers are already in those of the searches.
        if let Outcome::Limited { until, .. } = answer.outcome
            && awaited != Some(OrderKind::More)
        {
            next_search = next_search.max(until);
        }
        self.hold_until(next_search);
    }

    /// Whether each search is left to a click once the searches answered `outcome`: from a
    /// failure or a refusal of the trade site, until it answers a search or a fetch again, even
    /// with no offer.
    fn left_to_a_click_after(&self, outcome: &Outcome) -> bool {
        match outcome {
            Outcome::Found { .. } | Outcome::More { .. } => false,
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

    /// Takes in the answer of the last order, received at `now`, and gives it to the one of
    /// `offers`, those of every item remembered and of every currency of the market, that awaits
    /// it: none when they were forgotten since, their league changed or their item too old.
    pub fn apply<'a>(
        &mut self,
        answer: Answer,
        now: SystemTime,
        offers: impl IntoIterator<Item = &'a mut OffersState>,
    ) {
        let awaited = self.awaited.take();
        // The waiting time first, whatever the order: it keeps the account of the player safe.
        self.wait_after(&answer, awaited);
        // Whatever the order too: the answer tells all of it since the launch.
        self.unread_limits = answer.unread_limits;
        // And whatever the item the order was for: it tells how the trade site answers.
        self.left_to_a_click = self.left_to_a_click_after(&answer.outcome);
        if matches!(answer.outcome, Outcome::Found { .. }) {
            self.last_search = Some(now);
        }
        if awaited.is_none() {
            log::warn!("Trade site: an answer without an order");
            return;
        }
        deliver(answer.outcome, now, offers);
    }
}

/// Gives `outcome`, received at `now`, to the one of `offers` that awaits an answer, if any.
fn deliver<'a>(
    outcome: Outcome,
    now: SystemTime,
    offers: impl IntoIterator<Item = &'a mut OffersState>,
) {
    if let Some(awaiting) = offers.into_iter().find(|offers| offers.awaits_an_answer()) {
        awaiting.take_in(outcome, now);
    }
}

#[cfg(test)]
mod tests;
