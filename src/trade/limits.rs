//! The limits of the trade site API, as it announces them in the headers of each answer:
//! when the next request of each kind may be sent.
//!
//! Each kind of request has its own policy, with windows of `hits` requests per `period`
//! (`X-Rate-Limit-Ip: 5:10:60,15:60:300`), and the hits the trade site counted in each window
//! (`X-Rate-Limit-Ip-State: 1:10:0,1:60:0`), for every request of the IP address: a browser or
//! another tool on the same address counts too. The application keeps the times of its own
//! requests, and adds the hits the trade site counted beyond them, as if made when it told
//! them: they leave the window later than the real ones, which keeps on the safe side. Nothing
//! is taken from constants: before the first answer, no limit is known. When in doubt (limits
//! that can't be read), the limits known are kept.
//!
//! The limits are asked and told with `Instant`s, and count in a time of their own
//! ([`clock`]), which can tell a request sent before the start of the system: what they know
//! is kept in a file of the cache directory when a search leaves and after each answer, and
//! read at the next launch ([`kept`]).

mod clock;
mod kept;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};

use self::clock::{Clock, Time};
use self::kept::LimitsFile;
use crate::logging;

/// Added to the end of a window: the clock of the trade site isn't ours.
const MARGIN: Duration = Duration::from_secs(1);
/// How long the requests are kept before the windows are known: the longest window measured
/// (6 h).
const DEFAULT_HISTORY: Duration = Duration::from_hours(6);
/// The wait after a refusal that doesn't say how long to wait.
const DEFAULT_RETRY_AFTER: Duration = Duration::from_mins(1);
/// The longest time read in a header, so that a wrong number can't overflow a time: the
/// longest window measured is 6 h.
const LONGEST_HEADER_TIME: Duration = Duration::from_hours(24);

/// The kinds of requests, each with its own limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// A search, which gives the ids of the offers.
    Search,
    /// The offers of a search, a few per request
    /// ([`FETCH_SIZE`](super::client::FETCH_SIZE)).
    Fetch,
}

impl Policy {
    /// Every policy, in the order of [`Self::index`]: as many limits are kept.
    const ALL: [Self; 2] = [Self::Search, Self::Fetch];

    /// The policy named in `X-Rate-Limit-Policy`.
    fn named(name: &str) -> Option<Self> {
        match name {
            "trade-search-request-limit" => Some(Self::Search),
            "trade-fetch-request-limit" => Some(Self::Fetch),
            _ => None,
        }
    }

    /// The place of its limits among those of every policy, in memory and in the file that
    /// keeps them: a change of this order is a change of the version of the file ([`kept`]).
    fn index(self) -> usize {
        match self {
            Self::Search => 0,
            Self::Fetch => 1,
        }
    }
}

/// The headers of an answer the limits read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LimitHeaders {
    /// `X-Rate-Limit-Policy`.
    pub policy: Option<String>,
    /// One for each rule of `X-Rate-Limit-Rules`.
    pub rules: Vec<RuleHeaders>,
    /// `Retry-After`, in seconds.
    pub retry_after: Option<String>,
}

/// The headers of a rule; empty when missing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuleHeaders {
    /// `Ip`.
    pub name: String,
    /// `X-Rate-Limit-<name>`, e.g. `5:10:60,15:60:300`.
    pub limits: String,
    /// `X-Rate-Limit-<name>-State`, e.g. `1:10:0,1:60:0`.
    pub state: String,
}

impl RuleHeaders {
    /// The rule as the log writes it, each header on one short line: its name, its limits,
    /// then its state.
    pub fn to_log_text(&self) -> String {
        format!(
            "{} {} / {}",
            logging::plain(&self.name),
            logging::plain(&self.limits),
            logging::plain(&self.state)
        )
    }
}

/// What the trade site told of its limits since the launch that the application couldn't
/// read, its headers changed maybe: the limits known are kept each time. The first of each
/// case is logged, alone, since every answer would say the same and fill the last lines of
/// the log a bug report sends; the summary of the report tells them all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnreadLimits {
    /// The name of the first policy the application didn't know, as the log writes it.
    pub unknown_policy: Option<String>,
    /// The first rule it couldn't read, as the log writes it ([`RuleHeaders::to_log_text`]).
    pub unreadable_rule: Option<String>,
    /// A request was answered with a success that told no limits.
    pub has_answer_without_limits: bool,
}

/// A request of the application: when it left, and when its answer, or its failure, came.
/// The trade site counted it in between, if it did: it is in a window since it left at the
/// earliest, and until its answer leaves it at the latest; each count takes the time and
/// the case on the safe side. Told with `Instant`s, and kept in the [`Time`] of the limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hit<T = Instant> {
    pub sent: T,
    pub answered: T,
    /// The trade site counted it for sure: it answered a success with its limits. Only
    /// these are taken from its counts to find the hits of the other tools; all of them stay
    /// in the windows.
    pub counted: bool,
}

/// A window of a policy: `hits` requests at most per `period`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Window {
    hits: usize,
    period: Duration,
    /// The hits the trade site counted beyond the requests of the application…
    others: usize,
    /// …when it told them.
    told: Time,
}

impl Window {
    /// When the window allows one more request, among the `requests` of the application
    /// (oldest first). Without a new request or answer, the time told never comes sooner
    /// when asked again: the margin applies to whether a hit is in the window too.
    fn ready_at(&self, requests: &[Hit<Time>], now: Time) -> Time {
        if self.hits == 0 {
            // A window of no request allows none during its period.
            return (self.told + self.period + MARGIN).max(now);
        }
        let start = now.checked_sub(self.period + MARGIN);
        let inside = |time: Time| start.is_none_or(|start| time > start);
        // The requests of the application in the window, oldest first.
        let first = requests.partition_point(|request| !inside(request.answered));
        let ours = requests.get(first..).unwrap_or_default();
        let others = if inside(self.told) { self.others } else { 0 };
        let count = ours.len().saturating_add(others);
        if count < self.hits {
            return now;
        }
        // The window allows a request once `count - hits + 1` hits have left it: the one
        // of index `count - hits` among all of them, oldest first, found without listing
        // them.
        let index = count - self.hits;
        let before_told = ours.partition_point(|request| request.answered <= self.told);
        let leaving = if index < before_told {
            ours.get(index).map(|request| request.answered)
        } else if index - before_told < others {
            Some(self.told)
        } else {
            ours.get(index - others).map(|request| request.answered)
        };
        // Always found: the index is below the count.
        leaving.map_or(now, |leaving| leaving + self.period + MARGIN)
    }
}

/// The limits of one policy.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct PolicyLimits {
    /// The requests of the application, in the order of their answers, as long as a window
    /// counts them. Named `sent` in the file of the limits, as its version 1 wrote them.
    #[serde(rename = "sent")]
    requests: Vec<Hit<Time>>,
    windows: Vec<Window>,
    /// The end of a restriction told by the trade site.
    blocked_until: Option<Time>,
}

impl PolicyLimits {
    /// When the policy allows one more request, `now` at the earliest: once each of its
    /// windows does, and after the restriction the trade site told.
    fn ready_at(&self, now: Time) -> Time {
        self.windows
            .iter()
            .map(|window| window.ready_at(&self.requests, now))
            .fold(now.max(self.blocked_until.unwrap_or(now)), Time::max)
    }

    /// Counts a request of the application, the last one answered, and forgets those no
    /// window counts any more.
    fn count_request(&mut self, hit: Hit<Time>) {
        self.forget_before(hit.answered);
        self.requests.push(hit);
    }

    /// Forgets the requests no window counts any more at `now`: those answered before its
    /// longest window, or before 6 h while none is known.
    fn forget_before(&mut self, now: Time) {
        let history = self
            .windows
            .iter()
            .map(|window| window.period)
            .max()
            .unwrap_or(DEFAULT_HISTORY);
        if let Some(start) = now.checked_sub(history + MARGIN) {
            self.requests.retain(|request| request.answered > start);
        }
    }

    /// Reads the windows and the restriction the `headers` of an answer received at `now`
    /// tell. Gives the first rule that can't be read, if any: the windows known are then
    /// kept, as they are when the answer tells none.
    fn read_answer<'h>(&mut self, headers: &'h LimitHeaders, now: Time) -> Option<&'h RuleHeaders> {
        let read = read_rules(headers);
        if let Ok(read) = &read
            && !read.is_empty()
        {
            self.windows = read
                .iter()
                .map(|window| self.window_told(window, now))
                .collect();
        }
        // The longest restriction read applies, whatever the windows.
        let restricted = longest_restriction(headers);
        if !restricted.is_zero() {
            let until = now + restricted + MARGIN;
            self.blocked_until = Some(self.blocked_until.map_or(until, |known| known.max(until)));
        }
        read.err()
    }

    /// The window `read` in an answer received at `now`: the hits the trade site counted in
    /// it beyond the requests of the application are those of other tools.
    fn window_told(&self, read: &ReadWindow, now: Time) -> Window {
        // Only the requests the trade site counts for sure: counted, and left within the
        // window, less the margin. Fewer of ours leave more hits to the other tools.
        let start = now.checked_sub(read.period.saturating_sub(MARGIN));
        let ours = self
            .requests
            .iter()
            .filter(|request| request.counted && start.is_none_or(|start| request.sent > start))
            .count();
        Window {
            hits: read.hits,
            period: read.period,
            others: read.counted_hits.saturating_sub(ours),
            told: now,
        }
    }
}

/// A window as the headers tell it.
struct ReadWindow {
    hits: usize,
    period: Duration,
    /// The hits the trade site counted in it.
    counted_hits: usize,
}

/// The windows of every rule of `headers`, or the first rule that can't be read: one puts
/// the whole answer in doubt, so that no window is read from the rules beside it.
fn read_rules(headers: &LimitHeaders) -> Result<Vec<ReadWindow>, &RuleHeaders> {
    let rules: Result<Vec<_>, _> = headers
        .rules
        .iter()
        .map(|rule| read_rule(rule).ok_or(rule))
        .collect();
    Ok(rules?.into_iter().flatten().collect())
}

/// The windows of a rule; `None` when a window can't be read, or when the limits and the
/// state don't have the same windows.
fn read_rule(rule: &RuleHeaders) -> Option<Vec<ReadWindow>> {
    let limits: Vec<&str> = rule.limits.split(',').collect();
    let states: Vec<&str> = rule.state.split(',').collect();
    if limits.len() != states.len() {
        return None;
    }
    limits
        .iter()
        .zip(&states)
        .map(|(limit, state)| {
            let (hits, period, _) = triple(limit)?;
            let (counted_hits, counted_period, _) = triple(state)?;
            (period == counted_period).then(|| ReadWindow {
                hits: hit_count(hits),
                period: header_time(period),
                counted_hits: hit_count(counted_hits),
            })
        })
        .collect()
}

/// How long the trade site refuses the requests that went over a window, the longest time
/// the states of `headers` tell (the third number of `6:10:60`): of every state that can be
/// read, also those of a rule whose windows can't.
fn longest_restriction(headers: &LimitHeaders) -> Duration {
    headers
        .rules
        .iter()
        .flat_map(|rule| rule.state.split(','))
        .filter_map(triple)
        .map(|(_, _, restricted)| header_time(restricted))
        .max()
        .unwrap_or_default()
}

/// What the limits know, which their file keeps from one launch to the next.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Known {
    /// The limits of each policy, at its [`Policy::index`].
    #[serde(deserialize_with = "first_policies")]
    policies: [PolicyLimits; Policy::ALL.len()],
    /// When the last search left, whatever its kind.
    last_search: Option<Time>,
}

/// The limits of the policies in a file: the first ones, up to v0.6.2 those of the currency
/// exchange coming after them.
fn first_policies<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<[PolicyLimits; Policy::ALL.len()], D::Error> {
    let mut policies = Vec::<PolicyLimits>::deserialize(deserializer)?;
    policies.truncate(Policy::ALL.len());
    policies
        .try_into()
        .map_err(|_| de::Error::custom("the limits of a policy are missing"))
}

/// The limits of every policy, and the time of the last search. Outside the tests, only
/// [`Limits::kept_in`] builds them, so that the application can't be handed limits that
/// forget their cache directory.
#[derive(Debug)]
pub struct Limits {
    known: Known,
    /// Tells the time of each `Instant` the limits are given.
    clock: Clock,
    /// Where what they know is kept; without a cache directory, it ends with the application.
    file: Option<LimitsFile>,
    /// What the answers told that couldn't be read, since the launch.
    unread: UnreadLimits,
}

#[cfg(test)]
impl Default for Limits {
    /// No limit known yet nor kept, on a clock that starts now.
    fn default() -> Self {
        Self::kept_in(None)
    }
}

impl Limits {
    /// What the last launch knew, read from the file of the limits in `directory`, and what
    /// this one learns kept there in turn ([`Self::keep`]). Without a directory, no limit is
    /// known before the first answer.
    #[must_use]
    pub fn kept_in(directory: Option<PathBuf>) -> Self {
        Self::starting(Clock::starting_now(), directory)
    }

    /// The limits of an application launched when `clock` starts, read from `directory`.
    fn starting(clock: Clock, directory: Option<PathBuf>) -> Self {
        let file = directory.map(LimitsFile::in_directory);
        let read = file.as_ref().and_then(|file| file.read(clock.started_at()));
        let mut limits = Self {
            known: Known::default(),
            clock,
            file,
            unread: UnreadLimits::default(),
        };
        if let Some(read) = read {
            limits.known = read.known;
            if read.after_launch > 0 {
                // Kept as read, on a clock that just started on the clock of the system: a
                // time read as this launch is then one of the past for the next launch, which
                // doesn't start its wait over. Only then: a file without such a time stays as
                // it is, for a launch whose clock would be right again.
                limits.keep_behind(Duration::ZERO);
            }
        }
        limits
    }

    /// Keeps what the limits know in their file, for the next launch: asked when a search
    /// leaves, and after each answer.
    pub fn keep(&mut self) {
        self.keep_behind(self.clock.behind_system());
    }

    /// Keeps what the limits know, their clock `behind_system` behind the clock of the
    /// system.
    fn keep_behind(&mut self, behind_system: Duration) {
        if let Some(file) = &mut self.file {
            file.keep(&self.known, behind_system);
        }
    }

    /// When a request of `policy` may be sent, `now` at the earliest.
    #[must_use]
    pub fn ready_at(&self, policy: Policy, now: Instant) -> Instant {
        let time = self.clock.time_of(now);
        let ready = self.known.policies[policy.index()].ready_at(time);
        // Counted from `now`, which an `Instant` can always tell.
        now + ready.saturating_duration_since(time)
    }

    /// Counts a search that leaves at `now`, whatever its kind.
    pub fn count_search(&mut self, now: Instant) {
        self.known.last_search = Some(self.clock.time_of(now));
    }

    /// How long before `now` the last search left, of this launch or of the last one; `None`
    /// when no search is known.
    #[must_use]
    pub fn since_last_search(&self, now: Instant) -> Option<Duration> {
        let last = self.known.last_search?;
        Some(self.clock.time_of(now).saturating_duration_since(last))
    }

    /// Counts a request of `policy`, once its answer, or its failure, came: a request that
    /// failed counts too.
    pub fn count_request(&mut self, policy: Policy, hit: Hit) {
        self.known.policies[policy.index()].count_request(Hit {
            sent: self.clock.time_of(hit.sent),
            answered: self.clock.time_of(hit.answered),
            counted: hit.counted,
        });
    }

    /// Reads the limits of an answer received `now` to a request of `expected`, which the
    /// answer names itself when it can: of a refusal too, whose own wait every request shares
    /// ([`refusal_wait`]). A policy the application doesn't know and a rule it can't read are
    /// logged and noted ([`UnreadLimits`]), the first of each alone.
    pub fn read_answer(&mut self, expected: Policy, headers: &LimitHeaders, now: Instant) {
        let policy = match headers.policy.as_deref() {
            None => expected,
            Some(name) => Policy::named(name).unwrap_or_else(|| {
                if let Some(line) = self.note_unknown_policy(name) {
                    log::warn!("{line}");
                }
                expected
            }),
        };
        let unreadable =
            self.known.policies[policy.index()].read_answer(headers, self.clock.time_of(now));
        if let Some(line) = unreadable.and_then(|rule| self.note_unreadable_rule(rule)) {
            log::warn!("{line}");
        }
    }

    /// What the answers told of the limits that couldn't be read, since the launch.
    #[must_use]
    pub fn unread(&self) -> &UnreadLimits {
        &self.unread
    }

    /// Notes the policy `name`, which the application doesn't know, and gives its line of the
    /// log: for the first one of the launch alone.
    fn note_unknown_policy(&mut self, name: &str) -> Option<String> {
        if self.unread.unknown_policy.is_some() {
            return None;
        }
        let name = logging::plain(name);
        let line = format!("Unknown policy of the trade site: {name}");
        self.unread.unknown_policy = Some(name);
        Some(line)
    }

    /// Notes `rule`, which can't be read, and gives its line of the log: for the first one of
    /// the launch alone.
    fn note_unreadable_rule(&mut self, rule: &RuleHeaders) -> Option<String> {
        if self.unread.unreadable_rule.is_some() {
            return None;
        }
        let rule = rule.to_log_text();
        let line = format!("Unexpected limits of the trade site, the known ones are kept: {rule}");
        self.unread.unreadable_rule = Some(rule);
        Some(line)
    }

    /// Notes a success that told no limits, and gives its line of the log: for the first one
    /// of the launch alone. Its headers renamed, maybe: only the interval between two
    /// searches and the wait of a refusal hold then.
    pub fn note_answer_without_limits(&mut self) -> Option<&'static str> {
        if self.unread.has_answer_without_limits {
            return None;
        }
        self.unread.has_answer_without_limits = true;
        Some("Trade site: an answer told no limits, the known ones are kept")
    }
}

/// The longest wait a refusal can ask, and the longest restriction of a policy: a day, and
/// the margin.
pub const LONGEST_REFUSAL_WAIT: Duration = LONGEST_HEADER_TIME.saturating_add(MARGIN);

/// How long a refusal ([`RefusalStatus`](super::transport::RefusalStatus)) asks every
/// request to wait: the delay of `Retry-After`, or a minute when it gives none, or the
/// restriction its limits tell when longer, a day at most, and the margin.
pub fn refusal_wait(headers: &LimitHeaders) -> Duration {
    let delay = headers
        .retry_after
        .as_deref()
        .and_then(|seconds| seconds.trim().parse().ok())
        .map_or(DEFAULT_RETRY_AFTER, header_time);
    delay.max(longest_restriction(headers)) + MARGIN
}

/// A time read in a header, at most a day.
fn header_time(seconds: u64) -> Duration {
    Duration::from_secs(seconds).min(LONGEST_HEADER_TIME)
}

/// A number of hits read in a header.
fn hit_count(hits: u64) -> usize {
    usize::try_from(hits).unwrap_or(usize::MAX)
}

/// The three numbers of `5:10:60`.
fn triple(text: &str) -> Option<(u64, u64, u64)> {
    let mut numbers = text.trim().split(':').map(str::parse);
    match (
        numbers.next(),
        numbers.next(),
        numbers.next(),
        numbers.next(),
    ) {
        (Some(Ok(first)), Some(Ok(second)), Some(Ok(third)), None) => Some((first, second, third)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
