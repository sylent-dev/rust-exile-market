use super::*;
use crate::language::Language;
use crate::offers_state::fixtures::{
    SearchedItem, after, currency_search, currency_search_from, item_search, item_search_among,
    refusal_kept_until,
};
use crate::price::Orb;
use crate::price::offers_floor::OffersFloor;
use crate::trade::offers::fixtures::{every_currency_offer, item_offer};
use crate::trade::query::Sellers;
use crate::trade::search::{Rest, Search, WaitCause};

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
fn a_refusal_that_names_no_limit_says_so_and_what_to_do_while_its_wait_runs() {
    let i18n = Translator::new(Language::English);
    let minute = Duration::from_mins(1);
    let line = |cause, wait| {
        let ((line, color), hint) = limited_lines(&i18n, cause, wait).expect("a wait left");
        (line, color, hint.map(|hint| hint.text))
    };

    assert_eq!(
        line(WaitCause::Forbidden, minute),
        (
            "Refused by the trade site: next search in 1m.".to_owned(),
            color::WARNING,
            Some("If it happens again, report it.".to_owned())
        )
    );
    for limit in [WaitCause::Limits, WaitCause::TooManyRequests] {
        assert_eq!(
            line(limit, minute),
            (
                "Trade site limit reached: next search in 1m.".to_owned(),
                color::WARNING,
                None
            )
        );
    }
    // The wait over, the line before a search shows again.
    for cause in [
        WaitCause::Limits,
        WaitCause::TooManyRequests,
        WaitCause::Forbidden,
    ] {
        assert_eq!(limited_lines(&i18n, cause, Duration::ZERO), None);
    }
}

#[test]
fn the_line_before_a_search_says_when_the_hotkey_leaves_the_searches_to_a_click() {
    use crate::offers_state::fixtures::answer;
    use crate::trade::search::{Failure, Outcome};

    let now = Instant::now();
    // The gate once the trade site answered a search with each of `outcomes` in turn.
    let answered = |outcomes: Vec<Outcome>| {
        let mut item = SearchedItem::default();
        for outcome in outcomes {
            let _ = item.search(item_search(), now);
            item.apply(answer(outcome, after(now, 0)), SystemTime::UNIX_EPOCH);
        }
        item.gate
    };
    let line = |language, gate: &SearchGate, hotkey_searches| {
        let i18n = Translator::new(language);
        search_hint(&i18n, gate, Duration::ZERO, hotkey_searches)
    };
    let per_click = "One search per click, within the limits of the trade site.";
    let failed = answered(vec![Outcome::Failed(Failure::Unreachable)]);
    let found = Outcome::Found {
        offers: Vec::new(),
        total: 0,
        rest: Rest::new(Language::English, "Q1", &[]),
    };

    assert_eq!(
        line(Language::English, &SearchGate::default(), true),
        (per_click.to_owned(), color::FAINT)
    );
    // The last search failed: the hotkey that would search doesn't, in the same faint text.
    assert_eq!(
        line(Language::English, &failed, true),
        (
            "The last search failed: click to search.".to_owned(),
            color::FAINT
        )
    );
    assert_eq!(
        line(Language::French, &failed, true).0,
        "La dernière recherche a échoué\u{a0}: cliquez pour chercher."
    );
    // The hotkey off, or its setting: a click was the way to search already.
    assert_eq!(line(Language::English, &failed, false).0, per_click);
    // An answer of the trade site ends it, even with no offer.
    let again = answered(vec![Outcome::Failed(Failure::Unreachable), found]);
    assert_eq!(line(Language::English, &again, true).0, per_click);
}

/// The mock-up section "The wait at the launch (22ag)", lead 1.
#[test]
fn a_long_wait_tells_its_own_line_before_a_search_then_gives_way_to_the_usual_one() {
    let now = Instant::now();
    let minutes = Duration::from_mins;
    // The gate at a launch where the wait of a refusal still runs: left to a click.
    let mut refused = SearchGate::default();
    refused.apply_waits_at_launch(refusal_kept_until(now + minutes(28)));
    let free = SearchGate::default();
    let line = |gate: &SearchGate, wait, hotkey_searches| {
        search_hint(
            &Translator::new(Language::English),
            gate,
            wait,
            hotkey_searches,
        )
    };
    let limit = |wait: &str| {
        let line = format!("Trade site limit reached: next search in {wait}.");
        (line, color::WARNING)
    };
    let faint = |line: &str| (line.to_owned(), color::FAINT);
    let left_to_click = faint("The last search failed: click to search.");
    let per_click = faint("One search per click, within the limits of the trade site.");

    // When to come back, whatever asked the wait and whether the hotkey searches.
    assert_eq!(line(&refused, minutes(28), true), limit("28m"));
    assert_eq!(line(&refused, minutes(28), false), limit("28m"));
    assert_eq!(line(&free, minutes(4), true), limit("4m"));
    let over_a_minute = minutes(1) + Duration::from_secs(1);
    assert_eq!(line(&free, over_a_minute, true), limit("2m"));
    // From the last minute, the line before a search: what to do after a refusal.
    assert_eq!(line(&refused, minutes(1), true), left_to_click);
    assert_eq!(line(&refused, Duration::from_secs(52), true), left_to_click);
    assert_eq!(line(&refused, Duration::ZERO, true), left_to_click);
    assert_eq!(line(&free, minutes(1), true), per_click);
    assert_eq!(line(&free, Duration::from_secs(8), true), per_click);
    let french = Translator::new(Language::French);
    assert_eq!(
        search_hint(&french, &refused, minutes(28), true).0,
        "Limite du site atteinte\u{a0}: prochaine recherche dans 28m."
    );
}

/// The mock-up section "The special rows of Item History (26d4)".
#[test]
fn an_estimate_whose_offers_arent_kept_tells_the_age_of_its_search() {
    let day = Duration::from_hours(24);
    let line = |language, wait, age| forgotten_line(&Translator::new(language), wait, age);

    let (english, tint) = line(Language::English, Duration::ZERO, day);
    assert_eq!(english, "Searched 1d ago. Search again to see its offers.");
    assert_eq!(tint, color::FAINT);
    assert_eq!(
        line(Language::French, Duration::from_secs(8), day).0,
        "Cherché il y a 1j. Relancez pour voir ses offres."
    );
    // When to come back first.
    let (limit, tint) = line(Language::English, Duration::from_mins(4), day);
    assert_eq!(limit, "Trade site limit reached: next search in 4m.");
    assert_eq!(tint, color::WARNING);
}

/// The offers of a search of items among `sellers` that found `total`, none of them fetched.
fn found_among(sellers: Sellers, total: u64) -> ItemOffers {
    found_by(item_search_among(sellers), total)
}

/// The offers `search` found, `total` of them, none shown.
fn found_by(search: Search, total: u64) -> ItemOffers {
    ItemOffers {
        offers: Vec::new(),
        total,
        first_page: 0,
        rest: Rest::new(Language::English, "Q1", &[]),
        next: NextOffers::NotAwaited,
        search: Box::new(search),
        searched: SystemTime::UNIX_EPOCH,
    }
}

#[test]
fn no_offer_says_online_only_when_every_seller_searched_is_online() {
    let i18n = Translator::new(Language::English);
    let none = |list: &List| -> Vec<String> {
        results_messages(&i18n, list, SearchHelp::FiltersAndLink, Duration::ZERO)
            .into_iter()
            .map(|(message, _)| message)
            .collect()
    };
    let hint = i18n.text(Message::OffersNoneHint);
    let plain = ["No offer with these filters.".to_owned(), hint.clone()];
    let online = ["No offer online with these filters.".to_owned(), hint];

    assert_eq!(
        Sellers::ALL.map(|sellers| none(&List::of_items(&found_among(sellers, 0), &[], None))),
        [plain.clone(), plain, online]
    );
}

#[test]
fn a_long_wait_is_told_over_the_list_before_that_no_offer_is_left() {
    let i18n = Translator::new(Language::English);
    let items = found_among(Sellers::default(), 0);
    let list = List::of_items(&items, &[], None);
    let messages = |wait| results_messages(&i18n, &list, SearchHelp::FiltersAndLink, wait);
    let limit = "Trade site limit reached: next search in 4m.".to_owned();

    let long = messages(Duration::from_mins(4));

    assert_eq!(long.first(), Some(&(limit, color::WARNING)));
    assert_eq!(long.len(), 3, "then no offer, and its hint");
    assert_eq!(messages(Duration::from_mins(1)).len(), 2, "not long yet");
}

#[test]
fn the_count_says_online_only_when_every_seller_searched_is_online() {
    let i18n = Translator::new(Language::English);
    let rows = currency_rows(&[item_offer(15.0, "chaos")], SystemTime::UNIX_EPOCH);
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
        count(&List::of_currency(&found_by(currency_search(), 48), &rows)),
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
fn the_columns_follow_what_the_offers_have() {
    let items = found_among(Sellers::default(), 3);
    let currency = found_by(currency_search(), 3);
    let rows = currency_rows(&every_currency_offer(), SystemTime::UNIX_EPOCH);
    let (stacks, gems) = rows.split_at(3);

    assert_eq!(
        [
            List::of_items(&items, &[], Some(81)).column_set(),
            List::of_items(&items, &[], None).column_set(),
            List::of_currency(&currency, &rows).column_set(),
            List::of_currency(&currency, stacks).column_set(),
            List::of_currency(&currency, gems).column_set(),
        ],
        [
            ColumnSet::ItemsWithLevels,
            ColumnSet::Items,
            ColumnSet::Stacks,
            ColumnSet::Stacks,
            ColumnSet::Items,
        ]
    );
}

#[test]
fn only_the_rows_of_items_open_a_tooltip() {
    let items = found_among(Sellers::default(), 3);
    let currency = found_by(currency_search(), 3);

    assert!(List::of_items(&items, &[], None).item_offers().is_some());
    assert!(List::of_currency(&currency, &[]).item_offers().is_none());
}

/// The player's report of 2026-12-29: a currency has no filter to uncheck. Searched from a floor,
/// it may have offers under it.
#[test]
fn an_empty_search_of_a_currency_advises_no_filter_and_tells_its_floor() {
    let messages = |floor, language| {
        let none = found_by(currency_search_from(floor), 0);
        let list = List::of_currency(&none, &[]);
        results_messages(
            &Translator::new(language),
            &list,
            SearchHelp::Nothing,
            Duration::ZERO,
        )
        .into_iter()
        .map(|(message, _)| message)
        .collect::<Vec<_>>()
    };
    let floor = Some(OffersFloor {
        orb: Orb::Chaos,
        amount: 6.88,
    });

    assert_eq!(
        messages(floor, Language::English),
        ["No offer online near its price."]
    );
    assert_eq!(
        messages(floor, Language::French),
        ["Aucune offre en ligne proche de son prix."]
    );
    assert_eq!(
        messages(None, Language::English),
        ["No offer online for this item."]
    );
    assert_eq!(
        messages(None, Language::French),
        ["Aucune offre en ligne pour cet objet."]
    );
}

#[test]
fn a_failed_search_of_a_currency_advises_neither_a_filter_nor_its_link() {
    use crate::http::HttpError;

    let lines = |language, status, help| {
        let failure = Failure::of(&HttpError::Request(ureq::Error::StatusCode(status)));
        let ((line, tint), hint) = failure_lines(&Translator::new(language), failure, help);
        assert_eq!(tint, color::WARNING);
        [line, hint.expect("a hint").text]
    };
    let english = |status, help| lines(Language::English, status, help);
    let refused = "The trade site refused this search.";
    let account = "The trade site asks for an account.";

    assert_eq!(
        english(400, SearchHelp::FiltersAndLink),
        [
            refused,
            "Uncheck a filter and search again. If it happens again, report it."
        ]
    );
    assert_eq!(
        english(400, SearchHelp::Nothing),
        [refused, "If it happens again, report it."]
    );
    assert_eq!(
        english(401, SearchHelp::FiltersAndLink),
        [
            account,
            "Exile Market searches without one. See the offers in your browser, with Check on \
             trade."
        ]
    );
    // It has no Check on trade.
    assert_eq!(
        english(401, SearchHelp::Nothing),
        [account, "Exile Market searches without one."]
    );
    assert_eq!(
        lines(Language::French, 401, SearchHelp::FiltersAndLink),
        [
            "Le site d'échange demande un compte.",
            "Exile Market cherche sans compte. Voyez les offres dans votre navigateur, avec \
             «\u{a0}Voir sur l'échange\u{a0}»."
        ]
    );
}
