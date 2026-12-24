//! The lookup of a copied modifier on tables written by hand: what it does whatever the patch
//! of the game.

use super::*;
use crate::game_data::bases::BaseSpawn;
use crate::game_data::lines::modifier_stats;
use crate::game_data::modifiers::fixtures::{
    LIFE, copied, copied_line_without_number, copied_lines, equipment, marked, modifier, range,
    read_tables, table_json,
};
use crate::game_data::modifiers::tables::read;
use crate::item::{Currency, ModifierOrigin};
use crate::language::Language;

/// The tiers [`find`] finds, without the type of the modifiers that hold the copied one.
fn find_tiers(
    tables: &ItemTables<'_>,
    affix: TableAffix,
    copied: &Copied<'_>,
    tie: Tie,
) -> Option<ModifierTiers> {
    find(tables, affix, copied, tie).map(|found| found.tiers)
}

/// `tables` as an item of any level sees them on `base`.
fn any_level<'a>(tables: &'a [Table], base: &'a BaseSpawn) -> ItemTables<'a> {
    ItemTables {
        all: tables,
        base,
        item_level: None,
    }
}

#[test]
fn the_value_of_a_line_without_number_is_the_one_its_string_gives() {
    const BOLT: &str = "Loads an additional bolt";
    let tables = read(concat!(
        r#"{"type": "Bolts", "affix": "suffix", "lines": [{"template": "Loads an additional bolt"}], "#,
        r#""spawn": [["weapon", 1]], "tiers": [{"level": 1, "ranges": [[[1, 1]]]}, {"level": 50, "ranges": [[[2, 3]]]}]}"#
    ));
    let number = |copied| {
        find_tiers(
            &any_level(&tables, &equipment(&["weapon"])),
            TableAffix::Suffix,
            &copied,
            Tie::Best,
        )
        .and_then(|tiers| Some(tiers.tier()?.number))
    };

    // `Loads an additional bolt` gives the 1 of the stat, which its tier shows as it is.
    let one_bolt = copied_lines(vec![copied_line_without_number(BOLT, 1.0)]);
    assert_eq!(number(one_bolt), Some(2));
    assert_eq!(number(copied(&[(BOLT, 2.0)])), Some(1));
}

#[test]
fn of_two_tiers_as_good_the_one_the_advanced_copy_wrote_is_taken() {
    // A desecrated table of one tier first, then an ordinary one whose T3 has the same range.
    let tables = read(concat!(
        r##"{"type": "Lord", "affix": "prefix", "domain": "desecrated", "lines": [{"template": "# to maximum Life"}], "##,
        r#""spawn": [["helmet", 1]], "tiers": [{"level": 65, "ranges": [[[10, 20]]]}]}"#,
        "\n",
        r##"{"type": "Life", "affix": "prefix", "lines": [{"template": "# to maximum Life"}], "##,
        r#""spawn": [["helmet", 1]], "tiers": [{"level": 1, "ranges": [[[10, 20]]]}, {"level": 30, "ranges": [[[21, 30]]]}, {"level": 60, "ranges": [[[31, 40]]]}]}"#
    ));
    let copied = |tier: Option<u32>| Copied {
        ranges: Some(vec![range(10.0, 20.0)]),
        tier: tier.map_or(CopiedTier::Unknown, CopiedTier::Written),
        // A desecrated line: an ordinary modifier, or a lord's.
        origin: Some(ModifierOrigin::Desecrated),
        ..copied(&[("# to maximum Life", 15.0)])
    };
    let found = |tier| {
        find_tiers(
            &any_level(&tables, &equipment(&["helmet"])),
            TableAffix::Prefix,
            &copied(tier),
            Tie::Best,
        )
        .and_then(|tiers| Some((tiers.single(), tiers.tier()?.number)))
    };

    // A T3 isn't hidden by the modifier of one tier before it.
    assert_eq!(found(Some(3)), Some((false, 3)));
    assert_eq!(found(Some(1)), Some((true, 1)));
    // Without the number, the first of the file.
    assert_eq!(found(None), Some((true, 1)));
}

#[test]
fn the_number_the_advanced_copy_wrote_comes_before_the_best_tier_of_a_modifier() {
    // A life of 7 is within both tiers of one modifier: `1–10`, the T2, and `5–15`, the T1.
    let tables = read_tables(&[table_json(
        "Life",
        "prefix",
        &[LIFE],
        &[(1, &[(1, 10)]), (50, &[(5, 15)])],
    )]);
    let number = |tier| {
        let copied = Copied {
            tier,
            ..copied(&[(LIFE, 7.0)])
        };
        let helmet = equipment(&["helmet"]);
        let tables = any_level(&tables, &helmet);
        find_tiers(&tables, TableAffix::Prefix, &copied, Tie::Best)
            .and_then(|tiers| Some(tiers.tier()?.number))
    };

    assert_eq!(number(CopiedTier::Written(2)), Some(2));
    assert_eq!(number(CopiedTier::Unknown), Some(1));
}

#[test]
fn a_tier_that_holds_the_values_is_taken_before_one_that_rounds_them() {
    // A table of the life of a helmet, of one tier.
    let life = |modifier_type: &str, level: u32, (min, max): (f64, f64)| {
        format!(
            r#"{{"type": "{modifier_type}", "affix": "prefix", "lines": [{{"template": "{LIFE}"}}], "spawn": [["helmet", 1]], "tiers": [{{"level": {level}, "ranges": [[[{min}, {max}]]]}}]}}"#
        )
    };
    // A life of 20 is within `10–20` and, give or take the rounding of the game, in
    // `20.05–30`; a life of 20.05, the other way round.
    let (low, high) = ((10.0, 20.0), (20.05, 30.0));
    // The range of the tier found for a life of `value` among `tables`.
    let found = |tables: &[String], value: f64, tier: CopiedTier, tie: Tie| {
        let tables = read_tables(tables);
        let copied = Copied {
            tier,
            ..copied(&[(LIFE, value)])
        };
        let helmet = equipment(&["helmet"]);
        let tables = any_level(&tables, &helmet);
        find_tiers(&tables, TableAffix::Prefix, &copied, tie)
            .and_then(|tiers| tiers.tier()?.ranges.first().copied())
    };
    let held_by = |(min, max)| Some(range(min, max));

    // Two tiers of one modifier, `20.05–30` its T1 and `10–20` its T2: the one that holds
    // the value, though the tie would take the other one.
    let one_modifier = [life("Life", 1, low), life("Life", 50, high)];
    assert_eq!(
        found(&one_modifier, 20.0, CopiedTier::Unknown, Tie::Best),
        held_by(low)
    );
    assert_eq!(
        found(&one_modifier, 20.05, CopiedTier::Unknown, Tie::Worst),
        held_by(high)
    );
    // And though the advanced copy wrote the number of the other one.
    assert_eq!(
        found(&one_modifier, 20.0, CopiedTier::Written(1), Tie::Best),
        held_by(low)
    );
    // Two modifiers: the one that holds the value, though the other one comes first in the
    // file.
    let two_modifiers = [life("OtherLife", 1, high), life("Life", 1, low)];
    for tie in [Tie::Best, Tie::Worst] {
        assert_eq!(
            found(&two_modifiers, 20.0, CopiedTier::Unknown, tie),
            held_by(low)
        );
    }
}

#[test]
fn a_header_written_without_tier_takes_a_modifier_whose_tier_the_game_doesnt_write() {
    // An ordinary life first, then the life of an essence over the same range.
    let tables = read(concat!(
        r##"{"type": "Life", "affix": "prefix", "lines": [{"template": "# to maximum Life"}], "##,
        r#""spawn": [["helmet", 1]], "tiers": [{"level": 1, "ranges": [[[10, 20]]]}]}"#,
        "\n",
        r##"{"type": "Life", "affix": "prefix", "source": "essence", "lines": [{"template": "# to maximum Life"}], "##,
        r#""spawn": [["helmet", 1]], "tiers": [{"level": 1, "ranges": [[[10, 20]]]}]}"#
    ));
    // Whether the game writes the modifier found without tier, and its currency.
    let found = |tier| {
        let copied = Copied {
            ranges: Some(vec![range(10.0, 20.0)]),
            tier,
            ..copied(&[(LIFE, 15.0)])
        };
        let helmet = equipment(&["helmet"]);
        let tables = any_level(&tables, &helmet);
        find_tiers(&tables, TableAffix::Prefix, &copied, Tie::Best)
            .map(|tiers| (tiers.tier_unwritten, tiers.currency))
    };

    assert_eq!(
        found(CopiedTier::Unwritten),
        Some((true, Some(Currency::Essence)))
    );
    // A tier written, or no header: the ordinary one, the first of the file; the essence
    // holds it as well, so no currency is named.
    assert_eq!(found(CopiedTier::Written(1)), Some((false, None)));
    assert_eq!(found(CopiedTier::Unknown), Some((false, None)));
}

#[test]
fn two_tables_with_the_same_lines_in_another_order_are_two_modifiers() {
    let table = |modifier_type: &str, lines: [&str; 2], level: u32| {
        format!(
            r#"{{"type": "{modifier_type}", "affix": "prefix", "lines": [{{"template": "{}"}}, {{"template": "{}"}}], "spawn": [["weapon", 1]], "tiers": [{{"level": {level}, "ranges": [[[1, 5]], [[10, 20]]]}}]}}"#,
            lines[0], lines[1]
        )
    };
    let tables = read(
        &[
            table("Hybrid", ["A #", "B #"], 1),
            table("Hybrid", ["B #", "A #"], 50),
        ]
        .join("\n"),
    );
    let copied = copied(&[("B #", 15.0), ("A #", 3.0)]);

    let tiers = find_tiers(
        &any_level(&tables, &equipment(&["weapon"])),
        TableAffix::Prefix,
        &copied,
        Tie::Best,
    )
    .expect("its tiers");

    // The first table holds the copied values, its lines put in the copied order; the
    // second, its own lines in the copied order, holds neither 15 in 1–5 nor 3 in 10–20.
    assert_eq!(tiers.tiers.len(), 1);
    assert_eq!(tiers.tiers.first().map(|tier| tier.level), Some(1));
    assert_eq!(
        tiers.tier().map(|tier| tier.ranges.clone()),
        Some(vec![range(10.0, 20.0), range(1.0, 5.0)])
    );
}

#[test]
fn a_value_in_several_tiers_takes_the_worst_without_the_ranges_of_the_copy() {
    let tables = read(concat!(
        r##"{"type": "Life", "affix": "prefix", "lines": [{"template": "# to maximum Life"}], "##,
        r#""spawn": [["helmet", 1]], "tiers": [{"level": 1, "ranges": [[[1, 10]]]}, {"level": 50, "ranges": [[[5, 15]]]}]}"#
    ));
    let copied = copied(&[("# to maximum Life", 7.0)]);
    let number = |tie| {
        find_tiers(
            &any_level(&tables, &equipment(&["helmet"])),
            TableAffix::Prefix,
            &copied,
            tie,
        )
        .and_then(|tiers| Some(tiers.tier()?.number))
    };

    assert_eq!(number(Tie::Best), Some(1));
    assert_eq!(number(Tie::Worst), Some(2));
}

#[test]
fn only_the_worst_tie_is_bound_by_the_level_of_the_item() {
    // The T1 `5–15` needs the item level 50.
    let tables = read(concat!(
        r##"{"type": "Life", "affix": "prefix", "lines": [{"template": "# to maximum Life"}], "##,
        r#""spawn": [["helmet", 1]], "tiers": [{"level": 1, "ranges": [[[1, 10]]]}, {"level": 50, "ranges": [[[5, 15]]]}]}"#
    ));
    let unmarked = copied(&[("# to maximum Life", 12.0)]);
    // The number of the tier found, then the number and the level of every tier.
    let found_for = |copied: &Copied<'_>, tie, item_level| {
        let tables = ItemTables {
            all: &tables,
            base: &equipment(&["helmet"]),
            item_level,
        };
        let tiers = find_tiers(&tables, TableAffix::Prefix, copied, tie)?;
        let all: Vec<(u32, u32)> = tiers
            .tiers
            .iter()
            .map(|tier| (tier.number, tier.level))
            .collect();
        Some((tiers.tier()?.number, all))
    };
    let found = |tie, item_level| found_for(&unmarked, tie, item_level);
    // Every tier of the base, those above the level of the item too: the bar of the rolls
    // shows them all.
    let first_of_two = Some((1, vec![(1, 50), (2, 1)]));

    // The advanced copy wrote the tier: found whatever the level of the item.
    assert_eq!(found(Tie::Best, Some(10)), first_of_two);
    // From its values alone, a tier the item can't roll isn't one of its own, whatever the
    // game marks the line.
    assert_eq!(found(Tie::Worst, Some(10)), None);
    assert_eq!(found(Tie::Worst, Some(50)), first_of_two);
    assert_eq!(found(Tie::Worst, None), first_of_two);
    let crafted = marked(ModifierOrigin::Crafted, "# to maximum Life", 12.0);
    assert_eq!(found_for(&crafted, Tie::Worst, Some(10)), None);
    // Unless the lookup is one of any level: the worst tier still, of the two that hold 8.
    assert_eq!(found(Tie::WorstOfAnyLevel, Some(10)), first_of_two);
    let in_both = copied(&[("# to maximum Life", 8.0)]);
    assert_eq!(
        found_for(&in_both, Tie::WorstOfAnyLevel, Some(10)),
        Some((2, vec![(1, 50), (2, 1)]))
    );
    assert_eq!(
        found_for(&in_both, Tie::Best, Some(10)),
        Some((1, vec![(1, 50), (2, 1)]))
    );
}

#[test]
fn a_line_an_essence_and_an_alloy_hold_as_well_names_no_currency() {
    let table = |source: &str| {
        format!(
            r##"{{"type": "Speed{source}", "affix": "suffix", "lines": [{{"template": "#% increased Attack Speed"}}], "spawn": [["bow", 1]], "source": "{source}", "tiers": [{{"level": 1, "ranges": [[[5, 10]]]}}]}}"##
        )
    };
    let essence = read(&table("essence"));
    let both = read(&format!("{}\n{}", table("essence"), table("alloy")));
    // Crafted, as the game writes the modifier of an alloy.
    let suffix = Modifier {
        origin: Some(ModifierOrigin::Crafted),
        ..modifier(Some(Affix::Suffix), &["8% increased Attack Speed"])
    };
    let matches = modifier_stats(Language::English, &suffix, None);
    let copied = Copied::of(&suffix, &matches).expect("copied");
    let currency = |tables: &[Table]| {
        find_tiers(
            &any_level(tables, &equipment(&["bow"])),
            TableAffix::Suffix,
            &copied,
            Tie::Best,
        )
        .map(|tiers| tiers.currency)
    };

    assert_eq!(currency(&essence), Some(Some(Currency::Essence)));
    assert_eq!(currency(&both), Some(None));
}

/// The line of the file of the table of the life of `lord`, a lord of the Abyss, on the
/// helmets: one tier, from `min` to `max`.
fn lord_life(lord: &str, (min, max): (f64, f64)) -> String {
    format!(
        r#"{{"type": "Life{lord}", "affix": "prefix", "domain": "desecrated", "lines": [{{"template": "{LIFE}"}}], "spawn": [["helmet", 1]], "lord": "{lord}", "tiers": [{{"level": 65, "ranges": [[[{min}, {max}]]]}}]}}"#
    )
}

/// The lord named for a desecrated life of `value` on a helmet, which a modifier of `tables`
/// holds.
fn lord_named(tables: &[String], value: f64) -> Option<Lord> {
    let tables = read_tables(tables);
    let found = find_tiers(
        &any_level(&tables, &equipment(&["helmet"])),
        TableAffix::Prefix,
        &marked(ModifierOrigin::Desecrated, LIFE, value),
        Tie::Best,
    );
    found.expect("a modifier holds the life").lord
}

#[test]
fn a_line_two_lords_hold_as_well_names_no_lord() {
    let kurgal = lord_life("Kurgal", (10.0, 15.0));
    let both = [kurgal.clone(), lord_life("Ulaman", (10.0, 18.0))];

    assert_eq!(lord_named(&[kurgal], 12.0), Some(Lord::Kurgal));
    // 12 is Kurgal's or Ulaman's, 17 Ulaman's alone.
    assert_eq!(lord_named(&both, 12.0), None);
    assert_eq!(lord_named(&both, 17.0), Some(Lord::Ulaman));
}

#[test]
fn a_name_two_modifiers_that_hold_a_line_as_well_share_is_kept() {
    // One lord twice over the same range, as the cost efficiency of Kurgal on the maces: two
    // modifiers, both his.
    let kurgal = lord_life("Kurgal", (10.0, 15.0));
    assert_eq!(
        lord_named(&[kurgal.clone(), kurgal], 12.0),
        Some(Lord::Kurgal)
    );

    // The life of an essence, of two types: two modifiers, both of an essence.
    let essence = |modifier_type: &str| {
        format!(
            r#"{{"type": "{modifier_type}", "affix": "prefix", "source": "essence", "lines": [{{"template": "{LIFE}"}}], "spawn": [["helmet", 1]], "tiers": [{{"level": 1, "ranges": [[[10, 15]]]}}]}}"#
        )
    };
    let essences = read_tables(&[essence("Life"), essence("OtherLife")]);
    let found = find_tiers(
        &any_level(&essences, &equipment(&["helmet"])),
        TableAffix::Prefix,
        &copied(&[(LIFE, 12.0)]),
        Tie::Best,
    );
    assert_eq!(
        found.map(|tiers| tiers.currency),
        Some(Some(Currency::Essence))
    );
}

#[test]
fn a_modifier_that_holds_a_line_less_well_takes_no_name_from_the_one_found() {
    // A life of 20 is within the `10–20` of Kurgal and, give or take the rounding of the
    // game, in the `20.05–30` of Ulaman: Kurgal's, whichever comes first in the file.
    let kurgal = lord_life("Kurgal", (10.0, 20.0));
    let ulaman = lord_life("Ulaman", (20.05, 30.0));

    assert_eq!(
        lord_named(&[kurgal.clone(), ulaman.clone()], 20.0),
        Some(Lord::Kurgal)
    );
    assert_eq!(lord_named(&[ulaman, kurgal], 20.0), Some(Lord::Kurgal));
}

#[test]
fn the_type_of_a_copied_modifier_is_told_when_modifiers_of_one_type_alone_hold_it() {
    let life = |modifier_type: &str, level: u32, range: (u32, u32)| {
        table_json(modifier_type, "prefix", &[LIFE], &[(level, &[range])])
    };
    // The type found for a life of 25 on an item of `item_level`, among `tables`.
    let modifier_type = |tables: &[String], item_level: Option<u32>| {
        let tables = read_tables(tables);
        let tables = ItemTables {
            all: &tables,
            base: &equipment(&["helmet"]),
            item_level,
        };
        let found = find(
            &tables,
            TableAffix::Prefix,
            &copied(&[(LIFE, 25.0)]),
            Tie::Worst,
        );
        found.map(|found| found.modifier_type.map(str::to_owned))
    };
    let told = |modifier_type: &str| Some(Some(modifier_type.to_owned()));

    assert_eq!(
        modifier_type(&[life("Life", 1, (21, 30))], None),
        told("Life")
    );
    // Modifiers of two types hold it: nothing tells which rolled.
    let two_types = [life("Life", 1, (21, 30)), life("OtherLife", 1, (20, 31))];
    assert_eq!(modifier_type(&two_types, None), Some(None));
    // A modifier that has its lines without holding its values isn't one of them.
    let out_of_range = [life("Life", 1, (21, 30)), life("OtherLife", 1, (40, 50))];
    assert_eq!(modifier_type(&out_of_range, None), told("Life"));
    // Nor one whose tier the level of the item doesn't allow.
    let above = [life("Life", 1, (21, 30)), life("OtherLife", 70, (20, 31))];
    assert_eq!(modifier_type(&above, Some(60)), told("Life"));
    assert_eq!(modifier_type(&above, None), Some(None));
    // Two modifiers of one type, an ordinary one and an essence's: that type.
    let essence = concat!(
        r##"{"type": "Life", "affix": "prefix", "source": "essence", "lines": [{"template": "# to maximum Life"}], "##,
        r#""spawn": [["helmet", 1]], "tiers": [{"level": 1, "ranges": [[[20, 31]]]}]}"#
    );
    let one_type = [life("Life", 1, (21, 30)), essence.to_owned()];
    assert_eq!(modifier_type(&one_type, None), told("Life"));
    // Three modifiers, the last two of one type: two types all the same.
    let three = [
        life("OtherLife", 1, (20, 31)),
        life("Life", 1, (21, 30)),
        essence.to_owned(),
    ];
    assert_eq!(modifier_type(&three, None), Some(None));
    // A modifier of another type that holds it give or take the rounding of the game only
    // (`25.05–40`) is one of them: the tier could be its own.
    let rounded = concat!(
        r##"{"type": "OtherLife", "affix": "prefix", "lines": [{"template": "# to maximum Life"}], "##,
        r#""spawn": [["helmet", 1]], "tiers": [{"level": 1, "ranges": [[[25.05, 40]]]}]}"#
    );
    let held_less_well = [life("Life", 1, (21, 30)), rounded.to_owned()];
    assert_eq!(modifier_type(&held_less_well, None), Some(None));
}
