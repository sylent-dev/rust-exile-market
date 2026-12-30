use super::*;
use crate::language::Language;

#[test]
fn an_age_is_rounded_down_to_its_largest_unit() {
    let english = Translator::new(Language::English);
    let age = |seconds| english.age(Duration::from_secs(seconds));

    assert_eq!(age(59), "just now");
    assert_eq!(age(12 * 60 + 59), "12m ago");
    assert_eq!(age(3 * 3600 + 59 * 60), "3h ago");
    assert_eq!(age(2 * 86_400 + 3600), "2d ago");
    // Glued to the unit in French too.
    let french = Translator::new(Language::French);
    assert_eq!(french.age(Duration::from_secs(59)), "à l'instant");
    assert_eq!(french.age(Duration::from_mins(12)), "il y a 12m");
}

#[test]
fn an_age_is_a_number_and_its_unit_in_the_column_of_a_list() {
    let english = Translator::new(Language::English);
    let age = |seconds| english.short_age(Duration::from_secs(seconds));

    assert_eq!(age(59), "<1m");
    assert_eq!(age(12 * 60 + 59), "12m");
    assert_eq!(age(3 * 3600 + 59 * 60), "3h");
    assert_eq!(age(2 * 86_400 + 3600), "2d");
    let french = Translator::new(Language::French);
    assert_eq!(french.short_age(Duration::from_secs(59)), "<1m");
    assert_eq!(french.short_age(Duration::from_hours(48)), "2j");
}

#[test]
fn the_countdown_tells_the_number_of_the_sentence_over_its_unit() {
    let english = Translator::new(Language::English);
    let countdown = |millis| english.countdown(Duration::from_millis(millis));
    let (sec, min) = ("sec".to_owned(), "min".to_owned());

    assert_eq!(countdown(8_200), (9, sec.clone()));
    assert_eq!(countdown(59_000), (59, sec.clone()));
    assert_eq!(countdown(60_000), (1, min.clone()));
    assert_eq!(countdown(181_000), (4, min.clone()));
    // The same three letters in every language.
    for language in Language::ALL {
        let i18n = Translator::new(language);
        assert_eq!(i18n.countdown(Duration::from_secs(52)), (52, sec.clone()));
        assert_eq!(i18n.countdown(Duration::from_mins(28)), (28, min.clone()));
    }
}

#[test]
fn a_wait_is_rounded_up_so_that_it_never_ends_too_soon() {
    let english = Translator::new(Language::English);
    assert_eq!(english.wait(Duration::from_millis(8_200)), "9s");
    assert_eq!(english.wait(Duration::from_secs(8)), "8s");
    assert_eq!(english.wait(Duration::from_secs(59)), "59s");
    assert_eq!(english.wait(Duration::from_secs(60)), "1m");
    assert_eq!(english.wait(Duration::from_secs(181)), "4m");
    // The same wait in each sentence that tells it.
    assert_eq!(
        english.status_trade_wait(Duration::from_secs(181)),
        "GGG trade: next search in 4m"
    );
    assert_eq!(
        english.offers_next_search_tooltip(Duration::from_secs(8)),
        "Next search in 8s"
    );
    let french = Translator::new(Language::French);
    assert_eq!(
        french.offers_limit(Duration::from_secs(240)),
        "Limite du site atteinte\u{a0}: prochaine recherche dans 4m."
    );
}
