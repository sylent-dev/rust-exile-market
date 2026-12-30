use super::*;
use crate::files::TestDirectory;
use crate::price::Orb;
use crate::trade::fixtures::{
    FakeSite, SEARCH, assert_about, fetch_answer, leave_file, policy_headers,
    refusal_launched_with, ring,
};
use crate::trade::limits::LimitHeaders;
use std::sync::mpsc::{self, Receiver, Sender};

fn start(site: &FakeSite) -> (OfferSearch, Receiver<()>) {
    start_with(site, Refusal::default())
}

/// The searches of `site`, sharing the wait of `refusal` with the other requests, once
/// their thread told what the last launch kept.
fn start_with(site: &FakeSite, refusal: Refusal) -> (OfferSearch, Receiver<()>) {
    let site = site.clone();
    let (search, wakes, _) = started(move || TradeClient::with_transport(site, refusal));
    (search, wakes)
}

/// The searches of the client `open` builds, and what their thread tells at its start.
fn started(
    open: impl FnOnce() -> TradeClient<FakeSite> + Send + 'static,
) -> (OfferSearch, Receiver<()>, WaitsAtLaunch) {
    let (woken, wakes) = mpsc::channel();
    let mut search = OfferSearch::spawn(open, waking(woken));
    let waits = waits_at_launch(&mut search, &wakes);
    (search, wakes, waits)
}

/// What wakes the application up, told to `woken`.
fn waking(woken: Sender<()>) -> impl Fn() + Send + 'static {
    move || {
        let _ = woken.send(());
    }
}

/// The events received once the application is woken up.
fn events(search: &mut OfferSearch, wakes: &Receiver<()>) -> Vec<SearchEvent> {
    wakes
        .recv_timeout(Duration::from_secs(5))
        .expect("the application is woken up");
    let mut events = Vec::new();
    let _ = search.receive(|event| events.push(event));
    events
}

/// What the thread tells at its start, alone.
fn waits_at_launch(search: &mut OfferSearch, wakes: &Receiver<()>) -> WaitsAtLaunch {
    match events(search, wakes).as_slice() {
        [SearchEvent::Started(waits)] => *waits,
        events => panic!("the start alone: {events:?}"),
    }
}

fn answer(search: &mut OfferSearch, wakes: &Receiver<()>) -> Answer {
    match events(search, wakes).pop() {
        Some(SearchEvent::Answered(answer)) => answer,
        event => panic!("an answer: {event:?}"),
    }
}

fn search_ring() -> Order {
    Order::Search(Search {
        language: Language::English,
        league: League::new("Standard"),
        query: ring(),
    })
}

fn search_currency() -> Search {
    Search {
        language: Language::English,
        league: League::new("Standard"),
        query: Query::Currency(CurrencyQuery {
            name: "Divine Orb".to_owned(),
            floor: Some(OffersFloor {
                orb: Orb::Chaos,
                amount: 6.9,
            }),
        }),
    }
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
fn a_currency_is_searched_among_the_items() {
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), SEARCH);
    site.answer(200, LimitHeaders::default(), &fetch_answer(&["a", "b"]));
    let (mut search, wakes) = start(&site);

    search.order(Order::Search(search_currency()));
    let found = answer(&mut search, &wakes).outcome;

    let Outcome::Items { offers, total, .. } = found else {
        panic!("offers: {found:?}");
    };
    assert_eq!(ids(&offers), ["a", "b"]);
    assert_eq!(total, 13);
    let sent = &site.requests()[0];
    assert_eq!(
        sent.url,
        "https://www.pathofexile.com/api/trade2/search/poe2/Standard"
    );
    assert_eq!(
        sent.body,
        Some(search_currency().query.to_json().to_string())
    );
}

#[test]
fn the_log_tells_what_was_searched() {
    let any_price = Query::Currency(CurrencyQuery {
        name: "Divine Orb".to_owned(),
        floor: None,
    });

    assert_eq!(log_text(&ring()), "stat filters: 0");
    assert_eq!(
        log_text(&search_currency().query),
        "Divine Orb from 6.9 chaos"
    );
    assert_eq!(log_text(&any_price), "Divine Orb at any price");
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

    // Both may come before the application is woken up once.
    let mut answers = Vec::new();
    while answers.len() < 2 {
        for event in events(&mut search, &wakes) {
            match event {
                SearchEvent::Answered(answer) => answers.push(answer.outcome),
                SearchEvent::Started(waits) => panic!("told twice: {waits:?}"),
            }
        }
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
    assert_eq!(Failure::of(&status(401)), Failure::AccountNeeded);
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
fn a_search_held_back_by_the_wait_of_a_refusal_met_during_the_session_is_told_as_the_limits() {
    let site = FakeSite::default();
    let refusal = Refusal::default();
    let (mut search, wakes) = start_with(&site, refusal.clone());
    // Once the thread started, another request is refused (the download of the item names):
    // every request waits.
    let until = Instant::now() + Duration::from_secs(60);
    refusal.extend(until);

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

/// The mock-up section "The wait at the launch (22ag)", launched again right after a search:
/// the thread of the next launch tells the 10 seconds left without a search to learn them.
#[test]
fn the_thread_tells_at_its_start_the_wait_the_last_launch_kept() {
    let directory = TestDirectory::new("search-wait-kept");
    let launch = |site: &FakeSite| {
        let (site, cache_directory) = (site.clone(), directory.0.clone());
        started(move || TradeClient::launched_with(site, cache_directory))
    };
    let site = FakeSite::default();
    site.answer(200, LimitHeaders::default(), SEARCH);
    site.answer(200, LimitHeaders::default(), &fetch_answer(&["a"]));
    let (mut search, wakes, first_waits) = launch(&site);
    let searched = Instant::now();
    search.order(search_ring());
    answer(&mut search, &wakes);
    drop(search);

    let (_search, _wakes, waits) = launch(&FakeSite::default());

    assert!(first_waits.next_search.items <= searched);
    assert!(first_waits.next_search.exchange <= searched);
    assert!(!first_waits.refusal_wait_runs);
    // The 10 seconds after a search, of either kind.
    let next = searched + Duration::from_secs(10);
    assert_about(Some(waits.next_search.items), next);
    assert_about(Some(waits.next_search.exchange), next);
    assert!(!waits.refusal_wait_runs, "a wait, but of no refusal");
}

/// A window of the fetches alone, full: the next launch tells it for the searches of items,
/// which fetch their first offers, and not for those of the currency exchange.
#[test]
fn the_wait_kept_is_told_for_its_kind_of_search() {
    let directory = TestDirectory::new("search-wait-kept-by-kind");
    let launch = |site: &FakeSite| {
        let (site, cache_directory) = (site.clone(), directory.0.clone());
        started(move || TradeClient::launched_with(site, cache_directory))
    };
    let site = FakeSite::default();
    let full = policy_headers("trade-fetch-request-limit", "1:300:10", "1:300:0");
    site.answer(200, full, &fetch_answer(&["k"]));
    let (mut search, wakes, _) = launch(&site);
    search.order(Order::More(Rest::new(Language::English, "Q1", &["k"])));
    answer(&mut search, &wakes);
    drop(search);

    let relaunched = Instant::now();
    let (_search, _wakes, waits) = launch(&FakeSite::default());

    assert!(waits.next_search.items > relaunched + Duration::from_secs(290));
    assert!(waits.next_search.exchange <= Instant::now());
    assert!(!waits.refusal_wait_runs);
}

/// The whole way of a launch: the file the last one left, and the thread started as the
/// application starts it. Nothing is sent: no order is given.
#[test]
fn the_thread_tells_at_its_start_a_refusal_whose_wait_still_runs() {
    let directory = TestDirectory::new("search-refusal-kept");
    leave_file(&directory, "trade-refusal.json", 1);
    let (woken, wakes) = mpsc::channel();
    let launched = Instant::now();

    let mut search = OfferSearch::start(
        refusal_launched_with(&directory),
        Some(directory.0.clone()),
        waking(woken),
    );
    let waits = waits_at_launch(&mut search, &wakes);

    assert!(waits.refusal_wait_runs);
    let until = launched + Duration::from_mins(30);
    assert_about(Some(waits.next_search.items), until);
    assert_about(Some(waits.next_search.exchange), until);
}

#[test]
fn the_waits_kept_are_told_before_the_answer_to_an_order_given_at_once() {
    let site = FakeSite::default();
    let (woken, wakes) = mpsc::channel();
    let mut search = OfferSearch::spawn(
        move || TradeClient::with_transport(site, Refusal::default()),
        waking(woken),
    );

    // Before the thread told anything.
    search.order(search_ring());
    let mut told = Vec::new();
    while told.len() < 2 {
        told.extend(events(&mut search, &wakes));
    }

    assert!(
        matches!(
            told.as_slice(),
            [SearchEvent::Started(_), SearchEvent::Answered(_)]
        ),
        "{told:?}"
    );
}
