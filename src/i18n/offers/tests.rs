use super::*;
use crate::language::Language;

#[test]
fn the_gold_fee_of_an_offer_is_written_in_each_language() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);

    assert_eq!(english.gold_fee("15.1K"), "15.1K gold");
    assert_eq!(french.gold_fee("15.1K"), "15.1K or");
}

#[test]
fn the_kind_of_quality_of_an_offer_is_written_in_french() {
    let french = Translator::new(Language::French);

    assert_eq!(
        french.offer_quality_kind(Catalyst::Caster),
        "Qualité de sorts"
    );
}

#[test]
fn the_hint_of_a_failed_search_holds_its_link_in_each_language() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        for (hint, words) in [
            (translator.offers_forbidden_hint(), OFFERS_REPORT),
            (translator.offers_refused_hint(), OFFERS_REPORT),
            (translator.offers_unreadable_hint(), OFFERS_REPORT_START),
        ] {
            let words = translator.format(words, None);
            assert_eq!(
                hint.text.get(hint.link.clone()),
                Some(words.as_str()),
                "{hint:?} in {language:?}"
            );
        }
    }
    let english = Translator::new(Language::English).offers_unreadable_hint();
    assert_eq!(english.text.get(english.link), Some("Report it"));
}

#[test]
fn the_count_and_no_offer_say_online_only_among_the_sellers_in_person() {
    for (language, count, online, none, none_online) in [
        (
            Language::English,
            "10 of 3797",
            "10 of 3797 online",
            "No offer with these filters.",
            "No offer online with these filters.",
        ),
        (
            Language::French,
            "10 sur 3797",
            "10 sur 3797 en ligne",
            "Aucune offre avec ces filtres.",
            "Aucune offre en ligne avec ces filtres.",
        ),
    ] {
        let i18n = Translator::new(language);
        assert_eq!(
            Sellers::ALL.map(|sellers| i18n.offers_count(10, 3797, sellers)),
            [count, count, online],
            "{language:?}"
        );
        assert_eq!(
            Sellers::ALL.map(|sellers| i18n.offers_none(sellers)),
            [none, none, none_online],
            "{language:?}"
        );
    }
}
