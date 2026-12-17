use super::*;
use crate::trade::fixtures::{FakeSite, SEARCH, fetch_answer, policy_headers, ring};
use crate::trade::limits::LimitHeaders;
use std::sync::mpsc::{self, Receiver};

fn start(site: &FakeSite) -> (OfferSearch, Receiver<()>) {
    start_with(site, Refusal::default())
}

/// The searches of `site`, sharing the wait of `refusal` with the other requests.
fn start_with(site: &FakeSite, refusal: Refusal) -> (OfferSearch, Receiver<()>) {
    let (woken, wakes) = mpsc::channel();
    let site = site.clone();
    let search = OfferSearch::spawn(
        move || TradeClient::with_transport(site, refusal),
        move || {
            let _ = woken.send(());
        },
    );
    (search, wakes)
}

fn answer(search: &mut OfferSearch, wakes: &Receiver<()>) -> Answer {
    wakes
        .recv_timeout(Duration::from_secs(5))
        .expect("the application is woken up");
    let mut answers = Vec::new();
    let _ = search.receive(|answer| answers.push(answer));
    answers.pop().expect("an answer")
}

fn search_ring() -> Order {
    Order::Search(Search {
        language: Language::English,
        league: League::new("Standard"),
        query: Query::Items(ring()),
    })
}

fn ids(offers: &[ItemOffer]) -> Vec<&str> {
    offers.iter().map(|offer| offer.id.as_str()).collect()
}

#[test]
fn a_search_gives_its_first_ten_offers_then_ten_more_when_asked() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), SEARCH);
    site.answer(
        200,
        LimitHeaders::default(),
        &fetch_answer(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"]),
    );
    site.answer(
        200,
        LimitHeaders::default(),
        &fetch_answer(&["k", "l", "m"]),
    );
    let (mut search, wakes) = start(&site);

    search.order(search_ring());
    let first = answer(&mut search, &wakes);
    let Outcome::Items {
        offers,
        total,
        rest,
    } = first.outcome
    else {
        panic!("offers: {:?}", first.outcome);
    };
    search.order(Order::More(rest.clone()));
    let second = answer(&mut search, &wakes);

    assert_eq!(ids(&offers).len(), 10);
    assert_eq!(total, 13);
    assert_eq!(rest.offers, ["k", "l", "m"]);
    assert!(first.next_search.items > Instant::now());
    let Outcome::More { offers, rest } = second.outcome else {
        panic!("more offers: {:?}", second.outcome);
    };
    assert_eq!(ids(&offers), ["k", "l", "m"]);
    assert!(rest.is_empty());
    assert!(site.requests()[2].url.contains("/fetch/k,l,m?query=Q1"));
}

#[test]
fn a_trade_site_that_cant_be_reached_is_told() {
    let site = FakeSite::default();
    let (mut search, wakes) = start(&site);

    search.order(search_ring());

    assert_eq!(
        answer(&mut search, &wakes).outcome,
        Outcome::Failed(Failure::Unreachable)
    );
}

#[test]
fn a_refused_search_tells_when_to_search_again() {
    let site = FakeSite::default();
    let mut headers = policy_headers("trade-search-request-limit", "5:10:60", "6:10:60");
    headers.retry_after = Some("60".to_owned());
    site.answer(429, headers, "");
    let (mut search, wakes) = start(&site);

    search.order(search_ring());
    let refused = answer(&mut search, &wakes);

    let Outcome::Limited {
        until,
        cause: WaitCause::TooManyRequests,
    } = refused.outcome
    else {
        panic!("refused: {:?}", refused.outcome);
    };
    assert!(until > Instant::now() + Duration::from_secs(55));
    assert!(refused.next_search.items >= until);
    // The exchange has its own limits, but the same site refused the same address: it
    // waits for the delay of the refusal too.
    assert!(refused.next_search.exchange > Instant::now() + Duration::from_secs(55));
}

#[test]
fn a_refusal_that_names_no_limit_is_told_apart_from_a_limit() {
    let site = FakeSite::default();
    site.answer(403, LimitHeaders::default(), "");
    let (mut search, wakes) = start(&site);

    search.order(search_ring());
    let refused = answer(&mut search, &wakes);

    assert!(
        matches!(
            refused.outcome,
            Outcome::Limited {
                cause: WaitCause::Forbidden,
                ..
            }
        ),
        "{:?}",
        refused.outcome
    );
}

#[test]
fn more_offers_when_none_is_left_are_none() {
    let site = FakeSite::default();
    let (mut search, wakes) = start(&site);
    let none = Rest::new(Language::English, "Q1", &[]);

    search.order(Order::More(none.clone()));

    assert_eq!(
        answer(&mut search, &wakes).outcome,
        Outcome::More {
            offers: Vec::new(),
            rest: none
        }
    );
    assert_eq!(site.requests(), Vec::new());
}

#[test]
fn the_orders_given_during_a_search_leave_only_the_last_search() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), SEARCH);
    site.answer(200, LimitHeaders::default(), &fetch_answer(&["a"]));
    let (mut search, wakes) = start(&site);
    // The first search is blocked in its request while the player clicks.
    let blocked = site.answers.lock().unwrap();
    search.order(search_ring());
    let start = Instant::now();
    while site.requests().is_empty() {
        assert!(start.elapsed() < Duration::from_secs(5), "sent");
        thread::sleep(Duration::from_millis(5));
    }
    search.order(Order::More(Rest::new(Language::English, "Q1", &["k"])));
    search.order(Order::Search(Search {
        language: Language::English,
        league: League::new("Standard"),
        query: Query::Exchange("divine".to_owned()),
    }));
    search.order(Order::More(Rest::new(Language::English, "Q1", &["k"])));
    drop(blocked);

    let mut answers = Vec::new();
    while answers.len() < 2 {
        wakes
            .recv_timeout(Duration::from_secs(5))
            .expect("the application is woken up");
        let _ = search.receive(|answer| answers.push(answer.outcome));
    }

    assert!(matches!(answers[0], Outcome::Items { .. }), "{answers:?}");
    // Only the last search is answered, without the more offers asked around it: not
    // sent, 10 s after the first one.
    assert!(
        matches!(
            answers[1],
            Outcome::Limited {
                cause: WaitCause::Limits,
                ..
            }
        ),
        "{answers:?}"
    );
    assert_eq!(answers.len(), 2);
    assert_eq!(site.requests().len(), 2, "a search and its fetch");
}

#[test]
fn more_offers_of_a_search_come_after_another_search() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), SEARCH);
    site.answer(200, LimitHeaders::default(), &fetch_answer(&["a"]));
    site.answer(200, LimitHeaders::default(), &fetch_answer(&["x", "y"]));
    let (mut search, wakes) = start(&site);
    search.order(search_ring());
    answer(&mut search, &wakes);

    // The offers left of an item copied before, searched on the French site.
    search.order(Order::More(Rest::new(Language::French, "F7", &["x", "y"])));
    let more = answer(&mut search, &wakes);

    let Outcome::More { offers, rest } = more.outcome else {
        panic!("more offers: {:?}", more.outcome);
    };
    assert_eq!(ids(&offers), ["x", "y"]);
    assert!(rest.is_empty());
    let fetched = &site.requests()[2].url;
    assert!(fetched.contains("/fetch/x,y?query=F7"), "{fetched}");
    assert!(fetched.starts_with("https://fr."), "{fetched}");
}

#[test]
fn a_search_whose_first_offers_cant_be_fetched_cant_be_reached() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), SEARCH);
    site.answer(503, LimitHeaders::default(), "");
    let (mut search, wakes) = start(&site);

    search.order(search_ring());

    assert_eq!(
        answer(&mut search, &wakes).outcome,
        Outcome::Failed(Failure::Unreachable)
    );
    assert_eq!(site.requests().len(), 2, "a search and its fetch");
}

#[test]
fn a_failure_is_told_by_what_the_trade_site_answered() {
    let status = |code| HttpError::Request(ureq::Error::StatusCode(code));
    let json = serde_json::from_str::<u8>("{").unwrap_err();

    assert_eq!(Failure::of(&status(400)), Failure::Refused);
    assert_eq!(Failure::of(&status(404)), Failure::Refused);
    assert_eq!(Failure::of(&status(302)), Failure::Unreadable);
    assert_eq!(Failure::of(&HttpError::Json(json)), Failure::Unreadable);
    assert_eq!(
        Failure::of(&HttpError::Request(ureq::Error::BodyExceedsLimit(16))),
        Failure::Unreadable
    );
    assert_eq!(Failure::of(&status(500)), Failure::Unreachable);
    assert_eq!(Failure::of(&status(503)), Failure::Unreachable);
    assert_eq!(
        Failure::of(&HttpError::Request(ureq::Error::ConnectionFailed)),
        Failure::Unreachable
    );
}

#[test]
fn a_search_turned_down_is_told_refused() {
    let site = FakeSite::default();
    site.answer(
        400,
        LimitHeaders::default(),
        r#"{"error": {"code": 2, "message": "Unknown stat"}}"#,
    );
    let (mut search, wakes) = start(&site);

    search.order(search_ring());

    assert_eq!(
        answer(&mut search, &wakes).outcome,
        Outcome::Failed(Failure::Refused)
    );
}

#[test]
fn a_search_answered_in_another_form_is_told_unreadable() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), r#"{"id": 7}"#);
    let (mut search, wakes) = start(&site);

    search.order(search_ring());

    assert_eq!(
        answer(&mut search, &wakes).outcome,
        Outcome::Failed(Failure::Unreadable)
    );
}

/// For the bug report: each answer tells what the limits couldn't read so far, a failure too.
#[test]
fn an_answer_tells_what_couldnt_be_read_of_the_limits() {
    let site = FakeSite::default();
    let renamed = policy_headers("trade2-search-request-limit", "5:10:60", "1:10:0");
    site.answer(500, renamed, "{}");
    let (mut search, wakes) = start(&site);

    search.order(search_ring());
    let answer = answer(&mut search, &wakes);

    assert!(matches!(answer.outcome, Outcome::Failed(_)), "{answer:?}");
    assert_eq!(
        answer.unread_limits,
        UnreadLimits {
            unknown_policy: Some("trade2-search-request-limit".to_owned()),
            ..UnreadLimits::default()
        }
    );
}

#[test]
fn a_search_held_back_by_the_wait_of_a_refusal_met_elsewhere_is_told_as_the_limits() {
    let site = FakeSite::default();
    // Another request was refused (the download of the item names, the last launch): every
    // request waits.
    let refusal = Refusal::default();
    let until = Instant::now() + Duration::from_secs(60);
    refusal.extend(until);
    let (mut search, wakes) = start_with(&site, refusal);

    search.order(search_ring());
    let held = answer(&mut search, &wakes);

    // Nothing is sent, and the answer doesn't tell that wait from one of the limits: the
    // offers don't hold the hotkey back for it, a risk the owner accepted
    // (`docs/trade-site-usage.md`, Guardrails).
    assert!(site.requests().is_empty(), "not sent");
    let Outcome::Limited {
        until: told,
        cause: WaitCause::Limits,
    } = held.outcome
    else {
        panic!("held back: {:?}", held.outcome);
    };
    assert!(told >= until);
}
