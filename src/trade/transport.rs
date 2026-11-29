//! The way requests reach the trade site: over the network with `ureq`, or to a fake trade
//! site in the tests, and the answers, whatever their status, with the headers of their
//! limits. Every request goes through [`Guarded`], which sends nothing during the wait of a
//! refusal; the errors of the searches and of the download of the item names tell a request
//! not sent, or refused, with the texts written here.

use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;

use super::limits::{self, LimitHeaders, RuleHeaders};
use super::refusal::Refusal;
use crate::http::{self, HttpError};
use crate::logging;

/// The code of [`RefusalStatus::Forbidden`].
const FORBIDDEN: u16 = 403;
/// The code of [`RefusalStatus::TooManyRequests`].
const TOO_MANY_REQUESTS: u16 = 429;

/// The statuses by which the trade site refuses a request: nothing is sent for a while.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RefusalStatus {
    /// The trade site turns the address away without naming a limit, for a cause not known
    /// yet.
    Forbidden,
    /// The trade site refuses the request for its limits.
    TooManyRequests,
}

impl RefusalStatus {
    /// The refusal the `status` of an answer tells, if it is one.
    fn of(status: u16) -> Option<Self> {
        match status {
            FORBIDDEN => Some(Self::Forbidden),
            TOO_MANY_REQUESTS => Some(Self::TooManyRequests),
            _ => None,
        }
    }

    /// Its code, as the log writes it.
    fn code(self) -> u16 {
        match self {
            Self::Forbidden => FORBIDDEN,
            Self::TooManyRequests => TOO_MANY_REQUESTS,
        }
    }
}

/// How an error tells a request not sent, nothing being sent before `until`: one text for the
/// searches of offers and for the download of the item names.
pub(super) fn not_sent_text(until: Instant) -> String {
    format!("not sent, {} s to wait", seconds_left(until))
}

/// How an error tells a request refused with `status`, nothing being sent before `until`: one
/// text for the searches of offers and for the download of the item names.
pub(super) fn refused_text(status: RefusalStatus, until: Instant) -> String {
    format!(
        "refused with the status {}, {} s to wait",
        status.code(),
        seconds_left(until)
    )
}

/// The whole seconds left before `until`.
fn seconds_left(until: Instant) -> u64 {
    until.saturating_duration_since(Instant::now()).as_secs()
}

/// `status` is a success (2xx).
fn is_success(status: u16) -> bool {
    (200..300).contains(&status)
}

/// A request to the trade site: a `GET`, or a `POST` of a JSON body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Request {
    pub url: String,
    pub body: Option<String>,
}

/// An answer of the trade site, whatever its status: its limits are read even when its body
/// can't be.
#[derive(Debug)]
pub(super) struct Answer {
    pub status: u16,
    pub limits: LimitHeaders,
    /// Of an error status too: the trade site says there why it turned a search down.
    pub body: Result<String, ureq::Error>,
}

impl Answer {
    /// The status is a success (2xx).
    pub fn is_success(&self) -> bool {
        is_success(self.status)
    }

    /// The JSON of a success. An error status is an error, whose message is logged.
    pub fn into_json<A: DeserializeOwned>(self) -> Result<A, HttpError> {
        if !self.is_success() {
            self.log_error_message();
            return Err(HttpError::Request(ureq::Error::StatusCode(self.status)));
        }
        let body = self.body.map_err(HttpError::Request)?;
        serde_json::from_str(&body).map_err(HttpError::Json)
    }

    /// Writes to the log why the trade site answered with an error status, when it says so:
    /// after a change of the game, the filter it no longer knows is named there.
    fn log_error_message(&self) {
        let message = self.body.as_deref().ok().and_then(error_message);
        if let Some(message) = message {
            log::warn!("Trade site: status {}, \"{message}\"", self.status);
        }
    }
}

/// The message of the body of an error, `{"error": {"code": 2, "message": "Unknown item base
/// type"}}`, as the log writes a text of a web service: one short line.
fn error_message(body: &str) -> Option<String> {
    let body: serde_json::Value = serde_json::from_str(body).ok()?;
    let message = body.get("error")?.get("message")?.as_str()?;
    Some(logging::plain(message))
}

/// How the requests are sent: over the network, or to a fake trade site in the tests.
pub(super) trait Transport {
    /// Sends `request`, and gives its answer whatever its status; an error when none came.
    fn send(&mut self, request: &Request) -> Result<Answer, ureq::Error>;
}

/// The only way to the trade site: nothing is sent during the wait of a refusal, and a
/// refusal ([`RefusalStatus`]) starts one, for every request of the application, since all
/// of them reach the same site from the same address. No request can go around it: its
/// fields are private, and only [`Guarded::network`] builds a [`Network`] outside the tests.
pub(super) struct Guarded<T> {
    transport: T,
    /// The wait asked by a refusal, shared by the searches of offers and the download of the
    /// item names.
    refusal: Refusal,
}

/// What became of an attempt to send a request through [`Guarded`].
#[derive(Debug)]
pub(super) enum Attempt {
    /// Not sent: the trade site refused a request, of this Exile Market or of another one,
    /// and nothing is sent before this time.
    Waiting(Instant),
    /// Sent, but no answer came.
    Unanswered(ureq::Error),
    /// The trade site refused it: nothing is sent before `until`, nor after it while another
    /// refusal asks a longer wait.
    Refused {
        status: RefusalStatus,
        /// The limits its answer told.
        limits: LimitHeaders,
        until: Instant,
    },
    /// An answer that isn't a refusal, of any other status.
    Answered(Answer),
}

impl Guarded<Network> {
    /// The trade site over the network, whose wait of a refusal is `refusal`: the only way
    /// out of this module to build a [`Network`].
    pub fn network(refusal: Refusal) -> Self {
        Self {
            transport: Network::new(),
            refusal,
        }
    }
}

impl<T: Transport> Guarded<T> {
    /// A fake trade site `transport` behind the guard, for the tests.
    #[cfg(test)]
    pub fn new(transport: T, refusal: Refusal) -> Self {
        Self { transport, refusal }
    }

    /// The end of the wait of a refusal, while it is after `now`.
    pub fn refused_until(&self, now: Instant) -> Option<Instant> {
        self.refusal.until(now)
    }

    /// Sends `request`, unless the wait of a refusal holds, of this Exile Market or of another
    /// one; a refusal starts one, as long as it asks ([`limits::refusal_wait`]).
    pub fn send(&mut self, request: &Request) -> Attempt {
        // Its file read again: another Exile Market may have been refused since.
        if let Some(until) = self.refusal.until_read_again(Instant::now()) {
            return Attempt::Waiting(until);
        }
        let answer = match self.transport.send(request) {
            Ok(answer) => answer,
            Err(error) => return Attempt::Unanswered(error),
        };
        if let Some(status) = RefusalStatus::of(answer.status) {
            let wait = limits::refusal_wait(&answer.limits);
            log::warn!("{}", refusal_log(&answer, wait));
            answer.log_error_message();
            let until = Instant::now() + wait;
            self.refusal.extend(until);
            return Attempt::Refused {
                status,
                limits: answer.limits,
                until,
            };
        }
        Attempt::Answered(answer)
    }
}

/// The rules of a refusal its line of the log writes: the trade site tells one or two, and
/// their number is otherwise bounded by the size of the headers only.
const LOGGED_RULES: usize = 4;

/// The line of the log for the refusal `answer`, with the headers its `wait` was read from:
/// the first refusal a player meets tells what the trade site really writes in them (none
/// read yet on 2026-11-20, see `docs/trade-site-usage.md`).
fn refusal_log(answer: &Answer, wait: Duration) -> String {
    let limits = &answer.limits;
    let text_or_none = |header: &Option<String>| {
        header
            .as_deref()
            .map_or_else(|| "none".to_owned(), logging::plain)
    };
    // As the limits that can't be read are logged: the limits of a rule, then its state.
    let mut rules: Vec<String> = limits
        .rules
        .iter()
        .take(LOGGED_RULES)
        .map(|rule| {
            format!(
                "{} {} / {}",
                logging::plain(&rule.name),
                logging::plain(&rule.limits),
                logging::plain(&rule.state)
            )
        })
        .collect();
    if limits.rules.len() > LOGGED_RULES {
        rules.push(format!("… {} rules in all", limits.rules.len()));
    }
    if rules.is_empty() {
        rules.push("none".to_owned());
    }
    format!(
        "Trade site: request refused with the status {}, nothing sent for {} s (policy: {}; \
         Retry-After: {}; rules: {})",
        answer.status,
        wait.as_secs(),
        text_or_none(&limits.policy),
        text_or_none(&limits.retry_after),
        rules.join(", ")
    )
}

/// The requests sent with `ureq`, which keeps no cookie (its `cookies` feature is off, see
/// `Cargo.toml`), and follows no redirection: each request is one request counted by the
/// limits, and a redirection is an error status.
pub(super) struct Network(ureq::Agent);

impl Network {
    /// The network, reached with the agent of the application ([`http::agent`]).
    fn new() -> Self {
        Self(http::agent())
    }
}

impl Transport for Network {
    fn send(&mut self, request: &Request) -> Result<Answer, ureq::Error> {
        let mut response = match &request.body {
            Some(body) => any_status(self.0.post(&request.url))
                .content_type("application/json")
                .send(body)?,
            None => any_status(self.0.get(&request.url)).call()?,
        };
        let limits = limit_headers(response.headers());
        let status = response.status().as_u16();
        // Of an error too, a short one: see `Answer::log_error_message`.
        let body = if is_success(status) {
            http::read_text(response.body_mut())
        } else {
            http::read_error_text(response.body_mut())
        };
        Ok(Answer {
            status,
            limits,
            body,
        })
    }
}

/// An error status is an answer too, whose limits and message are read. The agent follows
/// no redirection (`http::agent`).
fn any_status<B>(request: ureq::RequestBuilder<B>) -> ureq::RequestBuilder<B> {
    request.config().http_status_as_error(false).build()
}

/// The headers of an answer the limits read: `X-Rate-Limit-Rules` names the rules, each with
/// its limits in `X-Rate-Limit-<rule>` and its counts in `X-Rate-Limit-<rule>-State`.
fn limit_headers(headers: &ureq::http::HeaderMap) -> LimitHeaders {
    let header = |name: &str| {
        headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    };
    let rules = header("x-rate-limit-rules")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|rule| !rule.is_empty())
        .map(|rule| {
            // Missing, its headers are empty: unreadable, they keep the limits known.
            let name = format!("x-rate-limit-{}", rule.to_ascii_lowercase());
            RuleHeaders {
                name: rule.to_owned(),
                limits: header(&name).unwrap_or_default(),
                state: header(&format!("{name}-state")).unwrap_or_default(),
            }
        })
        .collect();
    LimitHeaders {
        policy: header("x-rate-limit-policy"),
        rules,
        retry_after: header("retry-after"),
    }
}

#[cfg(test)]
mod tests;
