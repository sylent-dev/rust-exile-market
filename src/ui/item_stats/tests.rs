//! The stat rows of the item block as a whole, on the test items and on items built for a
//! case: the groups and their order, the notes, the active filters and the filters checked by
//! default.

use super::*;

use crate::filters::StatKey;
use crate::item::trade_copy::as_in_game_trade;
use crate::item::{CopiedItem, ItemState, RollsSource};
use crate::trade::pseudo::Pseudo;
use crate::trade::stat_checks::StatChecks;
use crate::ui::item_stats::fixtures::{
    base_type, checking, default_checks, default_checks_with, explicit_rows, parse, rare_item,
    read_again, rows, rows_of, rows_with, starting_at, stats_of, stats_with, texts,
    with_soul_tether_rolls,
};
use crate::ui::item_stats::model::StatRoll;

#[test]
fn the_note_shows_also_when_the_only_tiers_found_are_those_of_a_line_in_doubt() {
    // A helmet with one modifier, which a prefix and a suffix both roll.
    let helmet = read_again(parse(
        "Item Class: Helmets\nRarity: Rare\nChimeric Visage\nAncestral Tiara\n--------\n\
         Item Level: 82\n--------\n18% increased Rarity of Items found",
    ));

    let texts = texts(&helmet);
    assert_eq!(
        texts[texts.len() - 3..],
        [
            "Explicit",
            "□ 18% increased Rarity of Items found ≥16 [T1 16–19 AffixPrefix / T1 15–18 AffixSuffix]",
            "Trade copy note",
        ]
    );
}

#[test]
fn a_sanctified_item_copied_from_the_in_game_trade_shows_no_tier_and_a_note_of_its_own() {
    let text = include_str!("../../item/test-items/en-owner-trade-rare-helmet-fractured.txt");
    let tiara = read_again(parse(&format!(
        "{}\n--------\nSanctified\n",
        text.trim_end()
    )));
    assert!(tiara.has_state(crate::item::ItemState::Sanctified));

    // Its values can each have left their tier: every line as copied, without affix, tier,
    // bar nor word, its lines not being searched, and a note saying why, in place of the note
    // of the tiers.
    let texts = texts(&tiara);
    let explicit = texts
        .iter()
        .position(|text| text == "Explicit")
        .expect("its explicit modifiers");
    assert_eq!(
        texts[explicit..],
        [
            "Explicit",
            "□ 41% increased Energy Shield ≥37 [Fractured]",
            "□ +34 to maximum Mana ≥31 [Fractured]",
            "□ 98% increased Energy Shield ≥88",
            "□ 18% increased Rarity of Items found ≥16",
            "□ +43% to Fire Resistance ≥39",
            "□ +40% to Cold Resistance ≥36",
            "□ +69 to maximum Energy Shield ≥62 [Desecrated]",
            "Sanctified note",
        ]
    );
    // The advanced copy of a sanctified item writes its tiers: no note.
    let sceptre = parse(include_str!(
        "../../item/test-items/en-owner-rare-sceptre-sanctified.txt"
    ));
    assert!(sceptre.has_state(crate::item::ItemState::Sanctified));
    assert!(!rows(&sceptre).contains(&Row::SanctifiedNote));
}

#[test]
fn a_line_in_doubt_says_so_in_place_of_its_tier_and_the_note_says_when() {
    // Two pure prefixes or their hybrid, the helmet having room for either: no tier is found
    // on it, and the note of the tiers shows all the same, with when a tier is uncertain.
    let helmet = read_again(rare_item(
        "Ancestral Tiara",
        "Helmets",
        "",
        "30% increased Energy Shield\n+30 to maximum Life",
    ));

    let texts = texts(&helmet);
    assert_eq!(
        texts[texts.len() - 5..],
        [
            "Explicit",
            "□ 30% increased Energy Shield ≥27 [TierUncertain]",
            "□ +30 to maximum Life ≥27 [TierUncertain]",
            "Trade copy note",
            "Uncertain tier note",
        ]
    );
}

#[test]
fn a_value_no_modifier_holds_says_no_tier_found_with_its_tooltip() {
    let helmet = |lines| read_again(rare_item("Ancestral Tiara", "Helmets", "", lines));

    // A cold resistance above every tier, next to a tier found: the note of the tiers, without
    // when a tier is uncertain, none being.
    let texts_of = |lines| texts(&helmet(lines));
    let found = texts_of("+38% to Fire Resistance\n+99% to Cold Resistance");
    assert_eq!(
        found[found.len() - 3..],
        [
            "Explicit",
            "□ +99% to Cold Resistance ≥89 [TierNotFound TierNotFoundWhy]",
            "Trade copy note",
        ]
    );
    // Alone: no note, no tier being found from the values.
    let alone = texts_of("+99% to Cold Resistance");
    assert_eq!(
        alone[alone.len() - 2..],
        [
            "Explicit",
            "□ +99% to Cold Resistance ≥89 [TierNotFound TierNotFoundWhy]",
        ]
    );
}

#[test]
fn a_crafted_line_no_modifier_holds_shows_its_origin_alone() {
    let helmet = |lines| read_again(rare_item("Ancestral Tiara", "Helmets", "", lines));
    let texts_of = |lines| texts(&helmet(lines));

    // The game data hold the crafts of the alloys only: "Crafted" says why no tier is found.
    let unheld = texts_of("+99% to Cold Resistance (crafted)");
    assert_eq!(
        unheld[unheld.len() - 2..],
        ["Explicit", "□ +99% to Cold Resistance ≥89 [Crafted]"]
    );
    // An ordinary modifier a craft added finds its tier.
    let found = texts_of("+38% to Cold Resistance (crafted)");
    assert_eq!(
        found[found.len() - 3..],
        [
            "Suffixes 1/3",
            "□ +38% to Cold Resistance ≥34 [0.82 T2 36–40 Crafted]",
            "Trade copy note",
        ]
    );
    // Crafted lines in doubt, two pure prefixes or their hybrid, still say so.
    let in_doubt = texts_of("30% increased Energy Shield (crafted)\n+30 to maximum Life (crafted)");
    assert_eq!(
        in_doubt[in_doubt.len() - 4..],
        [
            "□ 30% increased Energy Shield ≥27 [TierUncertain Crafted]",
            "□ +30 to maximum Life ≥27 [TierUncertain Crafted]",
            "Trade copy note",
            "Uncertain tier note",
        ]
    );
}

#[test]
fn the_open_places_are_a_most_while_a_line_has_no_affix() {
    let resistances =
        "+38% to Fire Resistance\n+38% to Cold Resistance\n+38% to Lightning Resistance";
    let in_doubt = "30% increased Energy Shield\n+30 to maximum Life";
    let shield = "+69 to maximum Energy Shield";
    // The fills of a helmet of these lines, copied from the in-game trade.
    let fills = |lines: &[&str]| -> Vec<String> {
        let helmet = read_again(rare_item(
            "Ancestral Tiara",
            "Helmets",
            "",
            &lines.join("\n"),
        ));
        let is_fill = |text: &String| text.starts_with("Prefixes") || text.starts_with("Suffixes");
        texts(&helmet).into_iter().filter(is_fill).collect()
    };

    // Every affix known: the places left are open.
    assert_eq!(
        fills(&[shield, resistances]),
        ["Prefixes 1/3", "Suffixes 3/3"]
    );
    // Two prefixes left and no suffix, two lines in doubt, which make one modifier at least:
    // one prefix open at most.
    assert_eq!(
        fills(&[shield, resistances, in_doubt]),
        ["Prefixes 1/3 ≤1", "Suffixes 3/3 ≤0"]
    );
    // Two prefixes and a suffix left, a line no modifier holds: each affix its places left at
    // most, two of the three being open at most.
    assert_eq!(
        fills(&[
            shield,
            "+38% to Fire Resistance\n+38% to Cold Resistance",
            "+99% to Lightning Resistance",
        ]),
        ["Prefixes 1/3 ≤2", "Suffixes 2/3 ≤1"]
    );
}

#[test]
fn a_line_whose_tier_isnt_searched_yet_says_nothing() {
    // Copied from the in-game trade, not read again yet, as a magic item whose base the names
    // of the trade site don't tell yet.
    let helmet = rare_item(
        "Ancestral Tiara",
        "Helmets",
        "",
        "30% increased Energy Shield\n+30 to maximum Life",
    );

    let texts = texts(&helmet);
    assert_eq!(
        texts[texts.len() - 3..],
        [
            "Explicit",
            "□ 30% increased Energy Shield ≥27",
            "□ +30 to maximum Life ≥27",
        ]
    );
}

#[test]
fn only_the_tiers_found_from_the_values_have_the_note() {
    // Copied from the in-game trade, not read again yet: no tier found.
    let tiara = parse(include_str!(
        "../../item/test-items/en-owner-trade-rare-helmet-fractured.txt"
    ));
    assert!(!texts(&tiara).contains(&"Trade copy note".to_owned()));
    for text in [
        include_str!("../../item/test-items/en-rare-crossbow-all-modifiers.txt"),
        include_str!("../../item/test-items/en-owner-trade-unique-belt-mutated.txt"),
        include_str!("../../item/test-items/en-normal-helmet.txt"),
    ] {
        let item = parse(text);

        assert!(
            !texts(&item).contains(&"Trade copy note".to_owned()),
            "{text}"
        );
    }
}

#[test]
fn a_unique_copied_from_the_in_game_trade_shows_the_rolls_of_poe2scout_and_a_note() {
    let belt = with_soul_tether_rolls(parse(include_str!(
        "../../item/test-items/en-owner-trade-unique-belt-mutated.txt"
    )));

    assert_eq!(
        texts(&belt),
        [
            "Enchant",
            "□ 15% increased Evasion Rating ≥15",
            "Implicit",
            "■ 16% increased Charm Effect Duration ≥16 [15–20 0.20]",
            // poe2scout writes the plural.
            "■ Has 3 Charm Slots ≥3 [1–3 1.00]",
            "Unique",
            // The Vaal modifier, which poe2scout never holds.
            "□ 14% increased Energy Shield Recovery rate ≥14 [Vaal]",
            "■ +51 to maximum Energy Shield ≥51 [40–60 0.55]",
            // `(5-5)`: it never varies.
            "You lose 5% of maximum Energy Shield per second",
            "Excess Life Recovery from Leech is applied to Energy Shield",
            "Unique rolls note",
        ]
    );
}

#[test]
fn a_rare_shows_its_enchantment_runes_implicit_prefixes_and_suffixes() {
    let crossbow = parse(include_str!(
        "../../item/test-items/en-rare-crossbow-all-modifiers.txt"
    ));

    assert_eq!(
        texts(&crossbow),
        [
            // The base type checked, the item level unchecked at the level of the item.
            "Item",
            "■ Base: Gemini Crossbow",
            "■ Rarity: Rare",
            "□ ItemLevel: 80 ≥80",
            // Corrupted: no socket can be added any more.
            "■ Sockets: 2 ≥2",
            // 90 % of the DPS, the elemental one unchecked.
            "Weapon",
            "■ PhysicalDps: 288 ≥259",
            "□ ElementalDps: 267 ≥240",
            "Enchant",
            // The enchantment and the runes unchecked, with their value.
            "□ 45% increased Elemental Damage with Attacks ≥45",
            "Runes",
            "□ 18% increased Physical Damage ≥18",
            "□ Gain 30 Mana per enemy killed ≥30",
            "Implicit",
            // A line without number: no minimum.
            "□ Loads an additional bolt",
            "Prefixes 3/3",
            // 90 % of the copied value, of the average of two numbers; the damage and
            // the attack speed of the weapon unchecked, since its DPS counts them. Its origin
            // after the range of its tier. Without bar: the crossbow was copied before Path of
            // Exile 2 1.0, which changed the ranges of both damages, and no table holds those
            // it writes (the bar of two numbers: `the_owners_bow_of_1_0_shows_its_rows`).
            "□ Adds 10 to 273 Lightning Damage ≥127 [T2 1–16 · 239–300 Fractured]",
            "□ Adds 24 to 51 Physical Damage ≥34 [T3 23–35 · 39–59]",
            // Not a damage of the weapon: its attacks get it from any item.
            "□ 109% increased Elemental Damage with Attacks ≥98 [0.71 T2 100–119]",
            "Suffixes 3/3",
            // Copied before a tier was added above it: tier 1 then, 7.59 in 5–8.9 now.
            "□ Leeches 7.59% of Physical Damage as Mana ≥6.83 [0.66 T1 7–7.9]",
            "□ Gain 21 Mana per enemy killed ≥19 [0.44 T3 21–27 Desecrated]",
            "□ 18% increased Attack Speed ≥16 [0.93 T1 17–19]",
        ]
    );
}

#[test]
fn a_unique_has_no_pseudo_totals() {
    let unique = parse(
        "Item Class: Rings\nRarity: Unique\nTest Loop\nGold Ring\n--------\n\
         Item Level: 80\n--------\n{ Unique Modifier }\n+52(40-60) to maximum Life\n\
         { Unique Modifier }\n+30(25-35)% to Fire Resistance",
    );

    assert_eq!(
        texts(&unique),
        [
            "Unique",
            "■ +52 to maximum Life ≥52 [40–60 0.60]",
            "■ +30% to Fire Resistance ≥30 [25–35 0.50]",
        ]
    );
}

#[test]
fn an_unrevealed_modifier_is_a_line_of_its_group_and_unchecks_the_other_stats() {
    let english = parse(include_str!(
        "../../item/test-items/en-owner-rare-focus-unrevealed.txt"
    ));
    let french = parse(include_str!(
        "../../item/test-items/fr-rare-focus-unrevealed.txt"
    ));
    assert_eq!(
        texts(&english),
        [
            "Item",
            "■ Base: Plumed Focus",
            "■ Rarity: Rare",
            "□ ItemLevel: 39 ≥39",
            "□ RequiredLevel: 36 ≤36",
            // Searched with its number as minimum.
            "■ UnrevealedModifiers: 1 ≥1",
            // Its 72 of energy shield, without quality, as the trade site compares them.
            "Defences at 20%",
            "□ Defence(EnergyShield): 85 ≥76",
            "Pseudo",
            "□ ElementalResistance: 42 ≥38",
            // Counted in the fill, last of its group, without filter.
            "Prefixes 3/3",
            // Without bar: a focus has no such modifier since Path of Exile 2 1.0, before
            // which it was copied.
            "□ 52% increased Spell Damage ≥47 [T4 45–54]",
            "□ +36 to maximum Energy Shield ≥32 [0.32 T6 36–41]",
            "Unrevealed Prefix",
            "Suffixes 2/3",
            "□ +24% to Cold Resistance ≥22 [0.46 T5 21–25]",
            "□ +18% to Fire Resistance ≥16 [0.31 T6 16–20]",
            "Unrevealed note",
        ]
    );
    let french = texts(&french);
    assert_eq!(french[5], "■ UnrevealedModifiers: 1 ≥1");
    assert_eq!(french[13], "Unrevealed Prefix");
    assert_eq!(french.last().map(String::as_str), Some("Unrevealed note"));
}

#[test]
fn a_weapon_with_an_unrevealed_modifier_starts_with_its_dps_unchecked() {
    let weapon = parse(
        "Item Class: Two Hand Maces\nRarity: Rare\nStorm Fall\nTemple Maul\n--------\n\
         Physical Damage: 10-20\nLightning Damage: 1-59 (lightning)\n\
         Attacks per Second: 1.00\n--------\nItem Level: 80\n--------\n\
         { Prefix Modifier \"Veiled\" }\nDesecrated Prefix",
    );
    assert_eq!(
        texts(&weapon),
        [
            "Item",
            "■ Base: Temple Maul",
            "■ Rarity: Rare",
            "□ ItemLevel: 80 ≥80",
            "■ UnrevealedModifiers: 1 ≥1",
            "Weapon at 20%",
            // An unrevealed prefix can add damage.
            "□ PhysicalDps: 17 ≥15",
            "□ ElementalDps: 30 ≥27",
            "Prefixes 1/3",
            "Unrevealed Prefix",
            "Suffixes 0/3",
            "Unrevealed note",
        ]
    );
}

#[test]
fn a_corrupted_item_has_no_note_and_a_lit_state_tag_counts_among_the_active_filters() {
    let headhunter = parse(
        "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\n\
         Item Level: 80\n--------\n{ Unique Modifier }\n+55(40-60) to maximum Life\n\
         --------\nCorrupted",
    );
    let staff = parse(
        "Item Class: Staves\nRarity: Normal\nChiming Staff\n--------\n\
         Item Level: 82\n--------\nCorrupted",
    );
    let stats = |item| {
        Stats::new(
            item,
            LineFacts {
                copied_lines: &CopiedLines::default(),
                line_stats: &LineStats::default(),
                tier_rolls: &TierRolls::default(),
            },
            base_type(item),
            crate::settings::FilterSettings::default(),
        )
    };

    // The Corrupted tag says what is searched.
    assert_eq!(
        texts(&headhunter),
        ["Unique", "■ +55 to maximum Life ≥55 [40–60 0.75]"]
    );
    let headhunter_stats = Stats {
        item: &headhunter,
        base_type: base_type(&headhunter),
        rows: rows(&headhunter),
    };
    let mut filters = Filters::default();
    assert_eq!(headhunter_stats.active_filters(&filters), 1);
    filters.toggle_state(ItemState::Corrupted);
    assert_eq!(headhunter_stats.active_filters(&filters), 2);
    // A state the item doesn't have isn't counted.
    filters.toggle_state(ItemState::Mirrored);
    assert_eq!(headhunter_stats.active_filters(&filters), 2);
    // An item without modifiers has its filters to show.
    assert!(!stats(&staff).is_empty());
    assert_eq!(
        texts(&staff),
        [
            "Item",
            "■ Base: Chiming Staff",
            "■ Rarity: Normal",
            "■ ItemLevel: 82 ≥82"
        ]
    );
    let orb = parse("Item Class: Stackable Currency\nRarity: Currency\nExalted Orb");
    assert!(stats(&orb).is_empty());
}

#[test]
fn a_line_the_trade_site_cant_search_isnt_a_filter() {
    let unique = parse(
        "Item Class: Boots\nRarity: Unique\nStormtread\nLattice Sandals\n--------\n\
         Item Level: 72\n--------\n\
         { Unique Modifier }\n+52(40-60) to maximum Life\n\
         { Unique Modifier }\nGain 3(2-4) Thunder Charges when you Dodge Roll\n\
         { Unique Modifier }\n20(15-25)% chance to gain Onslaught for 3 seconds when you kill an\n\
         enemy affected by Abyssal Wasting\n\
         { Unique Modifier }\nLife that would be lost by taking Damage is instead Reserved\n\
         until you take no Damage to Life for 5(4-6) seconds",
    );
    let lines = CopiedLines::new(
        unique.language(),
        unique.modifiers(),
        &LineStats::default(),
        None,
    );
    let line_stats = LineStats::new(&unique, unique.modifiers(), None);
    let stats = Stats::new(
        &unique,
        LineFacts {
            copied_lines: &lines,
            line_stats: &line_stats,
            tier_rolls: &TierRolls::default(),
        },
        None,
        crate::settings::FilterSettings::default(),
    );

    assert_eq!(
        texts(&unique),
        [
            "Unique",
            "■ +52 to maximum Life ≥52 [40–60 0.60]",
            // Its roll still shows, without a filter.
            "⊘ Gain 3 Thunder Charges when you Dodge Roll [2–4 0.50]",
            // A stat on two lines is one row, searched by its first line: its field holds the
            // 20, not the 3 its string writes.
            "■ 20% chance to gain Onslaught for 3 seconds when you kill an / enemy affected by \
             Abyssal Wasting ≥20 [15–25 0.50]",
            // Or by the line with its numbers.
            "■ Life that would be lost by taking Damage is instead Reserved / until you take no \
             Damage to Life for 5 seconds ≤5 [4–6 0.50]",
        ]
    );
    let filters = Filters::default();
    assert_eq!(stats.active_filters(&filters), 3);
    let checked: Vec<FilterKey> = stats
        .checked(&filters)
        .into_iter()
        .map(|(key, _)| key)
        .collect();
    let key = |modifier, line| FilterKey::Stat(StatKey { modifier, line });
    assert_eq!(checked, [key(0, 0), key(2, 0), key(3, 1)]);
}

#[test]
fn the_rarity_of_the_item_is_searched_until_the_player_unchecks_it() {
    let ring = parse(
        "Item Class: Rings\nRarity: Magic\nSapphire Ring of the Furnace\n--------\nItem Level: 77",
    );
    let line_stats = LineStats::new(&ring, ring.modifiers(), None);
    let stats = Stats {
        item: &ring,
        base_type: Some("Sapphire Ring"),
        rows: rows_of(&ring, Some("Sapphire Ring")),
    };
    let searches_rarity = |filters: &Filters| {
        line_stats
            .search_filters(&stats.filters(filters))
            .searches_rarity
    };
    let mut filters = Filters::default();

    assert!(searches_rarity(&filters));
    filters.set(
        FilterKey::Rarity,
        Filter {
            checked: false,
            minimum: String::new(),
            maximum: String::new(),
            bounds: None,
        },
    );
    assert!(!searches_rarity(&filters));
    // A unique, searched by its name, and a gem have no filter of their rarity.
    for text in [
        "Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring",
        include_str!("../../item/test-items/en-owner-skill-gem.txt"),
    ] {
        let item = parse(text);
        assert!(
            !rows(&item)
                .iter()
                .any(|row| matches!(row, Row::Stat(stat) if stat.key == FilterKey::Rarity)),
            "{text}"
        );
    }
}

#[test]
fn the_active_filters_count_the_choices_of_the_player() {
    let crossbow = parse(include_str!(
        "../../item/test-items/en-rare-crossbow-all-modifiers.txt"
    ));
    let mut filters = Filters::default();

    let lines = CopiedLines::new(
        crossbow.language(),
        crossbow.modifiers(),
        &LineStats::default(),
        None,
    );
    let line_stats = LineStats::new(&crossbow, crossbow.modifiers(), None);
    let tiers = TierRolls::new(
        crossbow.language(),
        crossbow.modifiers(),
        base_type(&crossbow),
        crossbow.item_level(),
    );
    let stats = Stats::new(
        &crossbow,
        LineFacts {
            copied_lines: &lines,
            line_stats: &line_stats,
            tier_rolls: &tiers,
        },
        base_type(&crossbow),
        crate::settings::FilterSettings::default(),
    );
    let keys: Vec<FilterKey> = stats
        .rows
        .iter()
        .filter_map(|row| match row {
            Row::Stat(stat) => Some(stat.key),
            _ => None,
        })
        .collect();
    let choice = |checked| Filter {
        checked,
        minimum: String::new(),
        maximum: String::new(),
        bounds: None,
    };

    // The base type, the rarity, the sockets and the physical DPS; the item level, the
    // elemental DPS, the enchantment, the two runes, the implicit and the modifiers of a rare
    // unchecked.
    assert_eq!(stats.active_filters(&filters), 4);
    // A rune checked by the player.
    filters.set(keys[7], choice(true));
    assert_eq!(stats.active_filters(&filters), 5);
    // The implicit checked too.
    filters.set(keys[9], choice(true));
    assert_eq!(stats.active_filters(&filters), 6);
    // The rarity unchecked by the player.
    filters.set(FilterKey::Rarity, choice(false));
    assert_eq!(stats.active_filters(&filters), 5);
    // Another item copied: its own filters.
    filters = Filters::default();
    assert_eq!(stats.active_filters(&filters), 4);
}

/// The keys of the filters of the `stats` checked in `filters`.
fn checked_keys_of(stats: &Stats<'_>, filters: &Filters) -> Vec<FilterKey> {
    let checked = stats.checked(filters);
    checked.into_iter().map(|(key, _)| key).collect()
}

#[test]
fn every_stat_is_unchecked_at_once_and_what_the_item_is_stays() {
    use FilterKey::{BaseType, Rarity};
    let property = FilterKey::Property;
    for (text, what_the_item_is) in [
        (
            include_str!("../../item/test-items/en-rare-crossbow-all-modifiers.txt"),
            vec![
                BaseType,
                Rarity,
                property(Property::ItemLevel),
                property(Property::Sockets),
            ],
        ),
        (
            include_str!("../../item/test-items/en-owner-rare-focus-unrevealed.txt"),
            vec![
                BaseType,
                Rarity,
                property(Property::ItemLevel),
                property(Property::RequiredLevel),
                FilterKey::Pseudo(Pseudo::UnrevealedModifiers),
            ],
        ),
        (
            include_str!("../../item/test-items/en-normal-helmet.txt"),
            vec![
                BaseType,
                Rarity,
                property(Property::ItemLevel),
                property(Property::Quality),
            ],
        ),
        (
            include_str!("../../item/test-items/en-owner-rare-waystone.txt"),
            vec![
                Rarity,
                property(Property::ItemLevel),
                property(Property::WaystoneTier),
            ],
        ),
        (
            include_str!("../../item/test-items/en-owner-unique-mace-fixed-values.txt"),
            vec![],
        ),
        (
            include_str!("../../item/test-items/en-owner-skill-gem.txt"),
            vec![property(Property::GemLevel), property(Property::GemSockets)],
        ),
    ] {
        let item = parse(text);
        let stats = stats_of(&item);
        let mut filters = Filters::default();
        for (key, filter) in stats.filters(&filters) {
            filters.set(
                key,
                Filter {
                    checked: true,
                    ..filter
                },
            );
        }

        stats.uncheck_stats(&mut filters);

        assert_eq!(
            checked_keys_of(&stats, &filters),
            what_the_item_is,
            "{text}"
        );
        assert!(!stats.has_checked_stats(&filters), "{text}");
    }
}

#[test]
fn the_stats_unchecked_keep_their_numbers_and_the_choices_on_what_the_item_is_stay() {
    let crossbow = parse(include_str!(
        "../../item/test-items/en-rare-crossbow-all-modifiers.txt"
    ));
    let stats = stats_of(&crossbow);
    let dps = FilterKey::Property(Property::PhysicalDps);
    let mut filters = Filters::default();
    let mut choices = stats.filters(&filters);
    for (key, filter) in &mut choices {
        if *key == dps {
            filter.minimum = "200".to_owned();
        } else if *key == FilterKey::BaseType {
            filter.checked = false;
        }
        filters.set(*key, filter.clone());
    }
    filters.toggle_state(ItemState::Corrupted);
    assert!(stats.has_checked_stats(&filters));

    stats.uncheck_stats(&mut filters);

    // The physical DPS alone was a stat checked.
    for (key, filter) in &mut choices {
        filter.checked &= *key != dps;
    }
    assert_eq!(stats.filters(&filters), choices);
    assert!(filters.is_lit(ItemState::Corrupted));
}

#[test]
fn a_skill_gem_and_a_normal_item_without_line_dps_nor_defence_have_no_stat_to_uncheck() {
    for (text, has_stats) in [
        (
            include_str!("../../item/test-items/en-owner-skill-gem.txt"),
            false,
        ),
        (
            "Item Class: Jewels\nRarity: Normal\nSapphire\n--------\nItem Level: 80",
            false,
        ),
        // The defences of an armour piece, the DPS of a weapon, the implicit of a ring.
        (
            include_str!("../../item/test-items/en-normal-helmet.txt"),
            true,
        ),
        (
            include_str!("../../item/test-items/en-owner-normal-quarterstaff-exceptional.txt"),
            true,
        ),
        (
            include_str!("../../item/test-items/en-owner-normal-ring-implicit.txt"),
            true,
        ),
        (
            include_str!("../../item/test-items/en-owner-rare-waystone.txt"),
            true,
        ),
        (
            include_str!("../../item/test-items/en-unique-focus.txt"),
            true,
        ),
    ] {
        let item = parse(text);
        let stats = stats_of(&item);
        // Every filter of the item checked: its stats among them, when it has any.
        let mut filters = Filters::default();
        for (key, filter) in stats.filters(&filters) {
            let checked = Filter {
                checked: true,
                ..filter
            };
            filters.set(key, checked);
        }
        assert_eq!(stats.has_checked_stats(&filters), has_stats, "{text}");
    }
}

#[test]
fn the_filters_differ_from_their_start_by_a_checkbox_a_number_or_a_lit_tag() {
    let crossbow = parse(include_str!(
        "../../item/test-items/en-rare-crossbow-all-modifiers.txt"
    ));
    let stats = stats_of(&crossbow);
    let (key, start) = stats
        .filters(&Filters::default())
        .into_iter()
        .find(|(key, _)| *key == FilterKey::Property(Property::PhysicalDps))
        .expect("its physical DPS");
    let differs = |choice: Filter| {
        let mut filters = Filters::default();
        filters.set(key, choice);
        stats.differs_from_start(&filters)
    };

    assert!(!stats.differs_from_start(&Filters::default()));
    assert!(differs(Filter {
        checked: false,
        ..start.clone()
    }));
    assert!(differs(Filter {
        minimum: "200".to_owned(),
        ..start.clone()
    }));
    assert!(differs(Filter {
        maximum: "900".to_owned(),
        ..start.clone()
    }));
    // Back to its start by hand.
    assert!(!differs(start));
    // The tag of a state the item has, then of one it doesn't.
    for (state, lit) in [(ItemState::Corrupted, true), (ItemState::Mirrored, false)] {
        let mut filters = Filters::default();
        filters.toggle_state(state);
        assert_eq!(stats.differs_from_start(&filters), lit, "{state:?}");
    }
}

#[test]
fn the_bounds_of_a_filter_which_follow_the_data_are_no_difference_from_its_start() {
    let crossbow = parse(include_str!(
        "../../item/test-items/en-rare-crossbow-all-modifiers.txt"
    ));
    let stats = stats_of(&crossbow);
    let (key, start) = stats
        .filters(&Filters::default())
        .into_iter()
        .find(|(key, _)| *key == FilterKey::Property(Property::ItemLevel))
        .expect("its item level");
    assert!(start.bounds.is_some());
    // Set by the player before the data that bound it came, then back to its start.
    let mut filters = Filters::default();
    filters.set(
        key,
        Filter {
            bounds: None,
            ..start
        },
    );
    assert!(!stats.differs_from_start(&filters));
}

#[test]
fn the_filters_reset_start_at_the_share_of_the_setting_of_the_moment() {
    let crossbow = parse(include_str!(
        "../../item/test-items/en-rare-crossbow-all-modifiers.txt"
    ));
    let mut filters = Filters::default();
    stats_with(&crossbow, starting_at(90)).uncheck_stats(&mut filters);
    let stats = stats_with(&crossbow, starting_at(100));
    assert!(stats.differs_from_start(&filters));

    filters.reset();

    assert!(!stats.differs_from_start(&filters));
    let minimum = stats
        .filters(&filters)
        .into_iter()
        .find(|(key, _)| *key == FilterKey::Property(Property::PhysicalDps))
        .map(|(_, filter)| filter.minimum);
    assert_eq!(minimum.as_deref(), Some("288"));
}

/// The lines of the modifiers of the `stats` checked in `filters`, as the game writes them.
fn checked_lines_of(stats: &Stats<'_>, filters: &Filters) -> Vec<String> {
    let modifiers = stats.item().modifiers();
    stats
        .checked(filters)
        .into_iter()
        .filter_map(|(key, _)| match key {
            FilterKey::Stat(StatKey { modifier, line }) => {
                Some(modifiers[modifier].lines[line].text.clone())
            }
            FilterKey::BaseType
            | FilterKey::Rarity
            | FilterKey::Property(_)
            | FilterKey::Pseudo(_)
            | FilterKey::OpenPlaces(_) => None,
        })
        .collect()
}

/// The player sets the checkbox of the line `text` of the `stats`, in `filters`.
fn set_checked(stats: &Stats<'_>, filters: &mut Filters, text: &str, checked: bool) {
    let modifiers = stats.item().modifiers();
    let (key, filter) = stats
        .filters(filters)
        .into_iter()
        .find(|(key, _)| match key {
            FilterKey::Stat(StatKey { modifier, line }) => {
                modifiers[*modifier].lines[*line].text == text
            }
            FilterKey::BaseType
            | FilterKey::Rarity
            | FilterKey::Property(_)
            | FilterKey::Pseudo(_)
            | FilterKey::OpenPlaces(_) => false,
        })
        .unwrap_or_else(|| panic!("{text}: a line of the item"));
    filters.set(key, Filter { checked, ..filter });
}

#[test]
fn a_change_of_the_tiers_checked_moves_the_lines_the_player_left_and_reset_brings_its_checks() {
    let ring = parse(include_str!(
        "../../item/test-items/en-owner-rare-ring-catalyst.txt"
    ));
    let on = |tiers| stats_with(&ring, checking(tiers));
    let lightning = "Adds 1 to 65 Lightning damage to Attacks";
    let physical = "Adds 8 to 20 Physical Damage to Attacks";
    let mana = "67% increased Mana Regeneration Rate";
    let mut filters = Filters::default();
    let tier_1 = on(CheckedTiers::Tier1);
    assert_eq!(checked_lines_of(&tier_1, &filters), [lightning, mana]);
    // The player unchecks a tier 1.
    set_checked(&tier_1, &mut filters, mana, false);
    assert_eq!(checked_lines_of(&tier_1, &filters), [lightning]);

    // The setting moved to the tiers 1 to 3: the tier 3 they left follows, the line they
    // unchecked stays so.
    let tiers_1_to_3 = on(CheckedTiers::Tiers1To3);
    assert_eq!(
        checked_lines_of(&tiers_1_to_3, &filters),
        [lightning, physical]
    );
    assert!(tiers_1_to_3.differs_from_start(&filters));
    // Back on no tier, where the line unchecked is as it starts; a line they check there
    // stays checked.
    let none = on(CheckedTiers::None);
    assert_eq!(checked_lines_of(&none, &filters), Vec::<String>::new());
    assert!(!none.differs_from_start(&filters));
    set_checked(&none, &mut filters, physical, true);
    assert_eq!(checked_lines_of(&none, &filters), [physical]);
    assert_eq!(checked_lines_of(&tier_1, &filters), [lightning, physical]);

    // Reset brings back the checks of the setting of the moment.
    filters.reset();
    assert_eq!(
        checked_lines_of(&tiers_1_to_3, &filters),
        [lightning, physical, mana]
    );
    assert!(!tiers_1_to_3.differs_from_start(&filters));
}

/// The numbers of the tiers a `roll` draws under its line, the worse of two neighbouring
/// tiers; none for a tier drawn without number.
fn drawn_numbers(roll: Option<&StatRoll<'_>>) -> Vec<Option<u32>> {
    match roll {
        Some(StatRoll::Affix {
            tier: Some(tier), ..
        }) => vec![tier.tier.number],
        Some(StatRoll::Tiers { rows, .. }) => rows.iter().map(|row| row.tier.number).collect(),
        Some(
            StatRoll::Affix { tier: None, .. } | StatRoll::Bar { .. } | StatRoll::WaystoneTier(_),
        )
        | None => Vec::new(),
    }
}

/// The rares of the test items as the session shows them: each as it was copied, its tiers
/// found from its values for a copy from the in-game trade (`false`); and each advanced copy
/// written again as the in-game trade copies it (`true`).
fn rares_shown() -> Vec<(Item, bool)> {
    let shown = |text: &str| {
        let item = Item::parse(&CopiedItem::from_text(text)?).ok()?;
        (item.rarity() == Rarity::Rare).then(|| match item.rolls_source() {
            RollsSource::Values => read_again(item),
            RollsSource::Headers | RollsSource::Prices | RollsSource::Nowhere => item,
        })
    };
    let copied = crate::item::test_items::texts().filter_map(|text| Some((shown(text)?, false)));
    let written_again = crate::item::test_items::texts()
        .filter(|text| text.contains("\n{ "))
        .filter_map(|text| Some((shown(&as_in_game_trade(text)?)?, true)));
    copied.chain(written_again).collect()
}

/// What the setting checks over rares of the test items, on one of its choices.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct TierChecks {
    /// The lines it checks.
    lines: u32,
    /// The rares with such a line.
    rares: u32,
    /// The rares that start with four stat filters or more: a total, a DPS, a defence or a
    /// line checked.
    rares_of_four_filters: u32,
}

impl TierChecks {
    /// What the setting checks on `item`, a rare, on `tiers`, each of its lines compared with
    /// the tiers drawn for it: a line starts checked exactly when a tier is drawn for it, each
    /// of them with a number among `tiers`, and no DPS, defence nor pseudo total checked at
    /// first counts it. A line that starts otherwise is added to `unlike_drawn`, with its item,
    /// `tiers` and how it starts.
    fn of(item: &Item, tiers: CheckedTiers, unlike_drawn: &mut Vec<String>) -> Self {
        let line_stats = LineStats::new(item, item.modifiers(), None);
        let starts_by_tier = !item.has_unrevealed_modifiers() && !item.is_waystone();
        let rows = rows_with(item, base_type(item), checking(tiers));
        let stats: Vec<&Stat<'_>> = rows
            .iter()
            .filter_map(|row| match row {
                Row::Stat(stat) => Some(stat),
                Row::Group(_)
                | Row::UnrevealedNote
                | Row::TradeCopyNote
                | Row::UncertainTierNote
                | Row::SanctifiedNote
                | Row::UniqueRollsNote => None,
            })
            .collect();
        let is_checked =
            |stat: &Stat<'_>| stat.filtering.filter().is_some_and(|filter| filter.checked);
        let checked_sums: Vec<FilterKey> = stats
            .iter()
            .filter(|stat| is_checked(stat) && !matches!(stat.key, FilterKey::Stat(_)))
            .map(|stat| stat.key)
            .collect();
        let mut lines = 0;
        for stat in &stats {
            let FilterKey::Stat(key) = stat.key else {
                continue;
            };
            if stat.filtering.filter().is_none() {
                continue;
            }
            let numbers = numbers_drawn_for(stat, key, &stats);
            let are_among = !numbers.is_empty()
                && numbers
                    .iter()
                    .all(|number| number.is_some_and(|number| tiers.holds(number)));
            let is_counted = checked_sums
                .iter()
                .any(|&sum| line_stats.counts_in(key, sum));
            if is_checked(stat) != (starts_by_tier && are_among && !is_counted) {
                let how = if is_checked(stat) {
                    "checked"
                } else {
                    "unchecked"
                };
                unlike_drawn.push(format!(
                    "{tiers:?}, {}: {} {numbers:?} {how}",
                    item.base_type(),
                    item.modifiers()[key.modifier].lines[key.line].text,
                ));
            }
            lines += u32::from(is_checked(stat));
        }
        let stat_filters = stats
            .iter()
            .filter(|stat| is_checked(stat) && !stat.key.tells_what_the_item_is())
            .count();
        Self {
            lines,
            rares: u32::from(lines > 0),
            rares_of_four_filters: u32::from(stat_filters >= 4),
        }
    }

    /// These checks with those of `other` rares.
    fn with(self, other: Self) -> Self {
        Self {
            lines: self.lines + other.lines,
            rares: self.rares + other.rares,
            rares_of_four_filters: self.rares_of_four_filters + other.rares_of_four_filters,
        }
    }
}

/// The numbers of the tiers drawn for the line `key` of `stat`, among the `stats` of its item:
/// under it, else under the line of its modifier that holds its tier, else under the one that
/// holds the tiers of its two affixes.
fn numbers_drawn_for(stat: &Stat<'_>, key: StatKey, stats: &[&Stat<'_>]) -> Vec<Option<u32>> {
    let of_modifier = |is_held: fn(&StatRoll<'_>) -> bool| {
        stats
            .iter()
            .filter(
                |other| matches!(other.key, FilterKey::Stat(other) if other.modifier == key.modifier),
            )
            .filter(|other| other.roll.as_ref().is_some_and(is_held))
            .map(|other| drawn_numbers(other.roll.as_ref()))
            .find(|numbers| !numbers.is_empty())
    };
    Some(drawn_numbers(stat.roll.as_ref()))
        .filter(|numbers| !numbers.is_empty())
        .or_else(|| of_modifier(|roll| matches!(roll, StatRoll::Affix { .. })))
        .or_else(|| of_modifier(|roll| matches!(roll, StatRoll::Tiers { .. })))
        .unwrap_or_default()
}

/// What the setting checks over the `rares`, on each of its choices, and the lines that start
/// otherwise than the tiers drawn for them say ([`TierChecks::of`]).
fn tier_checks_over(rares: &[&Item]) -> ([TierChecks; 4], Vec<String>) {
    let mut unlike_drawn = Vec::new();
    let checks = CheckedTiers::ALL.map(|tiers| {
        rares
            .iter()
            .map(|item| TierChecks::of(item, tiers, &mut unlike_drawn))
            .fold(TierChecks::default(), TierChecks::with)
    });
    (checks, unlike_drawn)
}

/// The lines drawn with a tier the setting checks and that it leaves unchecked: a tier 1 the
/// copy writes and no table vouches for, which may be the only one (`Upgrades Radius to Large`
/// of the large jewel, which the game no longer rolls alone).
const DRAWN_T1_NEVER_CHECKED: [&str; 3] = [
    "Tier1, Saphir perdu dans le temps: Améliore le Rayon en Grand [Some(1)] unchecked",
    "Tiers1And2, Saphir perdu dans le temps: Améliore le Rayon en Grand [Some(1)] unchecked",
    "Tiers1To3, Saphir perdu dans le temps: Améliore le Rayon en Grand [Some(1)] unchecked",
];

/// Every rare of the test items, in both copies and on every choice of the setting. The rule
/// and the rows read a number from the same functions, but choose the tiers of a line apart
/// from each other: nothing else holds them together.
#[test]
fn a_line_of_a_rare_is_checked_exactly_when_the_tiers_drawn_for_it_are_among_those_chosen() {
    let rares = rares_shown();
    let checks_of = |is_written_again: bool| {
        let rares: Vec<&Item> = rares
            .iter()
            .filter(|(_, written_again)| *written_again == is_written_again)
            .map(|(item, _)| item)
            .collect();
        tier_checks_over(&rares)
    };
    let (as_copied, unlike_drawn) = checks_of(false);
    assert_eq!(unlike_drawn, DRAWN_T1_NEVER_CHECKED);
    let (as_written_again, unlike_drawn) = checks_of(true);
    assert_eq!(unlike_drawn, Vec::<String>::new());

    // Recorded with the rule as it is written, on no tier, on T1, on T1 and T2, then on T1 to
    // T3: over the 48 rares as they were copied, then over the 34 advanced copies written
    // again as the in-game trade copies them, whose tiers are more often in doubt.
    let recorded = |lines, rares, rares_of_four_filters| TierChecks {
        lines,
        rares,
        rares_of_four_filters,
    };
    let written_again = rares.iter().filter(|(_, written_again)| *written_again);
    assert_eq!((rares.len(), written_again.count()), (82, 34));
    assert_eq!(
        as_copied,
        [
            recorded(0, 0, 12),
            recorded(12, 7, 15),
            recorded(23, 13, 20),
            recorded(41, 20, 25),
        ]
    );
    assert_eq!(
        as_written_again,
        [
            recorded(0, 0, 9),
            recorded(2, 2, 9),
            recorded(12, 8, 14),
            recorded(26, 14, 17),
        ]
    );
}

/// The owner's bow of the league of Path of Exile 2 1.0 on the tables of 1.0: each modifier
/// with its bar over every tier of the bow, of two numbers the average of where each falls,
/// its tier and its ranges; the same rows from the in-game trade, every tier found from its
/// values.
#[test]
fn the_owners_bow_of_1_0_shows_its_rows() {
    let (advanced, in_game_trade) = both(include_str!(
        "../../item/test-items/en-owner-1-0-rare-bow-fractured.txt"
    ));
    let bow = [
        "Prefixes 3/3",
        "□ 75% increased Physical Damage ≥68 [0.25 T6 65–84 Fractured]",
        "□ Adds 4 to 8 Fire Damage ≥5 [0.03 T9 4–6 · 7–10]",
        "□ Adds 1 to 4 Cold Damage ≥2 [0.00 T10 1–2 · 3–4]",
        "Suffixes 2/3",
        "□ 12% increased Attack Speed ≥11 [0.50 T3 11–13]",
        "□ Gain 22 Life per enemy killed ≥20 [0.22 T5 19–28]",
    ];

    assert_eq!(explicit_rows(advanced), bow);
    assert_eq!(
        explicit_rows(in_game_trade),
        [bow.as_slice(), &["Trade copy note"]].concat()
    );
}

/// The rows of `text`, an advanced copy, and of the same copied from the in-game trade, its
/// tiers found from its values.
fn both(text: &str) -> (Vec<String>, Vec<String>) {
    (
        texts(&parse(text)),
        texts(&read_again(parse(
            &as_in_game_trade(text).expect("a known copy"),
        ))),
    )
}

#[test]
fn the_ring_of_two_item_rarities_starts_by_their_total_from_both_copies() {
    // Its rarity of 15% from a prefix and of 17% from a suffix, which the in-game trade writes
    // as one line of 32%.
    let copy = include_str!("../../item/test-items/fr-1-0-rare-ring-item-rarity.txt");
    let in_game_trade = as_in_game_trade(copy)
        .expect("a known copy")
        .replace("15% d'Augmentation de la Rareté des Objets cédés\n", "")
        .replace(
            "17% d'Augmentation de la Rareté",
            "32% d'Augmentation de la Rareté",
        );
    // The totals, the rarity the last of them, and the lines of rarity.
    let rarities = |item: &Item| -> Vec<String> {
        texts(item)
            .into_iter()
            .skip_while(|text| text != "Pseudo")
            .filter(|text| {
                [
                    "Pseudo",
                    "ElementalResistance",
                    "ItemRarity",
                    "Rareté des Objets",
                ]
                .iter()
                .any(|part| text.contains(part))
            })
            .collect()
    };

    assert_eq!(
        rarities(&parse(copy)),
        [
            "Pseudo",
            "□ ElementalResistance: 30 ≥27",
            "■ ItemRarity: 32 ≥29",
            "□ 15% d'Augmentation de la Rareté des Objets cédés ≥14 [0.64 T2 12–15]",
            "□ 17% d'Augmentation de la Rareté des Objets cédés ≥15 [0.92 T1 15–18]",
        ]
    );
    assert_eq!(
        rarities(&read_again(parse(&in_game_trade))),
        [
            "Pseudo",
            "□ ElementalResistance: 30 ≥27",
            "■ ItemRarity: 32 ≥29",
            "□ 32% d'Augmentation de la Rareté des Objets cédés ≥29 [TierUncertain]",
        ]
    );
}

#[test]
fn the_owners_rare_items_show_the_same_rows_from_the_in_game_trade() {
    // A fractured suffix among modifiers of several tiers: the same rows from the in-game
    // trade, every tier found from its value.
    let mace = |physical_damage: &'static str| {
        [
            "Prefixes 3/3",
            physical_damage,
            "□ Adds 2 to 6 Cold Damage ≥4 [0.01 T10 2–3 · 4–6]",
            "□ 68% increased Physical Damage ≥61 [0.20 T6 65–84]",
            "Suffixes 3/3",
            "□ Gain 3 Mana per enemy killed ≥3 [0.02 T8 2–3 Fractured]",
            "□ +12% to Critical Damage Bonus ≥11 [0.13 T5 12–13]",
            "□ +3 to Level of all Melee Skills ≥3 [0.33 T3]",
        ]
    };
    let (advanced, in_game_trade) = both(include_str!(
        "../../item/test-items/en-owner-rare-two-hand-mace-fractured.txt"
    ));
    // But one row: the mace was copied before Path of Exile 2 1.0, which changed the ranges of
    // its physical damage. The advanced copy writes those of then, without bar since no table
    // holds them; its values find the T6 of today.
    assert_eq!(
        explicit_rows(advanced),
        mace("□ Adds 12 to 26 Physical Damage ≥17 [T6 11–17 · 20–30]")
    );
    let read_again = mace("□ Adds 12 to 26 Physical Damage ≥17 [0.23 T6 10–16 · 18–28]");
    assert_eq!(
        explicit_rows(in_game_trade),
        [read_again.as_slice(), &["Trade copy note"]].concat()
    );

    // The desecrated modifier of each lord, over its range without tier, in both copies and
    // both languages; the stat of Kurgal written on two lines, one row with its bar.
    for (text, desecrated) in [
        (
            include_str!("../../item/test-items/en-owner-rare-helmet-ulaman.txt"),
            "□ 16% increased Critical Damage Bonus ≥14 [0.43 13–20 Desecrated]",
        ),
        (
            include_str!("../../item/test-items/fr-rare-helmet-ulaman.txt"),
            "□ 16% d'Augmentation du Bonus de Dégâts Critiques ≥14 [0.43 13–20 Desecrated]",
        ),
        (
            include_str!("../../item/test-items/en-owner-rare-focus-kurgal.txt"),
            "□ 23% chance when collecting an Elemental Infusion to gain an / additional \
             Elemental Infusion of the same type ≥21 [0.80 15–25 Desecrated]",
        ),
        (
            include_str!("../../item/test-items/fr-rare-focus-kurgal.txt"),
            "□ Lorsque vous collectez une Infusion élémentaire, vous avez 23% de chances de \
             gagner une / Infusion élémentaire supplémentaire du même type ≥21 [0.80 15–25 \
             Desecrated]",
        ),
        (
            include_str!("../../item/test-items/en-owner-rare-helmet-amanamu.txt"),
            "□ 35% increased Presence Area of Effect ≥32 [1.00 25–35 Desecrated]",
        ),
        (
            include_str!("../../item/test-items/fr-rare-helmet-amanamu.txt"),
            "□ Votre Présence a 35% d'Augmentation de Zone d'effet ≥32 [1.00 25–35 Desecrated]",
        ),
    ] {
        let (advanced, in_game_trade) = both(text);
        assert!(advanced.contains(&desecrated.to_owned()), "{advanced:?}");
        assert!(
            in_game_trade.contains(&desecrated.to_owned()),
            "{in_game_trade:?}"
        );
    }
}

#[test]
fn the_owners_unset_ring_and_helmet_of_amanamu_show_their_rows_from_the_in_game_trade() {
    // The French Unset Ring, rare: its implicit without number, then its modifiers. It was
    // copied before Path of Exile 2 1.0, which writes its mana regeneration `de Taux de
    // Régénération de Mana` in French: no stat is found for the line it wrote then.
    let (advanced, in_game_trade) = both(include_str!(
        "../../item/test-items/fr-rare-ring-implicit.txt"
    ));
    let ring = [
        "Implicit",
        "□ Octroie 1 Emplacement d'Aptitude supplémentaire",
        "Prefixes 2/3",
        "□ +210 au Score de Précision ≥189 [0.45 T3 168–236]",
        "□ +79 de Mana maximal ≥71 [0.41 T7 65–79]",
        "Suffixes 3/3",
        "□ +13% à toutes les Résistances Élémentaires ≥12 [0.77 T2 12–14]",
        "⊘ 49% d'Augmentation du Taux de Régénération de Mana [T3 40–49]",
        "□ +32% à la Résistance au froid ≥29 [0.67 T3 31–35]",
    ];
    let from_implicit = |texts: Vec<String>| -> Vec<String> {
        texts
            .into_iter()
            .skip_while(|text| text != "Implicit")
            .collect()
    };
    assert_eq!(from_implicit(advanced), ring);
    // From the in-game trade, the mana regeneration has no tier: explicit, without affix, a
    // prefix or a suffix open at most.
    assert_eq!(
        from_implicit(in_game_trade),
        [
            "Implicit",
            "□ Octroie 1 Emplacement d'Aptitude supplémentaire",
            "Prefixes 2/3 ≤1",
            "□ +210 au Score de Précision ≥189 [0.45 T3 168–236]",
            "□ +79 de Mana maximal ≥71 [0.41 T7 65–79]",
            "Suffixes 2/3 ≤1",
            "□ +13% à toutes les Résistances Élémentaires ≥12 [0.77 T2 12–14]",
            "□ +32% à la Résistance au froid ≥29 [0.67 T3 31–35]",
            "Explicit",
            "⊘ 49% d'Augmentation du Taux de Régénération de Mana [TierNotFound TierNotFoundWhy]",
            "Trade copy note",
        ]
    );

    // From the in-game trade, the rarity of the helmet of Amanamu, at the top of a prefix and
    // the bottom of a suffix, with room for both: in doubt.
    let (_, in_game_trade) = both(include_str!(
        "../../item/test-items/en-owner-rare-helmet-amanamu.txt"
    ));
    assert_eq!(
        explicit_rows(in_game_trade),
        [
            // One place left, a prefix or a suffix: the rarity, in Explicit, may take either.
            "Prefixes 2/3 ≤1",
            "□ +94 to maximum Mana ≥85 [0.60 T3 90–104]",
            "□ 69% increased Armour and Energy Shield ≥62 [0.64 T3 68–79]",
            "Suffixes 2/3 ≤1",
            "□ +28% to Cold Resistance ≥25 [0.56 T4 26–30]",
            "□ 35% increased Presence Area of Effect ≥32 [1.00 25–35 Desecrated]",
            "Explicit",
            "□ 15% increased Rarity of Items found ≥14 [T2 12–15 AffixPrefix / T1 15–18 \
             AffixSuffix]",
            "Trade copy note",
        ]
    );
}

#[test]
fn the_owners_normal_items_unique_charm_and_gems_show_their_rows() {
    // A normal quarterstaff: its rune, unchecked, and its implicit over its range, without it
    // from the in-game trade.
    let (advanced, in_game_trade) = both(include_str!(
        "../../item/test-items/fr-normal-quarterstaff-rune.txt"
    ));
    let quarterstaff = |implicit: &str| {
        [
            "Item",
            "■ Base: Bâton de combat d'écraseur de crânes",
            "■ Rarity: Normal",
            "■ ItemLevel: 80 ≥80",
            "■ Sockets: 1 ≥1",
            "■ Quality: 25 ≥25",
            "Weapon",
            "■ PhysicalDps: 148 ≥132",
            "□ ElementalDps: 19 ≥16",
            "Runes",
            "□ Ajoute 13 à 16 Dégâts de Feu ≥14.5",
            "Implicit",
            implicit,
        ]
        .map(str::to_owned)
    };
    assert_eq!(
        advanced,
        quarterstaff("■ 27% de chances d'Hébéter au Toucher ≥24 [20–50 0.23]")
    );
    assert_eq!(
        in_game_trade,
        quarterstaff("■ 27% de chances d'Hébéter au Toucher ≥24")
    );
    // The implicit of an Unset Ring, without number: searched without limit, in both copies.
    let (advanced, in_game_trade) = both(include_str!(
        "../../item/test-items/en-owner-normal-ring-implicit.txt"
    ));
    assert_eq!(advanced, in_game_trade);
    assert_eq!(
        advanced[advanced.len() - 2..],
        ["Implicit", "■ Grants 1 additional Skill Slot"]
    );

    // A unique charm: its lines of fixed value without filter, its other line over its range.
    // It was copied before Path of Exile 2 1.0, which writes that line `22% Chance to gain a
    // charge when you kill an enemy`: no stat is found for the one of then, which the trade
    // site can't search, from the in-game trade either.
    let charm = include_str!("../../item/test-items/en-owner-unique-charm.txt");
    assert_eq!(
        texts(&parse(charm)),
        [
            "Implicit",
            "Used when you become Frozen",
            "Unique",
            "⊘ 22% Chance to gain a Charge when you kill an enemy [20–25 0.40]",
            "Energy Shield Recharge starts on use",
        ]
    );
    assert_eq!(
        texts(&parse(&as_in_game_trade(charm).expect("a known copy"))),
        [
            "Implicit",
            "Used when you become Frozen",
            "Unique",
            "⊘ 22% Chance to gain a Charge when you kill an enemy",
            "Energy Shield Recharge starts on use",
        ]
    );

    // An uncut gem, an item of the currency exchange: no filter.
    for text in [
        include_str!("../../item/test-items/en-owner-currency-uncut-gem.txt"),
        include_str!("../../item/test-items/fr-currency-uncut-gem.txt"),
    ] {
        assert_eq!(texts(&parse(text)), Vec::<String>::new(), "{text}");
    }
}

#[test]
fn the_filters_of_an_item_by_default_compare_its_stats_or_ask_for_one() {
    use StatChecks::{Checked, NoneToCheck, Unchecked};

    let file = |name: &str| parse(crate::item::test_items::text(name));

    for (name, expected) in [
        // Its pseudo totals.
        ("en-owner-rare-ring-breach.txt", Checked),
        // Its DPS, which its damage lines count.
        ("en-owner-rare-two-hand-mace-fractured.txt", Checked),
        // Its item rarity and its drop chance.
        ("en-owner-rare-waystone.txt", Checked),
        // A magic item keeps its modifiers checked.
        ("en-magic-mace.txt", Checked),
        // No pseudo total: every modifier unchecked.
        ("en-owner-rare-jewel-time-lost.txt", Unchecked),
        // Only the count of its unrevealed modifiers checked, which compares nothing.
        ("en-owner-rare-focus-unrevealed.txt", Unchecked),
        // Unidentified: no line to check.
        ("en-plain-magic-jewel-unidentified.txt", NoneToCheck),
        // Unidentified, its implicit only, which comes with the base, and its total.
        ("en-plain-rare-ring-unidentified.txt", NoneToCheck),
        // In French, and copied from the in-game trade, without headers.
        ("fr-rare-two-hand-mace-fractured.txt", Checked),
        ("en-owner-trade-rare-bow-mirrored.txt", Checked),
        ("fr-trade-rare-bow-mirrored.txt", Checked),
    ] {
        assert_eq!(default_checks(&file(name)), expected, "{name}");
    }
}

#[test]
fn a_rare_that_only_a_line_of_a_tier_checked_compares_has_filters_that_compare_it() {
    use StatChecks::{Checked, Unchecked};

    // A ring of mana regeneration alone, a tier 1: no total adds it up.
    let ring = parse(
        "Item Class: Rings\nRarity: Rare\nStorm Spiral\nSapphire Ring\n--------\n\
         Item Level: 77\n--------\n\
         { Suffix Modifier \"of Nirvana\" (Tier: 1) }\n\
         67(60-69)% increased Mana Regeneration Rate",
    );
    assert_eq!(default_checks(&ring), Unchecked);
    assert_eq!(
        default_checks_with(&ring, checking(CheckedTiers::Tier1)),
        Checked
    );

    // A rare jewel still asks for a stat: each modifier of one tier only, or of a tier 1 no
    // table holds (the large one).
    for name in [
        "en-owner-rare-jewel-time-lost.txt",
        "fr-rare-jewel-time-lost-large.txt",
    ] {
        let jewel = parse(crate::item::test_items::text(name));
        assert_eq!(
            default_checks_with(&jewel, checking(CheckedTiers::Tiers1To3)),
            Unchecked,
            "{name}"
        );
    }
}

#[test]
fn an_item_whose_lines_the_trade_site_cant_search_has_nothing_to_check() {
    let unknown = rare_item("Ruby", "Jewels", "", "Strange words of a later patch");
    assert_eq!(default_checks(&unknown), StatChecks::NoneToCheck);
}
