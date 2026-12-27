//! Which modifier lines start checked, the half of the range field they fill, and the limit of
//! a line of decimal rolls.

use super::*;
use crate::filters::Filter;
use crate::item::{self, Affix, AffixTier, NoTier, PartTier};
use crate::settings::{FilterSettings, FilterStart};
use crate::trade::stat_checks::StatChecks;
use crate::ui::item_stats::fixtures::{
    base_type, checked_lines, checking, default_checks, default_checks_with, last_stat, limit,
    parse, part, read_again, row_texts, rows, rows_with, starting_at, texts, totals_hidden,
};
use crate::ui::item_stats::model::Filled;

/// The limit of `line`, a line of a rare whose stat the application doesn't know, the filters
/// starting at `start`.
fn limit_at(line: &StatLine, start: FilterStart) -> Option<Limit> {
    let context = LineContext {
        copied_lines: &CopiedLines::default(),
        line_stats: &LineStats::default(),
        tier_rolls: &TierRolls::default(),
        checked_sums: Vec::new(),
        lines_start: LinesStart::ByTier(CheckedTiers::None),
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
    assert_eq!(default_checks(&rare), StatChecks::Checked);
    assert_eq!(
        default_checks_with(&rare, totals_hidden()),
        StatChecks::Unchecked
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
             {{ Suffix Modifier \"of Nirvana\" (Tier: 1) }}\n\
             67(60-69)% increased Mana Regeneration Rate"
        )))
    };
    let modifiers = |texts: Vec<String>| -> Vec<String> {
        texts
            .into_iter()
            .filter(|text| text.contains("Evasion") || text.contains("Mana Regeneration"))
            .collect()
    };

    assert_eq!(
        modifiers(ring("Rare", "Storm Spiral\n")),
        [
            "□ +60 to Evasion Rating ≥54 [0.23 T6 52–79]",
            "□ 67% increased Mana Regeneration Rate ≥60 [0.97 T1 60–69]",
        ]
    );
    assert_eq!(
        modifiers(ring("Magic", "")),
        [
            "■ +60 to Evasion Rating ≥54 [0.23 T6 52–79]",
            "■ 67% increased Mana Regeneration Rate ≥60 [0.97 T1 60–69]",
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
    // Its DPS, whose minimum its base reaches (18 at 20 % quality), compares nothing: the
    // line it would count is checked in its place, as the other modifiers of a magic item.
    let weak = maul(
        "Physical Damage: 11-22 (augmented)",
        "10% increased Physical Damage",
    );
    assert_eq!(
        rows(&weak, &["PhysicalDps", "10%"]),
        [
            "□ PhysicalDps: 19 ≥16",
            "■ 10% increased Physical Damage ≥9"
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
            "■ PhysicalDps: 35 ≥31",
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
    assert_eq!(default_checks(&ring(cold)), StatChecks::Checked);
}

#[test]
fn a_line_of_a_magic_item_starts_unchecked_only_when_a_checked_defence_counts_it() {
    // The rows of `item` that start with one of `starts`, in their order.
    let rows = |item: &Item, starts: &[&str]| -> Vec<String> {
        texts(item)
            .into_iter()
            .filter(|row| starts.iter().any(|start| row[4..].starts_with(start)))
            .collect()
    };
    let crown = |defences: &str, lines: &str| {
        parse(&format!(
            "Item Class: Helmets\nRarity: Magic\nInculcated Divine Crown\n--------\n\
             {defences}\n--------\nItem Level: 80\n--------\n{lines}"
        ))
    };
    // Its armour, 197 and 10 more, which its base reaches at 20 % of quality, compares
    // nothing: the line it would count is checked in its place, as the other modifiers of a
    // magic item.
    let weak = crown("Armour: 207 (augmented)", "+10 to Armour");
    assert_eq!(
        rows(&weak, &["Defence(", "+10"]),
        ["□ Defence(Armour): 247 ≥222", "■ +10 to Armour ≥9"]
    );
    // Its armour and its energy shield checked both count their hybrid line: unchecked; not
    // its level of the minions, which neither counts.
    let strong = crown(
        "Armour: 333 (augmented)\nEnergy Shield: 93 (augmented)",
        "69% increased Armour and Energy Shield\n+2 to Level of all Minion Skills",
    );
    assert_eq!(
        rows(&strong, &["Defence(", "69%", "+2"]),
        [
            "■ Defence(Armour): 399 ≥359",
            "■ Defence(EnergyShield): 111 ≥99",
            "□ 69% increased Armour and Energy Shield ≥62",
            "■ +2 to Level of all Minion Skills ≥2",
        ]
    );
    // A shield whose block a line raised: its block never starts checked, so that nothing
    // counts the line.
    let shield = parse(
        "Item Class: Shields\nRarity: Magic\nMammoth Targe of Deflecting\n--------\n\
         Block chance: 31% (augmented)\nArmour: 112\n--------\nItem Level: 82\n--------\n\
         24% increased Block chance",
    );
    assert_eq!(
        rows(&shield, &["Defence(", "24%"]),
        [
            "□ Defence(Armour): 133 ≥119",
            "□ Defence(Block): 31 ≥27",
            "■ 24% increased Block chance ≥22",
        ]
    );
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
            "Prefixes 0/1",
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
            "Prefixes 0/3",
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
    let implicit = |item: &Item| limit(last_stat(&rows(item)));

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

/// The lines of the modifiers of `item` that start checked while the setting checks the
/// `tiers` of a rare.
fn checked_lines_on(item: &Item, tiers: CheckedTiers) -> Vec<String> {
    checked_lines(item, checking(tiers))
}

/// The lines of `item` checked at first with the setting on `tiers`, its pseudo totals hidden:
/// none counts its lines.
fn checked_lines_without_totals(item: &Item, tiers: CheckedTiers) -> Vec<String> {
    let settings = FilterSettings {
        checked_tiers: tiers,
        ..totals_hidden()
    };
    checked_lines(item, settings)
}

/// No line checked.
const NO_LINE: [&str; 0] = [];

#[test]
fn the_ring_of_the_owner_starts_with_its_lines_of_the_tiers_chosen_checked() {
    let ring = parse(include_str!(
        "../../../item/test-items/en-owner-rare-ring-catalyst.txt"
    ));
    let lightning = "Adds 1 to 65 Lightning damage to Attacks";
    let mana = "67% increased Mana Regeneration Rate";

    assert_eq!(checked_lines_on(&ring, CheckedTiers::None), NO_LINE);
    // Its tiers 1 but its rarity, counted by its total, checked; neither its implicit nor what
    // its corruption added.
    assert_eq!(
        checked_lines_on(&ring, CheckedTiers::Tier1),
        [lightning, mana]
    );
    // Its `+28 to Dexterity`, a tier 2, is counted by the total of dexterity, checked.
    assert_eq!(
        checked_lines_on(&ring, CheckedTiers::Tiers1And2),
        [lightning, mana]
    );
    // Its tier 3 too, and not `+125 to Evasion Rating`, a tier 4.
    assert_eq!(
        checked_lines_on(&ring, CheckedTiers::Tiers1To3),
        [lightning, "Adds 8 to 20 Physical Damage to Attacks", mana]
    );
}

#[test]
fn a_line_that_no_total_counts_any_more_is_checked_by_its_tier() {
    let ring = parse(include_str!(
        "../../../item/test-items/en-owner-rare-ring-catalyst.txt"
    ));

    // Without the totals of the rarity and of dexterity, its rarity, a tier 1, and its `+28 to
    // Dexterity`, a tier 2, start as their tiers say.
    assert_eq!(
        checked_lines_without_totals(&ring, CheckedTiers::Tier1),
        [
            "Adds 1 to 65 Lightning damage to Attacks",
            "16% increased Rarity of Items found",
            "67% increased Mana Regeneration Rate",
        ]
    );
    assert_eq!(
        checked_lines_without_totals(&ring, CheckedTiers::Tiers1And2),
        [
            "Adds 1 to 65 Lightning damage to Attacks",
            "16% increased Rarity of Items found",
            "+28 to Dexterity",
            "67% increased Mana Regeneration Rate",
        ]
    );
}

#[test]
fn the_desecrated_lines_of_the_amulet_of_the_owner_are_checked_by_their_tier() {
    let amulet = parse(include_str!(
        "../../../item/test-items/en-owner-rare-amulet-catalyst.txt"
    ));
    let flat = "+75 to maximum Energy Shield";
    let minions = "+2 to Level of all Minion Skills";

    assert_eq!(checked_lines_on(&amulet, CheckedTiers::None), NO_LINE);
    assert_eq!(checked_lines_on(&amulet, CheckedTiers::Tier1), NO_LINE);
    assert_eq!(
        checked_lines_on(&amulet, CheckedTiers::Tiers1And2),
        [flat, minions]
    );
    // Never its resistances, tiers 2, 3 and 6, which its two totals, checked, count.
    assert_eq!(
        checked_lines_on(&amulet, CheckedTiers::Tiers1To3),
        ["36% increased maximum Energy Shield", flat, minions]
    );
}

#[test]
fn a_modifier_of_one_tier_only_and_a_line_its_total_counts_are_never_checked_by_their_tier() {
    let ring = parse(include_str!(
        "../../../item/test-items/en-owner-rare-ring-breach.txt"
    ));
    let life = "Gain 35 Life per enemy killed";

    assert_eq!(checked_lines_on(&ring, CheckedTiers::None), NO_LINE);
    assert_eq!(checked_lines_on(&ring, CheckedTiers::Tier1), NO_LINE);
    assert_eq!(checked_lines_on(&ring, CheckedTiers::Tiers1And2), [life]);
    // Neither `+18% to Chaos Resistance`, a tier 3 its total counts, nor `Minions have 21%
    // increased maximum Life`, of one tier only on this base, written without number.
    assert_eq!(checked_lines_on(&ring, CheckedTiers::Tiers1To3), [life]);
}

#[test]
fn a_line_of_a_weapon_is_checked_by_its_tier_unless_a_checked_dps_counts_it() {
    // Its physical DPS checked and its elemental DPS not.
    let crossbow = parse(include_str!(
        "../../../item/test-items/en-rare-crossbow-all-modifiers.txt"
    ));
    let lightning = "Adds 10 to 273 Lightning Damage";
    let elemental = "109% increased Elemental Damage with Attacks";
    let leech = "Leeches 7.59% of Physical Damage as Mana";

    assert_eq!(checked_lines_on(&crossbow, CheckedTiers::None), NO_LINE);
    // Not `18% increased Attack Speed`, a tier 1 the physical DPS counts.
    assert_eq!(checked_lines_on(&crossbow, CheckedTiers::Tier1), [leech]);
    // Its lightning damage, fractured, which no checked DPS counts.
    assert_eq!(
        checked_lines_on(&crossbow, CheckedTiers::Tiers1And2),
        [lightning, elemental, leech]
    );
    // A desecrated line too, and not `Adds 24 to 51 Physical Damage`, a tier 3 the physical
    // DPS counts; neither a rune nor its enchantment.
    assert_eq!(
        checked_lines_on(&crossbow, CheckedTiers::Tiers1To3),
        [lightning, elemental, leech, "Gain 21 Mana per enemy killed"]
    );
}

#[test]
fn a_line_of_an_armour_piece_is_checked_by_its_tier_unless_a_checked_defence_counts_it() {
    // The crown of the owner, its armour and its energy shield checked: its hybrid of tier 3
    // is counted by both, its mana of tier 3 and its rarity of tier 1 by their totals.
    let crown = parse(include_str!(
        "../../../item/test-items/en-owner-rare-helmet-amanamu.txt"
    ));
    assert_eq!(checked_lines_on(&crown, CheckedTiers::Tiers1To3), NO_LINE);
    // Without its totals, the hybrid alone stays counted.
    let (mana, rarity) = ("+94 to maximum Mana", "15% increased Rarity of Items found");
    assert_eq!(
        checked_lines_without_totals(&crown, CheckedTiers::None),
        NO_LINE
    );
    assert_eq!(
        checked_lines_without_totals(&crown, CheckedTiers::Tier1),
        [rarity]
    );
    assert_eq!(
        checked_lines_without_totals(&crown, CheckedTiers::Tiers1To3),
        [mana, rarity]
    );

    // A crown whose armour, 197 × 1.1, its base reaches at 20 % of quality: unchecked, it
    // counts nothing, and the tier of its line decides. From its own value, its minimum of
    // 259 goes beyond the 236.7 of its base: checked, it counts the line.
    let small = parse(
        "Item Class: Helmets\nRarity: Rare\nGale Crest\nDivine Crown\n--------\n\
         Armour: 217 (augmented)\n--------\nItem Level: 80\n--------\n\
         { Prefix Modifier \"Reinforced\" (Tier: 2) — Armour }\n\
         10(8-12)% increased Armour",
    );
    let armour = "10% increased Armour";
    assert_eq!(checked_lines_on(&small, CheckedTiers::Tiers1And2), [armour]);
    let from_its_value = FilterSettings {
        start: FilterStart::try_from(100).expect("a share"),
        ..checking(CheckedTiers::Tiers1And2)
    };
    assert_eq!(checked_lines(&small, from_its_value), NO_LINE);
}

#[test]
fn the_setting_checks_no_line_of_a_jewel_nor_of_an_item_with_an_unrevealed_modifier() {
    let file = |name: &str| parse(crate::item::test_items::text(name));
    // Each modifier of a jewel is of one tier only, or, for `Améliore le Rayon en Grand` of the
    // large one, which the game no longer rolls alone, a tier 1 no table holds; the stats of an
    // item with an unrevealed modifier start unchecked but their number.
    for name in [
        "en-owner-rare-jewel-time-lost.txt",
        "fr-rare-jewel-time-lost.txt",
        "fr-rare-jewel-time-lost-large.txt",
        "en-owner-rare-focus-unrevealed.txt",
    ] {
        for tiers in CheckedTiers::ALL {
            assert_eq!(
                checked_lines_on(&file(name), tiers),
                NO_LINE,
                "{name} {tiers:?}"
            );
        }
    }

    // The focus of the owner has no tier the setting checks: with a tier 2, its unrevealed
    // modifier alone keeps the line unchecked.
    let focus = crate::item::test_items::text("en-owner-rare-focus-unrevealed.txt")
        .replace("\"Scholar's\" (Tier: 4)", "\"Scholar's\" (Tier: 2)");
    let unrevealed = parse(&focus);
    for tiers in CheckedTiers::ALL {
        assert_eq!(checked_lines_on(&unrevealed, tiers), NO_LINE, "{tiers:?}");
    }
    let revealed = parse(&focus.replace("{ Prefix Modifier \"Veiled\" }\nDesecrated Prefix", ""));
    assert_eq!(
        checked_lines_on(&revealed, CheckedTiers::Tiers1And2),
        ["52% increased Spell Damage"]
    );
}

#[test]
fn a_tier_1_no_table_holds_is_never_checked_and_a_tier_beyond_it_is() {
    // No table holds the attack speed of a ring: the tier is the word of the copy alone.
    let ring = |tier: u32| {
        parse(&format!(
            "Item Class: Rings\nRarity: Rare\nStorm Spiral\nSapphire Ring\n--------\n\
             Item Level: 77\n--------\n\
             {{ Suffix Modifier \"of Skill\" (Tier: {tier}) — Attack, Speed }}\n\
             8(7-9)% increased Attack Speed"
        ))
    };
    let speed = "8% increased Attack Speed";

    // A tier 1 may be the best of several or the only one: drawn as the copy writes it, and
    // never checked.
    let first = ring(1);
    assert!(
        texts(&first).contains(&"□ 8% increased Attack Speed ≥7 [T1 7–9]".to_owned()),
        "{:?}",
        texts(&first)
    );
    for tiers in CheckedTiers::ALL {
        assert_eq!(checked_lines_on(&first, tiers), NO_LINE, "{tiers:?}");
    }
    // A tier 2 tells that its modifier has several: checked as any other.
    let second = ring(2);
    assert_eq!(checked_lines_on(&second, CheckedTiers::Tier1), NO_LINE);
    assert_eq!(checked_lines_on(&second, CheckedTiers::Tiers1And2), [speed]);
}

#[test]
fn the_setting_changes_nothing_of_a_magic_item_a_unique_nor_a_waystone() {
    let file = |name: &str| parse(crate::item::test_items::text(name));
    for name in [
        "en-owner-1-0-magic-charm.txt",
        "en-unique-focus.txt",
        "en-owner-rare-waystone.txt",
    ] {
        let item = file(name);
        let base = base_type(&item);
        let at_first = rows_with(&item, base, checking(CheckedTiers::None));
        for tiers in CheckedTiers::ALL {
            assert_eq!(
                rows_with(&item, base, checking(tiers)),
                at_first,
                "{name} {tiers:?}"
            );
        }
    }
    // Each modifier of the waystone is of one tier only; with a tier 2 drawn under it, its line
    // still starts unchecked, as those of any waystone.
    let waystone = parse(
        &crate::item::test_items::text("en-owner-rare-waystone.txt")
            .replace("\"Painful\" (Tier: 1)", "\"Painful\" (Tier: 2)"),
    );
    assert!(
        texts(&waystone).contains(&"□ 18% increased Monster Damage ≥16 [0.75 T2 15–19]".to_owned()),
        "{:?}",
        texts(&waystone)
    );
    assert_eq!(
        checked_lines_on(&waystone, CheckedTiers::Tiers1To3),
        NO_LINE
    );
    // The lines of the magic charm start checked, as ever, whatever their tier.
    assert_eq!(
        checked_lines_on(&file("en-owner-1-0-magic-charm.txt"), CheckedTiers::Tier1),
        [
            "Used when you become Stunned",
            "23% increased Duration",
            "29% Chance to gain a charge when you kill an enemy",
        ]
    );
}

#[test]
fn a_line_of_the_in_game_trade_is_checked_by_the_tier_found_from_its_values() {
    let bow = read_again(parse(include_str!(
        "../../../item/test-items/en-owner-trade-rare-bow-mirrored.txt"
    )));

    assert_eq!(checked_lines_on(&bow, CheckedTiers::None), NO_LINE);
    // Its tiers 1 found, but the two lines its physical DPS counts; never `+5% to Critical
    // Hit Chance`, whose tier isn't found.
    for tiers in [
        CheckedTiers::Tier1,
        CheckedTiers::Tiers1And2,
        CheckedTiers::Tiers1To3,
    ] {
        assert_eq!(
            checked_lines_on(&bow, tiers),
            [
                "+195 to Accuracy Rating",
                "+25% to Critical Damage Bonus",
                "+4 to Level of all Projectile Skills",
            ],
            "{tiers:?}"
        );
    }
}

#[test]
fn a_line_in_doubt_and_a_line_of_a_sanctified_item_are_never_checked_by_the_setting() {
    // Four lines of the armour are in doubt between two readings; its three suffixes are
    // tiers 3 and 6, the first two counted by its totals.
    let armour = read_again(parse(include_str!(
        "../../../item/test-items/fr-trade-rare-body-armour.txt"
    )));
    assert_eq!(checked_lines_on(&armour, CheckedTiers::Tiers1To3), NO_LINE);

    // The tiers of a sanctified item copied from the in-game trade aren't searched; without its
    // totals, which count the lines its tiers would check.
    let tiara = include_str!("../../../item/test-items/en-owner-trade-rare-helmet-fractured.txt");
    let sanctified = read_again(parse(&format!("{tiara}\n--------\nSanctified\n")));
    assert_eq!(
        checked_lines_without_totals(&sanctified, CheckedTiers::Tiers1To3),
        NO_LINE
    );
    assert_ne!(
        checked_lines_without_totals(&read_again(parse(tiara)), CheckedTiers::Tiers1To3),
        NO_LINE
    );
}

#[test]
fn a_line_that_can_be_a_prefix_or_a_suffix_is_checked_by_the_worse_of_its_two_tiers() {
    let tiara = include_str!("../../../item/test-items/en-owner-trade-rare-helmet-fractured.txt");
    // Without the desecrated `+69 to maximum Energy Shield`, a prefix is open: the rarity is
    // a prefix or a suffix.
    let with_rarity = |rarity: &str| {
        read_again(parse(
            &tiara
                .replace("+69 to maximum Energy Shield (desecrated)\n", "")
                .replace(
                    "18% increased Rarity",
                    &format!("{rarity}% increased Rarity"),
                ),
        ))
    };
    // Its total hidden, which counts it otherwise.
    let is_checked = |item: &Item, tiers| {
        checked_lines_without_totals(item, tiers)
            .iter()
            .any(|line| line.ends_with("% increased Rarity of Items found"))
    };

    // The tier 1 of both.
    let best = with_rarity("16");
    assert!(texts(&best).contains(
        &"□ 16% increased Rarity of Items found ≥14 [T1 16–19 AffixPrefix / T1 15–18 AffixSuffix]"
            .to_owned()
    ));
    assert!(is_checked(&best, CheckedTiers::Tier1));
    // The tier 2 of the prefix or the tier 1 of the suffix.
    let either = with_rarity("15");
    assert!(texts(&either).contains(
        &"□ 15% increased Rarity of Items found ≥14 [T2 12–15 AffixPrefix / T1 15–18 AffixSuffix]"
            .to_owned()
    ));
    assert!(!is_checked(&either, CheckedTiers::Tier1));
    assert!(is_checked(&either, CheckedTiers::Tiers1And2));
    // The tier 3 of the prefix or the tier 2 of the suffix.
    let worse = with_rarity("11");
    assert!(!is_checked(&worse, CheckedTiers::Tiers1And2));
    assert!(is_checked(&worse, CheckedTiers::Tiers1To3));
}

#[test]
fn a_line_that_adds_up_two_modifiers_is_checked_by_the_worse_of_their_tiers() {
    // 115% is the pure tier 4 and the hybrid tier 1, with the flat armour and evasion.
    let armour = read_again(parse(
        "Item Class: Body Armours\nRarity: Rare\nStorm Shell\nAncestral Mail\n--------\n\
         Item Level: 80\n--------\n\
         +180 to maximum Life\n+50 to Armour\n+41 to Evasion Rating\n\
         115% increased Armour and Evasion\n+38% to Fire Resistance\n+29 to Strength\n",
    ));
    assert!(texts(&armour).contains(
        &"□ 115% increased Armour and Evasion ≥104 [T4 68–79 / T1 39–42 Hybrid (with +50 to Armour and +41 to Evasion Rating)]"
            .to_owned()
    ));

    // The other lines of the hybrid by the hybrid alone; the summed line never, a tier 4.
    for tiers in [
        CheckedTiers::Tier1,
        CheckedTiers::Tiers1And2,
        CheckedTiers::Tiers1To3,
    ] {
        assert_eq!(
            checked_lines_on(&armour, tiers),
            ["+50 to Armour", "+41 to Evasion Rating"],
            "{tiers:?}"
        );
    }
}

#[test]
fn a_part_in_two_neighbouring_tiers_counts_as_the_worse_of_them() {
    let bow = include_str!("../../../item/test-items/en-owner-trade-rare-bow-mirrored.txt");
    // A prefix and a suffix open: +600 is the pure prefix T1 or T2 and the hybrid suffix T1
    // with the Light Radius.
    let bow = read_again(parse(
        &bow.replace("258% increased Physical Damage\n", "")
            .replace("+25% to Critical Damage Bonus\n", "")
            .replace(
                "+195 to Accuracy Rating\n",
                "+600 to Accuracy Rating\n15% increased Light Radius\n",
            ),
    ));
    assert!(texts(&bow).contains(
        &"□ +600 to Accuracy Rating ≥540 [T1/T2 451–650 AffixPrefix / T1 41–60 HybridSuffix (with 15% increased Light Radius)]"
            .to_owned()
    ));
    let is_checked = |line: &str, tiers| checked_lines_on(&bow, tiers).contains(&line.to_owned());

    // The other line of the hybrid, a tier 1; the summed line once the tier 2 is chosen.
    assert!(is_checked(
        "15% increased Light Radius",
        CheckedTiers::Tier1
    ));
    assert!(!is_checked("+600 to Accuracy Rating", CheckedTiers::Tier1));
    assert!(is_checked(
        "+600 to Accuracy Rating",
        CheckedTiers::Tiers1And2
    ));
}

#[test]
fn the_worst_tier_found_from_values_is_the_worse_of_them_and_none_once_one_has_no_number() {
    let affix_tier = |affix, tier, hides_number| AffixTier {
        affix,
        tier,
        hides_number,
        ranges: Vec::new(),
        lord: None,
    };
    let either = |prefix, suffix| TierFromValues::EitherAffix { prefix, suffix };
    let part_of = |tiers: &[u32], hides_number| PartTier {
        tiers: tiers.to_vec(),
        hides_number,
        ..part(Affix::Prefix)
    };
    // The line 1 adds up the hybrid `whole` and the pure `added`; the line 0 is the hybrid's.
    let split = |whole, added| TierFromValues::Split {
        line: 1,
        whole,
        added,
    };

    // A prefix or a suffix: the worse of both, none when one is the only tier of a lord.
    let prefix = |hides_number| affix_tier(Affix::Prefix, 1, hides_number);
    let suffix = |hides_number| affix_tier(Affix::Suffix, 3, hides_number);
    assert_eq!(
        worst_tier_found(&either(prefix(false), suffix(false)), 0),
        Some(3)
    );
    let worse_prefix = either(
        affix_tier(Affix::Prefix, 3, false),
        affix_tier(Affix::Suffix, 1, false),
    );
    assert_eq!(worst_tier_found(&worse_prefix, 0), Some(3));
    assert_eq!(
        worst_tier_found(&either(prefix(true), suffix(false)), 0),
        None
    );
    assert_eq!(
        worst_tier_found(&either(prefix(false), suffix(true)), 0),
        None
    );
    // A summed line: the worse of its two parts, a part in two tiers by its worse; the other
    // line by the hybrid alone.
    let summed = split(part_of(&[1, 2], false), part_of(&[3], false));
    assert_eq!(worst_tier_found(&summed, 1), Some(3));
    assert_eq!(worst_tier_found(&summed, 0), Some(2));
    // The hybrid worse than the pure part: the summed line by the hybrid.
    let worse_hybrid = split(part_of(&[3], false), part_of(&[1], false));
    assert_eq!(worst_tier_found(&worse_hybrid, 1), Some(3));
    assert_eq!(worst_tier_found(&worse_hybrid, 0), Some(3));
    // None once a part hides its number, but for the other line when the pure part does.
    let pure_of_one_tier = split(part_of(&[1], false), part_of(&[1], true));
    assert_eq!(worst_tier_found(&pure_of_one_tier, 1), None);
    assert_eq!(worst_tier_found(&pure_of_one_tier, 0), Some(1));
    let hybrid_of_one_tier = split(part_of(&[1], true), part_of(&[1], false));
    assert_eq!(worst_tier_found(&hybrid_of_one_tier, 1), None);
    assert_eq!(worst_tier_found(&hybrid_of_one_tier, 0), None);
    // A line in doubt, without tier.
    let in_doubt = TierFromValues::NoTier(NoTier::InDoubt);
    assert_eq!(worst_tier_found(&in_doubt, 0), None);
}
