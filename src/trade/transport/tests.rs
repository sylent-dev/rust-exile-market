use super::*;
use crate::trade::fixtures::{
    FakeSite, SEARCH, assert_about, policy_headers, refusal_launched_with, retry_after,
};
use crate::trade::limits::{Limits, Policy};

/// The network review of 2026-11-10: after a change of the game, the log only said "http
/// status: 400".
#[test]
fn the_message_of_a_refused_search_is_read_as_one_short_line() {
    let body = r#"{"error": {"code": 2, "message": "Unknown item\nbase type"}}"#;

    assert_eq!(
        error_message(body).as_deref(),
        Some("Unknown item base type")
    );
    assert_eq!(error_message("<html>Bad Gateway</html>"), None);
    assert_eq!(error_message(r#"{"error": "no"}"#), None);
    let long = format!(r#"{{"error": {{"message": "{}"}}}}"#, "a".repeat(5_000));
    let length = error_message(&long).map(|message| message.chars().count());
    assert!(length.is_some_and(|length| length < 250), "{length:?}");
}

fn header_map(headers: &[(&'static str, &'static str)]) -> ureq::http::HeaderMap {
    headers
        .iter()
        .map(|&(name, value)| {
            (
                ureq::http::HeaderName::from_static(name),
                ureq::http::HeaderValue::from_static(value),
            )
        })
        .collect()
}

/// The headers of a search, as measured on 2026-10-23 (`docs/trade-site-usage.md`).
const SEARCH_HEADERS: [(&str, &str); 4] = [
    ("x-rate-limit-policy", "trade-search-request-limit"),
    ("x-rate-limit-rules", "Ip"),
    (
        "x-rate-limit-ip",
        "5:10:60,15:60:300,30:300:1800,600:21600:3600",
    ),
    ("x-rate-limit-ip-state", "1:10:0,1:60:0,1:300:0,1:21600:0"),
];

/// The network review of 2026-11-10: every test gave the client headers already read, so
/// that a header renamed left the application without limits, and without a test failing.
#[test]
fn the_limits_are_read_from_the_headers_of_an_answer() {
    let read = limit_headers(&header_map(&SEARCH_HEADERS));

    assert_eq!(
        read,
        policy_headers(
            "trade-search-request-limit",
            "5:10:60,15:60:300,30:300:1800,600:21600:3600",
            "1:10:0,1:60:0,1:300:0,1:21600:0"
        )
    );
    // The limits themselves read them: four windows, a search allowed at once.
    let mut known = Limits::default();
    let now = Instant::now();
    known.read_answer(Policy::Search, &read, now);
    assert_eq!(known.ready_at(Policy::Search, now), now);
}

/// The rule `Account` is the one of a signed-in session, which the application never has:
/// here for a second rule, and one that lacks its counts.
#[test]
fn each_rule_is_read_with_its_own_headers() {
    let read = limit_headers(&header_map(&[
        ("x-rate-limit-rules", "Ip, Account,"),
        ("x-rate-limit-ip", "5:10:60"),
        ("x-rate-limit-ip-state", "5:10:60"),
        ("x-rate-limit-account", "3:5:60"),
        ("retry-after", "60"),
    ]));

    assert_eq!(
        read,
        LimitHeaders {
            policy: None,
            rules: vec![
                RuleHeaders {
                    name: "Ip".to_owned(),
                    limits: "5:10:60".to_owned(),
                    state: "5:10:60".to_owned(),
                },
                RuleHeaders {
                    name: "Account".to_owned(),
                    limits: "3:5:60".to_owned(),
                    state: String::new(),
                },
            ],
            retry_after: Some("60".to_owned()),
        }
    );
}

#[test]
fn an_answer_without_the_headers_tells_no_rule() {
    let read = limit_headers(&header_map(&[("content-type", "application/json")]));

    assert_eq!(read, LimitHeaders::default());
}

/// The head of an answer of a local server with the headers of a search, written as the
/// trade site writes them, and a session cookie as it sets one in each answer.
fn search_head(status: &str) -> String {
    format!(
        "{status}\r\nSet-Cookie: POESESSID=abc; Path=/\r\n\
         X-Rate-Limit-Policy: trade-search-request-limit\r\nX-Rate-Limit-Rules: Ip\r\n\
         X-Rate-Limit-Ip: 5:10:60,15:60:300,30:300:1800,600:21600:3600\r\n\
         X-Rate-Limit-Ip-State: 1:10:0,1:60:0,1:300:0,1:21600:0"
    )
}

/// What stays on the network side of [`Transport`], through a real answer.
#[test]
fn a_request_over_the_network_reads_the_limits_and_sends_no_cookie_back() {
    use crate::http::fixtures::{header, local_agent, recording_server};

    let (url, _, heads) = recording_server(search_head("200 OK"), SEARCH.into());
    let mut network = Network(local_agent());
    let post = Request {
        url: url.clone(),
        body: Some(r#"{"query": {}}"#.to_owned()),
    };

    let answer = network.send(&post).expect("an answer");
    network
        .send(&Request { url, body: None })
        .expect("an answer");

    assert_eq!(answer.status, 200);
    assert_eq!(answer.limits, limit_headers(&header_map(&SEARCH_HEADERS)));
    assert_eq!(answer.body.expect("a body"), SEARCH);
    let heads = heads.lock().unwrap();
    assert!(heads[0][0].starts_with("POST "), "{:?}", heads[0]);
    assert_eq!(header(&heads[0], "content-type"), Some("application/json"));
    assert!(heads[1][0].starts_with("GET "), "{:?}", heads[1]);
    for request in heads.iter() {
        assert_eq!(header(request, "cookie"), None, "{request:?}");
        assert_eq!(
            header(request, "user-agent"),
            Some(http::user_agent().as_str())
        );
    }
}

#[test]
fn a_refusal_over_the_network_is_an_answer_with_its_delay_and_its_message() {
    use crate::http::fixtures::{local_agent, recording_server};

    let body = r#"{"error": {"code": 3, "message": "Rate limit exceeded"}}"#;
    let head = format!(
        "{}\r\nRetry-After: 60",
        search_head("429 Too Many Requests")
    );
    let (url, _, _) = recording_server(head, body.into());

    let answer = Network(local_agent())
        .send(&Request { url, body: None })
        .expect("an answer, not an error");

    assert_eq!(answer.status, 429);
    assert_eq!(answer.limits.retry_after.as_deref(), Some("60"));
    assert_eq!(answer.limits.rules.len(), 1);
    assert_eq!(answer.body.expect("a body"), body);
}

#[test]
fn a_redirection_over_the_network_is_an_answer_and_isnt_followed() {
    use crate::http::fixtures::{local_agent, server};
    use std::sync::atomic::Ordering;

    let (elsewhere, followed) = server("200 OK", SEARCH.into());
    let (url, requests) = server(format!("302 Found\r\nLocation: {elsewhere}"), Vec::new());
    let mut network = Network(local_agent());

    let post = network.send(&Request {
        url: url.clone(),
        body: Some("{}".to_owned()),
    });
    let get = network.send(&Request { url, body: None });

    assert_eq!(post.expect("an answer").status, 302);
    assert_eq!(get.expect("an answer").status, 302);
    assert_eq!(requests.load(Ordering::SeqCst), 2);
    assert_eq!(followed.load(Ordering::SeqCst), 0);
}

/// A request to the fake site.
fn get() -> Request {
    Request {
        url: "https://www.pathofexile.com/api/trade2/data/items".to_owned(),
        body: None,
    }
}

#[test]
fn a_refusal_stops_the_requests_that_follow() {
    let refusals = [
        (429, RefusalStatus::TooManyRequests),
        (403, RefusalStatus::Forbidden),
    ];
    for (status, expected) in refusals {
        let site = FakeSite::default();
        site.answer(status, retry_after("600"), "");
        let refusal = Refusal::default();
        let mut guarded = Guarded::new(site.clone(), refusal.clone());
        let start = Instant::now();

        let refused = guarded.send(&get());
        let next = guarded.send(&get());

        let Attempt::Refused {
            status: refused_with,
            until,
            ..
        } = refused
        else {
            panic!("a refusal: {refused:?}");
        };
        assert_eq!(refused_with, expected);
        assert!(until >= start + Duration::from_mins(10), "{status}");
        assert!(until < start + Duration::from_mins(11), "{status}");
        assert_eq!(refusal.until(start), Some(until), "{status}");
        assert!(
            matches!(next, Attempt::Waiting(wait) if wait == until),
            "{next:?}"
        );
        assert_eq!(site.requests().len(), 1, "{status}");
    }
}

/// The security audit of 2026-11-10 (finding 9): closing the application ended the wait,
/// and the next launch could send a request during the penalty.
#[test]
fn a_refusal_stops_the_requests_of_the_next_launch_too() {
    use crate::files::TestDirectory;

    let directory = TestDirectory::new("refusal-next-launch");
    let site = FakeSite::default();
    site.answer(429, retry_after("600"), "");
    let refused = Guarded::new(site, refusal_launched_with(&directory)).send(&get());
    let Attempt::Refused { until, .. } = refused else {
        panic!("a refusal: {refused:?}");
    };

    let site = FakeSite::default();
    let mut next_launch = Guarded::new(site.clone(), refusal_launched_with(&directory));
    let attempt = next_launch.send(&get());

    let Attempt::Waiting(wait) = attempt else {
        panic!("a wait: {attempt:?}");
    };
    assert_about(Some(wait), until);
    assert_eq!(site.requests(), []);
}

/// The security audit of v0.2.1 (2026-11-21): a second Exile Market, launched before the
/// refusal of the first, could send a request during its penalty.
#[test]
fn a_refusal_stops_the_requests_of_another_exile_market_too() {
    use crate::files::TestDirectory;

    let directory = TestDirectory::new("refusal-other-exile-market");
    let site = FakeSite::default();
    let mut other = Guarded::new(site.clone(), refusal_launched_with(&directory));
    let refusing = FakeSite::default();
    refusing.answer(429, retry_after("600"), "");
    let refused = Guarded::new(refusing, refusal_launched_with(&directory)).send(&get());
    let Attempt::Refused { until, .. } = refused else {
        panic!("a refusal: {refused:?}");
    };

    let attempt = other.send(&get());

    let Attempt::Waiting(wait) = attempt else {
        panic!("a wait: {attempt:?}");
    };
    assert_about(Some(wait), until);
    assert_about(other.refused_until(Instant::now()), until);
    assert_eq!(site.requests(), []);
}

#[test]
fn a_refusal_makes_every_request_wait_for_a_restriction_longer_than_its_delay() {
    let site = FakeSite::default();
    let headers = LimitHeaders {
        retry_after: Some("60".to_owned()),
        ..policy_headers("trade-search-request-limit", "5:10:60", "6:10:300")
    };
    site.answer(429, headers, "");
    let refusal = Refusal::default();
    let start = Instant::now();

    let refused = Guarded::new(site, refusal.clone()).send(&get());

    let Attempt::Refused { until, .. } = refused else {
        panic!("a refusal: {refused:?}");
    };
    assert!(until >= start + Duration::from_mins(5), "{until:?}");
    assert!(until < start + Duration::from_mins(6), "{until:?}");
    assert_eq!(refusal.until(start), Some(until));
}

/// The states of a refusal are written by hand in the tests, from the limits measured on
/// answers of status 200: the log keeps the headers of the first real one, whole enough
/// to be copied into a test.
#[test]
fn the_log_of_a_refusal_tells_the_headers_its_wait_was_read_from() {
    let refusal = |limits| Answer {
        status: 429,
        limits,
        body: Ok(String::new()),
    };
    let mut told = policy_headers("trade-search-request-limit", "5:10:60", "6:10:300");
    told.retry_after = Some("60".to_owned());

    assert_eq!(
        refusal_log(&refusal(told), Duration::from_secs(301)),
        "Trade site: request refused with the status 429, nothing sent for 301 s (policy: \
         trade-search-request-limit; Retry-After: 60; rules: Ip 5:10:60 / 6:10:300)"
    );
    assert_eq!(
        refusal_log(&refusal(LimitHeaders::default()), Duration::from_secs(61)),
        "Trade site: request refused with the status 429, nothing sent for 61 s (policy: \
         none; Retry-After: none; rules: none)"
    );
}

/// A text of the trade site can't fill the log: each header is cut, and so is their
/// number (64 KiB of headers could name thousands of rules).
#[test]
fn the_log_of_a_refusal_is_cut_when_its_headers_are_long_or_many() {
    let long = "9".repeat(300);
    let cut = format!("{}…", "9".repeat(200));
    let rule = RuleHeaders {
        name: long.clone(),
        limits: long.clone(),
        state: long.clone(),
    };
    let answer = Answer {
        status: 403,
        limits: LimitHeaders {
            policy: Some(long.clone()),
            rules: vec![rule; 6],
            retry_after: Some(long),
        },
        body: Ok(String::new()),
    };

    let logged_rule = format!("{cut} {cut} / {cut}");
    assert_eq!(
        refusal_log(&answer, Duration::from_secs(61)),
        format!(
            "Trade site: request refused with the status 403, nothing sent for 61 s \
             (policy: {cut}; Retry-After: {cut}; rules: {logged_rule}, {logged_rule}, \
             {logged_rule}, {logged_rule}, … 6 rules in all)"
        )
    );
}

#[test]
fn nothing_is_sent_during_the_wait_of_a_refusal_of_another_request() {
    let site = FakeSite::default();
    let refusal = Refusal::default();
    let until = Instant::now() + Duration::from_mins(5);
    refusal.extend(until);
    let mut guarded = Guarded::new(site.clone(), refusal);

    let attempt = guarded.send(&get());

    assert!(
        matches!(attempt, Attempt::Waiting(wait) if wait == until),
        "{attempt:?}"
    );
    assert_eq!(guarded.refused_until(Instant::now()), Some(until));
    assert_eq!(site.requests(), []);
}

#[test]
fn an_error_status_or_no_answer_isnt_a_refusal() {
    let site = FakeSite::default();
    site.answer(400, LimitHeaders::default(), "{}");
    let refusal = Refusal::default();
    let mut guarded = Guarded::new(site.clone(), refusal.clone());

    let error_status = guarded.send(&get());
    // The fake site has no answer left: a request without answer.
    let unanswered = guarded.send(&get());

    assert!(
        matches!(&error_status, Attempt::Answered(answer) if answer.status == 400),
        "{error_status:?}"
    );
    assert!(
        matches!(unanswered, Attempt::Unanswered(_)),
        "{unanswered:?}"
    );
    assert_eq!(refusal.until(Instant::now()), None);
    assert_eq!(site.requests().len(), 2);
}
