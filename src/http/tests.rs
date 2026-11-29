use std::io::Write as _;
use std::sync::atomic::Ordering;

use flate2::Compression;
use flate2::write::GzEncoder;

use super::fixtures::{header, local_agent, recording_server, server};
use super::*;

/// The address of a local server that answers with `text`, compressed.
fn gzip_server(text: &[u8]) -> String {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(text).expect("a compressed text");
    let body = encoder.finish().expect("a compressed text");
    server("200 OK\r\nContent-Encoding: gzip", body).0
}

/// The code review of the fixes of the audit: ureq gives a redirection it doesn't follow
/// as a success.
#[test]
fn a_redirection_is_an_error_status_and_isnt_followed() {
    let (elsewhere, followed) = server("200 OK", b"[1]".to_vec());
    let (url, requests) = server(format!("302 Found\r\nLocation: {elsewhere}"), Vec::new());

    let answer = get_text(&local_agent(), &url, &[]);

    assert!(
        matches!(
            answer,
            Err(HttpError::Request(ureq::Error::StatusCode(302)))
        ),
        "{answer:?}"
    );
    assert_eq!(requests.load(Ordering::SeqCst), 1);
    assert_eq!(followed.load(Ordering::SeqCst), 0);
}

#[test]
fn an_answer_that_isnt_utf8_is_read_with_the_replacement_character() {
    let (url, _) = server("200 OK", b"[\"\xff\"]".to_vec());

    let answer = get_text(&local_agent(), &url, &[]);

    assert_eq!(answer.expect("a text"), "[\"\u{fffd}\"]");
}

/// The security audit of 2026-11-10: the limit of ureq counted the compressed bytes then (up
/// to 3.5.1).
#[test]
fn an_answer_is_refused_past_the_limit_once_decompressed() {
    const LIMIT: u64 = 64 * 1024;
    // 8 MB of zeros: about 8 KB of gzip, far under the limit.
    let url = gzip_server(&vec![b'0'; 8 * 1024 * 1024]);
    let mut response = ureq::Agent::new_with_defaults()
        .get(&url)
        .call()
        .expect("an answer");

    let text = read_text_up_to(response.body_mut(), LIMIT);

    assert!(
        matches!(text, Err(ureq::Error::BodyExceedsLimit(LIMIT))),
        "{text:?}"
    );
}

#[test]
fn an_answer_up_to_the_limit_is_read_decompressed() {
    let url = gzip_server(b"[1, 2]");
    let mut response = ureq::Agent::new_with_defaults()
        .get(&url)
        .call()
        .expect("an answer");

    let text = read_text_up_to(response.body_mut(), 6).expect("a short answer");

    assert_eq!(text, "[1, 2]");
}

#[test]
fn the_agent_only_speaks_https_and_follows_no_redirection() {
    let agent = agent();

    assert_eq!(agent.config().max_redirects(), 0);
    let answer = get_text(&agent, "http://127.0.0.1:9/", &[]);
    assert!(
        matches!(
            answer,
            Err(HttpError::Request(ureq::Error::RequireHttpsOnly(_)))
        ),
        "{answer:?}"
    );
}

/// The network review of 2026-11-10: both usage documents ask for it, and nothing checked
/// what is really sent.
#[test]
fn each_request_names_the_application_its_version_and_its_repository() {
    let (url, _, heads) = recording_server("200 OK", b"[1]".to_vec());

    get_text(&local_agent(), &url, &[]).expect("an answer");

    let heads = heads.lock().unwrap();
    let sent = header(&heads[0], "user-agent").expect("a User-Agent");
    assert_eq!(sent, user_agent());
    assert_eq!(
        user_agent(),
        format!(
            "exile-market/{} (+https://github.com/sylent-dev/rust-exile-market)",
            env!("CARGO_PKG_VERSION")
        )
    );
}

/// The trade site sets a `POESESSID` cookie in each answer, which must never be sent
/// back (`docs/trade-site-usage.md`). Only the `cookies` feature of ureq being off
/// keeps it so, and the features of a crate are those every crate of the build asks
/// for: a dependency turning it on would send the cookie without a line changed here.
#[test]
fn a_cookie_set_by_an_answer_is_never_sent_back() {
    let (url, requests, heads) = recording_server(
        "200 OK\r\nSet-Cookie: POESESSID=abc; Path=/",
        b"[1]".to_vec(),
    );
    let agent = local_agent();

    for _ in 0..2 {
        get_text(&agent, &url, &[]).expect("an answer");
    }

    assert_eq!(requests.load(Ordering::SeqCst), 2);
    for request in heads.lock().unwrap().iter() {
        assert_eq!(header(request, "cookie"), None, "{request:?}");
    }
}

/// Only "not sooner" is checked: "at once" would depend on how busy the machine is. The
/// time is counted from before the first request, which the pace counts from: an instant
/// taken after each wait could come late, and the gap to the next one look too short.
#[test]
fn the_requests_are_spaced_by_the_interval_at_least() {
    const INTERVAL: Duration = Duration::from_millis(20);
    let mut pace = Pace::new(INTERVAL);
    let start = Instant::now();

    pace.wait();
    pace.wait();
    assert!(start.elapsed() >= INTERVAL);
    pace.wait();
    assert!(start.elapsed() >= INTERVAL * 2);
}

#[test]
fn an_error_status_or_an_unexpected_answer_is_an_answer_of_the_service() {
    let json = serde_json::from_str::<u8>("{").expect_err("not a number");

    assert!(HttpError::Request(ureq::Error::StatusCode(500)).answered());
    assert!(HttpError::Request(ureq::Error::BodyExceedsLimit(1)).answered());
    assert!(HttpError::Json(json).answered());
    assert!(!HttpError::Request(ureq::Error::HostNotFound).answered());
    assert!(!HttpError::Request(ureq::Error::ConnectionFailed).answered());
    assert!(!HttpError::Request(ureq::Error::Timeout(ureq::Timeout::Global)).answered());
}

#[test]
fn the_wait_after_an_answered_failure_doubles_up_to_the_longest() {
    let minute = Duration::from_mins(1);
    let mut backoff = Backoff::new(minute, Duration::from_hours(1));

    let waits: Vec<u64> = (0..8).map(|_| backoff.failed().as_secs() / 60).collect();

    assert_eq!(waits, [1, 2, 4, 8, 16, 32, 60, 60]);
}

#[test]
fn the_wait_never_overflows_after_many_failures() {
    let mut backoff = Backoff::new(Duration::from_mins(1), Duration::from_hours(1));

    let last = (0..100).map(|_| backoff.failed()).last();

    assert_eq!(last, Some(Duration::from_hours(1)));
}

#[test]
fn a_success_starts_the_wait_over() {
    let mut backoff = Backoff::new(Duration::from_mins(1), Duration::from_hours(1));
    backoff.failed();
    backoff.failed();

    backoff.succeeded();

    assert_eq!(backoff.failed(), Duration::from_mins(1));
}

#[test]
fn an_element_that_cant_be_read_is_left_out_of_its_list() {
    let values = vec![Value::from(1), Value::from("two"), Value::from(3)];

    let read = read_each::<u8>(values).expect("two numbers");

    assert_eq!(read, [1, 3]);
}

/// The code review of the quality fixes: a page with one price left in 250 replaced the
/// complete prices of the cache.
#[test]
fn a_list_more_than_half_of_which_cant_be_read_is_an_error() {
    let list = |numbers: usize, texts: usize| -> Vec<Value> {
        let numbers = (0..numbers).map(|_| Value::from(1));
        numbers
            .chain((0..texts).map(|_| Value::from("odd")))
            .collect()
    };

    assert_eq!(read_each::<u8>(list(2, 2)).expect("half").len(), 2);
    assert_eq!(read_each::<u8>(list(125, 125)).expect("half").len(), 125);
    assert!(read_each::<u8>(list(1, 2)).is_err());
    assert!(read_each::<u8>(list(1, 249)).is_err());
}

#[test]
fn the_values_of_a_map_keep_their_keys() {
    let values = vec![
        ("a", Value::from(1)),
        ("b", Value::Null),
        ("c", Value::from(3)),
    ];

    let read = read_each_keyed::<_, u8>(values).expect("two numbers");

    assert_eq!(read, [("a", 1), ("c", 3)]);
}

/// A list of another shape isn't an empty list: "no offer" would be shown for it.
#[test]
fn a_list_none_of_whose_elements_can_be_read_is_an_error() {
    let values = vec![Value::from("one"), Value::from("two")];

    assert!(read_each::<u8>(values).is_err());
    assert_eq!(
        read_each::<u8>(Vec::new()).expect("an empty list"),
        [0_u8; 0]
    );
}

#[test]
fn a_list_inside_an_answer_leaves_out_what_cant_be_read() {
    #[derive(Deserialize)]
    struct Answer {
        #[serde(deserialize_with = "each")]
        result: Vec<u8>,
    }

    let answer: Answer = serde_json::from_str(r#"{"result": [1, null, 3]}"#).expect("a list");

    assert_eq!(answer.result, [1, 3]);
    assert!(serde_json::from_str::<Answer>(r#"{"result": [null]}"#).is_err());
    assert!(serde_json::from_str::<Answer>(r#"{"result": 1}"#).is_err());
}

#[test]
fn a_text_is_escaped_for_a_url() {
    assert_eq!(encode("HC Forbidden Rites"), "HC%20Forbidden%20Rites");
    assert_eq!(
        encode("Rise of the Abyssal (PL1)"),
        "Rise%20of%20the%20Abyssal%20%28PL1%29"
    );
    assert_eq!(encode(r#"{"a":"é"}"#), "%7B%22a%22%3A%22%C3%A9%22%7D");
}
