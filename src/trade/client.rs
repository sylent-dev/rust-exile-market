//! The client of the trade site API: the searches of items and their offers, and the searches
//! of the currency exchange, within the limits the trade site announces.
//!
//! It never sends a request its limits don't allow, and lets [`SEARCH_INTERVAL`] pass at
//! least between two searches, whatever the item: what the limits know and the time of the
//! last search are kept in the cache directory when a search leaves and after each answer,
//! so that a new launch still counts them. It sends no session cookie: the searches work
//! without an account. The rules of its use are in `docs/trade-site-usage.md`.

use std::fmt;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;

use super::limits::{Hit, Limits, Policy, UnreadLimits};
use super::offers::{ApiExchange, ApiFetch, ApiSearch, ExchangeOffer, ItemOffer};
use super::query::{self, Query, SearchKind};
use super::refusal::Refusal;
use super::transport::{
    self, Answer, Attempt, Guarded, Network, RefusalStatus, Request, Transport,
};
use crate::http::{self, HttpError};
use crate::language::Language;
use crate::league::League;

/// The time between two searches, at least.
const SEARCH_INTERVAL: Duration = Duration::from_secs(10);
/// The offers one fetch gives at most.
pub const FETCH_SIZE: usize = 10;

/// Why the trade site gave no answer.
#[derive(Debug)]
pub enum TradeError {
    /// The limits don't allow the request before this time: it wasn't sent.
    Wait(Instant),
    /// The trade site refused the request with this status: nothing is sent before `until`.
    Refused {
        until: Instant,
        status: RefusalStatus,
    },
    /// No answer, an error status, or an answer that isn't the expected one.
    Http(HttpError),
}

impl fmt::Display for TradeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wait(until) => formatter.write_str(&transport::not_sent_text(*until)),
            Self::Refused { until, status } => {
                formatter.write_str(&transport::refused_text(*status, *until))
            }
            Self::Http(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for TradeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Http(error) => Some(error),
            Self::Wait(_) | Self::Refused { .. } => None,
        }
    }
}

impl From<HttpError> for TradeError {
    fn from(error: HttpError) -> Self {
        Self::Http(error)
    }
}

/// A search of items: the ids of its offers, the cheapest first, to fetch [`FETCH_SIZE`]
/// at a time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSearch {
    pub id: String,
    pub offers: Vec<String>,
    /// The offers found, more than the ids given when there are many.
    pub total: u64,
}

/// A search of the currency exchange, with its offers.
#[derive(Debug, Clone, PartialEq)]
pub struct ExchangeSearch {
    pub offers: Vec<ExchangeOffer>,
    pub total: u64,
}

/// The client of the trade site.
pub struct TradeClient<T = Network> {
    transport: Guarded<T>,
    /// The limits of the trade site, and when the last search left.
    limits: Limits,
}

impl TradeClient {
    /// The client of the trade site, which counts the requests the last launch kept in
    /// `cache_directory`, and keeps its own there.
    #[must_use]
    pub fn new(refusal: Refusal, cache_directory: Option<PathBuf>) -> Self {
        Self::with_guarded(Guarded::network(refusal), Limits::kept_in(cache_directory))
    }
}

impl<T: Transport> TradeClient<T> {
    /// The client of the fake trade site `transport`, for the tests.
    #[cfg(test)]
    pub(super) fn with_transport(transport: T, refusal: Refusal) -> Self {
        Self::with_guarded(Guarded::new(transport, refusal), Limits::default())
    }

    /// The client of the fake trade site `transport` in an application launched with
    /// `cache_directory`, which counts the requests the last launch kept there, for the tests.
    #[cfg(test)]
    pub(super) fn launched_with(transport: T, cache_directory: PathBuf) -> Self {
        Self::with_guarded(
            Guarded::new(transport, Refusal::default()),
            Limits::kept_in(Some(cache_directory)),
        )
    }

    /// The client of the trade site behind `transport`, which knows `limits` of it.
    fn with_guarded(transport: Guarded<T>, limits: Limits) -> Self {
        Self { transport, limits }
    }

    /// What the trade site told of its limits that couldn't be read, since the launch.
    #[must_use]
    pub fn unread_limits(&self) -> &UnreadLimits {
        self.limits.unread()
    }

    /// When a search of `kind` may be sent, `now` at the earliest: [`SEARCH_INTERVAL`] after
    /// the last search, of the last launch too, once its limits allow it; for items, once
    /// they also allow the fetch of its first offers.
    #[must_use]
    pub fn next_search(&self, kind: SearchKind, now: Instant) -> Instant {
        let interval = self
            .limits
            .since_last_search(now)
            .map_or(now, |since| now + SEARCH_INTERVAL.saturating_sub(since));
        let policies: &[Policy] = match kind {
            SearchKind::Items | SearchKind::Currency => &[Policy::Search, Policy::Fetch],
            SearchKind::Exchange => &[Policy::Exchange],
        };
        policies
            .iter()
            .map(|&policy| self.ready_at(policy, now))
            .fold(interval, Instant::max)
    }

    /// When a request of `policy` may be sent: once its limits allow it, and after the wait
    /// of a refusal, whichever request of the application the trade site refused.
    fn ready_at(&self, policy: Policy, now: Instant) -> Instant {
        let ready = self.limits.ready_at(policy, now);
        self.refused_until(now)
            .map_or(ready, |until| ready.max(until))
    }

    /// The end of the wait of a refusal, while it is after `now`: of a request of this launch,
    /// or of the last one, which kept it.
    #[must_use]
    pub fn refused_until(&self, now: Instant) -> Option<Instant> {
        self.transport.refused_until(now)
    }

    /// When the next offers of a search may be fetched.
    #[must_use]
    pub fn next_fetch(&self, now: Instant) -> Instant {
        self.ready_at(Policy::Fetch, now)
    }

    /// Searches `query`, of items or of a currency among them, in `league`, on the trade site of
    /// `language`.
    pub fn search_items(
        &mut self,
        language: Language,
        league: &League,
        query: &Query,
    ) -> Result<ItemSearch, TradeError> {
        self.check_search(SearchKind::Items)?;
        let request = Request {
            url: format!(
                "{}/api/trade2/search/poe2/{}",
                super::host(language),
                http::encode(league.id())
            ),
            body: Some(query.to_json().to_string()),
        };
        let answer: ApiSearch = self.send(Policy::Search, &request)?;
        Ok(ItemSearch {
            total: answer.total(),
            id: answer.id,
            offers: answer.result,
        })
    }

    /// The offers `ids` of the search `search`, [`FETCH_SIZE`] at most, in their order: never
    /// more offers than the ids asked, whatever the answer holds.
    pub fn fetch(
        &mut self,
        language: Language,
        search: &str,
        ids: &[String],
    ) -> Result<Vec<ItemOffer>, TradeError> {
        let ids = ids.get(..FETCH_SIZE).unwrap_or(ids);
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let request = Request {
            url: format!(
                "{}/api/trade2/fetch/{}?query={}&realm=poe2",
                super::host(language),
                ids.iter()
                    .map(|id| http::encode(id))
                    .collect::<Vec<_>>()
                    .join(","),
                http::encode(search)
            ),
            body: None,
        };
        let answer: ApiFetch = self.send(Policy::Fetch, &request)?;
        Ok(answer.at_most(ids.len()).offers(language))
    }

    /// Searches the offers of the item of the currency exchange `want` in `league`, on the
    /// trade site of `language`.
    pub fn search_exchange(
        &mut self,
        language: Language,
        league: &League,
        want: &str,
    ) -> Result<ExchangeSearch, TradeError> {
        self.check_search(SearchKind::Exchange)?;
        let request = Request {
            url: format!(
                "{}/api/trade2/exchange/poe2/{}",
                super::host(language),
                http::encode(league.id())
            ),
            body: Some(query::exchange_search(want).to_string()),
        };
        let answer: ApiExchange = self.send(Policy::Exchange, &request)?;
        let total = answer.total;
        let offers = answer.offers();
        Ok(ExchangeSearch {
            // Without the count of the trade site, at least the offers it gave.
            total: total.unwrap_or(offers.len() as u64),
            offers,
        })
    }

    /// Counts a search of `kind`, unless it must wait ([`Self::next_search`]). It is counted,
    /// and kept in the file of the limits, before it leaves: a search the guard then holds
    /// back, for a refusal met meanwhile, still counts its interval, on the safe side.
    fn check_search(&mut self, kind: SearchKind) -> Result<(), TradeError> {
        let now = Instant::now();
        let ready = self.next_search(kind, now);
        if ready > now {
            return Err(TradeError::Wait(ready));
        }
        self.limits.count_search(now);
        // Before the search leaves: closed before its answer, the application still counts
        // its interval at the next launch.
        self.limits.keep();
        Ok(())
    }

    /// Sends `request` of `policy`, when its limits allow it, and reads its answer.
    fn send<A: DeserializeOwned>(
        &mut self,
        policy: Policy,
        request: &Request,
    ) -> Result<A, TradeError> {
        let sent = Instant::now();
        let ready = self.ready_at(policy, sent);
        if ready > sent {
            return Err(TradeError::Wait(ready));
        }
        let attempt = self.transport.send(request);
        let answer = self.count(policy, sent, attempt);
        // Whatever came: the next launch counts this request too.
        self.limits.keep();
        Ok(answer?.into_json()?)
    }

    /// Counts the request of `policy` sent at `sent`, now that `attempt` tells what came of
    /// it, with the limits its answer tells; gives the answer, unless the trade site refused.
    fn count(
        &mut self,
        policy: Policy,
        sent: Instant,
        attempt: Attempt,
    ) -> Result<Answer, TradeError> {
        // Counted once answered, with both times: nothing else is sent meanwhile
        // (`&mut self`). Only a success that tells the limits was counted for sure by the
        // trade site: a request that didn't reach it, or that it refused, may not be.
        let now = Instant::now();
        let hit = |counted| Hit {
            sent,
            answered: now,
            counted,
        };
        let answer = match attempt {
            // A refusal met meanwhile: by the download of the item names, or by another
            // Exile Market, whose wait the guard just read in its file.
            Attempt::Waiting(until) => return Err(TradeError::Wait(until)),
            Attempt::Unanswered(error) => {
                self.limits.count_request(policy, hit(false));
                return Err(HttpError::Request(error).into());
            }
            Attempt::Refused { status, limits, .. } => {
                self.limits.count_request(policy, hit(false));
                self.limits.read_answer(policy, &limits, now);
                return Err(TradeError::Refused {
                    // When a request of this policy may leave again: after the wait the
                    // refusal started for every request, counted once by the guard, and
                    // after what the limits it told still ask of this policy.
                    until: self.ready_at(policy, now),
                    status,
                });
            }
            Attempt::Answered(answer) => answer,
        };
        let tells_limits = !answer.limits.rules.is_empty();
        let counted = answer.is_success() && tells_limits;
        self.limits.count_request(policy, hit(counted));
        if answer.is_success()
            && !tells_limits
            && let Some(line) = self.limits.note_answer_without_limits()
        {
            log::warn!("{line}");
        }
        self.limits.read_answer(policy, &answer.limits, now);
        Ok(answer)
    }
}

#[cfg(test)]
mod tests;
