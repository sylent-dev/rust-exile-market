use std::time::Instant;

use super::fixtures::{
    SearchedItem, after, answer, currency_search, found, item_search, item_search_among, last_ones,
    offer, rest,
};
use super::*;
use crate::trade::query::{Query, RulesOut, Sellers};
use crate::trade::search::Order;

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
        let mut item = SearchedItem::default();
        let _ = item.search(search, now);
        item.apply(
            answer(found(&["a"], false), after(now, 0)),
            SystemTime::UNIX_EPOCH,
        );
        item.offers.searched_catalyst(&mana)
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
    let mut item = SearchedItem::default();
    let mut with_stat = item_search();
    if let Query::Items(query) = &mut with_stat.query {
        query.stats.push(crate::trade::query::StatFilter {
            ids: vec!["explicit.stat_3917489142".to_owned()],
            minimum: Some(10.0),
            maximum: None,
            rules_out: RulesOut::OfTheBase,
        });
    }

    assert!(!item.offers.compared_stats(), "no search yet");
    let _ = item.search(with_stat, now);
    assert!(!item.offers.compared_stats(), "while searching");
    item.apply(answer(found(&["a"], true), after(now, 0)), at);
    assert!(item.offers.compared_stats());
    // The next offers keep what their search compared.
    let _ = item.more();
    let next = last_ones(&["b"]);
    item.apply(answer(next, after(now, 0)), at);
    assert!(item.offers.compared_stats(), "the next offers");

    // The base alone, its quality too: any items of the base.
    let _ = item.search(quality_search(), now);
    item.apply(answer(found(&["c"], false), after(now, 0)), at);
    assert!(!item.offers.compared_stats());
}

#[test]
fn the_quality_searched_lasts_with_its_offers_until_the_next_search() {
    let mana = amulet("Mana Modifiers");
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    let mut item = SearchedItem::default();

    let _ = item.search(quality_search(), now);
    assert_eq!(
        item.offers.searched_catalyst(&mana),
        None,
        "while searching"
    );
    item.apply(answer(found(&["a"], true), after(now, 0)), at);
    assert_eq!(item.offers.searched_catalyst(&mana), Some(Catalyst::Mana));
    assert_eq!(
        item.offers.searched_catalyst(&amulet("Strange Modifiers")),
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
        let _ = item.more();
        item.apply(answer(outcome.clone(), after(now, 0)), at);
        assert_eq!(
            item.offers.searched_catalyst(&mana),
            Some(Catalyst::Mana),
            "{outcome:?}"
        );
    }

    let _ = item.search(item_search(), now);
    item.apply(answer(found(&["c"], false), after(now, 0)), at);
    assert_eq!(
        item.offers.searched_catalyst(&mana),
        None,
        "a search without the quality"
    );
    let _ = item.search(quality_search(), now);
    item.apply(answer(found(&["d"], false), after(now, 0)), at);
    item.forget_offers();
    assert_eq!(
        item.offers.searched_catalyst(&mana),
        None,
        "another item copied"
    );
}

#[test]
fn more_offers_of_items_are_fetched_and_added_to_the_list() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    item.apply(
        answer(found(&["a", "b"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(item.more(), Some(Order::More(rest(true))));
    assert_eq!(item.more(), None, "once at a time");
    assert!(matches!(
        &item.offers,
        OffersState::Found(ItemOffers {
            next: NextOffers::Loading,
            ..
        })
    ));
    let outcome = last_ones(&["c"]);
    item.apply(answer(outcome, after(now, 10)), SystemTime::now());

    assert_eq!(item.ids(), ["a", "b", "c"]);
    assert!(matches!(
        &item.offers,
        OffersState::Found(ItemOffers { rest, next: NextOffers::NotAwaited, searched, .. })
            if rest.is_empty() && *searched == SystemTime::UNIX_EPOCH
    ));
    assert!(
        matches!(
            &item.offers,
            OffersState::Found(ItemOffers { first_page: 2, .. })
        ),
        "the next offers aren't in the answer to the search"
    );
    assert_eq!(item.more(), None, "none left");
}

#[test]
fn more_offers_that_cant_come_keep_the_list_to_ask_them_again() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    item.apply(
        answer(found(&["a"], true), after(now, 10)),
        SystemTime::UNIX_EPOCH,
    );
    let _ = item.more();

    item.apply(
        answer(Outcome::Failed(Failure::Unreadable), after(now, 10)),
        SystemTime::now(),
    );

    assert_eq!(item.ids(), ["a"]);
    assert!(matches!(
        &item.offers,
        OffersState::Found(ItemOffers {
            next: NextOffers::Failed(Failure::Unreadable),
            ..
        })
    ));
    assert_eq!(item.more(), Some(Order::More(rest(true))));
    assert!(
        matches!(
            &item.offers,
            OffersState::Found(ItemOffers {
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
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    item.apply(answer(found(&["a"], true), after(now, 0)), at);
    let shown = item.offers.clone();
    let _ = item.more();

    item.apply(
        answer(found(&["b"], false), after(now, 0)),
        SystemTime::now(),
    );

    assert_eq!(item.offers, shown);
    assert_eq!(item.more(), Some(Order::More(rest(true))), "asked again");
}

#[test]
fn a_failed_search_is_shown_with_its_reason() {
    for failure in [Failure::Unreachable, Failure::Refused, Failure::Unreadable] {
        let now = Instant::now();
        let mut item = SearchedItem::default();
        let _ = item.search(item_search(), now);

        item.apply(
            answer(Outcome::Failed(failure), after(now, 10)),
            SystemTime::UNIX_EPOCH,
        );

        assert_eq!(item.offers, OffersState::Failed(failure));
        assert_eq!(item.gate.last_search(), None);
    }
}

#[test]
fn the_offers_keep_the_sellers_their_search_asked_for() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    let sellers = |item: &SearchedItem| match &item.offers {
        OffersState::Found(items) => Some(items.search.query.sellers()),
        _ => None,
    };
    let mut item = SearchedItem::default();

    let _ = item.search(item_search_among(Sellers::InPerson), now);
    item.apply(answer(found(&["a"], true), after(now, 0)), at);
    assert_eq!(sellers(&item), Some(Sellers::InPerson));
    // The next offers keep them.
    let _ = item.more();
    let next = last_ones(&["b"]);
    item.apply(answer(next, after(now, 0)), at);
    assert_eq!(sellers(&item), Some(Sellers::InPerson), "the next offers");

    let _ = item.search(item_search(), now);
    item.apply(answer(found(&["c"], false), after(now, 0)), at);
    assert_eq!(sellers(&item), Some(Sellers::InstantBuyoutAndInPerson));
}

/// Check on trade of the tooltip of an offer opens the search that found it, narrowed to its
/// seller, whatever the player changed since: a search of the sellers in person, asked after
/// offers of instant buyout were shown, would leave them out.
#[test]
fn the_offers_keep_the_search_that_found_them_for_check_on_trade() {
    let now = Instant::now();
    let at = SystemTime::UNIX_EPOCH;
    let mut item = SearchedItem::default();
    assert_eq!(item.offers.found_by(), None, "no offers yet");

    let _ = item.search(item_search(), now);
    assert_eq!(item.offers.found_by(), None, "searching");
    item.apply(answer(found(&["a"], true), after(now, 0)), at);
    assert_eq!(item.offers.found_by(), Some(&item_search()));
    // The next offers keep it.
    let _ = item.more();
    let next = last_ones(&["b"]);
    item.apply(answer(next, after(now, 0)), at);
    assert_eq!(
        item.offers.found_by(),
        Some(&item_search()),
        "the next offers"
    );

    let _ = item.search(currency_search(), now);
    item.apply(answer(found(&["c"], false), after(now, 0)), at);
    assert_eq!(item.offers.found_by(), Some(&currency_search()));
}

#[test]
fn an_item_that_comes_back_shows_its_offers_and_a_search_under_way_but_no_failure() {
    let now = Instant::now();
    // A list whose next offers couldn't come: they may be asked again, nothing is told.
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);
    item.apply(
        answer(found(&["a"], true), after(now, 0)),
        SystemTime::UNIX_EPOCH,
    );
    let list = item.offers.clone();
    let _ = item.more();
    let loading = item.offers.clone();
    item.apply(
        answer(Outcome::Failed(Failure::Unreachable), after(now, 0)),
        SystemTime::UNIX_EPOCH,
    );
    assert_ne!(item.offers, list, "the failure of its next offers is told");
    assert_eq!(item.offers.back(), list);

    // An answer still awaited comes to it.
    let searching = OffersState::Searching(Box::new(item_search()));
    for awaiting in [loading, searching] {
        assert!(awaiting.awaits_an_answer());
        assert_eq!(awaiting.clone().back(), awaiting);
    }
    for told in [
        OffersState::Failed(Failure::Refused),
        OffersState::Limited(WaitCause::Forbidden),
    ] {
        assert_eq!(told.back(), OffersState::Idle);
    }
}

/// The thread of the searches answers a search with its offers, a failure or a refusal: next
/// offers would be a mistake, which must not leave the item searching for good.
#[test]
fn next_offers_given_for_a_search_leave_the_item_as_before_it() {
    let now = Instant::now();
    let mut item = SearchedItem::default();
    let _ = item.search(item_search(), now);

    item.apply(
        answer(last_ones(&["a"]), after(now, 0)),
        SystemTime::UNIX_EPOCH,
    );

    assert_eq!(item.offers, OffersState::Idle);
}
