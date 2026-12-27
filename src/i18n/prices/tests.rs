use super::*;
use crate::language::Language;

#[test]
fn the_state_of_the_prices_holds_their_age_in_every_language() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        for line in [
            translator.status_prices("age"),
            translator.status_prices_failed(Failure::Unreachable, "age"),
            translator.status_prices_failed(Failure::Unreadable, "age"),
            translator.prices_failed(Failure::Unreachable, "age"),
            translator.prices_failed(Failure::Unreadable, "age"),
        ] {
            assert!(line.contains("age"), "{line} in {language:?}");
        }
    }
}

#[test]
fn a_price_database_that_cant_be_read_is_told_apart_from_one_that_cant_be_reached() {
    let english = Translator::new(Language::English);
    let said = |failure| {
        [
            english.status_prices_failed(failure, "3h ago"),
            english.prices_failed(failure, "3h ago"),
            english.prices_unavailable(failure),
        ]
    };

    assert_eq!(
        said(Failure::Unreachable),
        [
            "poe2scout 3h ago (offline)",
            "The price database can't be reached. Last updated 3h ago.",
            "Prices unavailable, retrying…",
        ]
    );
    assert_eq!(
        said(Failure::Unreadable),
        [
            "poe2scout 3h ago (unreadable)",
            "The answer of the price database can't be read. Last updated 3h ago.",
            "Prices can't be read, retrying…",
        ]
    );
}

#[test]
fn a_low_reliability_says_what_the_price_stands_on_and_no_offer_has_its_own_words() {
    // In French, the plural category "one" covers 0 too.
    let french = Translator::new(Language::French);
    let english = Translator::new(Language::English);

    assert_eq!(
        [0, 1, 4].map(|count| french.low_reliability_offers(count)),
        [
            "Fiabilité faible\u{a0}: aucune offre récente",
            "Fiabilité faible\u{a0}: 1 offre",
            "Fiabilité faible\u{a0}: 4 offres",
        ]
    );
    assert_eq!(
        [0, 1, 3].map(|count| french.low_reliability_trades(count)),
        [
            "Fiabilité faible\u{a0}: aucun échange récent",
            "Fiabilité faible\u{a0}: 1 échange",
            "Fiabilité faible\u{a0}: 3 échanges",
        ]
    );
    assert_eq!(
        [1, 3].map(|counted| french.low_reliability_similar(counted)),
        [
            "Fiabilité faible\u{a0}: 1 offre similaire",
            "Fiabilité faible\u{a0}: 3 offres similaires",
        ]
    );
    assert_eq!(
        [0, 1, 4].map(|count| english.low_reliability_offers(count)),
        [
            "Low reliability: no offer lately",
            "Low reliability: 1 offer",
            "Low reliability: 4 offers",
        ]
    );
    assert_eq!(
        [0, 1, 3].map(|count| english.low_reliability_trades(count)),
        [
            "Low reliability: no trade lately",
            "Low reliability: 1 trade",
            "Low reliability: 3 trades",
        ]
    );
    assert_eq!(
        [1, 3].map(|counted| english.low_reliability_similar(counted)),
        [
            "Low reliability: 1 similar offer",
            "Low reliability: 3 similar offers",
        ]
    );
}

#[test]
fn an_estimate_from_one_offer_is_its_price() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        assert!(
            !translator.estimate_median(1, None, None).contains('1'),
            "{language:?}"
        );
        assert!(translator.estimate_median(3, None, None).contains('3'));
    }
}

#[test]
fn the_note_of_an_estimate_ends_with_the_range_of_its_offers() {
    let range = |cheapest: &str, dearest: &str, currency| WrittenRange {
        cheapest: cheapest.to_owned(),
        dearest: dearest.to_owned(),
        currency,
    };
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);

    assert_eq!(
        english.estimate_median(3, None, Some(&range("40", "300", "ex"))),
        "Median of the 3 similar offers, 40 to 300 ex."
    );
    assert_eq!(
        english.estimate_median_cheapest(5, Some(Catalyst::Mana), Some(&range("2", "3", "div"))),
        "Median of the 5 cheapest similar offers of mana quality, 2 to 3 div."
    );
    assert_eq!(
        french.estimate_median_cheapest(5, None, Some(&range("2", "3", "div"))),
        "Médiane des 5 offres similaires les moins chères, de 2 à 3 div."
    );
    assert_eq!(
        french.estimate_median(3, None, Some(&range("40", "300", "ex"))),
        "Médiane des 3 offres similaires, de 40 à 300 ex."
    );
}

#[test]
fn the_note_of_an_estimate_names_the_kind_of_quality_searched() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);

    assert_eq!(
        english.estimate_median_cheapest(5, Some(Catalyst::Mana), None),
        "Median of the 5 cheapest similar offers of mana quality."
    );
    assert_eq!(
        english.estimate_median_cheapest(5, None, None),
        "Median of the 5 cheapest similar offers."
    );
    assert_eq!(
        english.estimate_median(1, Some(Catalyst::Attack), None),
        "Price of the only similar offer of attack quality."
    );
    assert_eq!(
        french.estimate_median_cheapest(5, Some(Catalyst::Mana), None),
        "Médiane des 5 offres similaires les moins chères de qualité de mana."
    );
    assert_eq!(
        french.estimate_median(3, Some(Catalyst::Attack), None),
        "Médiane des 3 offres similaires de qualité d'attaque."
    );
    assert_eq!(
        french.offer_quality_kind(Catalyst::Caster),
        "Qualité de sorts"
    );
}
