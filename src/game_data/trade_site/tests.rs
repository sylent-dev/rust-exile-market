use super::fixtures::{templates, trade_stats};
use super::*;

#[test]
fn the_note_at_the_end_of_a_template_is_taken_out() {
    assert_eq!(
        string("# to Accuracy Rating (Local)"),
        "# to Accuracy Rating"
    );
    assert_eq!(string("# uses remaining (Gold Piles) "), "# uses remaining");
    assert_eq!(
        string("+#% to Spirit (Piles d'Or)"),
        "+#% to Spirit",
        "a note of French"
    );
    assert_eq!(
        string("Adds Irradiated to a Map \n# use remaining"),
        "Adds Irradiated to a Map\n# use remaining"
    );
    assert_eq!(
        string("Oasis(Ancestral Bond-Zealot's Oath)"),
        "Oasis(Ancestral Bond-Zealot's Oath)",
        "a part of the string, without a space before"
    );
    assert_eq!(string("# to Level (# times)"), "# to Level (# times)");
}

#[test]
fn a_trade_id_gives_its_group_and_its_option() {
    assert_eq!(
        parse_id("enchant.stat_2954116742|46224"),
        Some((
            TradeGroup::Enchant,
            "enchant.stat_2954116742".to_owned(),
            Some(46224)
        ))
    );
    assert_eq!(
        parse_id("rune.stat_1992191903"),
        Some((TradeGroup::Rune, "rune.stat_1992191903".to_owned(), None))
    );
    assert_eq!(parse_id("pseudo.pseudo_total_life"), None);
    assert_eq!(parse_id("sanctum.stat_2878762585"), None);
    assert_eq!(parse_id("explicit.stat_1|first"), None);
    assert_eq!(parse_id("explicit"), None);
}

#[test]
fn the_stats_of_the_same_template_are_one_stat_with_all_their_ids() {
    let english = templates(&[
        ("explicit.stat_803737631", "# to Accuracy Rating"),
        ("explicit.stat_691932474", "# to Accuracy Rating (Local)"),
        ("fractured.stat_691932474", "# to Accuracy Rating (Local)"),
        ("explicit.stat_691932474", "# to Accuracy Rating (Local)"),
    ]);
    let stats = TradeStats::new(&english, &[]);

    let found: Vec<_> = stats
        .of(Language::English)
        .stats
        .find("# to Accuracy Rating")
        .collect();

    let [(stat, 0)] = found.as_slice() else {
        panic!("{found:?}");
    };
    assert_eq!(
        stats
            .of(Language::English)
            .stats
            .find("# to Accuracy Rating (Local)")
            .count(),
        1,
        "with its note too"
    );
    assert_eq!(
        stat.trade_ids(TradeGroup::Explicit),
        ["explicit.stat_803737631", "explicit.stat_691932474"]
    );
    assert_eq!(
        stat.trade_ids(TradeGroup::Fractured),
        ["fractured.stat_691932474"]
    );
}

#[test]
fn a_stat_has_the_english_template_of_its_id() {
    let stats = trade_stats();

    let (stat, _) = stats
        .of(Language::French)
        .stats
        .find("#% de Réduction des Dégâts par patch")
        .next()
        .unwrap();
    assert_eq!(stat.reference, "#% reduced Damage per Patch");

    let (stat, _) = stats
        .of(Language::French)
        .stats
        .find("#% de Réduction de quelque chose")
        .next()
        .unwrap();
    assert_eq!(
        stat.reference, "#% de Réduction de quelque chose",
        "no English template: its own"
    );
}

#[test]
fn an_option_is_the_value_of_its_template() {
    let stats = trade_stats();

    let (stat, index) = stats
        .of(Language::English)
        .stats
        .find("Sacrifice up to 10 Chaos Orbs to receive double on Trial completion")
        .next()
        .unwrap();

    assert!(stat.option);
    assert_eq!(stat.matchers[index].value, Some(49977.0));
    assert_eq!(
        stat.trade_ids(TradeGroup::Explicit),
        ["explicit.stat_3076483222"]
    );
}

/// `count` templates of each of three texts: one id each, one note each, one option each.
fn many_templates(count: u32) -> Vec<StatTemplate> {
    // A note of letters for each number: a note with a digit stays in the text.
    let note = |number: u32| -> String {
        number
            .to_string()
            .bytes()
            .map(|digit| char::from(b'a' + (digit - b'0')))
            .collect()
    };
    (0..count)
        .flat_map(|number| {
            [
                (format!("explicit.stat_{number}"), "# to Life".to_owned()),
                (
                    "explicit.stat_1".to_owned(),
                    format!("# to Mana ({})", note(number)),
                ),
                (
                    format!("explicit.stat_2|{number}"),
                    "Allocates #".to_owned(),
                ),
            ]
        })
        .map(|(id, text)| StatTemplate { id, text })
        .collect()
}

/// The stats grouped from `many_templates(count)`, and the time the grouping took.
fn grouped(count: u32) -> (TradeStats, std::time::Duration) {
    let english = many_templates(count);
    let start = std::time::Instant::now();
    let stats = TradeStats::new(&english, &[]);
    (stats, start.elapsed())
}

/// The most templates the trade site may send in a language (`MAX_STAT_TEMPLATES` of
/// `trade::site`) for each of three texts. Searching the lists of a stat for each would
/// take minutes on a runner of the CI (the security audit of 2026-11-14).
#[test]
fn many_templates_of_one_text_are_grouped_at_once() {
    const COUNT: u32 = 50_000;
    // The longest of three, so that one quick run doesn't make the ratio look large.
    let small = (0..3)
        .map(|_| grouped(COUNT / 10).1)
        .max()
        .expect("three runs");

    let (stats, large) = grouped(COUNT);

    // Ten times the templates: about ten times the time in linear time, a hundred in
    // quadratic time (fifty with one list searched), on a fast machine as on a slow one.
    assert!(
        large < small * 30,
        "grouped in {small:?}, then in {large:?} for ten times more"
    );
    let count = usize::try_from(COUNT).expect("a count of a test");
    let english = &stats.of(Language::English).stats;
    let (life, _) = english.find("# to Life").next().unwrap();
    assert_eq!(life.trade_ids(TradeGroup::Explicit).len(), count);
    assert_eq!(english.find("# to Mana").count(), 1);
    assert_eq!(english.find("# to Mana (bcd)").count(), 1);
    assert_eq!(english.find("Allocates #").count(), count);
}

/// Templates of the modifier lines read on 2026-12-14 in the names the application downloaded
/// (`/data/stats`), a pseudo stat, which it leaves out of them, and a fake option that isn't a
/// number, which none of them has: its template is no stat, and its id stays listed.
#[test]
fn the_ids_listed_are_those_of_the_templates_without_their_option_and_with_it() {
    let english = templates(&[
        ("explicit.stat_3299347043", "# to maximum Life"),
        (
            "explicit.stat_3418580811|24",
            "Glorifying the defilement of # souls in tribute to Amanamu\n\
             Passives in radius are Conquered by the Abyssals\n\
             Desecration makes this item unstable",
        ),
        ("enchant.stat_2954116742|57190", "Allocates Doomsayer"),
        ("enchant.stat_2954116742|30456", "Allocates High Alert"),
        ("pseudo.pseudo_total_life", "+# total maximum Life"),
        ("explicit.stat_1050105434|first", "# to maximum Mana"),
    ]);
    let stats = TradeStats::new(&english, &[]);
    assert_eq!(
        stats
            .of(Language::English)
            .stats
            .find("# to maximum Mana")
            .count(),
        0
    );
    let listed = |language| {
        let ListedIds(ids) = &stats.of(language).ids;
        let mut ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        ids.sort_unstable();
        ids
    };

    assert_eq!(
        listed(Language::English),
        [
            "enchant.stat_2954116742",
            "enchant.stat_2954116742|30456",
            "enchant.stat_2954116742|57190",
            "explicit.stat_1050105434",
            "explicit.stat_1050105434|first",
            "explicit.stat_3299347043",
            "explicit.stat_3418580811",
            "explicit.stat_3418580811|24",
        ]
    );
    assert_eq!(
        listed(Language::French),
        [""; 0],
        "each language its own ids"
    );
}
