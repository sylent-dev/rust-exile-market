//! Which modifier lines start checked, the half of the range field they fill, and the limit of
//! a line of decimal rolls.

use super::*;
use crate::filters::Filter;
use crate::item;
use crate::settings::FilterStart;
use crate::ui::item_stats::fixtures::{
    base_type, default_checks, default_checks_with, limit, parse, row_texts, rows, rows_with,
    starting_at, texts, totals_hidden,
};
use crate::ui::item_stats::model::Filled;

/// The limit of `line`, a line of a rare whose stat the application doesn't know, the filters
/// starting at `start`.
fn limit_at(line: &StatLine, start: FilterStart) -> Option<Limit> {
    let context = LineContext {
        copied_lines: &CopiedLines::default(),
        line_stats: &LineStats::default(),
        tier_rolls: &TierRolls::default(),
        checked_totals: Vec::new(),
        starts_unchecked: true,
        start,
    };
    context.limit_of_line(
        StatKey {
            modifier: 0,
            line: 0,
        },
        line,
        None,
    )
}

#[test]
fn the_pseudo_totals_are_checked_and_the_lines_they_add_up_unchecked() {
    let ring = parse(
        "Item Class: Rings\nRarity: Rare\nStorm Spiral\nSapphire Ring\n--------\n\
         Item Level: 77\n--------\n{ Implicit Modifier }\n\
         +22(20-30)% to Cold Resistance\n--------\n\
         { Prefix Modifier \"Rotund\" (Tier: 4) — Life }\n+65(60-79) to maximum Life\n\
         { Prefix Modifier \"Agile\" (Tier: 6) — Defences }\n+60(52-79) to Evasion Rating\n\
         { Suffix Modifier \"of the Furnace\" (Tier: 2) — Elemental, Fire, Resistance }\n\
         +38(36-40)% to Fire Resistance\n\
         { Suffix Modifier \"of the Squall\" (Tier: 5) — Elemental, Lightning, Resistance }\n\
         +23(21-25)% to Lightning Resistance\n\
         { Suffix Modifier \"of the Lynx\" (Tier: 7) — Attribute }\n+12(9-12) to Dexterity",
    );

    assert_eq!(
        texts(&ring),
        [
            "Item",
            "■ Base: Sapphire Ring",
            "■ Rarity: Rare",
            "□ ItemLevel: 77 ≥77",
            "Pseudo",
            "■ ElementalResistance: 83 ≥75",
            "■ Life: 65 ≥59",
            "■ Dexterity: 12 ≥11",
            "Implicit",
            "□ +22% to Cold Resistance ≥20 [20–30 0.20]",
            "Prefixes 2/3",
            "□ +65 to maximum Life ≥59 [0.43 T4 60–79]",
            // Not added up by a total, unchecked as every modifier of a rare.
            "□ +60 to Evasion Rating ≥54 [0.23 T6 52–79]",
            "Suffixes 3/3",
            "□ +38% to Fire Resistance ≥34 [0.82 T2 36–40]",
            "□ +23% to Lightning Resistance ≥21 [0.44 T5 21–25]",
            "□ +12 to Dexterity ≥11 [0.25 T7 9–12]",
        ]
    );
}

/// The settings hide the pseudo totals (20b): no total is shown nor searched, and the lines a
/// total would count start as when none counts them.
#[test]
fn hidden_pseudo_totals_leave_the_lines_as_when_no_total_counts_them() {
    let ring = |rarity: &str, name: &str| {
        parse(&format!(
            "Item Class: Rings\nRarity: {rarity}\n{name}Sapphire Ring\n--------\n\
             Item Level: 77\n--------\n\
             {{ Prefix Modifier \"Rotund\" (Tier: 4) — Life }}\n+65(60-79) to maximum Life\n\
             {{ Suffix Modifier \"of the Furnace\" (Tier: 2) }}\n+38(36-40)% to Fire Resistance"
        ))
    };
    let hidden = |item: &Item| row_texts(rows_with(item, base_type(item), totals_hidden()));

    // A magic item: shown by default, its totals count its lines, unchecked; hidden, its lines
    // checked, as its other modifiers.
    let magic = ring("Magic", "");
    assert_eq!(
        texts(&magic),
        [
            "Item",
            "■ Base: Sapphire Ring",
            "■ Rarity: Magic",
            "□ ItemLevel: 77 ≥77",
            "Pseudo",
            "■ ElementalResistance: 38 ≥34",
            "■ Life: 65 ≥59",
            "Prefixes 1/1",
            "□ +65 to maximum Life ≥59 [0.43 T4 60–79]",
            "Suffixes 1/1",
            "□ +38% to Fire Resistance ≥34 [0.82 T2 36–40]",
        ]
    );
    assert_eq!(
        hidden(&magic),
        [
            "Item",
            "■ Base: Sapphire Ring",
            "■ Rarity: Magic",
            "□ ItemLevel: 77 ≥77",
            "Prefixes 1/1",
            "■ +65 to maximum Life ≥59 [0.43 T4 60–79]",
            "Suffixes 1/1",
            "■ +38% to Fire Resistance ≥34 [0.82 T2 36–40]",
        ]
    );
    // A rare: its modifiers unchecked, the base and its rarity checked alone, and the price
    // block asks for a stat ("Check a stat that sets this item apart to estimate it.").
    let rare = ring("Rare", "Storm Spiral\n");
    assert_eq!(default_checks(&rare), crate::ui::StatChecks::Checked);
    assert_eq!(
        default_checks_with(&rare, totals_hidden()),
        crate::ui::StatChecks::Unchecked
    );
    assert_eq!(
        hidden(&rare),
        [
            "Item",
            "■ Base: Sapphire Ring",
            "■ Rarity: Rare",
            "□ ItemLevel: 77 ≥77",
            "Prefixes 1/3",
            "□ +65 to maximum Life ≥59 [0.43 T4 60–79]",
            "Suffixes 1/3",
            "□ +38% to Fire Resistance ≥34 [0.82 T2 36–40]",
        ]
    );
}

#[test]
fn every_modifier_of_a_rare_starts_unchecked_and_those_of_a_magic_item_checked() {
    // The value of a rare lies in the few modifiers its buyer needs, which the application
    // can't tell: several checked at once left few offers (owner, 2026-11-10). A magic item
    // has two at most.
    let ring = |rarity: &str, name: &str| {
        texts(&parse(&format!(
            "Item Class: Rings\nRarity: {rarity}\n{name}Sapphire Ring\n--------\n\
             Item Level: 77\n--------\n\
             {{ Prefix Modifier \"Agile\" (Tier: 6) — Defences }}\n+60(52-79) to Evasion Rating\n\
             {{ Suffix Modifier \"of Archaeology\" (Tier: 1) }}\n\
             16(15-18)% increased Rarity of Items found"
        )))
    };
    let modifiers = |texts: Vec<String>| -> Vec<String> {
        texts
            .into_iter()
            .filter(|text| text.contains("Evasion") || text.contains("Rarity of Items"))
            .collect()
    };

    assert_eq!(
        modifiers(ring("Rare", "Storm Spiral\n")),
        [
            "□ +60 to Evasion Rating ≥54 [0.23 T6 52–79]",
            "□ 16% increased Rarity of Items found ≥14 [0.83 T1 15–18]",
        ]
    );
    assert_eq!(
        modifiers(ring("Magic", "")),
        [
            "■ +60 to Evasion Rating ≥54 [0.23 T6 52–79]",
            "■ 16% increased Rarity of Items found ≥14 [0.83 T1 15–18]",
        ]
    );
}

#[test]
fn a_line_of_a_magic_item_starts_unchecked_only_when_a_checked_dps_or_total_counts_it() {
    // The rows of `item` that start with one of `starts`, in their order.
    let rows = |item: &Item, starts: &[&str]| -> Vec<String> {
        texts(item)
            .into_iter()
            .filter(|row| starts.iter().any(|start| row[4..].starts_with(start)))
            .collect()
    };
    let maul = |damage: &str, lines: &str| {
        parse(&format!(
            "Item Class: Two Hand Maces\nRarity: Magic\nHeavy Temple Maul\n--------\n\
             {damage}\nAttacks per Second: 1.00\n--------\nItem Level: 80\n--------\n{lines}"
        ))
    };
    // Its DPS, which its base reaches at 20 % quality, compares nothing: the line it would
    // count is checked in its place, as the other modifiers of a magic item.
    let weak = maul(
        "Physical Damage: 10-20 (augmented)",
        "25% increased Physical Damage",
    );
    assert_eq!(
        rows(&weak, &["PhysicalDps", "25%"]),
        [
            "□ PhysicalDps: 15 ≥13",
            "■ 25% increased Physical Damage ≥23"
        ]
    );
    // Its physical DPS checked counts its physical damage; its elemental DPS, smaller, starts
    // unchecked, so that nothing counts its lightning damage: checked.
    let strong = maul(
        "Physical Damage: 20-40 (augmented)\nLightning Damage: 1-4 (lightning)",
        "100% increased Physical Damage\nAdds 1 to 4 Lightning Damage",
    );
    assert_eq!(
        rows(&strong, &["PhysicalDps", "ElementalDps", "100%", "Adds"]),
        [
            "■ PhysicalDps: 30 ≥27",
            "□ ElementalDps: 3 ≥2",
            "□ 100% increased Physical Damage ≥90",
            "■ Adds 1 to 4 Lightning Damage ≥2",
        ]
    );

    // A Prismatic Ring: its total elemental resistance, 30 with its implicit, which any
    // Prismatic Ring reaches, starts unchecked, so that nothing counts its cold resistance nor
    // its implicit: checked. Its total of Life checked counts its line of Life.
    let ring = |lines: &str| {
        parse(&format!(
            "Item Class: Rings\nRarity: Magic\nHale Prismatic Ring of the Seal\n--------\n\
             Item Level: 80\n--------\n{{ Implicit Modifier }}\n\
             +8(7-10)% to all Elemental Resistances\n--------\n{lines}"
        ))
    };
    let life = "{ Prefix Modifier }\n+30 to maximum Life";
    let cold = "{ Suffix Modifier }\n+6% to Cold Resistance";
    let both = ring(&format!("{life}\n{cold}"));
    assert_eq!(
        rows(
            &both,
            &["ElementalResistance", "Life:", "+8%", "+30", "+6%"]
        ),
        [
            "□ ElementalResistance: 30 ≥27",
            "■ Life: 30 ≥27",
            "■ +8% to all Elemental Resistances ≥7 [7–10 0.33]",
            "□ +30 to maximum Life ≥27",
            "■ +6% to Cold Resistance ≥5",
        ]
    );
    // Its cold resistance alone compares the ring.
    assert_eq!(default_checks(&ring(cold)), crate::ui::StatChecks::Checked);
}

#[test]
fn the_attack_speed_of_an_item_that_isnt_a_weapon_stays_checked() {
    let quiver = parse(
        "Item Class: Quivers\nRarity: Magic\nQuick Broadhead Quiver\n--------\n\
         { Suffix Modifier \"of Skill\" (Tier: 4) }\n8(7-9)% increased Attack Speed",
    );

    assert_eq!(
        texts(&quiver),
        [
            "Item",
            "■ Base: Quick Broadhead Quiver",
            "■ Rarity: Magic",
            "Suffixes 1/1",
            "■ 8% increased Attack Speed ≥7 [T4 7–9]",
        ]
    );
}

#[test]
fn a_line_better_lower_is_searched_with_a_maximum() {
    let unique = parse(
        "Item Class: Boots\nRarity: Unique\nStormtread\nLattice Sandals\n--------\n\
         { Unique Modifier }\n+52(40-60) to maximum Life\n\
         { Unique Modifier }\n18(15-25)% reduced Movement Speed",
    );
    let rare = parse(
        "Item Class: Rings\nRarity: Rare\nGale Loop\nRuby Ring\n--------\n\
         { Implicit Modifier }\n12(10-15)% increased Charm Charges used\n--------\n\
         { Suffix Modifier \"of the Hare\" (Tier: 2) }\n18(15-25)% reduced Movement Speed",
    );

    assert_eq!(
        texts(&unique),
        [
            "Unique",
            "■ +52 to maximum Life ≥52 [40–60 0.60]",
            // Its bar still shows where its value falls in its range.
            "■ 18% reduced Movement Speed ≤18 [15–25 0.30]",
        ]
    );
    // 110 % of the copied value, within the range of the implicit.
    assert_eq!(
        texts(&rare),
        [
            "Item",
            "■ Base: Ruby Ring",
            "■ Rarity: Rare",
            "Implicit",
            "□ 12% increased Charm Charges used ≤13 [10–15 0.40]",
            "Suffixes 1/3",
            "□ 18% reduced Movement Speed ≤20 [T2 15–25]",
        ]
    );
    let lower = limit(&rows(&unique)[2]);
    assert_eq!(lower.filled, Filled::Half(Half::Maximum));
    assert_eq!(
        StatFilter {
            checked: true,
            limit: Some(lower),
        }
        .default_choice(),
        Filter {
            checked: true,
            minimum: String::new(),
            maximum: "18".to_owned(),
            bounds: Some(Range {
                min: 15.0,
                max: 25.0
            }),
        }
    );
}

#[test]
fn the_lines_of_a_rare_start_at_the_share_of_the_settings_and_those_of_a_unique_at_its_values() {
    let unique = parse(
        "Item Class: Boots\nRarity: Unique\nStormtread\nLattice Sandals\n--------\n\
         { Unique Modifier }\n+52(40-60) to maximum Life\n\
         { Unique Modifier }\n18(15-25)% reduced Movement Speed",
    );
    let rare = parse(
        "Item Class: Rings\nRarity: Rare\nGale Loop\nRuby Ring\n--------\n\
         { Implicit Modifier }\n12(10-15)% increased Charm Charges used\n--------\n\
         { Suffix Modifier \"of the Hare\" (Tier: 2) }\n18(15-25)% reduced Movement Speed",
    );
    let lines = |item: &Item, percent| -> Vec<String> {
        row_texts(rows_with(item, base_type(item), starting_at(percent)))
            .into_iter()
            .filter(|text| text.contains(['≤', '≥']))
            .collect()
    };

    assert_eq!(
        lines(&rare, 100),
        [
            "□ 12% increased Charm Charges used ≤12 [10–15 0.40]",
            "□ 18% reduced Movement Speed ≤18 [T2 15–25]",
        ]
    );
    // 130 % of 12, 15.6, brought back within the range of the implicit; 23.4 written whole.
    assert_eq!(
        lines(&rare, 70),
        [
            "□ 12% increased Charm Charges used ≤15 [10–15 0.40]",
            "□ 18% reduced Movement Speed ≤23 [T2 15–25]",
        ]
    );
    for percent in [70, 100] {
        assert_eq!(lines(&unique, percent), lines(&unique, 90), "{percent} %");
    }
    assert_eq!(
        lines(&unique, 70),
        [
            "■ +52 to maximum Life ≥52 [40–60 0.60]",
            "■ 18% reduced Movement Speed ≤18 [15–25 0.30]",
        ]
    );
}

#[test]
fn a_limit_brought_back_within_the_rolls_doesnt_tell_a_share() {
    // A ring whose implicit rolled `strength` in 10 to 15.
    let ring = |strength: u32| {
        parse(&format!(
            "Item Class: Rings\nRarity: Rare\nGale Loop\nRuby Ring\n--------\n\
             {{ Implicit Modifier }}\n+{strength}(10-15) to Strength"
        ))
    };
    let implicit = |item: &Item| limit(rows(item).last().expect("its implicit"));

    // 90 % of 14, 12.6, within the rolls: written 13, its share told.
    let within = implicit(&ring(14));
    assert_eq!(
        (within.value, within.share_of.map(|share| share.value)),
        (13.0, Some(14.0))
    );
    // 90 % of 10 would be 9: brought back to 10, the lowest roll, which the tooltip writes.
    let brought_back = implicit(&ring(10));
    assert_eq!((brought_back.value, brought_back.share_of), (10.0, None));
}

#[test]
fn a_line_of_decimal_rolls_starts_at_the_share_in_their_decimals() {
    let line = StatLine {
        text: "# Life Regeneration per second".to_owned(),
        rolls: vec![item::Roll {
            value: 12.2,
            range: None,
        }],
    };
    let value = |percent| {
        let start = FilterStart::try_from(percent).expect("a share");
        limit_at(&line, start).expect("a limit").value
    };

    assert!((value(100) - 12.2).abs() < 1e-9);
    assert!((value(90) - 11.0).abs() < 1e-9);
    assert!((value(70) - 8.5).abs() < 1e-9);
}

#[test]
fn a_line_of_two_decimal_rolls_gets_a_limit_of_their_decimals() {
    let line = StatLine {
        text: "Adds # to # Fire Damage".to_owned(),
        rolls: vec![
            item::Roll {
                value: 2.4,
                range: None,
            },
            item::Roll {
                value: 4.4,
                range: None,
            },
        ],
    };
    let limit = limit_at(&line, FilterStart::default());
    // 90 % of their average, 3.4: 3.06, written with one decimal.
    assert!((limit.unwrap().value - 3.1).abs() < 1e-9);
    // Two whole rolls averaged to 37.5 get a whole minimum: 34, not 33.75.
    let whole = StatLine {
        rolls: vec![
            item::Roll {
                value: 30.0,
                range: None,
            },
            item::Roll {
                value: 45.0,
                range: None,
            },
        ],
        ..line
    };
    let limit = limit_at(&whole, FilterStart::default());
    assert!((limit.unwrap().value - 34.0).abs() < 1e-9);
}

#[test]
fn a_rune_and_an_enchantment_keep_their_value_at_every_share() {
    let crossbow = parse(include_str!(
        "../../../item/test-items/en-rare-crossbow-all-modifiers.txt"
    ));
    // The rows of its enchantment and of its runes, the filters starting at `percent`.
    let added = |percent| -> Vec<String> {
        row_texts(rows_with(
            &crossbow,
            base_type(&crossbow),
            starting_at(percent),
        ))
        .into_iter()
        .filter(|text| {
            text.contains("with Attacks ≥45")
                || text.contains("18% increased Physical")
                || text.contains("Gain 30 Mana")
        })
        .collect()
    };

    let expected = [
        "□ 45% increased Elemental Damage with Attacks ≥45",
        "□ 18% increased Physical Damage ≥18",
        "□ Gain 30 Mana per enemy killed ≥30",
    ];
    for percent in [70, 90, 100] {
        assert_eq!(added(percent), expected, "{percent} %");
    }
}
