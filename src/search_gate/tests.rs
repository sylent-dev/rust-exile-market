//! The gate of the searches with the offers of one item, then of two: when an order may leave, and
//! where its answer goes.

use super::*;
use crate::offers_state::fixtures::{
    SearchedItem, after, answer, currency_search, found, item_search, last_ones,
    refusal_kept_until, rest,
};
use crate::offers_state::{ItemOffers, NextOffers};

#[test]
fn a_search_shows_its_offers_then_waits_before_the_next_one() {
    let now = Instant::now();
    let mut item = SearchedItem::default();

    assert_eq!(item.gate.wait(now), Duration::ZERO);
    assert_eq!(
        item.search(currency_search(), now),
        Some(Order::Search(currency_search()))
    );
    assert_eq!(
        item.offers,
        OffersState::Searching(Box::new(currency_search()))
    );
    assert!(item.gate.is_busy(), "an answer is awaited");
    assert_eq!(item.search(currency_search(), now), None);

    item.apply(
        answer(found(&["a"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(item.ids(), ["a"]);
    assert_eq!(item.gate.last_search(), Some(SystemTime::UNIX_EPOCH));
    assert_eq!(item.gate.wait(now), Duration::from_secs(10));
    assert_eq!(item.search(currency_search(), now), None, "too soon");
    let later = now + Duration::from_secs(10);
    assert_eq!(
        item.search(currency_search(), later),
        Some(Order::Search(currency_search()))
    );
}

#[test]
fn an_answer_to_offers_forgotten_since_changes_only_the_waiting_time() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);

    item.forget_offers();
    assert_eq!(
        item.search(item_search(), now),
        None,
        "an answer is awaited"
    );
    item.apply(
        answer(found(&["a"], false), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(item.offers, OffersState::Idle);
    assert_eq!(item.gate.last_search(), Some(SystemTime::UNIX_EPOCH));
    assert_eq!(
        item.gate.wait(now),
        Duration::from_secs(10),
        "the waiting time applies to every item"
    );
}

/// For the bug report: what the last answer told, whichever item it was searched for, and
/// whatever is shown since.
#[test]
fn what_the_limits_couldnt_read_is_kept_from_the_last_answer() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    assert_eq!(item.gate.unread_limits(), &UnreadLimits::default());
    let unread = UnreadLimits {
        unknown_policy: Some("trade2-search-request-limit".to_owned()),
        ..UnreadLimits::default()
    };
    let _ = item.search(item_search(), now);
    item.forget_offers();

    item.apply(
        Answer {
            unread_limits: unread.clone(),
            // A failure tells it too.
            ..answer(Outcome::Failed(Failure::Unreachable), after(now, 10))
        },
        SystemTime::UNIX_EPOCH,
    );
    item.forget_offers();

    assert_eq!(item.gate.unread_limits(), &unread);
}

#[test]
fn a_refusal_waits_for_its_delay_and_shows_no_offer() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    let until = now + Duration::from_secs(240);
    let just_before = now + Duration::from_secs(239);
    let outcome = Outcome::Limited {
        until,
        cause: WaitCause::TooManyRequests,
    };

    // Limits that would allow a search sooner don't shorten the delay.
    item.apply(answer(outcome, after(now, 10)), SystemTime::UNIX_EPOCH);

    assert_eq!(
        item.offers,
        OffersState::Limited(WaitCause::TooManyRequests)
    );
    assert_eq!(item.gate.last_search(), None);
    assert_eq!(item.gate.wait(now), Duration::from_secs(240));
    assert_eq!(item.search(item_search(), just_before), None);
}

#[test]
fn more_offers_for_a_list_forgotten_since_change_only_the_waiting_time() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    item.apply(
        answer(found(&["a"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );
    assert_eq!(item.more(), Some(Order::More(rest(true))));

    item.forget_offers();
    let outcome = last_ones(&["b"]);
    item.apply(answer(outcome, after(now, 20)), SystemTime::now());

    assert_eq!(item.offers, OffersState::Idle);
    assert!(!item.gate.is_busy());
    assert_eq!(item.gate.wait(now), Duration::from_secs(20));
}

#[test]
fn refused_more_offers_wait_as_the_limits_of_the_fetch_tell() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    item.apply(
        answer(found(&["a"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );
    let _ = item.more();
    let outcome = Outcome::Limited {
        until: now + Duration::from_secs(240),
        cause: WaitCause::TooManyRequests,
    };

    // The limits of the fetch are already in the waiting time of the searches of items.
    item.apply(answer(outcome, after(now, 60)), SystemTime::now());

    assert_eq!(item.ids(), ["a"]);
    assert!(
        matches!(
            &item.offers,
            OffersState::Found(ItemOffers {
                next: NextOffers::NotAwaited,
                ..
            })
        ),
        "the waiting block tells the refusal"
    );
    assert_eq!(item.gate.wait(now), Duration::from_secs(60));
}

#[test]
fn no_answer_shortens_a_wait_told_before() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    let outcome = Outcome::Limited {
        until: now + Duration::from_secs(240),
        cause: WaitCause::TooManyRequests,
    };
    item.apply(answer(outcome, after(now, 10)), SystemTime::UNIX_EPOCH);

    // An answer without an order, and limits that would allow a search sooner.
    item.apply(
        answer(found(&["a"], false), after(now, 10)),
        SystemTime::now(),
    );

    assert_eq!(item.gate.wait(now), Duration::from_secs(240));
}

#[test]
fn a_limit_answered_without_an_order_holds_the_searches_back() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let outcome = Outcome::Limited {
        until: now + Duration::from_secs(240),
        cause: WaitCause::TooManyRequests,
    };

    item.apply(answer(outcome, after(now, 10)), SystemTime::UNIX_EPOCH);

    assert_eq!(item.offers, OffersState::Idle);
    assert_eq!(item.gate.wait(now), Duration::from_secs(240));
}

#[test]
fn a_lost_thread_of_the_searches_shows_the_trade_site_unreachable_for_good() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);

    item.thread_lost();

    assert_eq!(item.offers, OffersState::Failed(Failure::Unreachable));
    assert!(item.gate.is_busy());
    let later = now + Duration::from_mins(10);
    assert_eq!(item.search(item_search(), later), None);
}

#[test]
fn a_lost_thread_asks_no_more_offers() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    item.apply(
        answer(found(&["a"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );

    item.thread_lost();

    assert_eq!(item.more(), None);
    assert_eq!(item.ids(), ["a"], "the list shown stays");
}

#[test]
fn a_search_by_the_hotkey_isnt_sent_after_a_failure_or_a_refusal() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    // The wait of a refusal already over: only the rule holds the hotkey back.
    let limited = |cause| Outcome::Limited { until: now, cause };
    let failed = || Outcome::Failed(Failure::Unreachable);
    // The answers of the trade site in turn, and whether the hotkey searches after them.
    let cases = [
        (Vec::new(), true),
        (vec![found(&["a"], false)], true),
        (vec![failed()], false),
        (vec![Outcome::Failed(Failure::Refused)], false),
        (vec![Outcome::Failed(Failure::Unreadable)], false),
        (vec![limited(WaitCause::TooManyRequests)], false),
        (vec![limited(WaitCause::Forbidden)], false),
        // Held back by the limits known: nothing was sent, the trade site told nothing.
        (vec![limited(WaitCause::Limits)], true),
        (vec![failed(), limited(WaitCause::Limits)], false),
        // An answer with offers: the trade site answers again.
        (vec![failed(), found(&["a"], false)], true),
        (
            vec![limited(WaitCause::Forbidden), found(&["a"], false)],
            true,
        ),
    ];
    for (outcomes, searched) in cases {
        let mut item = SearchedItem::default();
        for outcome in &outcomes {
            let _ = item.search(item_search(), now);
            item.apply(answer(outcome.clone(), after(now, 0)), at);
        }

        // No wait left: a click searches in every case.
        let mut clicked = item.clone();
        assert!(clicked.search(item_search(), now).is_some(), "{outcomes:?}");
        let order = item.search_by_hotkey(item_search(), now);
        assert_eq!(order.is_some(), searched, "{outcomes:?}");
    }
}

#[test]
fn the_next_offers_tell_too_whether_the_hotkey_searches() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    item.apply(answer(found(&["a"], true), after(now, 0)), at);

    // Asked by a click, their failure holds the hotkey back as that of a search.
    let _ = item.more();
    let failed = Outcome::Failed(Failure::Unreachable);
    item.apply(answer(failed, after(now, 0)), at);
    assert_eq!(item.clone().search_by_hotkey(item_search(), now), None);

    // Fetched again, they tell that the trade site answers.
    let _ = item.more();
    let next = last_ones(&["b"]);
    item.apply(answer(next, after(now, 0)), at);
    assert!(item.search_by_hotkey(item_search(), now).is_some());
}

#[test]
fn an_answer_no_item_awaits_any_more_tells_too_whether_the_hotkey_searches() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    item.forget_offers();

    let refused = Outcome::Limited {
        until: now,
        cause: WaitCause::Forbidden,
    };
    item.apply(answer(refused, after(now, 0)), SystemTime::UNIX_EPOCH);

    assert_eq!(item.offers, OffersState::Idle);
    assert_eq!(item.clone().search_by_hotkey(item_search(), now), None);
    assert!(item.search(item_search(), now).is_some(), "on a click");
}

#[test]
fn a_wait_kept_from_the_last_launch_holds_the_searches_back_before_any_answer() {
    let now = Instant::now();
    let after = |seconds| now + Duration::from_secs(seconds);
    let mut item = SearchedItem::default();

    item.gate.apply_waits_at_launch(WaitsAtLaunch {
        next_search: after(240),
        refusal_wait_runs: false,
    });

    assert_eq!(item.offers, OffersState::Idle);
    assert_eq!(item.gate.wait(now), Duration::from_secs(240));
    assert_eq!(item.clone().search(item_search(), after(239)), None);
    // A limit, no refusal: once it is over, the hotkey searches as after any wait.
    assert!(!item.gate.left_to_a_click());
    assert!(item.search_by_hotkey(item_search(), after(240)).is_some());
}

#[test]
fn a_refusal_kept_from_the_last_launch_leaves_each_search_to_a_click_until_an_answer() {
    let now = Instant::now();
    let later = now + Duration::from_mins(28);
    let mut item = SearchedItem::default();

    item.gate.apply_waits_at_launch(refusal_kept_until(later));

    assert!(item.gate.left_to_a_click());
    assert_eq!(item.clone().search(item_search(), now), None);
    // Its wait over, a click alone searches.
    assert_eq!(item.clone().search_by_hotkey(item_search(), later), None);
    assert!(item.search(item_search(), later).is_some(), "on a click");
    // The trade site answers, even with no offer: the hotkey searches again.
    item.apply(
        answer(found(&[], false), after(later, 0)),
        SystemTime::UNIX_EPOCH,
    );
    assert!(!item.gate.left_to_a_click());
    assert!(item.search_by_hotkey(item_search(), later).is_some());
}

/// An order asked before the thread of the searches told the waits kept: the thread holds it
/// back, and its answer is still the one of that order.
#[test]
fn the_waits_kept_leave_the_order_awaited_its_answer() {
    let now = Instant::now();
    let later = now + Duration::from_mins(28);
    let mut item = SearchedItem::default();
    assert!(item.search_by_hotkey(item_search(), now).is_some());

    item.gate.apply_waits_at_launch(refusal_kept_until(later));

    assert_eq!(item.offers, OffersState::Searching(Box::new(item_search())));
    assert!(item.gate.is_busy());
    let held_back = Outcome::Limited {
        until: later,
        cause: WaitCause::Limits,
    };
    item.apply(answer(held_back, after(later, 0)), SystemTime::UNIX_EPOCH);
    assert_eq!(item.offers, OffersState::Limited(WaitCause::Limits));
    assert!(!item.gate.is_busy());
    // Nothing was sent: the refusal kept still leaves the searches to a click.
    assert!(item.gate.left_to_a_click());
}

/// The offers of an item that asked its search, then went out of the window: the player copied
/// another one before the answer.
#[test]
fn an_answer_goes_to_the_item_that_asked_whichever_is_shown() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    let mut gate = SearchGate::default();
    let (mut shown, mut left) = (OffersState::Idle, OffersState::Idle);
    assert!(gate.search(&mut left, item_search(), now).is_some());
    // One order at a time, whatever the item.
    assert_eq!(gate.search(&mut shown, currency_search(), now), None);
    assert_eq!(shown, OffersState::Idle);

    gate.apply(
        answer(found(&["a"], true), after(now, 0)),
        at,
        [&mut shown, &mut left],
    );

    assert_eq!(shown, OffersState::Idle);
    assert!(matches!(&left, OffersState::Found(items) if items.search == Box::new(item_search())));
    // The item shown searched meanwhile, the next offers of the other one go to it too.
    assert!(gate.search(&mut shown, currency_search(), now).is_some());
    gate.apply(
        answer(found(&["b"], false), after(now, 0)),
        at,
        [&mut shown, &mut left],
    );
    assert!(gate.more(&mut left).is_some());
    gate.apply(
        answer(last_ones(&["c"]), after(now, 0)),
        at,
        [&mut shown, &mut left],
    );
    let ids = |offers| SearchedItem {
        offers,
        ..SearchedItem::default()
    };
    assert_eq!(ids(shown).ids(), ["b"]);
    assert_eq!(ids(left).ids(), ["a", "c"]);
}

#[test]
fn a_lost_thread_fails_the_search_of_the_item_that_asked_alone() {
    let now = Instant::now();
    let mut gate = SearchGate::default();
    let (mut shown, mut left) = (OffersState::Idle, OffersState::Idle);
    let _ = gate.search(&mut left, item_search(), now);

    gate.thread_lost(SystemTime::UNIX_EPOCH, [&mut shown, &mut left]);

    assert_eq!(shown, OffersState::Idle);
    assert_eq!(left, OffersState::Failed(Failure::Unreachable));
}
