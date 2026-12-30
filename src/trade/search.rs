//! The searches of offers on the trade site, made on their own thread when the player asks:
//! a search of items and the fetch of its first offers ([`FETCH_SIZE`] at most), or a search
//! of the currency exchange; then as many more offers of a search of items, when asked: the
//! offers left to fetch go with its answer, so that each list of offers fetches the rest of
//! its own search. Nothing runs in the background, and nothing is tried again by itself.
//!
//! The thread first tells the waits the last launch left ([`WaitsAtLaunch`]), before any
//! order, so that the application shows them without a search to learn them; then it answers
//! each order ([`SearchEvent`]).

use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use super::client::{FETCH_SIZE, TradeClient, TradeError};
use super::limits::UnreadLimits;
use super::offers::{ExchangeOffer, ItemOffer};
use super::query::{CurrencyQuery, Query, SearchKind};
use super::refusal::Refusal;
use super::transport::{RefusalStatus, Transport};
use crate::http::HttpError;
use crate::language::Language;
use crate::league::League;
use crate::logging;
use crate::price::offers_floor::OffersFloor;
use crate::worker::{OnDrop, Outbox, Waited, Worker};

/// The longest wait for the limits of a fetch asked by the player: a fetch that must wait
/// longer fails, rather than leaving the player without an answer.
const LONGEST_FETCH_WAIT: Duration = Duration::from_secs(5);

/// A search, in `league`, on the trade site of `language`.
#[derive(Debug, Clone, PartialEq)]
pub struct Search {
    pub language: Language,
    pub league: League,
    pub query: Query,
}

/// What the player asks.
#[derive(Debug, Clone, PartialEq)]
pub enum Order {
    Search(Search),
    /// [`FETCH_SIZE`] more offers among the offers left of a search of items.
    More(Rest),
}

/// The offers of a search of items left to fetch, given with its answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Rest {
    language: Language,
    /// The id the trade site gave the search, which the next offers are fetched with.
    search_id: String,
    offers: Vec<String>,
}

impl Rest {
    /// No offer is left to fetch.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.offers.is_empty()
    }
}

#[cfg(test)]
impl Rest {
    /// The offers `offers` left of the search `search_id`, on the trade site of `language`.
    pub fn new(language: Language, search_id: &str, offers: &[&str]) -> Self {
        Self {
            language,
            search_id: search_id.to_owned(),
            offers: offers.iter().map(|&id| id.to_owned()).collect(),
        }
    }
}

/// The answer to an order.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// The first offers of a search of items, the cheapest first.
    Items {
        offers: Vec<ItemOffer>,
        total: u64,
        /// The offers left to fetch.
        rest: Rest,
    },
    /// The offers of the currency exchange, the cheapest first, all of them.
    Exchange {
        offers: Vec<ExchangeOffer>,
        total: u64,
    },
    /// The next offers of a search of items, and those left after them.
    More { offers: Vec<ItemOffer>, rest: Rest },
    /// The search or the fetch failed, for this reason.
    Failed(Failure),
    /// Nothing is sent before `until`, for this reason.
    Limited { until: Instant, cause: WaitCause },
}

/// Why nothing is sent to the trade site before the end of a wait: a wait is a duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitCause {
    /// The limits the trade site announced didn't allow the request: it wasn't sent.
    Limits,
    /// The trade site refused the request for its limits (HTTP 429).
    TooManyRequests,
    /// The trade site refused the request without naming a limit (HTTP 403), for a cause not
    /// known yet.
    Forbidden,
}

impl WaitCause {
    /// The cause of the wait of a refusal of the trade site with `status`.
    fn of_refusal(status: RefusalStatus) -> Self {
        match status {
            RefusalStatus::TooManyRequests => Self::TooManyRequests,
            RefusalStatus::Forbidden => Self::Forbidden,
        }
    }
}

/// Why a search, or the fetch of its next offers, failed: told apart for the player, since
/// trying again helps only when the trade site couldn't be reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// No answer, or a trouble of the trade site (a status from 500), which may pass.
    Unreachable,
    /// The trade site turned the request down (a status from 400 to 499, but 401, and 403 and
    /// 429, which ask to wait): the likely one after a patch renames a stat id.
    Refused,
    /// The trade site asks for an account (401), which the application searches without: the
    /// answer of the currency exchange since 2026-12-29 (`docs/trade-site-usage.md`).
    AccountNeeded,
    /// An answer of another form than expected: a redirection, a body too large, a JSON the
    /// application can't read, or more than half of the offers of a page unreadable.
    Unreadable,
}

impl Failure {
    /// Why the request that failed with `error` failed.
    #[must_use]
    pub fn of(error: &HttpError) -> Self {
        match error {
            error if error.is_unreadable() => Self::Unreadable,
            HttpError::Request(ureq::Error::StatusCode(401)) => Self::AccountNeeded,
            HttpError::Request(ureq::Error::StatusCode(400..=499)) => Self::Refused,
            _ => Self::Unreachable,
        }
    }
}

/// When the next search may be sent, for each kind of search: their limits differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NextSearch {
    pub items: Instant,
    pub exchange: Instant,
}

impl NextSearch {
    /// When a search of `kind` may be sent.
    #[must_use]
    pub fn of(&self, kind: SearchKind) -> Instant {
        match kind {
            SearchKind::Items | SearchKind::Currency => self.items,
            SearchKind::Exchange => self.exchange,
        }
    }
}

/// An outcome, and the waiting time it leaves.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub outcome: Outcome,
    pub next_search: NextSearch,
    /// What the trade site told of its limits that couldn't be read, since the launch: for
    /// the bug report.
    pub unread_limits: UnreadLimits,
}

/// What the last launch left to wait for, as the thread of the searches knows it at its
/// start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitsAtLaunch {
    /// When the next search of each kind may leave: at once when nothing is kept.
    pub next_search: NextSearch,
    /// Whether the wait of a refusal of the trade site still runs, whichever request it
    /// refused: its file tells neither a search from the download of the item names, nor its
    /// status. A refusal whose wait is over doesn't count.
    pub refusal_wait_runs: bool,
}

/// What the thread of the searches tells the application.
#[derive(Debug, Clone, PartialEq)]
pub enum SearchEvent {
    /// Once, at its start, before the answer to any order.
    Started(WaitsAtLaunch),
    /// The answer to an order.
    Answered(Answer),
}

/// The searches of offers, on their own thread for as long as this value lives.
pub struct OfferSearch {
    worker: Worker<SearchEvent, Order>,
}

impl OfferSearch {
    /// Starts the thread; `wake` is called from it after each event. No request is sent
    /// during the wait of `refusal`, shared with the download of the item names, and the
    /// requests are counted from one launch to the next in `cache_directory`.
    ///
    /// # Panics
    ///
    /// If the system can't start a thread.
    #[must_use]
    pub fn start(
        refusal: Refusal,
        cache_directory: Option<PathBuf>,
        wake: impl Fn() + Send + 'static,
    ) -> Self {
        Self::spawn(move || TradeClient::new(refusal, cache_directory), wake)
    }

    /// Starts the thread, with the client `open` builds on it: the one of the trade site
    /// ([`Self::start`]), or of a fake one in the tests.
    fn spawn<T: Transport + 'static>(
        open: impl FnOnce() -> TradeClient<T> + Send + 'static,
        wake: impl Fn() + Send + 'static,
    ) -> Self {
        let worker = Worker::spawn("trade-search", OnDrop::Detach, wake, move |outbox, wake| {
            let mut searches = Searches { client: open() };
            // Before any order: no answer of the thread comes before it.
            if !outbox.send(SearchEvent::Started(searches.waits_at_launch())) {
                return;
            }
            wake();
            loop {
                let order = match outbox.wait_for_order(Duration::MAX) {
                    Waited::Order(order) => order,
                    Waited::Elapsed => continue,
                    Waited::Stop => return,
                };
                let Some(order) = latest(order, outbox) else {
                    return;
                };
                if !outbox.send(SearchEvent::Answered(searches.answer(order))) {
                    return;
                }
                wake();
            }
        });
        Self { worker }
    }

    /// Asks `order`; its answer comes through [`Self::receive`]. The orders given while the
    /// thread is busy are answered once, by the last search among them (see [`latest`]).
    pub fn order(&self, order: Order) {
        self.worker.order(order);
    }

    /// Gives the events received since the last call to `handle`, without waiting; `true`
    /// the first time the thread is found gone (a panic): no answer will come any more.
    #[must_use]
    pub fn receive(&mut self, handle: impl FnMut(SearchEvent)) -> bool {
        self.worker.receive(handle)
    }
}

/// The order to answer among `first` and the orders given meanwhile: the last search, since
/// the player only sees its offers, or else one request of more offers; `None` when the
/// application asks the thread to stop.
fn latest(first: Order, outbox: &Outbox<SearchEvent, Order>) -> Option<Order> {
    let mut latest = first;
    while let Some(waited) = outbox.pending_order() {
        match waited {
            Waited::Order(order @ Order::Search(_)) => latest = order,
            // More offers of a search answered before, or asked twice.
            Waited::Order(Order::More(_)) | Waited::Elapsed => {}
            Waited::Stop => return None,
        }
    }
    Some(latest)
}

/// What the log tells of `query`, whose offers were found: how many stat filters were sent, a
/// search with the lines checked from one without; or the currency, and from what price.
fn log_text(query: &Query) -> String {
    match query {
        Query::Items(query) => format!("stat filters: {}", query.stats.len()),
        Query::Currency(CurrencyQuery { name, floor }) => {
            let name = logging::plain(name);
            match floor {
                Some(OffersFloor { orb, amount }) => format!("{name} from {amount} {}", orb.id()),
                None => format!("{name} at any price"),
            }
        }
        Query::Exchange(id) => logging::plain(id),
    }
}

/// The client of the searches.
struct Searches<T> {
    client: TradeClient<T>,
}

impl<T: Transport> Searches<T> {
    /// What the last launch left to wait for, read as the thread starts: the limits and the
    /// time of the last search its client read in the cache directory, and the wait of a
    /// refusal. A refusal the download of the item names met since the launch, before the
    /// thread started, counts as one kept: on the safe side.
    fn waits_at_launch(&self) -> WaitsAtLaunch {
        let now = Instant::now();
        WaitsAtLaunch {
            next_search: self.next_search(now),
            refusal_wait_runs: self.client.refused_until(now).is_some(),
        }
    }

    /// When the next search of each kind may leave, `now` at the earliest.
    fn next_search(&self, now: Instant) -> NextSearch {
        NextSearch {
            items: self.client.next_search(SearchKind::Items, now),
            exchange: self.client.next_search(SearchKind::Exchange, now),
        }
    }

    /// The answer to `order`: its outcome, a failure too, which the log tells, when the next
    /// search of each kind may leave, and what couldn't be read of the limits so far.
    fn answer(&mut self, order: Order) -> Answer {
        let outcome = self.outcome(order).unwrap_or_else(|error| {
            log::warn!("Trade site: {error}");
            match error {
                TradeError::Wait(until) => Outcome::Limited {
                    until,
                    cause: WaitCause::Limits,
                },
                TradeError::Refused { until, status } => Outcome::Limited {
                    until,
                    cause: WaitCause::of_refusal(status),
                },
                TradeError::Http(error) => Outcome::Failed(Failure::of(&error)),
            }
        });
        Answer {
            outcome,
            next_search: self.next_search(Instant::now()),
            unread_limits: self.client.unread_limits().clone(),
        }
    }

    /// What `order` gives: a search of items with its first offers, a search of the currency
    /// exchange, or the next offers of a search of items.
    fn outcome(&mut self, order: Order) -> Result<Outcome, TradeError> {
        match order {
            Order::Search(Search {
                language,
                league,
                query: query @ (Query::Items(_) | Query::Currency(_)),
            }) => {
                let search = self.client.search_items(language, &league, &query)?;
                log::info!(
                    "Trade site: {} offers found ({})",
                    search.total,
                    log_text(&query)
                );
                // The player never sees a search whose first offers can't be fetched.
                let (offers, rest) = self.fetch_next(Rest {
                    language,
                    search_id: search.id,
                    offers: search.offers,
                })?;
                Ok(Outcome::Items {
                    offers,
                    total: search.total,
                    rest,
                })
            }
            Order::Search(Search {
                language,
                league,
                query: Query::Exchange(want),
            }) => {
                let search = self.client.search_exchange(language, &league, &want)?;
                log::info!(
                    "Trade site: {} exchange offers of {}",
                    search.total,
                    logging::plain(&want)
                );
                Ok(Outcome::Exchange {
                    offers: search.offers,
                    total: search.total,
                })
            }
            Order::More(rest) => {
                let (offers, rest) = self.fetch_next(rest)?;
                Ok(Outcome::More { offers, rest })
            }
        }
    }

    /// The next [`FETCH_SIZE`] offers of `rest`, and those left after them.
    fn fetch_next(&mut self, mut rest: Rest) -> Result<(Vec<ItemOffer>, Rest), TradeError> {
        if rest.is_empty() {
            return Ok((Vec::new(), rest));
        }
        let wait = self
            .client
            .next_fetch(Instant::now())
            .saturating_duration_since(Instant::now());
        if wait > LONGEST_FETCH_WAIT {
            return Err(TradeError::Wait(Instant::now() + wait));
        }
        thread::sleep(wait);
        let count = rest.offers.len().min(FETCH_SIZE);
        let ids = rest.offers.get(..count).unwrap_or_default();
        let offers = self.client.fetch(rest.language, &rest.search_id, ids)?;
        rest.offers.drain(..count);
        Ok((offers, rest))
    }
}

#[cfg(test)]
mod tests;
