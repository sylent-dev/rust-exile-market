use super::*;
use crate::files::TestDirectory;
use crate::trade::fixtures::{
    FakeSite, SEARCH, assert_about, fetch_answer, policy_headers, retry_after, ring,
};
use crate::trade::limits::LimitHeaders;

#[test]
fn a_search_is_posted_to_the_trade_site_of_the_language_of_the_item() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), SEARCH);
    let mut client = TradeClient::with_transport(site.clone(), Refusal::default());

    let search = client
        .search_items(
            Language::French,
            &League::new("HC Forbidden Rites"),
            &ring(),
        )
        .expect("an answer");

    assert_eq!(search.id, "Q1");
    assert_eq!(search.offers.len(), 13);
    assert_eq!(search.total, 13);
    let request = &site.requests()[0];
    assert_eq!(
        request.url,
        "https://fr.pathofexile.com/api/trade2/search/poe2/HC%20Forbidden%20Rites"
    );
    assert_eq!(
        request.body.as_deref(),
        Some(ring().to_json().to_string().as_str())
    );
}

#[test]
fn ten_offers_at_most_are_fetched_by_their_ids() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), r#"{"result": []}"#);
    let mut client = TradeClient::with_transport(site.clone(), Refusal::default());
    let ids: Vec<String> = ('a'..='m').map(String::from).collect();

    client
        .fetch(Language::English, "Q1", &ids)
        .expect("an answer");

    assert_eq!(
        site.requests()[0],
        Request {
            url: "https://www.pathofexile.com/api/trade2/fetch/a,b,c,d,e,f,g,h,i,j?query=Q1&realm=poe2"
                .to_owned(),
            body: None,
        }
    );
    assert!(
        client.fetch(Language::English, "Q1", &[]).is_ok(),
        "nothing to fetch, nothing sent"
    );
    assert_eq!(site.requests().len(), 1);
}

/// The security audit of 2026-11-29: the list draws a row per offer kept, at each frame.
#[test]
fn a_fetch_keeps_no_more_offers_than_the_ids_asked() {
    let site = FakeSite::default();
    site.answer(
        200,
        LimitHeaders::default(),
        &fetch_answer(&["a", "b", "c"]),
    );
    let mut client = TradeClient::with_transport(site, Refusal::default());
    let ids = ["a".to_owned(), "b".to_owned()];

    let offers = client
        .fetch(Language::English, "Q1", &ids)
        .expect("an answer");

    let kept: Vec<&str> = offers.iter().map(|offer| offer.id.as_str()).collect();
    assert_eq!(kept, ["a", "b"]);
}

#[test]
fn a_second_search_waits_ten_seconds_whatever_the_item() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), SEARCH);
    let mut client = TradeClient::with_transport(site.clone(), Refusal::default());
    let league = League::new("Standard");
    client
        .search_items(Language::English, &league, &ring())
        .expect("an answer");

    let exchange = client.search_exchange(Language::English, &league, "divine");

    assert!(matches!(exchange, Err(TradeError::Wait(_))));
    assert_eq!(site.requests().len(), 1, "not sent");
    let now = Instant::now();
    let next = client.next_search(SearchKind::Exchange, now);
    assert!(next + Duration::from_secs(1) > now + SEARCH_INTERVAL);
}

/// Neither sooner, nor counted again from each time it is asked.
#[test]
fn the_ten_seconds_end_ten_seconds_after_the_search_whenever_asked() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), SEARCH);
    let mut client = TradeClient::with_transport(site, Refusal::default());
    let before = Instant::now();
    client
        .search_items(Language::English, &League::new("Standard"), &ring())
        .expect("an answer");
    let after = Instant::now();

    for seconds in [0, 4, 9] {
        let now = after + Duration::from_secs(seconds);
        let next = client.next_search(SearchKind::Exchange, now);
        assert!(
            before + SEARCH_INTERVAL <= next && next <= after + SEARCH_INTERVAL,
            "{seconds}"
        );
    }
    let later = after + SEARCH_INTERVAL;
    assert_eq!(client.next_search(SearchKind::Exchange, later), later);
}

/// The client of an application launched with the cache directory `directory`.
fn launched_with(directory: &TestDirectory, site: FakeSite) -> TradeClient<FakeSite> {
    TradeClient::with_guarded(
        Guarded::new(site, Refusal::default()),
        Limits::kept_in(Some(directory.0.clone())),
    )
}

/// Closing the application and launching it again doesn't shorten the 10 seconds.
#[test]
fn a_search_makes_the_next_launch_wait_its_ten_seconds() {
    let directory = TestDirectory::new("client-search-kept");
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), SEARCH);
    let league = League::new("Standard");
    let searched = Instant::now();
    launched_with(&directory, site)
        .search_items(Language::English, &league, &ring())
        .expect("an answer");

    let site = FakeSite::default();
    let mut next_launch = launched_with(&directory, site.clone());

    let next = next_launch.next_search(SearchKind::Exchange, Instant::now());
    assert_about(Some(next), searched + SEARCH_INTERVAL);
    let search = next_launch.search_items(Language::English, &league, &ring());
    assert!(matches!(search, Err(TradeError::Wait(_))), "{search:?}");
    assert!(site.requests().is_empty(), "not sent");
}

/// Closed before the answer of a search, the application still counts its 10 seconds.
/// Both clients built by `TradeClient::new`, as `OfferSearch::start` builds its own: nothing
/// is sent.
#[test]
fn a_search_that_left_makes_the_next_launch_wait_before_its_answer_comes() {
    let directory = TestDirectory::new("client-search-left");
    let launch = || TradeClient::new(Refusal::default(), Some(directory.0.clone()));
    let searched = Instant::now();
    launch().check_search(SearchKind::Items).expect("allowed");

    let next_launch = launch();

    let next = next_launch.next_search(SearchKind::Items, Instant::now());
    assert_about(Some(next), searched + SEARCH_INTERVAL);
}

/// Each one written to the file: a request without an answer, an answer, an error status.
#[test]
fn every_request_is_counted_by_the_next_launch() {
    let fetch_limits = |state| policy_headers("trade-fetch-request-limit", "4:300:10", state);
    let directory = TestDirectory::new("client-requests-kept");
    let ids = ["a".to_owned()];
    // Nothing to answer the first request: the connection fails.
    let _ = launched_with(&directory, FakeSite::default()).fetch(Language::English, "Q1", &ids);
    let site = FakeSite::default();
    site.answer(200, fetch_limits("1:300:0"), r#"{"result": []}"#);
    site.answer(400, fetch_limits("2:300:0"), "{}");
    let mut client = launched_with(&directory, site);
    client.fetch(Language::English, "Q1", &ids).expect("offers");
    let _ = client.fetch(Language::English, "Q1", &ids);

    let next_launch = launched_with(&directory, FakeSite::default());

    // 4 per 300 s: the three requests, and the one of another tool the trade site
    // counted beyond the only request it counted for sure.
    let now = Instant::now();
    assert!(next_launch.next_fetch(now) > now + Duration::from_secs(290));
}

#[test]
fn a_request_the_limits_dont_allow_isnt_sent() {
    let site = FakeSite::default();
    site.answer(
        200,
        policy_headers("trade-fetch-request-limit", "1:4:10", "1:4:0"),
        r#"{"result": []}"#,
    );
    let mut client = TradeClient::with_transport(site.clone(), Refusal::default());
    let ids = ["a".to_owned()];
    client
        .fetch(Language::English, "Q1", &ids)
        .expect("an answer");

    let second = client.fetch(Language::English, "Q1", &ids);

    assert!(matches!(second, Err(TradeError::Wait(_))));
    assert_eq!(site.requests().len(), 1);
    // A search of items waits for its fetch too.
    let now = Instant::now();
    assert!(client.next_search(SearchKind::Items, now) > now);
    assert_eq!(client.next_search(SearchKind::Exchange, now), now);
}

#[test]
fn a_refusal_waits_for_its_delay_without_retrying() {
    let site = FakeSite::default();
    let mut headers = policy_headers("trade-search-request-limit", "5:10:60", "6:10:60");
    headers.retry_after = Some("60".to_owned());
    site.answer(429, headers, "");
    let mut client = TradeClient::with_transport(site.clone(), Refusal::default());

    let search = client.search_items(Language::English, &League::new("Standard"), &ring());

    let Err(TradeError::Refused { until, .. }) = search else {
        panic!("refused: {search:?}");
    };
    assert!(until > Instant::now() + Duration::from_secs(55));
    assert_eq!(site.requests().len(), 1);
    assert!(client.next_search(SearchKind::Items, Instant::now()) >= until);
}

/// The code review of 22k: the wait shown to the player was counted apart from the one
/// every request shares, which ended with the delay when the restriction was longer.
#[test]
fn the_wait_a_refusal_shows_is_the_one_every_request_shares() {
    let site = FakeSite::default();
    let mut headers = policy_headers("trade-search-request-limit", "5:10:60", "6:10:300");
    headers.retry_after = Some("60".to_owned());
    site.answer(429, headers, "");
    let refusal = Refusal::default();
    let mut client = TradeClient::with_transport(site, refusal.clone());
    let start = Instant::now();

    let search = client.search_items(Language::English, &League::new("Standard"), &ring());

    let Err(TradeError::Refused { until, .. }) = search else {
        panic!("refused: {search:?}");
    };
    assert!(until >= start + Duration::from_mins(5), "{until:?}");
    assert_about(refusal.until(start), until);
}

/// The same for a refusal that tells no limits: the wait shown is the shared one, which
/// the policy no longer counts by itself.
#[test]
fn a_refusal_without_limits_shows_the_wait_every_request_shares() {
    let site = FakeSite::default();
    site.answer(403, retry_after("600"), "");
    let refusal = Refusal::default();
    let mut client = TradeClient::with_transport(site, refusal.clone());
    let start = Instant::now();

    let search = client.search_items(Language::English, &League::new("Standard"), &ring());

    let Err(TradeError::Refused { until, .. }) = search else {
        panic!("refused: {search:?}");
    };
    assert_eq!(Some(until), refusal.until(start));
    assert!(until >= start + Duration::from_mins(10), "{until:?}");
}

/// The limits a refusal tells are read too: a window still full once its wait is over
/// (600 searches per 6 h are refused for an hour only, measured on 2026-10-26; the state
/// is written by hand) lets no search of its policy leave before it has room.
#[test]
fn the_windows_a_refusal_tells_still_count_after_its_wait() {
    let site = FakeSite::default();
    let mut headers = policy_headers(
        "trade-search-request-limit",
        "600:21600:3600",
        "601:21600:3600",
    );
    headers.retry_after = Some("3600".to_owned());
    site.answer(429, headers, "");
    let refusal = Refusal::default();
    let mut client = TradeClient::with_transport(site, refusal.clone());
    let start = Instant::now();

    let search = client.search_items(Language::English, &League::new("Standard"), &ring());

    let Err(TradeError::Refused { until, .. }) = search else {
        panic!("refused: {search:?}");
    };
    // Every request waits an hour; the searches of items, the six hours of their window.
    let shared = refusal.until(start).expect("a shared wait");
    assert!(shared < start + Duration::from_hours(2), "{shared:?}");
    assert!(until >= start + Duration::from_hours(6), "{until:?}");
    assert!(client.next_search(SearchKind::Items, start) >= until);
    assert!(client.next_search(SearchKind::Exchange, start) < start + Duration::from_hours(2));
}

/// The security audit of 2026-11-10: the download of the item names shares this wait.
#[test]
fn a_refusal_makes_every_request_to_the_trade_site_wait() {
    for status in [429, 403] {
        let site = FakeSite::default();
        let mut headers = policy_headers("trade-search-request-limit", "5:10:60", "6:10:60");
        headers.retry_after = Some("1800".to_owned());
        site.answer(status, headers, "");
        let refusal = Refusal::default();
        let mut client = TradeClient::with_transport(site.clone(), refusal.clone());
        let start = Instant::now();

        let search = client.search_items(Language::English, &League::new("Standard"), &ring());

        assert!(
            matches!(search, Err(TradeError::Refused { .. })),
            "{search:?}"
        );
        let until = refusal.until(start).expect("a shared wait");
        assert!(until >= start + Duration::from_mins(30), "{status}");
        // The other policies wait too: the same site refused the same address.
        assert!(client.next_search(SearchKind::Exchange, start) >= until);
        assert!(client.next_fetch(start) >= until);
        assert_eq!(site.requests().len(), 1, "{status}");
    }
}

#[test]
fn a_refusal_without_delay_waits_a_minute() {
    let site = FakeSite::default();
    site.answer(403, LimitHeaders::default(), "");
    let refusal = Refusal::default();
    let mut client = TradeClient::with_transport(site, refusal.clone());
    let start = Instant::now();

    let search = client.search_items(Language::English, &League::new("Standard"), &ring());

    let Err(TradeError::Refused { until, .. }) = search else {
        panic!("refused: {search:?}");
    };
    assert!(until >= start + Duration::from_mins(1));
    assert!(
        refusal
            .until(start)
            .is_some_and(|wait| wait >= start + Duration::from_mins(1))
    );
}

#[test]
fn nothing_is_sent_during_the_wait_of_refused_item_names() {
    let site = FakeSite::default();
    let refusal = Refusal::default();
    let until = Instant::now() + Duration::from_hours(2);
    refusal.extend(until);
    let mut client = TradeClient::with_transport(site.clone(), refusal);
    let league = League::new("Standard");

    let items = client.search_items(Language::English, &league, &ring());
    let exchange = client.search_exchange(Language::English, &league, "divine");
    let fetch = client.fetch(Language::English, "Q1", &["a".to_owned()]);

    assert!(matches!(items, Err(TradeError::Wait(wait)) if wait == until));
    assert!(matches!(exchange, Err(TradeError::Wait(wait)) if wait == until));
    assert!(matches!(fetch, Err(TradeError::Wait(wait)) if wait == until));
    assert_eq!(site.requests(), []);
}

#[test]
fn a_refusal_whose_body_cant_be_read_waits_all_the_same() {
    let site = FakeSite::default();
    let mut headers = policy_headers("trade-search-request-limit", "5:10:60", "6:10:60");
    headers.retry_after = Some("120".to_owned());
    site.answers.lock().unwrap().push_back(Answer {
        status: 429,
        limits: headers,
        body: Err(ureq::Error::ConnectionFailed),
    });
    let mut client = TradeClient::with_transport(site, Refusal::default());

    let search = client.search_items(Language::English, &League::new("Standard"), &ring());

    let Err(TradeError::Refused { until, .. }) = search else {
        panic!("refused: {search:?}");
    };
    assert!(until > Instant::now() + Duration::from_secs(115));
}

#[test]
fn the_limits_of_an_answer_whose_body_cant_be_read_are_kept() {
    let site = FakeSite::default();
    site.answers.lock().unwrap().push_back(Answer {
        status: 200,
        limits: policy_headers("trade-fetch-request-limit", "1:4:10", "1:4:0"),
        body: Err(ureq::Error::ConnectionFailed),
    });
    let mut client = TradeClient::with_transport(site, Refusal::default());

    let fetch = client.fetch(Language::English, "Q1", &["a".to_owned()]);

    assert!(matches!(
        fetch,
        Err(TradeError::Http(HttpError::Request(_)))
    ));
    assert!(client.next_fetch(Instant::now()) > Instant::now());
}

/// The line of the log of a search that got no answer: "Trade site: refused with…".
#[test]
fn the_error_of_a_wait_or_of_a_refusal_tells_the_seconds_left_and_the_status() {
    // The text reads the clock again: 0.9 s of margin.
    let until = Instant::now() + Duration::from_millis(90_900);

    assert_eq!(
        TradeError::Wait(until).to_string(),
        "not sent, 90 s to wait"
    );
    assert_eq!(
        [RefusalStatus::TooManyRequests, RefusalStatus::Forbidden]
            .map(|status| TradeError::Refused { until, status }.to_string()),
        [
            "refused with the status 429, 90 s to wait",
            "refused with the status 403, 90 s to wait"
        ]
    );
    // A wait already over.
    assert_eq!(
        TradeError::Wait(Instant::now()).to_string(),
        "not sent, 0 s to wait"
    );
}

#[test]
fn an_error_status_or_an_unexpected_answer_is_an_error() {
    let site = FakeSite::default();
    site.answer(400, LimitHeaders::default(), r#"{"error": {"code": 2}}"#);
    site.answer(200, LimitHeaders::default(), r#"{"result": "?"}"#);
    let mut client = TradeClient::with_transport(site, Refusal::default());
    let ids = ["a".to_owned()];

    assert!(matches!(
        client.fetch(Language::English, "Q1", &ids),
        Err(TradeError::Http(HttpError::Request(
            ureq::Error::StatusCode(400)
        )))
    ));
    assert!(matches!(
        client.fetch(Language::English, "Q1", &ids),
        Err(TradeError::Http(HttpError::Json(_)))
    ));
}

/// Noted for the bug report, and logged once ([`Limits::answer_without_limits_line`]).
#[test]
fn a_success_without_limits_is_noticed_and_one_with_limits_isnt() {
    let site = FakeSite::default();
    site.answer(
        200,
        policy_headers("trade-fetch-request-limit", "12:4:10", "1:4:0"),
        r#"{"result": []}"#,
    );
    site.answer(400, LimitHeaders::default(), "{}");
    site.answer(200, LimitHeaders::default(), r#"{"result": []}"#);
    let mut client = TradeClient::with_transport(site, Refusal::default());
    let ids = ["a".to_owned()];

    let nothing = UnreadLimits::default();
    client.fetch(Language::English, "Q1", &ids).expect("offers");
    assert_eq!(client.unread_limits(), &nothing, "its limits were told");
    let _ = client.fetch(Language::English, "Q1", &ids);
    assert_eq!(client.unread_limits(), &nothing, "an error status");
    client.fetch(Language::English, "Q1", &ids).expect("offers");
    assert_eq!(
        client.unread_limits(),
        &UnreadLimits {
            has_answer_without_limits: true,
            ..nothing
        }
    );
}

/// A success that tells no limits may not have been counted by the trade site: it isn't
/// taken from the counts of the next answer, which then stand for a hit of another tool.
#[test]
fn a_success_without_limits_isnt_taken_from_the_counts_of_the_next_answer() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), r#"{"result": []}"#);
    let told = policy_headers("trade-fetch-request-limit", "3:300:10", "2:300:0");
    site.answer(200, told, r#"{"result": []}"#);
    let mut client = TradeClient::with_transport(site, Refusal::default());
    let ids = ["a".to_owned()];
    client.fetch(Language::English, "Q1", &ids).expect("offers");
    client.fetch(Language::English, "Q1", &ids).expect("offers");

    // 3 per 300 s: both requests, and the hit counted beyond the one counted for sure.
    let now = Instant::now();
    assert!(client.next_fetch(now) > now + Duration::from_secs(290));
}
