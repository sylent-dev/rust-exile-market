use super::*;
use crate::game_data::{english_trade_stats, trade_stats};
use crate::item::{
    Affix, CopiedItem, Item, ModifierKind, ModifierOrigin, Roll, StatLine, test_items,
};

fn modifier(kind: ModifierKind, origin: Option<ModifierOrigin>, lines: &[&str]) -> Modifier {
    Modifier {
        kind,
        origin,
        name: None,
        tier: None,
        tags: Vec::new(),
        is_unrevealed: false,
        lines: lines.iter().map(|line| StatLine::parse(line)).collect(),
        tier_from_values: None,
    }
}

fn explicit(lines: &[&str]) -> Modifier {
    modifier(ModifierKind::Explicit(None), None, lines)
}

/// The stat of a modifier of one line.
fn stat(language: Language, modifier: &Modifier) -> StatMatch<'static> {
    stat_with(language, modifier, None)
}

/// The stat of a modifier of one line, with the stats of the trade site `trade`.
fn stat_with<'a>(
    language: Language,
    modifier: &Modifier,
    trade: Option<&'a TradeStats>,
) -> StatMatch<'a> {
    match modifier_stats(language, modifier, trade).as_slice() {
        [
            LineMatch {
                stat: Some(stat), ..
            },
        ] => stat.clone(),
        other => panic!("{modifier:?}: {other:?}"),
    }
}

/// The ids `found` is searched by.
fn searched_ids<'a>(found: &StatMatch<'a>) -> Vec<&'a str> {
    found.trade_ids().collect()
}

/// The ids of `found` the trade site doesn't list.
fn unlisted_ids<'a>(found: &StatMatch<'a>) -> Vec<&'a str> {
    found.unlisted_trade_ids().collect()
}

#[test]
fn the_numbers_and_their_signs_are_read() {
    let numbers = numbers("+15% to -2.5 X-10 ricochets 2 times.");

    let read: Vec<f64> = numbers.iter().map(Number::value).collect();
    assert_eq!(read, [15.0, -2.5, 10.0, 2.0]);
    assert_eq!((numbers[0].start, numbers[0].digits), (0, 1));
    assert_eq!(numbers[2].start, numbers[2].digits);
}

#[test]
fn a_line_finds_its_stat_and_its_values() {
    let found = stat(
        Language::English,
        &explicit(&["Adds 10(1-16) to 273(239-300) Lightning Damage"]),
    );

    assert_eq!(found.stat.reference, "Adds # to # Lightning Damage");
    assert_eq!(found.values, [10.0, 273.0]);
    assert_eq!(found.matcher_value, None);
}

#[test]
fn the_sign_goes_into_the_value() {
    let found = stat(Language::English, &explicit(&["+42 to maximum Life"]));
    assert_eq!(
        (found.stat.reference.as_str(), found.values.as_slice()),
        ("# to maximum Life", [42.0].as_slice())
    );

    let found = stat(Language::English, &explicit(&["-10% to Cold Resistance"]));
    assert_eq!(found.values, [-10.0]);

    let found = stat(
        Language::English,
        &explicit(&["-5% to all Elemental Resistances per Socket filled"]),
    );
    assert_eq!(found.values, [-5.0]);
}

#[test]
fn a_reduced_line_is_the_opposite_of_its_stat() {
    let found = stat(
        Language::English,
        &explicit(&["20% reduced Charm Charges used"]),
    );
    assert_eq!(found.stat.reference, "#% reduced Charm Charges used");
    assert_eq!(found.values, [-20.0]);

    let found = stat(
        Language::French,
        &explicit(&["Réduit la durée des saignements vous affectant de 41(45-41) %."]),
    );
    assert_eq!(found.values, [-41.0]);
}

#[test]
fn a_number_written_in_the_string_stays_written() {
    let found = stat(
        Language::English,
        &explicit(&["25% chance for Skills to retain 40% of Glory on use"]),
    );
    assert!(found.stat.reference.contains("40% of Glory"));
    assert_eq!(found.values, [25.0]);

    let found = stat(
        Language::English,
        &explicit(&["Skills to retain 40% of Glory on use"]),
    );
    assert_eq!(found.values, Vec::<f64>::new());
    assert_eq!(found.matcher_value, Some(100.0));
}

#[test]
fn the_numbers_a_stat_counts_are_those_of_its_hashes() {
    // The 25 is a `#` of the stat, the 40 a number its string writes.
    let glory = explicit(&["25% chance for Skills to retain 40% of Glory on use"]);
    let found = stat(Language::English, &glory);
    let counted = |numbers: &[&'static str]| -> Vec<&'static str> {
        found.counted(numbers.iter().copied()).collect()
    };

    assert_eq!(counted(&["25", "40"]), ["25"]);
    // Numbers that don't line up with those the stat read stop at the fewer of both.
    assert_eq!(counted(&["25"]), ["25"]);
    assert_eq!(counted(&["25", "40", "7"]), ["25"]);
    assert_eq!(counted(&[]), [""; 0]);
}

#[test]
fn the_counted_numbers_of_lines_that_dont_line_up_with_their_stat_are_all_of_them() {
    let glory = explicit(&["25% chance for Skills to retain 40% of Glory on use"]);
    let matches = modifier_stats(Language::English, &glory, None);
    let found = matches.first().expect("its line");

    // The 25 only.
    assert_eq!(found.counted_numbers(&glory), [vec![0]]);
    // The line read with one number more than the stat read: nothing tells which the stat
    // counts, so every number is counted.
    let mut longer = glory.clone();
    longer.lines[0].rolls.push(Roll {
        value: 7.0,
        range: None,
    });
    assert_eq!(found.counted_numbers(&longer), [vec![0, 1, 2]]);
    // A line found nowhere has no stat to tell: every number too.
    let unknown = explicit(&["12 of something no stat writes 3"]);
    let matches = modifier_stats(Language::English, &unknown, None);
    let found = matches.first().expect("its line");
    assert_eq!(found.stat, None);
    assert_eq!(found.counted_numbers(&unknown), [vec![0, 1]]);
}

#[test]
fn a_stat_with_an_id_in_the_group_is_preferred_to_a_string_with_more_hashes() {
    for (language, line) in [
        (
            Language::English,
            "100% of Armour also applies to Lightning Damage",
        ),
        (
            Language::French,
            "100% de l'Armure s'applique également aux Dégâts de Foudre",
        ),
    ] {
        let found = stat(language, &explicit(&[line]));

        assert_eq!(
            searched_ids(&found),
            ["explicit.stat_2134207902"],
            "{language:?}"
        );
    }
}

#[test]
fn beyond_six_numbers_only_the_string_with_every_hash_is_looked_up() {
    let text = "1 2 3 4 5 6 7";
    let numbers = numbers(text);

    let strings: Vec<String> = templates(text, &numbers)
        .map(|template| template.string)
        .collect();

    assert_eq!(strings, ["# # # # # # #"]);
    assert_eq!(templates("1 2", &super::numbers("1 2")).count(), 4);
}

#[test]
fn a_string_without_number_gives_its_value() {
    let found = stat(Language::English, &explicit(&["Blind Enemies on Hit"]));

    assert_eq!(found.values, Vec::<f64>::new());
    assert_eq!(found.matcher_value, Some(100.0));
}

#[test]
fn an_option_stat_gives_its_option() {
    let found = stat(
        Language::English,
        &explicit(&["+3 to Level of all Spark Skills"]),
    );

    assert!(found.stat.option);
    assert_eq!(found.values, [3.0]);
    assert_eq!(found.matcher_value, Some(154.0));
}

#[test]
fn a_stat_on_several_lines_takes_them_together() {
    let modifier = explicit(&[
        "+30 to maximum Life",
        "Spells fire 2 additional Projectiles",
        "Spells fire Projectiles in a circle",
    ]);

    let matches = modifier_stats(Language::English, &modifier, None);

    let lines: Vec<_> = matches.iter().map(|found| found.lines.clone()).collect();
    assert_eq!(lines, [0..1, 1..3]);
    let projectiles = matches[1].stat.as_ref().unwrap();
    assert!(projectiles.stat.reference.contains("in a circle"));
    assert_eq!(projectiles.values, [2.0]);
}

#[test]
fn a_line_found_nowhere_has_no_stat() {
    let matches = modifier_stats(
        Language::English,
        &explicit(&["Grants a strange power", "+30 to maximum Life"]),
        None,
    );

    assert_eq!(matches[0].stat, None);
    assert!(matches[1].stat.is_some());
}

#[test]
fn the_group_of_the_line_picks_its_trade_id() {
    let fractured = modifier(
        ModifierKind::Explicit(None),
        Some(ModifierOrigin::Fractured),
        &["+42 to maximum Life"],
    );
    let found = stat(Language::English, &fractured);
    assert_eq!(
        searched_ids(&found),
        ["explicit.stat_3299347043"],
        "a fractured line is searched by its explicit id: it finds the plain lines too"
    );
    let desecrated = modifier(
        ModifierKind::Explicit(Some(Affix::Suffix)),
        Some(ModifierOrigin::Desecrated),
        &["+22% to Chaos Resistance"],
    );
    assert_eq!(TradeGroup::of(&desecrated), TradeGroup::Explicit);
    let crafted = modifier(
        ModifierKind::Explicit(Some(Affix::Prefix)),
        Some(ModifierOrigin::Crafted),
        &["+42 to maximum Life"],
    );
    assert_eq!(TradeGroup::of(&crafted), TradeGroup::Crafted);

    let rune = modifier(ModifierKind::Rune, None, &["+12% to Fire Resistance"]);
    assert_eq!(TradeGroup::of(&rune), TradeGroup::Rune);
    assert_eq!(
        searched_ids(&stat(Language::English, &rune)),
        ["rune.stat_3372524247"]
    );
    let corruption = modifier(ModifierKind::Corruption, None, &[]);
    assert_eq!(TradeGroup::of(&corruption), TradeGroup::Enchant);
}

#[test]
fn a_local_and_a_global_stat_keep_both_ids() {
    let found = stat(Language::English, &explicit(&["+120 to Accuracy Rating"]));

    assert_eq!(
        searched_ids(&found),
        ["explicit.stat_691932474", "explicit.stat_803737631"]
    );
    assert_eq!(
        unlisted_ids(&found),
        [""; 0],
        "none told before the trade site gave its stats"
    );
}

/// The game data older than the game: on 2026-12-14, three of their stats were on the trade
/// site under another id, their text unchanged (`#% increased Culling Strike Threshold`,
/// `explicit.stat_3563080185` then `explicit.stat_2830644599`), and a search with the old id
/// was refused whole (`docs/game-data.md`, Checks on the copied items). Tried here on the
/// maximum Life, which game data generated later still hold under its id.
#[test]
fn a_stat_the_trade_site_renumbered_is_found_under_its_new_id() {
    let trade = english_trade_stats(&[("explicit.stat_1000000009", "# to maximum Life")]);

    let found = stat_with(
        Language::English,
        &explicit(&["+42 to maximum Life"]),
        Some(&trade),
    );

    assert_eq!(found.source, StatSource::TradeSite);
    assert_eq!(searched_ids(&found), ["explicit.stat_1000000009"]);
    assert_eq!(unlisted_ids(&found), [""; 0]);
    assert_eq!(found.values, [42.0]);
}

#[test]
fn a_stat_whose_id_the_trade_site_doesnt_list_isnt_searched() {
    // The maximum Mana is listed as a rune only, and the maximum Life as an explicit too.
    let trade = english_trade_stats(&[
        ("explicit.stat_3299347043", "# to maximum Life"),
        ("rune.stat_1050105434", "# to maximum Mana"),
    ]);
    let found = |line: &str| stat_with(Language::English, &explicit(&[line]), Some(&trade));

    let mana = found("+42 to maximum Mana");
    assert_eq!(mana.source, StatSource::GameData);
    assert_eq!(mana.stat.id.as_deref(), Some("base_maximum_mana"));
    assert_eq!(searched_ids(&mana), [""; 0]);
    assert!(!mana.has_trade_id());
    assert_eq!(unlisted_ids(&mana), ["explicit.stat_1050105434"]);

    let life = found("+42 to maximum Life");
    assert_eq!(life.source, StatSource::GameData);
    assert_eq!(searched_ids(&life), ["explicit.stat_3299347043"]);
    assert_eq!(unlisted_ids(&life), [""; 0]);
}

#[test]
fn a_stat_of_two_ids_keeps_the_one_the_trade_site_lists() {
    let trade = english_trade_stats(&[("explicit.stat_803737631", "# to Accuracy Rating")]);

    let found = stat_with(
        Language::English,
        &explicit(&["+120 to Accuracy Rating"]),
        Some(&trade),
    );

    assert_eq!(found.source, StatSource::GameData);
    assert_eq!(searched_ids(&found), ["explicit.stat_803737631"]);
    assert_eq!(unlisted_ids(&found), ["explicit.stat_691932474"]);
}

/// The unique gloves whose rarity is written on two lines, their first line being the ordinary
/// rarity too, which the trade site lists here.
#[test]
fn a_stat_on_several_lines_whose_id_isnt_listed_keeps_its_lines() {
    let trade = english_trade_stats(&[(
        "explicit.stat_3917489142",
        "#% increased Rarity of Items found",
    )]);
    let gloves = explicit(&[
        "25% increased Rarity of Items found",
        "Your other Modifiers to Rarity of Items found do not apply",
    ]);

    let matches = modifier_stats(Language::English, &gloves, Some(&trade));

    let [found] = matches.as_slice() else {
        panic!("{matches:?}");
    };
    assert_eq!(found.lines, 0..2);
    let stat = found.stat.as_ref().unwrap();
    assert_eq!(
        stat.stat.id.as_deref(),
        Some("unique_gloves_item_rarity_only_+%")
    );
    assert_eq!(searched_ids(stat), [""; 0]);
    assert_eq!(
        unlisted_ids(stat),
        ["explicit.stat_1602191394", "explicit.stat_2261942307"]
    );
}

/// The two lines of the rarity of the unique gloves, an explicit stat, read as a rune: their
/// stat isn't of that group, and the first line alone is the ordinary rarity, which is.
#[test]
fn a_run_of_lines_outside_the_group_gives_way_to_a_shorter_one_of_the_group() {
    let rune = modifier(
        ModifierKind::Rune,
        None,
        &[
            "25% increased Rarity of Items found",
            "Your other Modifiers to Rarity of Items found do not apply",
        ],
    );

    let matches = modifier_stats(Language::English, &rune, None);

    let [first, second] = matches.as_slice() else {
        panic!("{matches:?}");
    };
    assert_eq!(first.lines, 0..1);
    let stat = first.stat.as_ref().unwrap();
    assert_eq!(stat.stat.id.as_deref(), Some("base_item_found_rarity_+%"));
    assert_eq!(searched_ids(stat), ["rune.stat_3917489142"]);
    assert_eq!((second.lines.clone(), &second.stat), (1..2, &None));
}

/// `Vaal Pact`, a keystone two stats of the game data write the same: the first of the file,
/// whose ids aren't listed here, and the stat of its own id, which is.
#[test]
fn a_stat_whose_id_isnt_listed_gives_way_to_a_stat_of_the_game_data_written_the_same() {
    let vaal_pact = explicit(&["Vaal Pact"]);
    let trade = english_trade_stats(&[("explicit.stat_2257118425", "Vaal Pact")]);

    let alone = stat(Language::English, &vaal_pact);
    let found = stat_with(Language::English, &vaal_pact, Some(&trade));

    assert_ne!(alone.stat.id, found.stat.id);
    assert_eq!(found.source, StatSource::GameData);
    assert_eq!(found.stat.id.as_deref(), Some("keystone_vaal_pact"));
    assert_eq!(searched_ids(&found), ["explicit.stat_2257118425"]);
}

#[test]
fn the_first_of_the_highest_rank_is_taken_and_the_best_rank_ends_the_search() {
    let rank = |&(rank, _): &(u8, char)| rank;

    let none_of_the_best = [(1, 'a'), (2, 'b'), (2, 'c'), (1, 'd')];
    assert_eq!(
        first_of_best_rank(none_of_the_best.into_iter(), rank, &3),
        Some((2, 'b'))
    );

    let mut read = 0;
    let one_of_the_best = [(1, 'a'), (3, 'b'), (2, 'c')];
    let items = one_of_the_best.into_iter().inspect(|_| read += 1);
    assert_eq!(first_of_best_rank(items, rank, &3), Some((3, 'b')));
    assert_eq!(read, 2, "the items after the best one aren't read");

    assert_eq!(first_of_best_rank([].into_iter(), rank, &3), None);
}

/// `100% of Armour also applies to Lightning Damage`, an explicit stat that writes its number,
/// and the stat of a rune written the same with `#`, looked up first.
#[test]
fn a_stat_whose_id_isnt_listed_is_preferred_to_a_stat_of_another_group() {
    let trade = english_trade_stats(&[(
        "rune.stat_2200571612",
        "#% of Armour also applies to Lightning Damage",
    )]);

    let found = stat_with(
        Language::English,
        &explicit(&["100% of Armour also applies to Lightning Damage"]),
        Some(&trade),
    );

    assert_eq!(
        found.stat.id.as_deref(),
        Some("base_armour_applies_to_lightning_damage")
    );
    assert_eq!(searched_ids(&found), [""; 0]);
    assert_eq!(unlisted_ids(&found), ["explicit.stat_2134207902"]);
}

/// The trade site writes one side of a stat: the `reduced` side of a stat it renumbered has no
/// template there, and can't be searched. Tried on the Cast Speed, as the maximum Life above.
#[test]
fn the_reduced_side_of_a_stat_the_trade_site_renumbered_isnt_searched() {
    let trade = english_trade_stats(&[("explicit.stat_1000000009", "#% increased Cast Speed")]);
    let found = |line: &str| stat_with(Language::English, &explicit(&[line]), Some(&trade));

    let increased = found("10% increased Cast Speed");
    assert_eq!(increased.source, StatSource::TradeSite);
    assert_eq!(searched_ids(&increased), ["explicit.stat_1000000009"]);

    let reduced = found("10% reduced Cast Speed");
    assert_eq!(reduced.source, StatSource::GameData);
    assert_eq!(searched_ids(&reduced), [""; 0]);
    assert_eq!(unlisted_ids(&reduced), ["explicit.stat_2891184298"]);
}

/// The tribute of a timeless jewel, whose id the game data write with its option
/// (`explicit.stat_3418580811|24`), as its template of the trade site (read on 2026-12-14, with
/// that of Kulemak, another option of the same number).
#[test]
fn an_id_the_game_data_write_with_its_option_is_listed_with_it() {
    let tribute = |name: &str| {
        format!(
            "Glorifying the defilement of # souls in tribute to {name}\n\
             Passives in radius are Conquered by the Abyssals\n\
             Desecration makes this item unstable"
        )
    };
    let lines = [
        "Glorifying the defilement of 5000 souls in tribute to Amanamu",
        "Passives in radius are Conquered by the Abyssals",
        "Desecration makes this item unstable",
    ];
    let searched = |id, name| {
        let trade = english_trade_stats(&[(id, &tribute(name))]);
        let found = stat_with(Language::English, &explicit(&lines), Some(&trade));
        assert_eq!(found.source, StatSource::GameData);
        found.trade_ids().map(str::to_owned).collect::<Vec<_>>()
    };

    assert_eq!(
        searched("explicit.stat_3418580811|24", "Amanamu"),
        ["explicit.stat_3418580811|24"]
    );
    assert_eq!(
        searched("explicit.stat_3418580811|25", "Kulemak"),
        [""; 0],
        "another option of its number"
    );
}

/// An option stat, whose id the game data write without its option, told by the line: listed
/// once the trade site lists one of its options, whichever the line has. On 2026-12-14, the
/// trade site listed 3,554 of the 3,844 options the game data hold for the ids it lists, at the
/// start of a league, and what it answers to an option it doesn't list isn't measured.
#[test]
fn an_option_stat_is_listed_by_any_of_its_options() {
    let trade = english_trade_stats(&[("enchant.stat_2954116742|57190", "Allocates Doomsayer")]);
    let allocation = modifier(ModifierKind::Enchant, None, &["Allocates High Alert"]);

    let found = stat_with(Language::English, &allocation, Some(&trade));

    assert_eq!(found.source, StatSource::GameData);
    assert_eq!(found.matcher_value, Some(30456.0));
    assert_eq!(searched_ids(&found), ["enchant.stat_2954116742"]);
}

/// The English stats of Exiled Exchange 2 hold the rarity of the items found with that of
/// a map (`explicit.stat_2306002879`, "#% increased Rarity of Items found in Map" on the
/// trade site, checked on 2026-10-28), the French ones apart: an equipment searches its line
/// with both ids in English (either of them), one in French, and finds the same offers,
/// since no equipment rolls the rarity of a map.
#[test]
fn the_rarity_of_the_items_found_has_the_id_of_a_map_too_in_english() {
    let ids = |language, line| searched_ids(&stat(language, &explicit(&[line])));

    assert_eq!(
        ids(Language::English, "16% increased Rarity of Items found"),
        ["explicit.stat_3917489142", "explicit.stat_2306002879"]
    );
    assert_eq!(
        ids(
            Language::French,
            "16% d'Augmentation de la Rareté des Objets cédés"
        ),
        ["explicit.stat_3917489142"]
    );
    assert_eq!(
        ids(
            Language::French,
            "30% d'Augmentation de la Rareté des Objets trouvés dans la Carte"
        ),
        ["explicit.stat_2306002879"]
    );
}

#[test]
fn a_line_the_game_data_doesnt_know_is_found_on_the_trade_site() {
    let trade = trade_stats();
    let line = "Sacrifice up to 10 Chaos Orbs to receive double on Trial completion";

    let without = modifier_stats(Language::English, &explicit(&[line]), None);
    assert_eq!(without[0].stat, None, "not in the game data");

    let found = stat_with(Language::English, &explicit(&[line]), Some(&trade));
    assert_eq!(found.source, StatSource::TradeSite);
    assert_eq!(searched_ids(&found), ["explicit.stat_3076483222"]);
    assert_eq!(found.values, Vec::<f64>::new());
    assert_eq!(found.matcher_value, Some(49977.0), "its option");
}

#[test]
fn a_line_without_id_in_its_group_takes_the_one_of_the_trade_site() {
    let trade = trade_stats();
    let rune = modifier(
        ModifierKind::Rune,
        None,
        &["+2 to Level of all Mark Skills"],
    );

    let known = stat(Language::English, &rune);
    assert_eq!(known.source, StatSource::GameData);
    assert_eq!(searched_ids(&known), [""; 0]);

    let found = stat_with(Language::English, &rune, Some(&trade));
    assert_eq!(found.source, StatSource::TradeSite);
    assert_eq!(searched_ids(&found), ["rune.stat_1992191903"]);
    assert_eq!(found.values, [2.0]);
}

#[test]
fn a_line_without_id_in_its_group_in_both_keeps_the_stat_of_the_game_data() {
    let trade = trade_stats();
    // The trade site has the Mark skills as a rune only.
    let implicit = modifier(
        ModifierKind::Implicit,
        None,
        &["+2 to Level of all Mark Skills"],
    );

    let found = stat_with(Language::English, &implicit, Some(&trade));

    assert_eq!(found.source, StatSource::GameData);
    assert_eq!(searched_ids(&found), [""; 0]);
}

#[test]
fn a_french_line_of_the_game_data_keeps_its_english_string() {
    let trade = trade_stats();

    assert_eq!(
        english_string(
            Language::French,
            "10% de Réduction de l'Armure",
            TradeGroup::Explicit,
            Some(&trade)
        ),
        Some("#% reduced Armour")
    );
}

#[test]
fn a_line_of_the_game_data_is_taken_from_it_first() {
    let trade = trade_stats();

    let found = stat_with(
        Language::English,
        &explicit(&["+42 to maximum Life"]),
        Some(&trade),
    );

    assert_eq!(found.source, StatSource::GameData);
    assert_eq!(found.stat.id.as_deref(), Some("base_maximum_life"));
}

#[test]
fn a_stat_of_the_trade_site_on_several_lines_takes_them_together() {
    let trade = trade_stats();
    let modifier = explicit(&["+30 to maximum Life", "Gain 3 Patches", "while it Patches"]);

    let matches = modifier_stats(Language::English, &modifier, Some(&trade));

    let lines: Vec<_> = matches.iter().map(|found| found.lines.clone()).collect();
    assert_eq!(lines, [0..1, 1..3]);
    let patches = matches[1].stat.as_ref().unwrap();
    assert_eq!(patches.source, StatSource::TradeSite);
    assert_eq!(patches.values, [3.0]);
}

#[test]
fn a_french_line_of_the_trade_site_has_the_english_template_of_its_id() {
    let trade = trade_stats();
    let english = |text| english_string(Language::French, text, TradeGroup::Explicit, Some(&trade));

    assert_eq!(
        english("12% de Réduction des Dégâts par patch"),
        Some("#% reduced Damage per Patch")
    );
    assert_eq!(
        english("12% de Réduction de quelque chose"),
        Some("#% de Réduction de quelque chose"),
        "no English template: its own"
    );
    assert_eq!(
        english_string(
            Language::French,
            "12% de Réduction des Dégâts par patch",
            TradeGroup::Explicit,
            None
        ),
        None
    );
}

/// The parser reads the numbers of a line into its rolls (`StatLine::parse`), and
/// [`numbers`] reads them again in its text for the strings and the values the stats
/// count: the ranges of a tier are put on the rolls by their place, so both must find
/// the same numbers in the same order. Both take a point into a number only between two
/// digits: the parser used to take the point that ends a sentence too, and read no
/// value in `de 2.5.`, which a French string of the stats can write.
#[test]
fn the_parser_and_the_strings_read_the_same_numbers() {
    // The lines of an offer are read the same, by `line_template`.
    let same = |line: &str| {
        let parsed = StatLine::parse(line);
        let rolls: Vec<f64> = parsed.rolls.iter().map(|roll| roll.value).collect();
        let read: Vec<f64> = numbers(&parsed.text).iter().map(Number::value).collect();
        assert_eq!(read, rolls, "{line}");
    };
    let mut lines = 0;
    for (_, text) in test_items::ALL {
        let item = Item::parse(&CopiedItem::from_text(text).unwrap()).unwrap();
        for line in item.modifiers().iter().flat_map(|modifier| &modifier.lines) {
            let rolls: Vec<f64> = line.rolls.iter().map(|roll| roll.value).collect();
            let read: Vec<f64> = numbers(&line.text).iter().map(Number::value).collect();
            assert_eq!(read, rolls, "{}", line.text);
            lines += 1;
        }
    }
    assert!(lines >= 330, "{lines} lines");
    // Every string of the stats, a number in place of each `#`: a whole one, a decimal
    // one, and one the advanced copy writes with its range.
    let mut strings = 0;
    for language in [Language::English, Language::French] {
        for stat in Stats::of(language).all() {
            for matcher in &stat.matchers {
                for number in ["7", "2.5", "7(5-10)", "2.5(1.5-3.5)"] {
                    matcher.string.replace('#', number).lines().for_each(same);
                }
                strings += 1;
            }
        }
    }
    assert!(strings >= 9_000, "{strings} strings");
}

/// The lines the game data don't know yet. The first since step 22: the French data of Exiled
/// Exchange 2 write the notable with its English name, `Attribue Paragon`. The eleven others
/// came with Path of Exile 2 1.0, after the data were generated (`fr-1-0-*` and
/// `en-owner-1-0-*`, 1.0b1; to generate again, 1.0d): four implicits of its bases, two of which
/// the French client writes in English; the two lines of the implicit of a trap; two stats
/// written again, the regeneration of the mana, on two modifiers (`du Taux` before), and the
/// charge of a charm (`a Charge` before); and a stat of a unique, written on two lines. In the
/// application, the templates of the trade site find these eleven but the delay of the trap
/// (`docs/game-data.md`, The copies of Path of Exile 2 1.0).
const UNKNOWN_LINES: [&str; 12] = [
    "Attribue Parangon",
    "Coup de grâce contre les Ennemis Uniques",
    "+1 à la Limite de Totems Baliste",
    "50% increased Broken Stance Magnitude",
    "Gain 1 Reckoning when Hit by an Enemy",
    "Le délai de Réarmement des Pièges est de 4 secondes",
    "Les Pièges ont 100% de Chances cumulatives de se Réarmer",
    "20% d'Augmentation de Taux de Régénération de Mana",
    "10% d'Augmentation de Taux de Régénération de Mana",
    "29% Chance to gain a charge when you kill an enemy",
    "Ignites you inflict deal Damage 10% faster per Ignite you",
    "have inflicted Recently, up to a maximum of 200%",
];

/// Every modifier line of the copied items (`src/item/test-items/`) finds its stat, and an
/// id in its group, but the [`UNKNOWN_LINES`], none of which does.
#[test]
fn every_line_of_the_copied_items_finds_its_stat() {
    let mut missing = Vec::new();
    let mut unknown = Vec::new();
    let mut found = 0;
    for (name, text) in test_items::ALL {
        let item = Item::parse(&CopiedItem::from_text(text).unwrap()).unwrap();
        for modifier in item.modifiers() {
            let group = TradeGroup::of(modifier);
            for line in modifier_stats(item.language(), modifier, None) {
                let texts: Vec<&str> = modifier.lines[line.lines.clone()]
                    .iter()
                    .map(|line| line.text.as_str())
                    .collect();
                match line.stat {
                    Some(stat) if stat.has_trade_id() => found += 1,
                    Some(_) => missing.push(format!("{name}: no {group:?} id: {texts:?}")),
                    None if texts.iter().all(|text| UNKNOWN_LINES.contains(text)) => {
                        unknown.extend(
                            UNKNOWN_LINES
                                .into_iter()
                                .filter(|line| texts.contains(line)),
                        );
                    }
                    None => missing.push(format!("{name}: {texts:?}")),
                }
            }
        }
    }

    assert!(missing.is_empty(), "{missing:#?}");
    // A line the data know again leaves the list.
    let known_again: Vec<&str> = UNKNOWN_LINES
        .into_iter()
        .filter(|line| !unknown.contains(line))
        .collect();
    assert_eq!(known_again, [""; 0]);
    assert!(found >= 360, "{found} lines");
}
