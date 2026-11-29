//! What the clients of the web services share: an agent that identifies the application and
//! gives up the requests that hang, the pace of the requests, and the JSON of the answers.

use std::fmt::{self, Write};
use std::io::Read;
use std::thread;
use std::time::{Duration, Instant};

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::logging;

/// A request that hangs is given up, and tried again later.
const TIMEOUT: Duration = Duration::from_secs(30);
/// A server that doesn't answer is given up sooner.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The longest answer read, once decompressed: the largest ones (the stats of the trade site,
/// a page of prices) are a few megabytes.
const MAX_BODY: u64 = 16 * 1024 * 1024;

/// Why a web service couldn't be read.
#[derive(Debug)]
pub enum HttpError {
    /// No answer, or an error status (e.g. 429 when its limits are reached).
    Request(ureq::Error),
    /// An answer that isn't the expected JSON: the service changed.
    Json(serde_json::Error),
}

impl HttpError {
    /// The service answered, with an error or something else than the expected JSON: the same
    /// request would likely fail the same way, so the next attempt waits longer and longer
    /// ([`Backoff`]). Without an answer (no network, a request that hangs), the next attempt
    /// can come soon; a request that hangs may have reached the service all the same, which
    /// this error alone can't tell: a client that sends several requests in a row counts a
    /// failure after its first answers as answered too (`after_answers` in its error).
    #[must_use]
    pub fn answered(&self) -> bool {
        match self {
            Self::Request(error) => matches!(
                error,
                ureq::Error::StatusCode(_) | ureq::Error::BodyExceedsLimit(_)
            ),
            Self::Json(_) => true,
        }
    }

    /// The service answered something of another form than the one expected: a redirection,
    /// a body too large, or JSON the application can't read. The service may have changed:
    /// trying again wouldn't help, unlike no answer or an error status.
    #[must_use]
    pub fn is_unreadable(&self) -> bool {
        match self {
            Self::Request(error) => matches!(
                error,
                ureq::Error::StatusCode(300..=399) | ureq::Error::BodyExceedsLimit(_)
            ),
            Self::Json(_) => true,
        }
    }
}

impl fmt::Display for HttpError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Request(error) => write!(formatter, "request failed: {error}"),
            Self::Json(error) => write!(formatter, "unexpected answer: {error}"),
        }
    }
}

impl std::error::Error for HttpError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Request(error) => Some(error),
            Self::Json(error) => Some(error),
        }
    }
}

impl From<ureq::Error> for HttpError {
    fn from(error: ureq::Error) -> Self {
        Self::Request(error)
    }
}

impl From<serde_json::Error> for HttpError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// An agent that sends the name of the application, its version and the address of its
/// repository with each request, as the services ask. It only speaks HTTPS and follows no
/// redirection: every address is written in the code, so that a request never leaves for
/// another host, nor in clear text. A redirection is then an answer of its status (ureq
/// gives it as a success): [`get_text`] makes it an error.
#[must_use]
pub fn agent() -> ureq::Agent {
    agent_over(Scheme::HttpsOnly)
}

/// Whether an agent refuses the addresses in clear text: always, but for the local server of
/// the tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scheme {
    HttpsOnly,
    #[cfg(test)]
    AlsoHttp,
}

/// The agent of the application ([`agent`]), which speaks over `scheme`.
fn agent_over(scheme: Scheme) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .https_only(scheme == Scheme::HttpsOnly)
        .max_redirects(0)
        .timeout_global(Some(TIMEOUT))
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .user_agent(user_agent())
        .build();
    ureq::Agent::new_with_config(config)
}

/// What the application says it is in each request: its name, its version and the address
/// of its repository.
#[must_use]
pub fn user_agent() -> String {
    format!(
        "{}/{} (+{})",
        crate::FOLDER_NAME,
        crate::VERSION,
        env!("CARGO_PKG_REPOSITORY")
    )
}

/// The text of the answer of `url` with the parameters `query`.
pub fn get_text(
    agent: &ureq::Agent,
    url: &str,
    query: &[(&str, &str)],
) -> Result<String, HttpError> {
    let mut response = agent.get(url).query_pairs(query.iter().copied()).call()?;
    let status = response.status().as_u16();
    // Not followed (see `agent`), and not the answer asked for.
    if (300..400).contains(&status) {
        return Err(ureq::Error::StatusCode(status).into());
    }
    Ok(read_text(response.body_mut())?)
}

/// The longest body read of an error status: a line of JSON that says why.
const MAX_ERROR_BODY: u64 = 64 * 1024;

/// The text of the answer of an error status, refused past a few kilobytes: only a short
/// message is read in it.
pub fn read_error_text(body: &mut ureq::Body) -> Result<String, ureq::Error> {
    read_text_up_to(body, MAX_ERROR_BODY)
}

/// The text of an answer, refused past `MAX_BODY` once decompressed. The limit is the
/// application's own, counted on the bytes read after decoding whatever the version of ureq:
/// up to 3.5.1, which `Cargo.toml` still accepts, the limit of `Body::read_to_string` counted
/// the bytes received, before they are decompressed, and a few megabytes of gzip could fill
/// the memory. As there, a byte that isn't UTF-8 is read as the replacement character.
pub fn read_text(body: &mut ureq::Body) -> Result<String, ureq::Error> {
    read_text_up_to(body, MAX_BODY)
}

/// The text of `body`, refused past `limit` bytes once decompressed: one byte more is read
/// at most.
fn read_text_up_to(body: &mut ureq::Body, limit: u64) -> Result<String, ureq::Error> {
    let mut bytes = Vec::new();
    body.as_reader()
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).is_ok_and(|length| length <= limit) {
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    } else {
        Err(ureq::Error::BodyExceedsLimit(limit))
    }
}

/// Each element of a list read on its own: one the application can't read is left out, so
/// that a single odd item doesn't lose a whole answer. An error when more than half of them
/// can't be read, since the service changed its answer then: a list with a few elements left
/// would replace the complete one of the cache, or say "nothing" instead.
pub fn read_each<T: DeserializeOwned>(values: Vec<Value>) -> Result<Vec<T>, serde_json::Error> {
    let keyed = values.into_iter().map(|value| ((), value)).collect();
    Ok(read_each_keyed(keyed)?
        .into_iter()
        .map(|((), element)| element)
        .collect())
}

/// [`read_each`] for the values of a map, each kept with its key.
pub fn read_each_keyed<K, T: DeserializeOwned>(
    values: Vec<(K, Value)>,
) -> Result<Vec<(K, T)>, serde_json::Error> {
    let total = values.len();
    let mut read = Vec::with_capacity(total);
    let mut first = None;
    for (key, value) in values {
        match serde_json::from_value(value) {
            Ok(element) => read.push((key, element)),
            Err(error) => {
                first.get_or_insert(error);
            }
        }
    }
    match first {
        Some(error) if read.len() * 2 < total => Err(error),
        Some(error) => {
            log::warn!(
                "{} of the {total} elements of an answer can't be read, the first one: {}",
                total - read.len(),
                logging::plain(&error.to_string())
            );
            Ok(read)
        }
        None => Ok(read),
    }
}

/// [`read_each`] for a list inside an answer: `#[serde(deserialize_with = "http::each")]`.
pub fn each<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    read_each(Vec::<Value>::deserialize(deserializer)?).map_err(D::Error::custom)
}

/// `text` escaped for a segment of a path or a value of a query, e.g. a league name with
/// spaces: everything but the letters, the digits and `-._~` is written as `%XX`.
#[must_use]
pub fn encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            // Writing to a `String` never fails.
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// Spaces the requests to a service.
#[derive(Debug)]
pub struct Pace {
    interval: Duration,
    last: Option<Instant>,
}

impl Pace {
    /// At most one request every `interval`.
    #[must_use]
    pub fn new(interval: Duration) -> Self {
        Self {
            interval,
            last: None,
        }
    }

    /// Waits until `interval` has passed since the last request, and counts the next one
    /// from now.
    pub fn wait(&mut self) {
        if let Some(last) = self.last {
            thread::sleep(self.interval.saturating_sub(last.elapsed()));
        }
        // Counted even when it fails: a refused request counts in the limits too.
        self.last = Some(Instant::now());
    }
}

/// The wait after a failure the service answered ([`HttpError::answered`]): `first`, then
/// doubled at each failure in a row, `longest` at most. A changed answer fails the same way
/// at each attempt: asking again as often would only cost the service requests.
#[derive(Debug, Clone, Copy)]
pub struct Backoff {
    first: Duration,
    longest: Duration,
    failures: u32,
}

impl Backoff {
    /// The wait of a service that hasn't failed yet: `first` after its first failure,
    /// `longest` at most.
    #[must_use]
    pub fn new(first: Duration, longest: Duration) -> Self {
        Self {
            first,
            longest,
            failures: 0,
        }
    }

    /// The wait before the next attempt, after one more failure.
    pub fn failed(&mut self) -> Duration {
        let factor = 2_u32.saturating_pow(self.failures);
        self.failures = self.failures.saturating_add(1);
        self.first.saturating_mul(factor).min(self.longest)
    }

    /// The service answered as expected: the next failure waits `first` again.
    pub fn succeeded(&mut self) {
        self.failures = 0;
    }
}

#[cfg(test)]
pub mod fixtures;
#[cfg(test)]
mod tests;
