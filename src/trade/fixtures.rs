//! The helpers the tests of the trade site share: a fake trade site and the headers of its
//! answers, a search and its offers, and the file of a wait a launch left.

use std::collections::VecDeque;
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use super::limits::{LimitHeaders, RuleHeaders};
use super::query::{ItemQuery, Query, RarityFilter, SearchedBase, Sellers, StateFilters};
use super::refusal::Refusal;
use super::transport::{Answer, Request, Transport};
use crate::files::TestDirectory;

/// A trade site that gives the answers it was given, in their order, and keeps the
/// requests it got.
#[derive(Default, Clone)]
pub struct FakeSite {
    pub answers: Arc<Mutex<VecDeque<Answer>>>,
    pub requests: Arc<Mutex<Vec<Request>>>,
}

impl FakeSite {
    /// Queues the answer to the next request not answered yet.
    pub fn answer(&self, status: u16, limits: LimitHeaders, body: &str) {
        self.answers.lock().unwrap().push_back(Answer {
            status,
            limits,
            body: Ok(body.to_owned()),
        });
    }

    /// The requests received so far, in their order.
    pub fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }
}

impl Transport for FakeSite {
    fn send(&mut self, request: &Request) -> Result<Answer, ureq::Error> {
        self.requests.lock().unwrap().push(request.clone());
        self.answers
            .lock()
            .unwrap()
            .pop_front()
            .ok_or(ureq::Error::ConnectionFailed)
    }
}

/// The headers of a policy with the rule `Ip`.
pub fn policy_headers(policy: &str, limits: &str, state: &str) -> LimitHeaders {
    LimitHeaders {
        policy: Some(policy.to_owned()),
        rules: vec![rule_headers("Ip", limits, state)],
        retry_after: None,
    }
}

/// The headers of the rule `name`.
pub fn rule_headers(name: &str, limits: &str, state: &str) -> RuleHeaders {
    RuleHeaders {
        name: name.to_owned(),
        limits: limits.to_owned(),
        state: state.to_owned(),
    }
}

/// The headers of a refusal that asks to wait `seconds`.
pub fn retry_after(seconds: &str) -> LimitHeaders {
    LimitHeaders {
        retry_after: Some(seconds.to_owned()),
        ..LimitHeaders::default()
    }
}

/// The answer of a search of 13 offers.
pub const SEARCH: &str = r#"{"id": "Q1", "complexity": 4, "total": 13,
    "result": ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m"]}"#;
/// One offer of `/fetch`, shortened.
fn listed(id: &str) -> String {
    format!(
        r#"{{"id": "{id}", "listing": {{"price": {{"amount": 1, "currency": "divine"}},
        "account": {{"online": {{}}}}, "whisper": "@seller Hi"}},
        "item": {{"name": "Andvarius", "typeLine": "Gold Ring"}}}}"#
    )
}

/// The answer of `/fetch` with the offers `ids`.
pub fn fetch_answer(ids: &[&str]) -> String {
    let listed: Vec<String> = ids.iter().map(|id| listed(id)).collect();
    format!(r#"{{"result": [{}]}}"#, listed.join(","))
}

/// The query of the unique Andvarius, a Gold Ring.
pub fn ring() -> Query {
    Query::Items(ItemQuery {
        name: Some("Andvarius".to_owned()),
        base: SearchedBase::Type("Gold Ring".to_owned()),
        properties: Vec::new(),
        rarity: Some(RarityFilter::Unique),
        states: StateFilters::default(),
        stats: Vec::new(),
        sellers: Sellers::default(),
        seller_account: None,
    })
}

/// The refusal of an application launched with the cache directory `directory`.
pub fn refusal_launched_with(directory: &TestDirectory) -> Refusal {
    Refusal::kept_in(Some(directory.0.clone()))
}

/// `until` is `expected`, but for the moment between two readings of the clocks.
pub fn assert_about(until: Option<Instant>, expected: Instant) {
    let moment = Duration::from_secs(1);
    assert!(
        until.is_some_and(|until| until + moment > expected && until < expected + moment),
        "{until:?}, expected about {expected:?}"
    );
}

/// Writes the file `name` of `version` a launch left in `directory`, as the version 1
/// writes it, with a wait that ends in 30 minutes.
pub fn leave_file(directory: &TestDirectory, name: &str, version: u32) {
    let until = (SystemTime::now() + Duration::from_mins(30))
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("after 1970");
    let json = format!(
        r#"{{"version":{version},"value":{{"until":{{"secs_since_epoch":{},"nanos_since_epoch":{}}}}}}}"#,
        until.as_secs(),
        until.subsec_nanos()
    );
    fs::create_dir_all(&directory.0).expect("a directory");
    fs::write(directory.0.join(name), json).expect("a file");
}
