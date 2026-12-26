use super::fixtures::{after, answer, exchange_search, item_search, item_search_among};
use super::*;
use crate::language::Language;
use crate::trade::offers::fixtures::{exchange_offer, item_offer};
use crate::trade::query::{Query, RulesOut, Sellers};

/// An offer of the item `id` for one Divine Orb.
fn offer(id: &str) -> ItemOffer {
    ItemOffer {
        id: id.to_owned(),
        ..item_offer(1.0, "divine")
    }
}

fn items(ids: &[&str], more: bool) -> Outcome {
    Outcome::Items {
        offers: ids.iter().map(|id| offer(id)).collect(),
        total: 13,
        rest: rest(more),
    }
}

/// The offers left of the search: one, or none.
fn rest(more: bool) -> Rest {
    let left: &[&str] = if more { &["k"] } else { &[] };
    Rest::new(Language::English, "Q1", left)
}

/// The owner's amulet, its quality of a catalyst of the kind `words`.
fn amulet(words: &str) -> Item {
    let text = include_str!("../item/test-items/en-owner-rare-amulet-catalyst.txt")
        .replace("Mana Modifiers", words);
    Item::parse(&crate::item::CopiedItem::from_text(&text).unwrap()).unwrap()
}

/// The search of the item with its quality, from `minimum` to `maximum`.
fn quality_between(minimum: Option<f64>, maximum: Option<f64>) -> Search {
    let mut search = item_search();
    if let Query::Items(query) = &mut search.query {
        query.properties.push(crate::trade::query::PropertyFilter {
            property: Property::Quality,
            minimum,
            maximum,
            rules_out: RulesOut::OfTheLeague,
        });
    }
    search
}

/// The search of the item with its quality, 40 % at least.
fn quality_search() -> Search {
    quality_between(Some(40.0), None)
}

#[test]
fn a_quality_without_limits_isnt_searched() {
    let mana = amulet("Mana Modifiers");
    let now = Instant::now();
    let searched = |search| {
        let mut offers = Offers::default();
        let _ = offers.search(search, now);
        offers.apply(
            answer(items(&["a"], false), after(now, 0)),
            SystemTime::UNIX_EPOCH,
        );
        offers.searched_catalyst(&mana)
    };

    // The trade site gets no filter: it finds the offers without quality too.
    assert_eq!(searched(quality_between(None, None)), None);
    assert_eq!(
        searched(quality_between(None, Some(30.0))),
        Some(Catalyst::Mana)
    );
    assert_eq!(searched(quality_search()), Some(Catalyst::Mana));
}

#[test]
fn the_offers_tell_whether_their_search_compared_the_stats_of_the_item() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    let mut offers = Offers::default();
    let mut with_stat = item_search();
    if let Query::Items(query) = &mut with_stat.query {
        query.stats.push(crate::trade::query::StatFilter {
            ids: vec!["explicit.stat_3917489142".to_owned()],
            minimum: Some(10.0),
            maximum: None,
            rules_out: RulesOut::OfTheBase,
        });
    }

    assert!(!offers.compared_stats(), "no search yet");
    let _ = offers.search(with_stat, now);
    assert!(!offers.compared_stats(), "while searching");
    offers.apply(answer(items(&["a"], true), after(now, 0)), at);
    assert!(offers.compared_stats());
    // The next offers keep what their search compared.
    let _ = offers.more();
    let next = Outcome::More {
        offers: vec![offer("b")],
        rest: rest(false),
    };
    offers.apply(answer(next, after(now, 0)), at);
    assert!(offers.compared_stats(), "the next offers");

    // The base alone, its quality too: any items of the base.
    let _ = offers.search(quality_search(), now);
    offers.apply(answer(items(&["c"], false), after(now, 0)), at);
    assert!(!offers.compared_stats());
}

#[test]
fn the_quality_searched_lasts_with_its_offers_until_the_next_search() {
    let mana = amulet("Mana Modifiers");
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    let mut offers = Offers::default();

    let _ = offers.search(quality_search(), now);
    assert_eq!(offers.searched_catalyst(&mana), None, "while searching");
    offers.apply(answer(items(&["a"], true), after(now, 0)), at);
    assert_eq!(offers.searched_catalyst(&mana), Some(Catalyst::Mana));
    assert_eq!(
        offers.searched_catalyst(&amulet("Strange Modifiers")),
        None,
        "a kind the application doesn't know"
    );
    // The next offers, those that couldn't come, and those refused by the limits.
    for outcome in [
        Outcome::More {
            offers: vec![offer("b")],
            rest: rest(true),
        },
        Outcome::Failed(Failure::Unreachable),
        Outcome::Limited {
            until: now,
            cause: WaitCause::TooManyRequests,
        },
    ] {
        let _ = offers.more();
        offers.apply(answer(outcome.clone(), after(now, 0)), at);
        assert_eq!(
            offers.searched_catalyst(&mana),
            Some(Catalyst::Mana),
            "{outcome:?}"
        );
    }

    let _ = offers.search(item_search(), now);
    offers.apply(answer(items(&["c"], false), after(now, 0)), at);
    assert_eq!(
        offers.searched_catalyst(&mana),
        None,
        "a search without the quality"
    );
    let _ = offers.search(quality_search(), now);
    offers.apply(answer(items(&["d"], false), after(now, 0)), at);
    offers.clear();
    assert_eq!(offers.searched_catalyst(&mana), None, "another item copied");
}

fn ids(offers: &Offers) -> Vec<String> {
    match offers.state() {
        OffersState::Items(ItemOffers { offers, .. }) => {
            offers.iter().map(|offer| offer.id.clone()).collect()
        }
        state => panic!("no offers of items: {state:?}"),
    }
}

#[test]
fn a_search_shows_its_offers_then_waits_before_the_next_one() {
    let now = Instant::now();
    let mut offers = Offers::default();

    assert_eq!(offers.wait(SearchKind::Exchange, now), Duration::ZERO);
    assert_eq!(
        offers.search(exchange_search(), now),
        Some(Order::Search(exchange_search()))
    );
    assert_eq!(offers.state(), &OffersState::Searching);
    assert!(offers.busy(), "an answer is awaited");
    assert_eq!(offers.search(exchange_search(), now), None);

    let outcome = Outcome::Exchange {
        offers: vec![exchange_offer(); 14],
        total: 14,
    };
    offers.apply(answer(outcome, after(now, 10)), SystemTime::UNIX_EPOCH);

    assert!(matches!(
        offers.state(),
        OffersState::Exchange {
            shown: 10,
            total: 14,
            ..
        }
    ));
    assert_eq!(offers.last_search(), Some(SystemTime::UNIX_EPOCH));
    assert_eq!(
        offers.wait(SearchKind::Exchange, now),
        Duration::from_secs(10)
    );
    assert_eq!(offers.search(exchange_search(), now), None, "too soon");
    let later = now + Duration::from_secs(10);
    assert_eq!(
        offers.search(exchange_search(), later),
        Some(Order::Search(exchange_search()))
    );
}

#[test]
fn the_offers_of_the_exchange_are_all_known_and_shown_ten_more_at_a_time() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(exchange_search(), now);
    let outcome = Outcome::Exchange {
        offers: vec![exchange_offer(); 14],
        total: 48,
    };
    offers.apply(answer(outcome, after(now, 10)), SystemTime::UNIX_EPOCH);

    assert_eq!(offers.more(), None, "no request");
    assert!(matches!(
        offers.state(),
        OffersState::Exchange {
            shown: 14,
            total: 48,
            ..
        }
    ));
}

#[test]
fn more_offers_of_items_are_fetched_and_added_to_the_list() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);
    offers.apply(
        answer(items(&["a", "b"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(offers.more(), Some(Order::More(rest(true))));
    assert_eq!(offers.more(), None, "once at a time");
    assert!(matches!(
        offers.state(),
        OffersState::Items(ItemOffers {
            next: NextOffers::Loading,
            ..
        })
    ));
    let outcome = Outcome::More {
        offers: vec![offer("c")],
        rest: rest(false),
    };
    offers.apply(answer(outcome, after(now, 10)), SystemTime::now());

    assert_eq!(ids(&offers), ["a", "b", "c"]);
    assert!(matches!(
        offers.state(),
        OffersState::Items(ItemOffers { rest, next: NextOffers::NotAwaited, searched, .. })
            if rest.is_empty() && *searched == SystemTime::UNIX_EPOCH
    ));
    assert!(
        matches!(
            offers.state(),
            OffersState::Items(ItemOffers { first_page: 2, .. })
        ),
        "the next offers aren't in the answer to the search"
    );
    assert_eq!(offers.more(), None, "none left");
}

#[test]
fn more_offers_that_cant_come_keep_the_list_to_ask_them_again() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);
    offers.apply(
        answer(items(&["a"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );
    let _ = offers.more();

    offers.apply(
        answer(Outcome::Failed(Failure::Unreadable), after(now, 10)),
        SystemTime::now(),
    );

    assert_eq!(ids(&offers), ["a"]);
    assert!(matches!(
        offers.state(),
        OffersState::Items(ItemOffers {
            next: NextOffers::Failed(Failure::Unreadable),
            ..
        })
    ));
    assert_eq!(offers.more(), Some(Order::More(rest(true))));
    assert!(
        matches!(
            offers.state(),
            OffersState::Items(ItemOffers {
                next: NextOffers::Loading,
                ..
            })
        ),
        "asked again"
    );
}

/// The thread of the searches answers more offers with more offers, a failure or a refusal:
/// the offers of a search would be a mistake, which must not replace the offers shown.
#[test]
fn the_offers_of_a_search_given_for_more_offers_leave_the_list_shown() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    for outcome in [
        items(&["b"], false),
        Outcome::Exchange {
            offers: vec![exchange_offer()],
            total: 1,
        },
    ] {
        let mut offers = Offers::default();
        let _ = offers.search(item_search(), now);
        offers.apply(answer(items(&["a"], true), after(now, 0)), at);
        let shown = offers.state().clone();
        let _ = offers.more();

        offers.apply(answer(outcome.clone(), after(now, 0)), SystemTime::now());

        assert_eq!(offers.state(), &shown, "{outcome:?}");
        assert_eq!(
            offers.more(),
            Some(Order::More(rest(true))),
            "asked again: {outcome:?}"
        );
    }
}

#[test]
fn the_answer_to_a_previous_item_changes_only_the_waiting_time() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);

    offers.clear();
    assert_eq!(
        offers.search(item_search(), now),
        None,
        "an answer is awaited"
    );
    offers.apply(
        answer(items(&["a"], false), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(offers.state(), &OffersState::Idle);
    assert_eq!(offers.last_search(), Some(SystemTime::UNIX_EPOCH));
    assert_eq!(
        offers.wait(SearchKind::Items, now),
        Duration::from_secs(10),
        "the waiting time applies to every item"
    );
}

/// For the bug report: what the last answer told, whichever item it was searched for, and
/// whatever is shown since.
#[test]
fn what_the_limits_couldnt_read_is_kept_from_the_last_answer() {
    let now = Instant::now();
    let mut offers = Offers::default();
    assert_eq!(offers.unread_limits(), &UnreadLimits::default());
    let unread = UnreadLimits {
        unknown_policy: Some("trade2-search-request-limit".to_owned()),
        ..UnreadLimits::default()
    };
    let _ = offers.search(item_search(), now);
    offers.clear();

    offers.apply(
        Answer {
            unread_limits: unread.clone(),
            // A failure tells it too.
            ..answer(Outcome::Failed(Failure::Unreachable), after(now, 10))
        },
        SystemTime::UNIX_EPOCH,
    );
    offers.clear();

    assert_eq!(offers.unread_limits(), &unread);
}

#[test]
fn a_refusal_waits_for_its_delay_and_shows_no_offer() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);
    let until = now + Duration::from_secs(240);
    let just_before = now + Duration::from_secs(239);
    let outcome = Outcome::Limited {
        until,
        cause: WaitCause::TooManyRequests,
    };

    // Limits that would allow a search sooner don't shorten the delay.
    offers.apply(answer(outcome, after(now, 10)), SystemTime::UNIX_EPOCH);

    assert_eq!(
        offers.state(),
        &OffersState::Limited(WaitCause::TooManyRequests)
    );
    assert_eq!(offers.last_search(), None);
    assert_eq!(
        offers.wait(SearchKind::Items, now),
        Duration::from_secs(240)
    );
    assert_eq!(offers.search(item_search(), just_before), None);
}

#[test]
fn a_failed_search_is_shown_with_its_reason() {
    for failure in [Failure::Unreachable, Failure::Refused, Failure::Unreadable] {
        let now = Instant::now();
        let mut offers = Offers::default();
        let _ = offers.search(item_search(), now);

        offers.apply(
            answer(Outcome::Failed(failure), after(now, 10)),
            SystemTime::UNIX_EPOCH,
        );

        assert_eq!(offers.state(), &OffersState::Failed(failure));
        assert_eq!(offers.last_search(), None);
    }
}

#[test]
fn more_offers_for_a_previous_item_change_only_the_waiting_time() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);
    offers.apply(
        answer(items(&["a"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );
    assert_eq!(offers.more(), Some(Order::More(rest(true))));

    offers.clear();
    let outcome = Outcome::More {
        offers: vec![offer("b")],
        rest: rest(false),
    };
    offers.apply(answer(outcome, after(now, 20)), SystemTime::now());

    assert_eq!(offers.state(), &OffersState::Idle);
    assert!(!offers.busy());
    assert_eq!(offers.wait(SearchKind::Items, now), Duration::from_secs(20));
}

#[test]
fn a_refused_search_of_the_exchange_waits_only_before_the_next_one() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(exchange_search(), now);
    let outcome = Outcome::Limited {
        until: now + Duration::from_secs(240),
        cause: WaitCause::TooManyRequests,
    };

    offers.apply(answer(outcome, after(now, 10)), SystemTime::UNIX_EPOCH);

    assert_eq!(
        offers.wait(SearchKind::Exchange, now),
        Duration::from_secs(240)
    );
    assert_eq!(offers.wait(SearchKind::Items, now), Duration::from_secs(10));
}

#[test]
fn refused_more_offers_wait_as_the_limits_of_the_fetch_tell() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);
    offers.apply(
        answer(items(&["a"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );
    let _ = offers.more();
    let outcome = Outcome::Limited {
        until: now + Duration::from_secs(240),
        cause: WaitCause::TooManyRequests,
    };

    // The limits of the fetch are already in the waiting time of the searches of items.
    offers.apply(answer(outcome, after(now, 60)), SystemTime::now());

    assert_eq!(ids(&offers), ["a"]);
    assert!(
        matches!(
            offers.state(),
            OffersState::Items(ItemOffers {
                next: NextOffers::NotAwaited,
                ..
            })
        ),
        "the waiting block tells the refusal"
    );
    assert_eq!(offers.wait(SearchKind::Items, now), Duration::from_secs(60));
}

#[test]
fn no_answer_shortens_a_wait_told_before() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);
    let outcome = Outcome::Limited {
        until: now + Duration::from_secs(240),
        cause: WaitCause::TooManyRequests,
    };
    offers.apply(answer(outcome, after(now, 10)), SystemTime::UNIX_EPOCH);

    // An answer without an order, and limits that would allow a search sooner.
    offers.apply(
        answer(items(&["a"], false), after(now, 10)),
        SystemTime::now(),
    );

    assert_eq!(
        offers.wait(SearchKind::Items, now),
        Duration::from_secs(240)
    );
}

#[test]
fn a_limit_answered_without_an_order_applies_to_both_kinds_of_searches() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let outcome = Outcome::Limited {
        until: now + Duration::from_secs(240),
        cause: WaitCause::TooManyRequests,
    };

    offers.apply(answer(outcome, after(now, 10)), SystemTime::UNIX_EPOCH);

    assert_eq!(offers.state(), &OffersState::Idle);
    assert_eq!(
        offers.wait(SearchKind::Items, now),
        Duration::from_secs(240)
    );
    assert_eq!(
        offers.wait(SearchKind::Exchange, now),
        Duration::from_secs(240)
    );
}

#[test]
fn a_lost_thread_of_the_searches_shows_the_trade_site_unreachable_for_good() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);

    offers.thread_lost();

    assert_eq!(offers.state(), &OffersState::Failed(Failure::Unreachable));
    assert!(offers.busy());
    let later = now + Duration::from_mins(10);
    assert_eq!(offers.search(item_search(), later), None);
}

#[test]
fn a_lost_thread_asks_no_more_offers() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);
    offers.apply(
        answer(items(&["a"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );

    offers.thread_lost();

    assert_eq!(offers.more(), None);
}

#[test]
fn the_offers_of_an_item_left_keep_its_list_but_not_a_failure_nor_a_search_under_way() {
    let now = Instant::now();
    // A list whose next offers couldn't come, then asked again.
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);
    offers.apply(
        answer(items(&["a"], true), after(now, 0)),
        SystemTime::UNIX_EPOCH,
    );
    let _ = offers.more();
    offers.apply(
        answer(Outcome::Failed(Failure::Unreachable), after(now, 0)),
        SystemTime::now(),
    );
    let _ = offers.more();

    let left = offers.swap(OffersState::Idle);

    assert!(matches!(
        &left,
        OffersState::Items(ItemOffers {
            next: NextOffers::NotAwaited,
            rest,
            ..
        }) if !rest.is_empty()
    ));
    assert_eq!(offers.state(), &OffersState::Idle);
    // The next offers of the item left come to nothing.
    offers.apply(
        answer(items(&["b"], false), after(now, 0)),
        SystemTime::now(),
    );
    assert_eq!(offers.state(), &OffersState::Idle);
    // Shown again, its list loads the rest of its search.
    assert_eq!(offers.swap(left), OffersState::Idle);
    assert_eq!(ids(&offers), ["a"]);
    assert_eq!(offers.more(), Some(Order::More(rest(true))));

    // A failure, or a search under way, comes back as before the first search.
    for state in [
        OffersState::Searching,
        OffersState::Failed(Failure::Refused),
        OffersState::Limited(WaitCause::Forbidden),
    ] {
        let mut offers = Offers::default();
        let _ = offers.swap(state);
        assert_eq!(offers.swap(OffersState::Idle), OffersState::Idle);
    }
}

#[test]
fn the_offers_keep_the_sellers_their_search_asked_for() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    let sellers = |offers: &Offers| match offers.state() {
        OffersState::Items(items) => Some(items.search.query.sellers()),
        _ => None,
    };
    let mut offers = Offers::default();

    let _ = offers.search(item_search_among(Sellers::InPerson), now);
    offers.apply(answer(items(&["a"], true), after(now, 0)), at);
    assert_eq!(sellers(&offers), Some(Sellers::InPerson));
    // The next offers keep them.
    let _ = offers.more();
    let next = Outcome::More {
        offers: vec![offer("b")],
        rest: rest(false),
    };
    offers.apply(answer(next, after(now, 0)), at);
    assert_eq!(sellers(&offers), Some(Sellers::InPerson), "the next offers");

    let _ = offers.search(item_search(), now);
    offers.apply(answer(items(&["c"], false), after(now, 0)), at);
    assert_eq!(sellers(&offers), Some(Sellers::InstantBuyoutAndInPerson));
}

/// Check on trade of the tooltip of an offer opens the search that found it, narrowed to its
/// seller, whatever the player changed since: a search of the sellers in person, asked after
/// offers of instant buyout were shown, would leave them out.
#[test]
fn the_offers_keep_the_search_that_found_them_for_check_on_trade() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    let mut offers = Offers::default();
    assert_eq!(offers.found_by(), None, "no offers yet");

    let _ = offers.search(item_search(), now);
    assert_eq!(offers.found_by(), None, "searching");
    offers.apply(answer(items(&["a"], true), after(now, 0)), at);
    assert_eq!(offers.found_by(), Some(&item_search()));
    // The next offers keep it.
    let _ = offers.more();
    let next = Outcome::More {
        offers: vec![offer("b")],
        rest: rest(false),
    };
    offers.apply(answer(next, after(now, 0)), at);
    assert_eq!(offers.found_by(), Some(&item_search()), "the next offers");

    let _ = offers.search(exchange_search(), now);
    offers.apply(
        answer(
            Outcome::Exchange {
                offers: vec![exchange_offer()],
                total: 1,
            },
            after(now, 0),
        ),
        at,
    );
    assert_eq!(offers.found_by(), None, "the currency exchange");
}

#[test]
fn a_search_by_the_hotkey_isnt_sent_after_a_failure_or_a_refusal() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    // The wait of a refusal already over: only the rule holds the hotkey back.
    let limited = |cause| Outcome::Limited { until: now, cause };
    let failed = || Outcome::Failed(Failure::Unreachable);
    let exchange = Outcome::Exchange {
        offers: vec![exchange_offer()],
        total: 1,
    };
    // The answers of the trade site in turn, and whether the hotkey searches after them.
    let cases = [
        (Vec::new(), true),
        (vec![items(&["a"], false)], true),
        (vec![failed()], false),
        (vec![Outcome::Failed(Failure::Refused)], false),
        (vec![Outcome::Failed(Failure::Unreadable)], false),
        (vec![limited(WaitCause::TooManyRequests)], false),
        (vec![limited(WaitCause::Forbidden)], false),
        // Held back by the limits known: nothing was sent, the trade site told nothing.
        (vec![limited(WaitCause::Limits)], true),
        (vec![failed(), limited(WaitCause::Limits)], false),
        // An answer with offers: the trade site answers again.
        (vec![failed(), items(&["a"], false)], true),
        (vec![limited(WaitCause::Forbidden), exchange], true),
    ];
    for (outcomes, searched) in cases {
        let mut offers = Offers::default();
        for outcome in &outcomes {
            let _ = offers.search(item_search(), now);
            offers.apply(answer(outcome.clone(), after(now, 0)), at);
        }

        // No wait left: a click searches in every case.
        let mut clicked = offers.clone();
        assert!(clicked.search(item_search(), now).is_some(), "{outcomes:?}");
        let order = offers.search_by_hotkey(item_search(), now);
        assert_eq!(order.is_some(), searched, "{outcomes:?}");
    }
}

#[test]
fn the_next_offers_tell_too_whether_the_hotkey_searches() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);
    offers.apply(answer(items(&["a"], true), after(now, 0)), at);

    // Asked by a click, their failure holds the hotkey back as that of a search.
    let _ = offers.more();
    let failed = Outcome::Failed(Failure::Unreachable);
    offers.apply(answer(failed, after(now, 0)), at);
    assert_eq!(offers.clone().search_by_hotkey(item_search(), now), None);

    // Fetched again, they tell that the trade site answers.
    let _ = offers.more();
    let next = Outcome::More {
        offers: vec![offer("b")],
        rest: rest(false),
    };
    offers.apply(answer(next, after(now, 0)), at);
    assert!(offers.search_by_hotkey(item_search(), now).is_some());
}

#[test]
fn the_answer_to_an_item_left_tells_too_whether_the_hotkey_searches() {
    let now = Instant::now();
    let mut offers = Offers::default();
    let _ = offers.search(item_search(), now);
    // Another item is shown before the answer.
    let _ = offers.swap(OffersState::Idle);

    let refused = Outcome::Limited {
        until: now,
        cause: WaitCause::Forbidden,
    };
    offers.apply(answer(refused, after(now, 0)), SystemTime::UNIX_EPOCH);

    assert_eq!(offers.state(), &OffersState::Idle);
    assert_eq!(offers.clone().search_by_hotkey(item_search(), now), None);
    assert!(offers.search(item_search(), now).is_some(), "on a click");
}

/// A refusal of the trade site kept from the last launch, whose wait runs until `until` for
/// every search.
fn refusal_kept_until(until: Instant) -> WaitsAtLaunch {
    WaitsAtLaunch {
        next_search: NextSearch {
            items: until,
            exchange: until,
        },
        refusal_wait_runs: true,
    }
}

#[test]
fn a_wait_kept_from_the_last_launch_holds_the_searches_back_before_any_answer() {
    let now = Instant::now();
    let after = |seconds| now + Duration::from_secs(seconds);
    let mut offers = Offers::default();

    offers.apply_waits_at_launch(WaitsAtLaunch {
        next_search: NextSearch {
            items: after(240),
            exchange: after(8),
        },
        refusal_wait_runs: false,
    });

    assert_eq!(offers.state(), &OffersState::Idle);
    assert_eq!(
        offers.wait(SearchKind::Items, now),
        Duration::from_secs(240)
    );
    assert_eq!(
        offers.wait(SearchKind::Exchange, now),
        Duration::from_secs(8)
    );
    assert_eq!(offers.clone().search(item_search(), after(239)), None);
    assert!(offers.clone().search(exchange_search(), after(8)).is_some());
    // A limit, no refusal: once it is over, the hotkey searches as after any wait.
    assert!(!offers.left_to_a_click());
    assert!(offers.search_by_hotkey(item_search(), after(240)).is_some());
}

#[test]
fn a_refusal_kept_from_the_last_launch_leaves_each_search_to_a_click_until_an_answer() {
    let now = Instant::now();
    let later = now + Duration::from_mins(28);
    let mut offers = Offers::default();

    offers.apply_waits_at_launch(refusal_kept_until(later));

    assert!(offers.left_to_a_click());
    assert_eq!(offers.clone().search(item_search(), now), None);
    // Its wait over, a click alone searches.
    assert_eq!(offers.clone().search_by_hotkey(item_search(), later), None);
    assert!(offers.search(item_search(), later).is_some(), "on a click");
    // The trade site answers, even with no offer: the hotkey searches again.
    offers.apply(
        answer(items(&[], false), after(later, 0)),
        SystemTime::UNIX_EPOCH,
    );
    assert!(!offers.left_to_a_click());
    assert!(offers.search_by_hotkey(item_search(), later).is_some());
}

/// An order asked before the thread of the searches told the waits kept: the thread holds it
/// back, and its answer is still the one of that order.
#[test]
fn the_waits_kept_leave_the_order_awaited_its_answer() {
    let now = Instant::now();
    let later = now + Duration::from_mins(28);
    let mut offers = Offers::default();
    assert!(offers.search_by_hotkey(item_search(), now).is_some());

    offers.apply_waits_at_launch(refusal_kept_until(later));

    assert_eq!(offers.state(), &OffersState::Searching);
    assert!(offers.busy());
    let held_back = Outcome::Limited {
        until: later,
        cause: WaitCause::Limits,
    };
    offers.apply(answer(held_back, after(later, 0)), SystemTime::UNIX_EPOCH);
    assert_eq!(offers.state(), &OffersState::Limited(WaitCause::Limits));
    assert!(!offers.busy());
    // Nothing was sent: the refusal kept still leaves the searches to a click.
    assert!(offers.left_to_a_click());
}
