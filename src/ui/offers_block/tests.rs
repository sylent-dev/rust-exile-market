use super::*;
use crate::language::Language;
use crate::offers_state::fixtures::{item_search, item_search_among};
use crate::trade::offers::fixtures::{exchange_offer, item_offer};
use crate::trade::query::Sellers;
use crate::trade::search::{Rest, WaitCause};

#[test]
fn no_offer_is_said_only_when_none_is_left_to_fetch() {
    assert!(no_offer(&[], More::None));
    assert!(
        !no_offer(&[], More::Chevron),
        "a page left out for its currency: the next ones may be shown"
    );
    assert!(!no_offer(&[], More::Loading));
    let counting = Counting {
        reference: None,
        estimate_worth: None,
        searched_catalyst: None,
    };
    let rows = item_rows(
        &[item_offer(1.0, "divine")],
        counting,
        rows::OfferFacts {
            compared_level: None,
            has_rarity_bars: false,
        },
        SystemTime::UNIX_EPOCH,
    );
    assert!(!no_offer(&rows, More::None));
}

#[test]
fn the_offers_of_items_show_the_chevron_while_some_are_left_and_the_spinner_while_they_come() {
    let mut items = ItemOffers {
        offers: vec![item_offer(1.0, "divine")],
        total: 12,
        first_page: 1,
        rest: Rest::new(Language::English, "Q2", &["x"]),
        next: NextOffers::NotAwaited,
        search: Box::new(item_search()),
        searched: SystemTime::UNIX_EPOCH,
    };
    assert_eq!(More::of_items(&items), More::Chevron);

    items.next = NextOffers::Loading;
    assert_eq!(More::of_items(&items), More::Loading);

    items.next = NextOffers::Failed(Failure::Unreachable);
    assert_eq!(More::of_items(&items), More::Chevron, "to ask them again");

    items.next = NextOffers::Loading;

    items.rest = Rest::new(Language::English, "Q2", &[]);
    assert_eq!(More::of_items(&items), More::Loading, "the last ones come");

    items.next = NextOffers::NotAwaited;
    assert_eq!(More::of_items(&items), More::None);
}

#[test]
fn the_offers_of_the_exchange_show_the_chevron_until_all_are_shown() {
    let offers = vec![exchange_offer(); 3];
    let rows = exchange_rows(&offers, None, SystemTime::UNIX_EPOCH);

    let first = List::of_exchange(&rows[..2], &offers, 3, SystemTime::UNIX_EPOCH);
    let all = List::of_exchange(&rows, &offers, 3, SystemTime::UNIX_EPOCH);

    assert_eq!(first.more, More::Chevron);
    assert_eq!(all.more, More::None);
}

#[test]
fn a_refusal_that_names_no_limit_says_so_and_what_to_do_while_its_wait_runs() {
    let i18n = Translator::new(Language::English);
    let minute = Duration::from_mins(1);
    let line = |cause, wait| {
        let ((line, color), hint) = limited_lines(&i18n, cause, wait);
        (line, color, hint.map(|hint| hint.text))
    };

    assert_eq!(
        line(WaitCause::Forbidden, minute),
        (
            "Refused by the trade site: next search in 1min.".to_owned(),
            color::WARNING,
            Some("If it happens again, report it.".to_owned())
        )
    );
    for limit in [WaitCause::Limits, WaitCause::TooManyRequests] {
        assert_eq!(
            line(limit, minute),
            (
                "Trade site limit: next search in 1min.".to_owned(),
                color::WARNING,
                None
            )
        );
    }
    // The wait over, the line before the first search.
    assert_eq!(
        line(WaitCause::Forbidden, Duration::ZERO),
        (
            "One search per click, within the limits of the trade site.".to_owned(),
            color::FAINT,
            None
        )
    );
}

/// The offers of a search of items among `sellers` that found `total`, none of them fetched.
fn found_among(sellers: Sellers, total: u64) -> ItemOffers {
    ItemOffers {
        offers: Vec::new(),
        total,
        first_page: 0,
        rest: Rest::new(Language::English, "Q1", &[]),
        next: NextOffers::NotAwaited,
        search: Box::new(item_search_among(sellers)),
        searched: SystemTime::UNIX_EPOCH,
    }
}

#[test]
fn no_offer_says_online_only_when_every_seller_searched_is_online() {
    let i18n = Translator::new(Language::English);
    let none = |list: &List| -> Vec<String> {
        results_messages(&i18n, list, Duration::ZERO)
            .into_iter()
            .map(|(message, _)| message)
            .collect()
    };
    let hint = i18n.text(Message::OffersNoneHint);
    let plain = ["No offer with these filters.".to_owned(), hint.clone()];
    let online = ["No offer online with these filters.".to_owned(), hint];

    assert_eq!(
        Sellers::ALL.map(|sellers| none(&List::of_items(&found_among(sellers, 0), &[], None))),
        [plain.clone(), plain, online.clone()]
    );
    assert_eq!(
        none(&List::of_exchange(&[], &[], 0, SystemTime::UNIX_EPOCH)),
        online
    );
}

#[test]
fn the_count_says_online_only_when_every_seller_searched_is_online() {
    let i18n = Translator::new(Language::English);
    let offers = [exchange_offer()];
    let rows = exchange_rows(&offers, None, SystemTime::UNIX_EPOCH);
    let count = |list: &List| head::results_count(&i18n, list);

    assert_eq!(
        Sellers::ALL.map(|sellers| count(&List::of_items(
            &found_among(sellers, 3797),
            &rows,
            None
        ))),
        [
            Some("1 of 3797".to_owned()),
            Some("1 of 3797".to_owned()),
            Some("1 of 3797 online".to_owned()),
        ]
    );
    assert_eq!(
        count(&List::of_exchange(
            &rows,
            &offers,
            48,
            SystemTime::UNIX_EPOCH
        )),
        Some("1 of 48 online".to_owned())
    );
    assert_eq!(
        count(&List::of_items(
            &found_among(Sellers::InPerson, 0),
            &[],
            None
        )),
        None
    );
}

#[test]
fn the_offers_of_an_item_whose_level_is_compared_have_the_column_of_the_levels() {
    let items = found_among(Sellers::default(), 3);

    assert_eq!(
        [
            List::of_items(&items, &[], Some(81)).column_set(),
            List::of_items(&items, &[], None).column_set(),
            List::of_exchange(&[], &[], 0, SystemTime::UNIX_EPOCH).column_set(),
        ],
        [
            ColumnSet::ItemsWithLevels,
            ColumnSet::Items,
            ColumnSet::Exchange
        ]
    );
    assert!(
        List::of_items(&items, &[], Some(81))
            .item_offers()
            .is_some()
    );
    assert!(
        List::of_exchange(&[], &[], 0, SystemTime::UNIX_EPOCH)
            .item_offers()
            .is_none()
    );
}
