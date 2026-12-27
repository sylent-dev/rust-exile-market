//! The filters of the properties of the item, of a waystone and of a gem, of the DPS, of the
//! defences and of the pseudo totals, and the values of the game their fields stay within.

use super::*;
use crate::filters::{Filter, Filters};
use crate::i18n::{Message, Translator};
use crate::item::Defence;
use crate::language::Language;
use crate::roll_difference::CopiedLines;
use crate::tier_rolls::TierRolls;
use crate::trade::stat_checks::StatChecks;
use crate::ui::item_stats::fixtures::{
    base_type, default_checks, default_checks_with, parse, rare_item, row_texts, rows, rows_of,
    rows_with, starting_at, texts, totals_hidden,
};
use crate::ui::item_stats::model::{Filtering, Group, Row};
use crate::ui::item_stats::{LineFacts, Stats};

#[test]
fn a_weapon_mostly_elemental_is_searched_by_its_elemental_dps_too() {
    // With `lines`, its modifiers.
    let weapon = |physical: &str, lightning: &str, lines: &str| {
        parse(&format!(
            "Item Class: Two Hand Maces\nRarity: Rare\nStorm Fall\nTemple Maul\n--------\n\
             Physical Damage: {physical} (augmented)\nLightning Damage: {lightning} (lightning)\n\
             Attacks per Second: 1.00\n--------\nItem Level: 80\n--------\n{lines}"
        ))
    };
    let dps = |item: &Item| -> Vec<String> {
        texts(item)
            .into_iter()
            .filter(|text| text.contains("Dps"))
            .collect()
    };
    let strong = "100% increased Physical Damage";

    // Without quality, its physical DPS of 30 is compared at 35: as much elemental DPS.
    assert_eq!(
        dps(&weapon(
            "20-40",
            "1-69",
            &format!("{strong}\nAdds 1 to 69 Lightning Damage")
        )),
        ["■ PhysicalDps: 35 ≥31", "■ ElementalDps: 35 ≥31"]
    );
    // As much as the physical DPS it shows, and less than the one the trade site compares.
    assert_eq!(
        dps(&weapon(
            "20-40",
            "1-59",
            &format!("{strong}\nAdds 1 to 59 Lightning Damage")
        )),
        ["■ PhysicalDps: 35 ≥31", "□ ElementalDps: 30 ≥27"]
    );
    // 90 % of a small DPS, of 2.5 and not of the 3 shown, rounded down: the weapon
    // passes its own filter.
    assert_eq!(
        dps(&weapon(
            "20-40",
            "1-4",
            &format!("{strong}\nAdds 1 to 4 Lightning Damage")
        )),
        ["■ PhysicalDps: 35 ≥31", "□ ElementalDps: 3 ≥2"]
    );
    // A small line of physical damage: its base reaches 15 at 20 % quality, which its minimum
    // doesn't go beyond, so that every weapon of it may pass; the elemental one, smaller, is
    // checked in its place.
    assert_eq!(
        dps(&weapon(
            "10-20",
            "1-4",
            "20% increased Physical Damage\nAdds 1 to 4 Lightning Damage"
        )),
        ["□ PhysicalDps: 17 ≥15", "■ ElementalDps: 3 ≥2"]
    );
    // Without a line of damage nor of attack speed: the DPS of its base, unchecked.
    assert_eq!(
        dps(&weapon("10-20", "1-59", "+20 to Strength")),
        ["□ PhysicalDps: 17 ≥15", "□ ElementalDps: 30 ≥27"]
    );
}

#[test]
fn a_corrupted_item_counts_each_unrevealed_modifier() {
    let ring = parse(
        "Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring\n--------\n\
         Item Level: 80\n--------\n\
         { Prefix Modifier \"Veiled\" }\nDesecrated Prefix\n\
         { Suffix Modifier \"of the Veil\" }\nDesecrated Suffix\n--------\nCorrupted",
    );
    assert_eq!(
        texts(&ring),
        [
            "Item",
            "■ Base: Ruby Ring",
            "■ Rarity: Rare",
            "□ ItemLevel: 80 ≥80",
            "■ UnrevealedModifiers: 2 ≥2",
            "Prefixes 1/3",
            "Unrevealed Prefix",
            "Suffixes 1/3",
            "Unrevealed Suffix",
            "Unrevealed note",
        ]
    );
}

/// The rows of the Item group of `item`, without its title.
fn item_group(item: &Item) -> Vec<String> {
    item_group_of(item, base_type(item))
}

/// The rows of the Item group of `item` searched by `base_type`, without its title: the
/// base type of a magic item is found among the names of the trade site.
fn item_group_of<'a>(item: &'a Item, base_type: Option<&'a str>) -> Vec<String> {
    let lines = CopiedLines::default();
    let stats = LineStats::new(item, item.modifiers(), None);
    let rows = crate::ui::item_stats::rows(
        item,
        LineFacts {
            copied_lines: &lines,
            line_stats: &stats,
            tier_rolls: &TierRolls::default(),
        },
        base_type,
        crate::settings::FilterSettings::default(),
    );
    row_texts(
        rows.into_iter()
            .skip_while(|row| *row != Row::Group(Group::Item))
            .skip(1)
            .take_while(|row| matches!(row, Row::Stat(_))),
    )
}

#[test]
fn a_normal_item_is_searched_by_its_base_sockets_item_level_and_quality() {
    let shield = parse(include_str!(
        "../../../item/test-items/fr-normal-exceptional-shield.txt"
    ));
    let helmet = parse(include_str!(
        "../../../item/test-items/en-normal-helmet.txt"
    ));
    let targe = parse(
        "Item Class: Shields\nRarity: Normal\nExceptional Mammoth Targe\n--------\n\
         Quality: +24% (augmented)\nArmour: 139 (augmented)\n--------\nItem Level: 82",
    );

    // An exceptional base by its sockets: the trade site doesn't know its name.
    assert_eq!(
        item_group(&shield),
        [
            "■ Base: Targe de mammouth",
            "■ Rarity: Normal",
            "■ ItemLevel: 82 ≥82",
            "■ Sockets: 2 ≥2",
        ]
    );
    assert_eq!(
        item_group(&helmet),
        [
            "■ Base: Divine Crown",
            "■ Rarity: Normal",
            "■ ItemLevel: 81 ≥81",
            "□ Quality: 9 ≥9",
        ]
    );
    // An exceptional base by its quality.
    assert_eq!(
        item_group(&targe),
        [
            "■ Base: Mammoth Targe",
            "■ Rarity: Normal",
            "■ ItemLevel: 82 ≥82",
            "■ Quality: 24 ≥24",
        ]
    );
}

#[test]
fn the_base_type_tells_the_item_class_searched_when_it_is_unchecked() {
    // The class under the base type `base_type` of `item`, when it is unchecked.
    let class_of = |item: &Item, base_type: &str| {
        let lines = CopiedLines::default();
        let stats = LineStats::new(item, item.modifiers(), None);
        let tiers = TierRolls::default();
        crate::ui::item_stats::rows(
            item,
            LineFacts {
                copied_lines: &lines,
                line_stats: &stats,
                tier_rolls: &tiers,
            },
            Some(base_type),
            crate::settings::FilterSettings::default(),
        )
        .into_iter()
        .find_map(|row| match row {
            Row::Stat(Stat {
                text: StatText::BaseType { class, .. },
                ..
            }) => Some(class.map(str::to_owned)),
            _ => None,
        })
    };

    // The item class of the copied text, in its language.
    let armour = parse(include_str!(
        "../../../item/test-items/fr-rare-body-armour.txt"
    ));
    assert_eq!(
        class_of(&armour, armour.base_type()),
        Some(Some("Armures".to_owned()))
    );
    // A magic item, by the base type its name holds.
    let mace = parse(include_str!("../../../item/test-items/en-magic-mace.txt"));
    assert_eq!(
        class_of(&mace, "Temple Maul"),
        Some(Some("Two Hand Maces".to_owned()))
    );
    // A base the game data doesn't know is searched among any base instead.
    let ring = parse("Item Class: Rings\nRarity: Rare\nWoe Loop\nMystery Ring");
    assert_eq!(class_of(&ring, ring.base_type()), Some(None));
}

/// The filter of `property` among the filters of `item`.
fn property_filter_of(item: &Item, property: Property) -> StatFilter {
    rows(item)
        .into_iter()
        .find_map(|row| match row {
            Row::Stat(Stat {
                key: FilterKey::Property(key),
                filtering: Filtering::Filter(filter),
                ..
            }) if key == property => Some(filter),
            _ => None,
        })
        .expect("the filter of the property")
}

/// The value the player types in `half` of the field of `property`, as it is when they
/// leave it.
fn settled(item: &Item, property: Property, half: Half, typed: &str) -> String {
    let mut choice = property_filter_of(item, property).default_choice();
    *choice.text_mut(half) = typed.to_owned();
    choice.settle(half);
    choice.text(half).to_owned()
}

#[test]
fn the_fields_of_the_properties_stay_within_the_values_of_the_game() {
    let crossbow = parse(include_str!(
        "../../../item/test-items/en-rare-crossbow-all-modifiers.txt"
    ));
    let leveling = parse(
        "Item Class: Body Armours\nRarity: Rare\nHate Shell\nWaxed Jacket\n--------\n\
         Quality: +23% (augmented)\nEvasion Rating: 120\n--------\n\
         Requires: Level 40, 30 Dex\n--------\nItem Level: 45",
    );

    assert_eq!(
        settled(&crossbow, Property::ItemLevel, Half::Minimum, "5000"),
        "100"
    );
    assert_eq!(
        settled(&crossbow, Property::ItemLevel, Half::Minimum, "0"),
        "1"
    );
    assert_eq!(
        settled(&crossbow, Property::Sockets, Half::Minimum, "9"),
        "6"
    );
    // Up to the 30 % of an exceptional base or of a Vaal Infuser.
    assert_eq!(
        settled(&leveling, Property::Quality, Half::Minimum, "80"),
        "30"
    );
    assert_eq!(
        settled(&leveling, Property::RequiredLevel, Half::Maximum, "95"),
        "90"
    );
}

#[test]
fn a_property_out_of_the_values_of_the_game_widens_its_field() {
    let item = parse(
        "Item Class: Rings\nRarity: Rare\nStorm Loop\nGold Ring\n--------\n\
         Item Level: 101",
    );

    // Its own value stays; a higher one is brought back to it.
    assert_eq!(
        settled(&item, Property::ItemLevel, Half::Minimum, "101"),
        "101"
    );
    assert_eq!(
        settled(&item, Property::ItemLevel, Half::Minimum, "5000"),
        "101"
    );
}

#[test]
fn the_sockets_are_checked_above_those_of_the_base_or_on_a_corrupted_item() {
    let armour = |sockets: &str, corrupted: &str| {
        parse(&format!(
            "Item Class: Body Armours\nRarity: Rare\nHate Shell\nWaxed Jacket\n--------\n\
             Sockets: {sockets}\n--------\nItem Level: 80\n--------\n\
             {{ Prefix Modifier }}\n+80 to maximum Life{corrupted}"
        ))
    };
    let sockets = |item: &Item| {
        item_group(item)
            .into_iter()
            .find(|text| text.contains("Sockets"))
    };

    // A body armour usually has two.
    assert_eq!(
        sockets(&armour("S S", "")).as_deref(),
        Some("□ Sockets: 2 ≥2")
    );
    assert_eq!(
        sockets(&armour("S S S", "")).as_deref(),
        Some("■ Sockets: 3 ≥3")
    );
    assert_eq!(
        sockets(&armour("S", "\n--------\nCorrupted")).as_deref(),
        Some("■ Sockets: 1 ≥1")
    );
    let none = parse(
        "Item Class: Body Armours\nRarity: Rare\nHate Shell\nWaxed Jacket\n--------\n\
         Item Level: 80\n--------\n{ Prefix Modifier }\n+80 to maximum Life",
    );
    assert_eq!(sockets(&none), None);
}

#[test]
fn an_exceptional_quality_is_checked_except_on_a_rare() {
    let bow = parse(include_str!(
        "../../../item/test-items/en-rare-bow-fractured.txt"
    ));
    let magic = parse(
        "Item Class: Gloves\nRarity: Magic\nVaal Mitts of the Fox\n--------\n\
         Quality: +23% (augmented)\n--------\nItem Level: 70\n--------\n\
         { Suffix Modifier }\n+20 to Dexterity",
    );
    let twenty = parse(
        "Item Class: Gloves\nRarity: Magic\nVaal Mitts of the Fox\n--------\n\
         Quality: +20% (augmented)\n--------\nItem Level: 70\n--------\n\
         { Suffix Modifier }\n+20 to Dexterity",
    );

    // Its bow usually has two sockets; its required level is above 75.
    assert_eq!(
        item_group(&bow),
        [
            "■ Base: Obliterator Bow",
            "■ Rarity: Rare",
            "□ ItemLevel: 81 ≥81",
            "□ Sockets: 2 ≥2",
            "□ Quality: 25 ≥25",
        ]
    );
    assert!(item_group(&magic).contains(&"■ Quality: 23 ≥23".to_owned()));
    assert!(
        !item_group(&twenty)
            .iter()
            .any(|text| text.contains("Quality"))
    );
}

#[test]
fn a_rare_for_leveling_has_its_required_level_as_a_maximum() {
    let ring = |required: u32, item_level: u32| {
        parse(&format!(
            "Item Class: Rings\nRarity: Rare\nHate Loop\nRuby Ring\n--------\n\
             Requires: Level {required}\n--------\nItem Level: {item_level}\n--------\n\
             {{ Prefix Modifier }}\n+30 to maximum Life"
        ))
    };
    let required = |item: &Item| {
        item_group(item)
            .into_iter()
            .find(|text| text.contains("RequiredLevel"))
    };

    assert_eq!(
        required(&ring(40, 45)).as_deref(),
        Some("□ RequiredLevel: 40 ≤40")
    );
    assert_eq!(
        required(&ring(75, 75)).as_deref(),
        Some("□ RequiredLevel: 75 ≤75")
    );
    assert_eq!(required(&ring(40, 80)), None);
    assert_eq!(required(&ring(78, 80)), None);
    // A magic item, even for leveling.
    let magic = parse(
        "Item Class: Rings\nRarity: Magic\nVital Ruby Ring\n--------\n\
         Requires: Level 40\n--------\nItem Level: 45\n--------\n\
         { Prefix Modifier }\n+30 to maximum Life",
    );
    assert_eq!(required(&magic), None);
}

#[test]
fn the_sockets_of_a_base_the_data_doesnt_know_are_checked_only_on_a_corrupted_item() {
    let armour = |corrupted: &str| {
        parse(&format!(
            "Item Class: Body Armours\nRarity: Rare\nHate Shell\nPatch Jacket\n--------\n\
             Sockets: S S S\n--------\nItem Level: 80\n--------\n\
             {{ Prefix Modifier }}\n+80 to maximum Life{corrupted}"
        ))
    };
    let sockets = |item: &Item| {
        item_group(item)
            .into_iter()
            .find(|text| text.contains("Sockets"))
    };

    assert_eq!(sockets(&armour("")).as_deref(), Some("□ Sockets: 3 ≥3"));
    assert_eq!(
        sockets(&armour("\n--------\nCorrupted")).as_deref(),
        Some("■ Sockets: 3 ≥3")
    );
}

#[test]
fn the_quality_of_a_catalyst_is_a_filter_with_its_kind_unchecked() {
    let amulet = parse(include_str!(
        "../../../item/test-items/en-owner-rare-amulet-catalyst.txt"
    ));
    let ring = parse(include_str!(
        "../../../item/test-items/fr-rare-ring-catalyst.txt"
    ));

    assert_eq!(
        item_group(&amulet),
        [
            "■ Base: Gloam Amulet",
            "■ Rarity: Rare",
            "□ ItemLevel: 79 ≥79",
            "□ Mana quality: 40 ≥40",
        ]
    );
    // 20 %, a quality a base of a ring has only from a catalyst, is a filter too.
    assert_eq!(
        item_group(&ring),
        [
            "■ Base: Bague prismatique",
            "■ Rarity: Rare",
            "□ ItemLevel: 82 ≥82",
            "□ Cold quality: 20 ≥20",
        ]
    );
    // Its text says that the trade site searches any kind.
    let catalyst = rows(&amulet)
        .into_iter()
        .find_map(|row| match row {
            Row::Stat(stat) if matches!(stat.text, StatText::CatalystQuality(..)) => {
                Some(stat.text)
            }
            _ => None,
        })
        .expect("the filter of the quality");
    assert_eq!(catalyst.tip(), Some(Message::FilterAnyQualityKind));
}

#[test]
fn the_field_of_the_quality_stays_within_the_highest_quality_of_the_base() {
    // A normal item, whose quality is a filter.
    let normal = |class: &str, base: &str| {
        parse(&format!(
            "Item Class: {class}\nRarity: Normal\n{base}\n--------\n\
             Quality: +10% (augmented)\n--------\nItem Level: 80"
        ))
    };
    let highest = |item: &Item| settled(item, Property::Quality, Half::Minimum, "99");
    assert_eq!(highest(&normal("Bows", "Gemini Bow")), "30");
    assert_eq!(highest(&normal("One Hand Maces", "Flanged Mace")), "40");
    assert_eq!(highest(&normal("Life Flasks", "Ultimate Life Flask")), "23");
    assert_eq!(highest(&normal("Charms", "Ruby Charm")), "23");
    let jewel = parse(
        "Item Class: Jewels\nRarity: Rare\nWoe Spark\nSapphire\n--------\n\
         Quality (Caster Modifiers): +20% (augmented)\n--------\nItem Level: 80",
    );
    assert_eq!(highest(&jewel), "20");
    // A quality above the highest of its base widens its field.
    let bow = parse(
        "Item Class: Bows\nRarity: Normal\nGemini Bow\n--------\n\
         Quality: +45% (augmented)\n--------\nItem Level: 80",
    );
    assert_eq!(highest(&bow), "45");
    assert_eq!(
        highest(&parse(include_str!(
            "../../../item/test-items/en-owner-rare-amulet-catalyst.txt"
        ))),
        "50"
    );
    assert_eq!(
        highest(&parse(include_str!(
            "../../../item/test-items/en-owner-rare-ring-catalyst.txt"
        ))),
        "75"
    );
    // A base the game data doesn't know: the highest quality of any item.
    assert_eq!(highest(&normal("Rings", "Mystery Ring")), "75");
}

#[test]
fn the_quality_of_a_charm_counts_from_10_and_of_a_flask_from_20() {
    let quality = |class: &str, name: &str, base: &str, quality: u32| {
        let item = parse(&format!(
            "Item Class: {class}\nRarity: Magic\n{name}\n--------\n\
             Quality: +{quality}% (augmented)\n--------\nItem Level: 60\n--------\n\
             {{ Suffix Modifier }}\n+10% to Fire Resistance"
        ));
        item_group_of(&item, Some(base))
            .into_iter()
            .find(|text| text.contains("Quality"))
    };
    let charm = |value| quality("Charms", "Ruby Charm of the Fox", "Ruby Charm", value);
    let flask = |value| {
        quality(
            "Life Flasks",
            "Ultimate Life Flask of the Fox",
            "Ultimate Life Flask",
            value,
        )
    };

    assert_eq!(charm(5).as_deref(), Some("□ Quality: 5 ≥5"));
    assert_eq!(charm(10).as_deref(), Some("■ Quality: 10 ≥10"));
    assert_eq!(flask(15), None);
    assert_eq!(flask(20).as_deref(), Some("□ Quality: 20 ≥20"));
    assert_eq!(flask(23).as_deref(), Some("■ Quality: 23 ≥23"));
}

#[test]
fn a_waystone_is_searched_by_its_properties_and_its_tier() {
    // The owner's waystones of tier 12: no filter of the base, the rarity first in the group
    // Item; the tier first in the group of the waystone, checked, from 12 to 12, a bar of the
    // tier under it; then the properties, the item rarity and the drop chance checked, a
    // percentage from 90 % of its value, rounded down, the revives from their number.
    let english = parse(include_str!(
        "../../../item/test-items/en-owner-rare-waystone.txt"
    ));
    let french = parse(include_str!(
        "../../../item/test-items/fr-rare-waystone.txt"
    ));
    let properties = |texts: Vec<String>| -> Vec<String> {
        texts
            .into_iter()
            .take_while(|text| !text.starts_with("Prefixes"))
            .collect()
    };

    assert_eq!(
        properties(texts(&english)),
        [
            "Item",
            "■ Rarity: Rare",
            "□ ItemLevel: 80 ≥80",
            "Waystone",
            "■ WaystoneTier: 12 =12 [Waystone T12]",
            "□ Waystone(Revives): 3 ≥3",
            "■ Waystone(ItemRarity): 11 ≥9",
            "□ Waystone(MonsterRarity): 25 ≥22",
            "□ Waystone(MonsterEffectiveness): 13 ≥11",
            "■ Waystone(DropChance): 50 ≥45",
        ]
    );
    assert_eq!(
        properties(texts(&french)),
        [
            "Item",
            "■ Rarity: Rare",
            "□ ItemLevel: 78 ≥78",
            "Waystone",
            "■ WaystoneTier: 12 =12 [Waystone T12]",
            "□ Waystone(Revives): 2 ≥2",
            "■ Waystone(ItemRarity): 25 ≥22",
            "□ Waystone(PackSize): 9 ≥8",
            "□ Waystone(MonsterRarity): 23 ≥20",
            "■ Waystone(DropChance): 65 ≥58",
        ]
    );

    // A corrupted waystone raised to tier 16, without revives left: a property of zero
    // searches nothing.
    let corrupted = parse(
        "Item Class: Waystones\nRarity: Normal\nWaystone (Tier 16)\n--------\n\
         Revives Available: 0 (augmented)\nItem Rarity: +38% (augmented)\n--------\n\
         Item Level: 82\n--------\nCorrupted",
    );
    assert_eq!(
        properties(texts(&corrupted)),
        [
            "Item",
            "■ Rarity: Normal",
            "■ ItemLevel: 82 ≥82",
            "Waystone",
            "■ WaystoneTier: 16 =16 [Waystone T16]",
            "■ Waystone(ItemRarity): 38 ≥34",
        ]
    );
}

#[test]
fn the_dps_and_the_percentages_of_a_waystone_start_at_the_share_rounded_down() {
    // The rows of `item` with a minimum, the filters starting at `percent`.
    let limited = |item: &Item, percent| -> Vec<String> {
        row_texts(rows_with(item, base_type(item), starting_at(percent)))
            .into_iter()
            .filter(|text| text.contains("Dps") || text.contains("Waystone("))
            .collect()
    };
    let maul = parse(
        "Item Class: Two Hand Maces\nRarity: Rare\nStorm Fall\nTemple Maul\n--------\n\
         Physical Damage: 20-40 (augmented)\nLightning Damage: 1-69 (lightning)\n\
         Attacks per Second: 1.00\n--------\nItem Level: 80\n--------\n\
         100% increased Physical Damage\nAdds 1 to 69 Lightning Damage",
    );
    let waystone = parse(include_str!(
        "../../../item/test-items/en-owner-rare-waystone.txt"
    ));

    // Its physical DPS of 30, compared at 35, and as much elemental DPS.
    assert_eq!(
        limited(&maul, 100),
        ["■ PhysicalDps: 35 ≥35", "■ ElementalDps: 35 ≥35"]
    );
    // 24.5, rounded down.
    assert_eq!(
        limited(&maul, 70),
        ["■ PhysicalDps: 35 ≥24", "■ ElementalDps: 35 ≥24"]
    );
    // The revives keep their number.
    assert_eq!(
        limited(&waystone, 100),
        [
            "□ Waystone(Revives): 3 ≥3",
            "■ Waystone(ItemRarity): 11 ≥11",
            "□ Waystone(MonsterRarity): 25 ≥25",
            "□ Waystone(MonsterEffectiveness): 13 ≥13",
            "■ Waystone(DropChance): 50 ≥50",
        ]
    );
    // 7.7, 17.5, 9.1 and 35, rounded down.
    assert_eq!(
        limited(&waystone, 70),
        [
            "□ Waystone(Revives): 3 ≥3",
            "■ Waystone(ItemRarity): 11 ≥7",
            "□ Waystone(MonsterRarity): 25 ≥17",
            "□ Waystone(MonsterEffectiveness): 13 ≥9",
            "■ Waystone(DropChance): 50 ≥35",
        ]
    );
}

#[test]
fn a_dps_on_a_whole_number_starts_at_it_and_its_base_still_reaches_it() {
    // 30-60 at 1.40 and 20 % quality, 63 a second, which a `f64` works out as 62.999…: its
    // minimum at 100 % is 63, which any Temple Maul reaches at the usual quality.
    let maul = rare_item(
        "Temple Maul",
        "Two Hand Maces",
        "Quality: +20% (augmented)\nPhysical Damage: 30-60 (augmented)\n\
         Attacks per Second: 1.40\n--------\n",
        LIFE_ON_KILL,
    );
    let dps: Vec<String> = row_texts(rows_with(&maul, base_type(&maul), starting_at(100)))
        .into_iter()
        .filter(|text| text.contains("Dps"))
        .collect();

    assert_eq!(dps, ["□ PhysicalDps: 63 ≥63"]);
}

/// Each stat of `item` with a limit, and the value of the item its limit is a share of, if it
/// is: `"■ PhysicalDps: 30 ≥27 · of 30"`, `"□ ItemLevel: 80 ≥80 · -"`.
fn shares_of(item: &Item) -> Vec<String> {
    let rows = rows(item);
    let shares: Vec<_> = rows
        .iter()
        .map(|row| match row {
            Row::Stat(stat) => stat
                .filtering
                .filter()
                .and_then(|filter| filter.limit)
                .map(|limit| limit.share_of.map(|share| share.value)),
            _ => None,
        })
        .collect();
    row_texts(rows)
        .into_iter()
        .zip(shares)
        .filter_map(|(text, share)| {
            let share = share?.map_or("-".to_owned(), |value| format!("of {value}"));
            Some(format!("{text} · {share}"))
        })
        .collect()
}

/// A Temple Maul of 30.5 physical DPS, shown 31, at 20 % of quality: compared as it is.
fn maul_of_a_dps_with_decimals() -> Item {
    parse(
        "Item Class: Two Hand Maces\nRarity: Rare\nStorm Fall\nTemple Maul\n--------\n\
         Quality: +20% (augmented)\nPhysical Damage: 20-41 (augmented)\n\
         Attacks per Second: 1.00\n--------\n\
         Item Level: 80\n--------\n100% increased Physical Damage",
    )
}

#[test]
fn a_dps_with_decimals_is_shown_and_told_by_its_tooltip_rounded_as_the_item_block_shows_it() {
    // Shown 31 and told of 31; its minimum, 27, is the same from 30.5 or 31.
    let dps: Vec<String> = shares_of(&maul_of_a_dps_with_decimals())
        .into_iter()
        .filter(|text| text.contains("Dps"))
        .collect();

    assert_eq!(dps, ["■ PhysicalDps: 31 ≥27 · of 31"]);
}

#[test]
fn the_minimum_of_a_dps_with_decimals_starts_from_its_dps_so_that_the_weapon_passes_it() {
    // At 100 %, 30.5 rounded down, not the 31 shown, which the weapon wouldn't reach.
    let maul = maul_of_a_dps_with_decimals();
    let dps: Vec<String> = row_texts(rows_with(&maul, base_type(&maul), starting_at(100)))
        .into_iter()
        .filter(|text| text.contains("Dps"))
        .collect();

    assert_eq!(dps, ["■ PhysicalDps: 31 ≥30"]);
}

#[test]
fn the_filters_at_a_share_of_the_item_tell_its_value_and_the_others_dont() {
    let maul = parse(
        "Item Class: Two Hand Maces\nRarity: Rare\nStorm Fall\nTemple Maul\n--------\n\
         Physical Damage: 20-40 (augmented)\nAttacks per Second: 1.00\n--------\n\
         Item Level: 80\n--------\n100% increased Physical Damage\n+12% to Fire Resistance",
    );
    let waystone = parse(include_str!(
        "../../../item/test-items/en-owner-rare-waystone.txt"
    ));
    let unique = parse(
        "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\n\
         Item Level: 80\n--------\n{ Unique Modifier }\n+55(40-60) to maximum Life",
    );

    // The item level starts at the value of the item, not at a share of it.
    assert_eq!(
        shares_of(&maul),
        [
            "□ ItemLevel: 80 ≥80 · -",
            "■ PhysicalDps: 35 ≥31 · of 35",
            "■ ElementalResistance: 12 ≥11 · of 12",
            "□ 100% increased Physical Damage ≥90 · of 100",
            "□ +12% to Fire Resistance ≥11 · of 12",
        ]
    );
    let waystone_shares: Vec<_> = shares_of(&waystone)
        .into_iter()
        .filter(|text| text.contains("Waystone"))
        .collect();
    // The tier, from that tier to that tier, and the revives keep their number.
    assert_eq!(
        waystone_shares,
        [
            "■ WaystoneTier: 12 =12 [Waystone T12] · -",
            "□ Waystone(Revives): 3 ≥3 · -",
            "■ Waystone(ItemRarity): 11 ≥9 · of 11",
            "□ Waystone(MonsterRarity): 25 ≥22 · of 25",
            "□ Waystone(MonsterEffectiveness): 13 ≥11 · of 13",
            "■ Waystone(DropChance): 50 ≥45 · of 50",
        ]
    );
    assert_eq!(
        shares_of(&unique),
        ["■ +55 to maximum Life ≥55 [40–60 0.75] · -"]
    );
}

#[test]
fn a_waystone_whose_tier_cant_be_read_keeps_the_filter_of_its_base() {
    // A base of the class of the waystones that writes no tier, as a patch could add: searched
    // by its base type, never among every tier.
    let waystone = parse(
        "Item Class: Waystones\nRarity: Normal\nStrange Waystone\n--------\n\
         Item Rarity: +11% (augmented)\n--------\nItem Level: 80",
    );
    assert_eq!(
        texts(&waystone),
        [
            "Item",
            "■ Base: Strange Waystone",
            "■ Rarity: Normal",
            "■ ItemLevel: 80 ≥80",
            "Waystone",
            "■ Waystone(ItemRarity): 11 ≥9",
        ]
    );
}

#[test]
fn the_tier_of_a_waystone_alone_doesnt_compare_the_item() {
    // Its tier narrows the waystones of the league, not the ones of its tier: with its
    // properties left unchecked, the price block asks for a stat to estimate it.
    let waystone = parse(
        "Item Class: Waystones\nRarity: Rare\nGrim Path\nWaystone (Tier 12)\n--------\n\
         Revives Available: 3 (augmented)\nMonster Rarity: +25% (augmented)\n--------\n\
         Item Level: 80\n--------\n{ Prefix Modifier \"Painful\" (Tier: 1) }\n\
         18(15-19)% increased Monster Damage",
    );
    assert_eq!(
        texts(&waystone)[..6],
        [
            "Item",
            "■ Rarity: Rare",
            "□ ItemLevel: 80 ≥80",
            "Waystone",
            "■ WaystoneTier: 12 =12 [Waystone T12]",
            "□ Waystone(Revives): 3 ≥3",
        ]
    );
    assert_eq!(default_checks(&waystone), StatChecks::Unchecked);
}

/// The query sent for the waystone copied as `text`, of `base_type`, its filter of the tier
/// set by the player to `tier` (its minimum, its maximum, checked) when given.
fn waystone_query(
    text: &str,
    base_type: &str,
    tier: Option<(&str, &str, bool)>,
) -> serde_json::Value {
    let item = parse(text);
    let lines = CopiedLines::new(
        item.language(),
        item.modifiers(),
        &LineStats::default(),
        None,
    );
    let line_stats = LineStats::new(&item, item.modifiers(), None);
    let tiers = TierRolls::new(
        item.language(),
        item.modifiers(),
        Some(base_type),
        item.item_level(),
    );
    let stats = Stats::new(
        &item,
        LineFacts {
            copied_lines: &lines,
            line_stats: &line_stats,
            tier_rolls: &tiers,
        },
        Some(base_type),
        crate::settings::FilterSettings::default(),
    );
    let mut filters = Filters::default();
    if let Some((minimum, maximum, checked)) = tier {
        let key = FilterKey::Property(Property::WaystoneTier);
        let (_, mut filter) = stats
            .filters(&filters)
            .into_iter()
            .find(|(filter, _)| *filter == key)
            .expect("the filter of the tier");
        minimum.clone_into(&mut filter.minimum);
        maximum.clone_into(&mut filter.maximum);
        filter.checked = checked;
        filters.set(key, filter);
    }
    let target = link::target(&item, None, None).expect("a target");
    match link::query(
        &item,
        &target,
        line_stats.search_filters(&stats.filters(&filters)),
        crate::trade::query::Sellers::default(),
    ) {
        crate::trade::query::Query::Items(items) => items.to_json(),
        crate::trade::query::Query::Exchange(_) => panic!("an item search"),
    }
}

#[test]
fn a_waystone_searches_its_tier_and_its_checked_properties() {
    // From the copied waystone to the query sent: the category of the waystones, its tier from
    // 12 to 12, as many offers as its base type (checked on the trade site on 2026-11-18); the
    // item rarity and the drop chance among the endgame filters; no modifier.
    for (text, base_type, item_rarity, drop_chance) in [
        (
            include_str!("../../../item/test-items/en-owner-rare-waystone.txt"),
            "Waystone (Tier 12)",
            9.0,
            45.0,
        ),
        (
            include_str!("../../../item/test-items/fr-rare-waystone.txt"),
            "Pierre de téléportation (Palier 12)",
            22.0,
            58.0,
        ),
    ] {
        let json = waystone_query(text, base_type, None);
        assert!(json["query"].get("type").is_none(), "{json}");
        assert_eq!(
            json["query"]["filters"]["type_filters"]["filters"]["category"],
            serde_json::json!({ "option": "map.waystone" })
        );
        assert_eq!(
            json["query"]["filters"]["map_filters"],
            serde_json::json!({ "filters": {
                "map_tier": { "min": 12.0, "max": 12.0 },
                "map_iir": { "min": item_rarity },
                "map_bonus": { "min": drop_chance }
            } })
        );
        assert!(json["query"].get("stats").is_none(), "{json}");
    }
}

#[test]
fn the_tier_of_a_waystone_is_searched_as_the_player_widens_it() {
    let query = |minimum, maximum, checked| {
        waystone_query(
            include_str!("../../../item/test-items/en-owner-rare-waystone.txt"),
            "Waystone (Tier 12)",
            Some((minimum, maximum, checked)),
        )
    };
    let map_filters = |tier: Option<serde_json::Value>| {
        let mut filters =
            serde_json::json!({ "map_iir": { "min": 9.0 }, "map_bonus": { "min": 45.0 } });
        if let Some(tier) = tier {
            filters["map_tier"] = tier;
        }
        serde_json::json!({ "filters": filters })
    };

    // From 11, of any tier above.
    assert_eq!(
        query("11", "", true)["query"]["filters"]["map_filters"],
        map_filters(Some(serde_json::json!({ "min": 11.0 })))
    );
    // A tier beyond the highest, brought back to it.
    assert_eq!(
        query("11", "20", true)["query"]["filters"]["map_filters"],
        map_filters(Some(serde_json::json!({ "min": 11.0, "max": 16.0 })))
    );
    // Unchecked: any waystone, of any tier.
    let json = query("12", "12", false);
    assert_eq!(json["query"]["filters"]["map_filters"], map_filters(None));
    assert_eq!(
        json["query"]["filters"]["type_filters"]["filters"]["category"],
        serde_json::json!({ "option": "map.waystone" })
    );
}

#[test]
fn the_filter_of_a_waystone_property_writes_its_value_as_the_game() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);
    let text = |property, value, i18n| {
        StatText::Property(Property::Waystone(property), value)
            .text(i18n)
            .into_owned()
    };

    assert_eq!(
        text(WaystoneProperty::ItemRarity, 11.0, &english),
        "Item rarity: +11%"
    );
    assert_eq!(
        text(WaystoneProperty::Revives, 3.0, &english),
        "Revives available: 3"
    );
    assert_eq!(
        text(WaystoneProperty::DropChance, 65.0, &french),
        "Chances de trouver des pierres de téléportation\u{a0}: +65%"
    );
    // A zero, as the tooltip of an offer writes a property it lacks, and a negative value,
    // without a sign of their own.
    assert_eq!(
        text(WaystoneProperty::PackSize, 0.0, &english),
        "Pack size: 0%"
    );
    assert_eq!(
        text(WaystoneProperty::ItemRarity, -5.0, &english),
        "Item rarity: -5%"
    );
    assert_eq!(
        text(WaystoneProperty::Revives, 0.0, &english),
        "Revives available: 0"
    );
}

#[test]
fn a_skill_gem_is_searched_by_its_level_quality_and_sockets() {
    // The owner's gem of level 2: its level checked, its 2 sockets, which every gem has, not.
    for text in [
        include_str!("../../../item/test-items/en-owner-skill-gem.txt"),
        include_str!("../../../item/test-items/fr-skill-gem.txt"),
    ] {
        assert_eq!(
            texts(&parse(text)),
            ["Gem", "■ GemLevel: 2 ≥2", "□ GemSockets: 2 ≥2"],
            "{text}"
        );
    }
    // The quality checked from 16 %, the sockets from 3, the level always.
    let gem = |level: u32, quality: u32, sockets: usize| {
        let sockets = "G ".repeat(sockets);
        parse(&format!(
            "Item Class: Skill Gems\nRarity: Gem\nComet\n--------\nSpell, AoE, Cold\n\
             Level: {level}\nQuality: +{quality}% (augmented)\n--------\nSockets: {sockets}"
        ))
    };
    assert_eq!(
        texts(&gem(15, 12, 3)),
        [
            "Gem",
            "■ GemLevel: 15 ≥15",
            "□ Quality: 12 ≥12",
            "■ GemSockets: 3 ≥3"
        ]
    );
    assert_eq!(
        texts(&gem(20, 16, 2)),
        [
            "Gem",
            "■ GemLevel: 20 ≥20",
            "■ Quality: 16 ≥16",
            "□ GemSockets: 2 ≥2"
        ]
    );
    // The fields within the levels, qualities and sockets of a gem, widened to hold a value
    // beyond them.
    let bounds = |item: &Item| -> Vec<(f64, f64)> {
        rows(item)
            .into_iter()
            .filter_map(|row| match row {
                Row::Stat(stat) => {
                    let bounds = stat.filtering.filter()?.limit?.bounds?;
                    Some((bounds.min, bounds.max))
                }
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        bounds(&gem(21, 23, 5)),
        [(1.0, 21.0), (0.0, 23.0), (0.0, 5.0)]
    );
    assert_eq!(
        bounds(&gem(22, 25, 6)),
        [(1.0, 22.0), (0.0, 25.0), (0.0, 6.0)]
    );
    // A quality of zero searches nothing: no filter.
    assert_eq!(
        texts(&gem(15, 0, 2)),
        ["Gem", "■ GemLevel: 15 ≥15", "□ GemSockets: 2 ≥2"]
    );
}

#[test]
fn the_search_of_a_skill_gem_sends_its_name_and_its_checked_properties() {
    for (text, name) in [
        (
            include_str!("../../../item/test-items/en-owner-skill-gem.txt"),
            "Flame Wall",
        ),
        (
            include_str!("../../../item/test-items/fr-skill-gem.txt"),
            "Mur de flammes",
        ),
    ] {
        let item = parse(text);
        let lines = CopiedLines::default();
        let line_stats = LineStats::new(&item, item.modifiers(), None);
        let tiers = TierRolls::default();
        let target = link::target(&item, None, None).expect("a target");
        assert_eq!(target, link::TradeTarget::Base { base_type: name });
        let stats = Stats::new(
            &item,
            LineFacts {
                copied_lines: &lines,
                line_stats: &line_stats,
                tier_rolls: &tiers,
            },
            target.base_type(),
            crate::settings::FilterSettings::default(),
        );
        let crate::trade::query::Query::Items(query) = link::query(
            &item,
            &target,
            line_stats.search_filters(&stats.filters(&Filters::default())),
            crate::trade::query::Sellers::default(),
        ) else {
            panic!("an item search");
        };
        let json = query.to_json();

        // Its level, checked; its 2 sockets, unchecked, aren't sent; no base type filter.
        assert_eq!(json["query"]["type"], name, "{json}");
        assert_eq!(
            json["query"]["filters"]["misc_filters"],
            serde_json::json!({ "filters": {
                "gem_level": { "min": 2.0 },
                "corrupted": { "option": "false" }
            } }),
            "{json}"
        );
        assert_eq!(
            json["query"]["filters"]["type_filters"],
            serde_json::json!({ "filters": { "rarity": { "option": "nonunique" } } }),
            "{json}"
        );
    }
}

#[test]
fn a_support_gem_without_level_has_no_filter() {
    let support = "Item Class: Support Gems\nRarity: Gem\nFire Penetration I\n--------\n\
                   Support, Fire\n--------\nRequires: Level 5";
    assert_eq!(texts(&parse(support)), Vec::<String>::new());
}

/// A rare item of `base`, of the item `class`, as the advanced copy writes it: its `implicit`
/// line under its header, then each of its modifier `lines` under the header of a prefix (what
/// a filter compares doesn't depend on the affix).
fn advanced_rare(base: &str, class: &str, implicit: &str, lines: &str) -> Item {
    let modifiers = lines
        .lines()
        .map(|line| format!("{{ Prefix Modifier }}\n{line}"))
        .collect::<Vec<_>>()
        .join("\n");
    parse(&format!(
        "Item Class: {class}\nRarity: Rare\nGale Coil\n{base}\n--------\n\
         Item Level: 80\n--------\n{{ Implicit Modifier }}\n{implicit}\n--------\n{modifiers}"
    ))
}

/// A line no pseudo total nor DPS counts, to check on a rare.
const LIFE_ON_KILL: &str = "Gain 35 Life per enemy killed";

#[test]
fn a_total_that_the_lines_of_the_base_reach_compares_nothing() {
    use StatChecks::{Checked, Unchecked};

    // A Prismatic Ring, its implicit +8(7-10)% to all Elemental Resistances, with `lines`.
    let ring = |lines: &str| {
        let implicit = "+8(7-10)% to all Elemental Resistances";
        advanced_rare("Prismatic Ring", "Rings", implicit, lines)
    };
    // Its resistance from its implicit only, which every Prismatic Ring has.
    let alone = ring(&format!("+125 to Evasion Rating\n{LIFE_ON_KILL}"));
    assert_eq!(default_checks(&alone), Unchecked);
    // A small resistance on top, 32 in all: its minimum of 29 within the 30 of the best roll
    // of the implicit.
    let small = ring(&format!("+8% to Cold Resistance\n{LIFE_ON_KILL}"));
    assert_eq!(default_checks(&small), Unchecked);
    // 34 in all: its minimum of 31 beyond the best roll, within the 36 it gives with the
    // usual quality of a catalyst, which any Prismatic Ring may have.
    let catalysed = ring(&format!("+10% to Cold Resistance\n{LIFE_ON_KILL}"));
    assert_eq!(default_checks(&catalysed), Unchecked);
    assert_eq!(default_checks(&ring("+40% to Cold Resistance")), Checked);
    // Copied from the in-game trade, its implicit without range: its best roll unknown, so
    // that no resistance on top compares it.
    let traded = rare_item(
        "Prismatic Ring",
        "Rings",
        "",
        &format!(
            "+8% to all Elemental Resistances (implicit)\n--------\n+40% to Cold Resistance\n{LIFE_ON_KILL}"
        ),
    );
    assert_eq!(default_checks(&traded), Unchecked);
    // In the advanced copy, a number without range is a fixed value, its best roll: 10 of
    // Strength, 12 with a catalyst, under the minimum of 20 of its total of 22.
    let fixed = advanced_rare(
        "Prismatic Ring",
        "Rings",
        "+10 to Strength",
        "+12 to Strength",
    );
    assert_eq!(default_checks(&fixed), Checked);
    // The quality of an armour raises its defences, not its implicit: 80 of Life at its best
    // roll, under the minimum of 87 of its total of 97 (96 with a catalyst).
    let armour = advanced_rare(
        "Ancestral Mail",
        "Body Armours",
        "+65(60-80) to maximum Life",
        "+32 to maximum Life",
    );
    assert_eq!(default_checks(&armour), Checked);
    // A rune goes on any item of the base: a total it alone gives compares nothing.
    let helmet = rare_item(
        "Hunter Hood",
        "Helmets",
        "",
        &format!("+12% to Fire Resistance (rune)\n--------\n{LIFE_ON_KILL}"),
    );
    assert_eq!(default_checks(&helmet), Unchecked);
}

#[test]
fn whether_a_total_or_a_dps_compares_the_item_is_told_at_the_share_its_filters_start_at() {
    use StatChecks::{Checked, Unchecked};

    // A Prismatic Ring, 40 of resistance in all: its implicit reaches 36 with the usual
    // quality of a catalyst, beyond the minimum of 36 at 90 %, under the 40 of 100 %.
    let ring = advanced_rare(
        "Prismatic Ring",
        "Rings",
        "+8(7-10)% to all Elemental Resistances",
        &format!("+16% to Cold Resistance\n{LIFE_ON_KILL}"),
    );
    // A Temple Maul whose base reaches 27 of DPS with its attack speed: its DPS, compared at
    // 28.6, has a minimum of 25 at 90 %, of 28 at 100 %.
    let maul = rare_item(
        "Temple Maul",
        "Two Hand Maces",
        "Physical Damage: 17-28 (augmented)\nAttacks per Second: 1.10 (augmented)\n--------\n",
        &format!(
            "10% increased Attack Speed (implicit)\n--------\n\
             10% increased Physical Damage\n{LIFE_ON_KILL}"
        ),
    );

    for item in [&ring, &maul] {
        assert_eq!(default_checks_with(item, starting_at(70)), Unchecked);
        assert_eq!(default_checks(item), Unchecked);
        assert_eq!(default_checks_with(item, starting_at(100)), Checked);
    }
}

#[test]
fn a_dps_that_the_base_of_a_weapon_reaches_compares_nothing() {
    use StatChecks::{Checked, Unchecked};

    let maul = |top: &str, lines: &str| {
        rare_item(
            "Temple Maul",
            "Two Hand Maces",
            &format!("{top}\n--------\n"),
            lines,
        )
    };
    // A small line of physical damage: its base reaches the minimum at 20 % quality.
    let small = maul(
        "Physical Damage: 10-20 (augmented)\nAttacks per Second: 1.00",
        &format!("20% increased Physical Damage\n{LIFE_ON_KILL}"),
    );
    assert_eq!(default_checks(&small), Unchecked);
    // An attack speed of its base, implicit: every Temple Maul has it. Its DPS reaches
    // 22.5 / 1.1 × 1.2 × 1.10 = 27, beyond the minimum of 25 (24.5 with its implicit left
    // out).
    let fast = maul(
        "Physical Damage: 17-28 (augmented)\nAttacks per Second: 1.10 (augmented)",
        &format!(
            "10% increased Attack Speed (implicit)\n--------\n\
             10% increased Physical Damage\n{LIFE_ON_KILL}"
        ),
    );
    assert_eq!(default_checks(&fast), Unchecked);

    let projectiles = "+3 to Level of all Projectile Skills";
    let bow = |top: &str, lines: &str| {
        let top = format!("Physical Damage: 40-90\n{top}Attacks per Second: 1.20\n--------\n");
        rare_item("Gemini Bow", "Bows", &top, lines)
    };
    // Without a line of damage nor of attack speed: the DPS of its base.
    assert_eq!(default_checks(&bow("", projectiles)), Unchecked);
    // A rune goes on any bow: the elemental DPS it alone gives compares nothing.
    let runed = bow(
        "Fire Damage: 5-10 (fire)\n",
        &format!("Adds 5 to 10 Fire Damage (rune)\n--------\n{projectiles}"),
    );
    assert_eq!(default_checks(&runed), Unchecked);
    // A strong rune and a small modifier: 31 of elemental damage a hit, 37.2 a second, its
    // minimum of 33 within the 34.8 the bow reaches with its rune alone.
    let strong_rune = bow(
        "Fire Damage: 26-32 (fire)\nCold Damage: 1-3 (cold)\n",
        &format!(
            "Adds 26 to 32 Fire Damage (rune)\n--------\nAdds 1 to 3 Cold Damage\n{projectiles}"
        ),
    );
    assert_eq!(default_checks(&strong_rune), Unchecked);
    // As much from a modifier as from the rune: 58 a hit, its minimum of 62 beyond 34.8.
    let strong_modifier = bow(
        "Fire Damage: 26-32 (fire)\nCold Damage: 26-32 (cold)\n",
        "Adds 26 to 32 Fire Damage (rune)\n--------\nAdds 26 to 32 Cold Damage",
    );
    assert_eq!(default_checks(&strong_modifier), Checked);
}

/// The group of `item` that `is_group` tells, its title then its filters; nothing without the
/// group.
fn group_rows(item: &Item, is_group: fn(Group) -> bool) -> Vec<String> {
    let mut rows = rows(item)
        .into_iter()
        .skip_while(|row| !matches!(row, Row::Group(group) if is_group(*group)));
    let title = rows.next();
    row_texts(
        title
            .into_iter()
            .chain(rows.take_while(|row| matches!(row, Row::Stat(_)))),
    )
}

/// The group of the DPS of `item`, a weapon.
fn weapon_rows(item: &Item) -> Vec<String> {
    group_rows(item, |group| matches!(group, Group::Weapon { .. }))
}

/// The owner's rare mace, without quality: 118 to 175 of physical damage and 2 to 6 of cold
/// damage, at 1.10 attacks per second.
const MACE: &str =
    include_str!("../../../item/test-items/en-owner-rare-two-hand-mace-fractured.txt");

#[test]
fn the_physical_dps_under_the_usual_quality_is_searched_as_the_trade_site_compares_it() {
    // 117.5 × 1.2 = 141 and 174.5 × 1.2 = 209.4: a hit of 175 at 1.10, 192.5 a second where
    // the mace shows 161, from 90 % of it, rounded down; its elemental DPS, 4.4, has no
    // quality.
    assert_eq!(
        weapon_rows(&parse(MACE)),
        [
            "Weapon at 20%",
            "■ PhysicalDps: 193 ≥173",
            "□ ElementalDps: 4 ≥3",
        ]
    );
    // A French crossbow, 72 to 201 at 1.50: 85 to 240, 243.75 a second.
    let crossbow = parse(include_str!(
        "../../../item/test-items/fr-1-0-rare-crossbow.txt"
    ));
    assert_eq!(
        weapon_rows(&crossbow),
        ["Weapon at 20%", "■ PhysicalDps: 244 ≥219"]
    );
    // A maul at 10 % of quality, 20 to 40 at 1.00: 19.5 × 120 / 110 = 21.3 and
    // 39.5 × 120 / 110 = 43.1, a hit of 32.
    let maul = rare_item(
        "Temple Maul",
        "Two Hand Maces",
        "Quality: +10% (augmented)\nPhysical Damage: 20-40 (augmented)\n\
         Attacks per Second: 1.00\n--------\n",
        &format!("100% increased Physical Damage\n{LIFE_ON_KILL}"),
    );
    assert_eq!(
        weapon_rows(&maul),
        ["Weapon at 20%", "■ PhysicalDps: 32 ≥28"]
    );
}

#[test]
fn the_physical_dps_compared_at_the_quality_of_the_weapon_is_searched_as_it_shows_it() {
    // A bow at 20 % of quality, 99.225 a second: its own number, and nothing after the title.
    let bow = parse(include_str!(
        "../../../item/test-items/en-owner-1-0-rare-bow-fractured.txt"
    ));
    assert_eq!(
        weapon_rows(&bow),
        ["Weapon", "■ PhysicalDps: 99 ≥89", "□ ElementalDps: 11 ≥10",]
    );
    // The mace corrupted, without quality: nothing can raise it any more.
    let corrupted = parse(&format!("{}\n--------\nCorrupted", MACE.trim_end()));
    assert!(corrupted.is_corrupted());
    assert_eq!(
        weapon_rows(&corrupted),
        ["Weapon", "■ PhysicalDps: 161 ≥145", "□ ElementalDps: 4 ≥3"]
    );
    // A mirrored bow at 30 % of quality.
    let mirrored = parse(include_str!(
        "../../../item/test-items/en-owner-trade-rare-bow-mirrored.txt"
    ));
    assert_eq!(
        weapon_rows(&mirrored),
        ["Weapon", "■ PhysicalDps: 720 ≥648"]
    );
}

#[test]
fn a_weapon_without_physical_damage_says_no_quality_after_its_title() {
    // A maul of fire damage alone, without quality: no number of its group was brought to
    // 20 %.
    let maul = rare_item(
        "Temple Maul",
        "Two Hand Maces",
        "Fire Damage: 26-47 (fire)\nAttacks per Second: 1.30\n--------\n",
        &format!("Adds 26 to 47 Fire Damage\n{LIFE_ON_KILL}"),
    );
    assert_eq!(maul.quality(), None);
    assert_eq!(weapon_rows(&maul), ["Weapon", "■ ElementalDps: 47 ≥42"]);
}

/// The group of the defences of `item`.
fn defence_rows(item: &Item) -> Vec<String> {
    group_rows(item, |group| matches!(group, Group::Defences { .. }))
}

/// The owner's rare crown, without quality: 333 of armour and 93 of energy shield.
const CROWN: &str = include_str!("../../../item/test-items/en-owner-rare-helmet-amanamu.txt");

#[test]
fn the_defences_under_the_usual_quality_are_searched_as_the_trade_site_compares_them() {
    // 332.5 × 1.2 = 399 and 92.5 × 1.2 = 111, the lowest the numbers shown can stand for at
    // 20 % of quality, each from 90 % of it, rounded down.
    assert_eq!(
        defence_rows(&parse(CROWN)),
        [
            "Defences at 20%",
            "■ Defence(Armour): 399 ≥359",
            "■ Defence(EnergyShield): 111 ≥99",
        ]
    );
    // The same crown runeforged, 314, 88 and 56: its Runic Ward is raised too, and comes last.
    let runeforged = parse(include_str!(
        "../../../item/test-items/en-owner-rare-helmet-runeforged.txt"
    ));
    assert_eq!(
        defence_rows(&runeforged),
        [
            "Defences at 20%",
            "■ Defence(Armour): 376 ≥338",
            "■ Defence(EnergyShield): 105 ≥94",
            "□ Defence(RunicWard): 66 ≥59",
        ]
    );
    // A French body armour of two defences, 479 and 434.
    let hybrid = parse(include_str!(
        "../../../item/test-items/fr-rare-body-armour-two-hybrids.txt"
    ));
    assert_eq!(
        defence_rows(&hybrid),
        [
            "Defences at 20%",
            "■ Defence(Armour): 574 ≥516",
            "■ Defence(Evasion): 520 ≥468",
        ]
    );
    // Boots without a line of defence, 58 of energy shield.
    let boots = parse(include_str!(
        "../../../item/test-items/fr-1-0-rare-boots.txt"
    ));
    assert_eq!(
        defence_rows(&boots),
        ["Defences at 20%", "□ Defence(EnergyShield): 69 ≥62",]
    );
}

#[test]
fn the_defences_compared_at_the_quality_of_the_item_are_searched_as_it_shows_them() {
    // A tiara at 20 % of quality: its 511, and nothing after the title.
    let tiara = parse(include_str!(
        "../../../item/test-items/en-owner-trade-rare-helmet-fractured.txt"
    ));
    assert_eq!(
        defence_rows(&tiara),
        ["Defences", "■ Defence(EnergyShield): 511 ≥459",]
    );
    // The crown corrupted, without quality: nothing can raise it any more.
    let corrupted = parse(&format!("{}\n--------\nCorrupted", CROWN.trim_end()));
    assert!(corrupted.is_corrupted());
    assert_eq!(
        defence_rows(&corrupted),
        [
            "Defences",
            "■ Defence(Armour): 333 ≥299",
            "■ Defence(EnergyShield): 93 ≥83",
        ]
    );
}

#[test]
fn the_block_of_a_shield_is_searched_as_the_item_shows_it_whatever_its_quality() {
    // A normal shield without quality, 112, 102 and 25 %: its armour and its evasion brought to
    // 20 %, its block, which no quality raises, after them.
    let shield = parse(include_str!(
        "../../../item/test-items/fr-normal-exceptional-shield.txt"
    ));
    assert_eq!(
        defence_rows(&shield),
        [
            "Defences at 20%",
            "■ Defence(Armour): 133 ≥119",
            "■ Defence(Evasion): 121 ≥108",
            "□ Defence(Block): 25 ≥22",
        ]
    );
    // Its block alone: no number of the group was brought to 20 %, so its title says nothing.
    let block_alone = parse(
        "Item Class: Shields\nRarity: Normal\nMammoth Targe\n--------\n\
         Block chance: 25%\n--------\nItem Level: 82",
    );
    assert_eq!(
        defence_rows(&block_alone),
        ["Defences", "□ Defence(Block): 25 ≥22",]
    );
}

#[test]
fn the_group_of_the_defences_comes_right_under_the_item_group() {
    let titles: Vec<String> = texts(&parse(CROWN))
        .into_iter()
        .filter(|text| !text.starts_with(['■', '□']))
        .collect();
    assert_eq!(
        titles,
        [
            "Item",
            "Defences at 20%",
            "Pseudo",
            "Prefixes 2/3",
            "Suffixes 3/3",
        ]
    );
}

#[test]
fn an_item_without_defence_and_a_unique_have_no_group_of_defences() {
    let ring = parse(include_str!(
        "../../../item/test-items/en-owner-rare-ring-catalyst.txt"
    ));
    assert_eq!(defence_rows(&ring), Vec::<String>::new());
    // A unique, searched by its name and its rolls, though it has 44 of energy shield.
    let unique = parse(include_str!("../../../item/test-items/en-unique-focus.txt"));
    assert_eq!(unique.defences().energy_shield, Some(44));
    assert_eq!(defence_rows(&unique), Vec::<String>::new());
}

#[test]
fn a_defence_starts_at_the_share_of_the_number_compared_rounded_down_and_tells_it() {
    let crown = parse(CROWN);
    let defences = |percent| -> Vec<String> {
        row_texts(rows_with(&crown, base_type(&crown), starting_at(percent)))
            .into_iter()
            .filter(|text| text.contains("Defence("))
            .collect()
    };

    // At 100 %, the number compared itself, which the crown reaches at 20 % of quality.
    assert_eq!(
        defences(100),
        [
            "■ Defence(Armour): 399 ≥399",
            "■ Defence(EnergyShield): 111 ≥111"
        ]
    );
    // 279.3 and 77.7, rounded down.
    assert_eq!(
        defences(70),
        [
            "■ Defence(Armour): 399 ≥279",
            "■ Defence(EnergyShield): 111 ≥77"
        ]
    );
    // The tooltip of its field tells the number compared, the one its row shows.
    let shares: Vec<String> = shares_of(&crown)
        .into_iter()
        .filter(|text| text.contains("Defence("))
        .collect();
    assert_eq!(
        shares,
        [
            "■ Defence(Armour): 399 ≥359 · of 399",
            "■ Defence(EnergyShield): 111 ≥99 · of 111"
        ]
    );
}

#[test]
fn the_defences_checked_are_searched_among_the_equipment_filters() {
    let item = parse(CROWN);
    let lines = CopiedLines::default();
    let line_stats = LineStats::new(&item, item.modifiers(), None);
    let tiers = TierRolls::default();
    let target = link::target(&item, None, None).expect("a target");
    let stats = Stats::new(
        &item,
        LineFacts {
            copied_lines: &lines,
            line_stats: &line_stats,
            tier_rolls: &tiers,
        },
        target.base_type(),
        crate::settings::FilterSettings::default(),
    );
    let searched = |filters: &Filters| {
        let crate::trade::query::Query::Items(query) = link::query(
            &item,
            &target,
            line_stats.search_filters(&stats.filters(filters)),
            crate::trade::query::Sellers::default(),
        ) else {
            panic!("an item search");
        };
        query.to_json()["query"]["filters"]["equipment_filters"].clone()
    };

    // As the crown starts, its armour and its energy shield checked: each from the number its
    // field holds.
    let mut filters = Filters::default();
    assert_eq!(
        searched(&filters),
        serde_json::json!({ "filters": { "ar": { "min": 359.0 }, "es": { "min": 99.0 } } })
    );
    // Its energy shield unchecked by the player: its armour alone.
    let key = FilterKey::Property(Property::Defence(Defence::EnergyShield));
    let (_, energy_shield) = stats
        .filters(&filters)
        .into_iter()
        .find(|(filter, _)| *filter == key)
        .expect("the filter of the energy shield");
    filters.set(
        key,
        Filter {
            checked: false,
            ..energy_shield
        },
    );
    assert_eq!(
        searched(&filters),
        serde_json::json!({ "filters": { "ar": { "min": 359.0 } } })
    );
}

/// A rare Divine Crown, 197 of armour at its base, as the in-game trade copies it: its
/// `armour` and its modifier `lines`.
fn crown(armour: u32, lines: &str) -> Item {
    rare_item(
        "Divine Crown",
        "Helmets",
        &format!("Armour: {armour} (augmented)\n--------\n"),
        lines,
    )
}

#[test]
fn a_defence_any_item_of_the_base_reaches_starts_unchecked() {
    // Boots without a line of defence: the energy shield of their base, at 100 % too.
    let boots = parse(include_str!(
        "../../../item/test-items/fr-1-0-rare-boots.txt"
    ));
    assert_eq!(
        defence_rows(&boots)[1..],
        ["□ Defence(EnergyShield): 69 ≥62"]
    );
    let at_the_value: Vec<String> =
        row_texts(rows_with(&boots, base_type(&boots), starting_at(100)))
            .into_iter()
            .filter(|text| text.contains("Defence("))
            .collect();
    assert_eq!(at_the_value, ["□ Defence(EnergyShield): 69 ≥69"]);
    // Boots of two defences, 41 and 35, an essence on a line that raises neither.
    let essence = parse(include_str!(
        "../../../item/test-items/fr-1-0-rare-boots-essence.txt"
    ));
    assert_eq!(
        defence_rows(&essence)[1..],
        ["□ Defence(Armour): 48 ≥43", "□ Defence(Evasion): 41 ≥36"]
    );
    // A crown whose armour comes from a rune alone, which any crown may have: 197 × 1.2.
    let rune = "20% increased Armour, Evasion and Energy Shield (rune)";
    let rune_alone = crown(236, &format!("{rune}\n--------\n{LIFE_ON_KILL}"));
    assert_eq!(
        defence_rows(&rune_alone)[1..],
        ["□ Defence(Armour): 282 ≥253"]
    );
    // A small line on top, 5 % more: its minimum of 264 within the 283.4 the base reaches
    // with its rune at 20 % of quality.
    let small = crown(246, &format!("{rune}\n--------\n5% increased Armour"));
    assert_eq!(defence_rows(&small)[1..], ["□ Defence(Armour): 294 ≥264"]);
    // A prefix of 69 % on top: its minimum of 400 beyond the 283.4 of the base.
    let strong = crown(372, &format!("{rune}\n--------\n69% increased Armour"));
    assert_eq!(defence_rows(&strong)[1..], ["■ Defence(Armour): 445 ≥400"]);
}

#[test]
fn whether_a_defence_compares_the_item_is_told_at_the_share_its_filter_starts_at() {
    // A crown of 197 × 1.25: its base reaches 236.2 at 20 % of quality, beyond the minimum
    // of 220 at 75 %, under the 264 of 90 %.
    let crown = crown(246, "25% increased Armour");
    let armour = |percent| -> Vec<String> {
        row_texts(rows_with(&crown, base_type(&crown), starting_at(percent)))
            .into_iter()
            .filter(|text| text.contains("Defence("))
            .collect()
    };
    assert_eq!(armour(75), ["□ Defence(Armour): 294 ≥220"]);
    assert_eq!(armour(90), ["■ Defence(Armour): 294 ≥264"]);
}

#[test]
fn the_block_and_the_runic_ward_never_start_checked() {
    // A runeforged crown whose prefix raises its Runic Ward beyond the one of its base: it
    // compares the item once the player checks it, and starts unchecked.
    let runeforged = rare_item(
        "Runeforged Divine Crown",
        "Helmets",
        "Armour: 197\nRunic Ward: 78 (augmented)\n--------\n",
        "40% increased Runic Ward",
    );
    assert_eq!(
        defence_rows(&runeforged)[1..],
        [
            "□ Defence(Armour): 235 ≥211",
            "□ Defence(RunicWard): 93 ≥83"
        ]
    );
    let line_stats = LineStats::new(&runeforged, runeforged.modifiers(), None);
    assert!(line_stats.property_compares(Property::Defence(Defence::RunicWard), 83.0));
    // A shield whose block a line raised: its armour alone is checked.
    let shield = rare_item(
        "Mammoth Targe",
        "Shields",
        "Block chance: 31% (augmented)\nArmour: 170 (augmented)\n--------\n",
        "24% increased Block chance\n52% increased Armour",
    );
    assert_eq!(
        defence_rows(&shield)[1..],
        ["■ Defence(Armour): 203 ≥182", "□ Defence(Block): 31 ≥27"]
    );
}

#[test]
fn the_defences_of_a_normal_item_start_checked_and_those_of_a_magic_one_by_its_lines() {
    // A normal item is priced by its base: its armour and its evasion, which the base
    // reaches, are what it is compared by.
    let shield = parse(include_str!(
        "../../../item/test-items/fr-normal-exceptional-shield.txt"
    ));
    assert_eq!(
        defence_rows(&shield)[1..],
        [
            "■ Defence(Armour): 133 ≥119",
            "■ Defence(Evasion): 121 ≥108",
            "□ Defence(Block): 25 ≥22",
        ]
    );
    // A magic item is priced by its lines, as a rare.
    let magic = |energy_shield: &str, line: &str| {
        parse(&format!(
            "Item Class: Boots\nRarity: Magic\nStudded Sandals of the Yeti\n--------\n\
             Energy Shield: {energy_shield}\n--------\nItem Level: 56\n--------\n{line}"
        ))
    };
    let bare = magic("58", "+24% to Cold Resistance");
    let rolled = magic("93 (augmented)", "+35 to maximum Energy Shield");
    let texts = |item: &Item| -> Vec<String> {
        row_texts(rows_of(item, Some("Studded Sandals")))
            .into_iter()
            .filter(|text| text.contains("Defence("))
            .collect()
    };
    assert_eq!(texts(&bare), ["□ Defence(EnergyShield): 69 ≥62"]);
    assert_eq!(texts(&rolled), ["■ Defence(EnergyShield): 111 ≥99"]);
}

#[test]
fn a_rare_whose_defence_alone_is_checked_is_compared_by_it() {
    use StatChecks::{Checked, Unchecked};

    // No line the player would check at first, its totals hidden: its armour alone.
    let rolled = crown(333, "69% increased Armour");
    assert_eq!(default_checks_with(&rolled, totals_hidden()), Checked);
    // The armour of its base: nothing compares it until the player checks a line.
    let bare = crown(197, LIFE_ON_KILL);
    assert_eq!(default_checks_with(&bare, totals_hidden()), Unchecked);
}

#[test]
fn the_filter_of_a_defence_is_named_as_the_item_block_names_it() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);
    let text = |defence, value, i18n| {
        StatText::Property(Property::Defence(defence), value)
            .text(i18n)
            .into_owned()
    };
    let texts = |i18n| {
        [
            (Defence::Armour, 399.0),
            (Defence::Evasion, 520.0),
            (Defence::EnergyShield, 111.0),
            (Defence::Block, 25.0),
            (Defence::RunicWard, 66.0),
        ]
        .map(|(defence, value)| text(defence, value, i18n))
    };

    assert_eq!(
        texts(&english),
        [
            "Armour: 399",
            "Evasion: 520",
            "Energy Shield: 111",
            "Block: 25%",
            "Runic Ward: 66",
        ]
    );
    assert_eq!(
        texts(&french),
        [
            "Armure\u{a0}: 399",
            "Évasion\u{a0}: 520",
            "Bouclier d'énergie\u{a0}: 111",
            "Blocage\u{a0}: 25%",
            "Sauvegarde runique\u{a0}: 66",
        ]
    );
    // The same names as in the item block, before their number.
    for (defence, name) in [
        (Defence::Armour, Message::DefenceArmour),
        (Defence::Evasion, Message::DefenceEvasion),
        (Defence::EnergyShield, Message::DefenceEnergyShield),
        (Defence::Block, Message::DefenceBlock),
        (Defence::RunicWard, Message::DefenceRunicWard),
    ] {
        for i18n in [&english, &french] {
            let name = i18n.text(name);
            assert!(text(defence, 1.0, i18n).starts_with(&name), "{name}");
        }
    }
}

/// A number of the group of the defences was brought to 20 % of quality.
const RAISED: Option<u32> = Some(20);
/// Every number of the group as the item shows it.
const AS_SHOWN: Option<u32> = None;

/// What the defences of every test item that has some start with, recorded with the rules as
/// they are written (step 22x4): whether a number of the group was brought to the usual quality,
/// then each filter.
const DEFENCES_AT_FIRST: [(&str, Option<u32>, &[&str]); 20] = [
    (
        "en-normal-helmet.txt",
        RAISED,
        &[
            "■ Defence(Armour): 191 ≥171",
            "■ Defence(EnergyShield): 65 ≥58",
        ],
    ),
    (
        "en-owner-rare-focus-kurgal.txt",
        RAISED,
        &["■ Defence(EnergyShield): 199 ≥179"],
    ),
    (
        "en-owner-rare-focus-unrevealed.txt",
        RAISED,
        &["□ Defence(EnergyShield): 85 ≥76"],
    ),
    (
        "en-owner-rare-helmet-amanamu.txt",
        RAISED,
        &[
            "■ Defence(Armour): 399 ≥359",
            "■ Defence(EnergyShield): 111 ≥99",
        ],
    ),
    (
        "en-owner-rare-helmet-runeforged.txt",
        RAISED,
        &[
            "■ Defence(Armour): 376 ≥338",
            "■ Defence(EnergyShield): 105 ≥94",
            "□ Defence(RunicWard): 66 ≥59",
        ],
    ),
    (
        "en-owner-rare-helmet-ulaman.txt",
        RAISED,
        &["■ Defence(Evasion): 555 ≥499"],
    ),
    (
        "en-owner-trade-rare-helmet-fractured.txt",
        AS_SHOWN,
        &["■ Defence(EnergyShield): 511 ≥459"],
    ),
    (
        "fr-1-0-rare-boots-essence.txt",
        RAISED,
        &["□ Defence(Armour): 48 ≥43", "□ Defence(Evasion): 41 ≥36"],
    ),
    (
        "fr-1-0-rare-boots.txt",
        RAISED,
        &["□ Defence(EnergyShield): 69 ≥62"],
    ),
    (
        "fr-normal-exceptional-shield.txt",
        RAISED,
        &[
            "■ Defence(Armour): 133 ≥119",
            "■ Defence(Evasion): 121 ≥108",
            "□ Defence(Block): 25 ≥22",
        ],
    ),
    (
        "fr-rare-body-armour-two-hybrids.txt",
        RAISED,
        &[
            "■ Defence(Armour): 574 ≥516",
            "■ Defence(Evasion): 520 ≥468",
        ],
    ),
    (
        "fr-rare-body-armour.txt",
        AS_SHOWN,
        &["■ Defence(EnergyShield): 567 ≥510"],
    ),
    (
        "fr-rare-focus-kurgal.txt",
        RAISED,
        &["■ Defence(EnergyShield): 199 ≥179"],
    ),
    (
        "fr-rare-focus-unrevealed.txt",
        RAISED,
        &["□ Defence(EnergyShield): 85 ≥76"],
    ),
    (
        "fr-rare-gloves-alloy.txt",
        RAISED,
        &[
            "■ Defence(Evasion): 175 ≥157",
            "■ Defence(EnergyShield): 54 ≥48",
        ],
    ),
    (
        "fr-rare-helmet-amanamu.txt",
        RAISED,
        &[
            "■ Defence(Armour): 399 ≥359",
            "■ Defence(EnergyShield): 111 ≥99",
        ],
    ),
    (
        "fr-rare-helmet-runeforged.txt",
        RAISED,
        &[
            "■ Defence(Armour): 376 ≥338",
            "■ Defence(EnergyShield): 105 ≥94",
            "□ Defence(RunicWard): 66 ≥59",
        ],
    ),
    (
        "fr-rare-helmet-ulaman.txt",
        RAISED,
        &["■ Defence(Evasion): 555 ≥499"],
    ),
    (
        "fr-trade-rare-body-armour.txt",
        RAISED,
        &[
            "■ Defence(Armour): 574 ≥516",
            "■ Defence(Evasion): 520 ≥468",
        ],
    ),
    (
        "fr-trade-rare-helmet-fractured.txt",
        AS_SHOWN,
        &["■ Defence(EnergyShield): 511 ≥459"],
    ),
];

/// A change of the quality compared, of what a base reaches or of what starts checked shows
/// here, on the items as the game copies them.
#[test]
fn the_defences_of_every_test_item_start_as_recorded() {
    let started: Vec<(&str, Option<u32>, Vec<String>)> = crate::item::test_items::ALL
        .into_iter()
        .filter_map(|(name, text)| {
            let item = parse(text);
            let mut rows = rows(&item)
                .into_iter()
                .skip_while(|row| !matches!(row, Row::Group(Group::Defences { .. })));
            let Row::Group(Group::Defences { raised_to_quality }) = rows.next()? else {
                return None;
            };
            let filters = row_texts(rows.take_while(|row| matches!(row, Row::Stat(_))));
            Some((name, raised_to_quality, filters))
        })
        .collect();
    let recorded: Vec<(&str, Option<u32>, Vec<String>)> = DEFENCES_AT_FIRST
        .into_iter()
        .map(|(name, raised, filters)| {
            let filters = filters.iter().map(ToString::to_string).collect();
            (name, raised, filters)
        })
        .collect();
    assert_eq!(started, recorded);
}
