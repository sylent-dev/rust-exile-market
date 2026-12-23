//! The tables of the game as the embedded file holds them: what the application expects of
//! them, to look at again when the game data are generated again.

use super::*;
use crate::game_data::bases;
use crate::game_data::stats::Stats;
use crate::language::Language;

#[test]
fn every_table_of_the_embedded_file_is_read() {
    let text = include_str!("../../../../assets/game-data/modifiers.ndjson");

    assert_eq!(TABLES.len(), text.lines().count());
}

#[test]
fn a_table_rolls_on_the_bases_of_its_domain_only() {
    let charges = TABLES
        .iter()
        .find(|table| table.modifier_type == "FlaskIncreasedMaxCharges")
        .expect("the charges of a flask");
    let base = |name| bases::spawn(Language::English, name).expect("a base");

    // Its only tag, `default`, is a tag of every base.
    assert_eq!(charges.spawn, [("default".to_owned(), 1)]);
    assert!(charges.rolls_on(base("Ultimate Life Flask")));
    assert!(!charges.rolls_on(base("Gold Ring")));
    assert!(!charges.rolls_on(base("Ruby")));

    // A desecrated table rolls on the equipment and the jewels: the presence of Amanamu on
    // the helmets, and a hybrid of the Abyss on the jewels.
    let desecrated = |modifier_type: &str| {
        TABLES
            .iter()
            .find(|table| {
                table.modifier_type == modifier_type && table.domain == Domain::Desecrated
            })
            .expect(modifier_type)
    };
    let presence = desecrated("PresenceRadius");
    assert!(presence.rolls_on(base("Divine Crown")));
    assert!(!presence.rolls_on(base("Gold Ring")));
    let jewel = desecrated("HybridAbyssModJewelSpellDamageArmour");
    assert!(jewel.rolls_on(base("Ruby")));
    assert!(!jewel.rolls_on(base("Ultimate Life Flask")));
}

#[test]
fn a_tag_at_zero_before_the_others_keeps_the_traps_off_a_table() {
    let of_a_currency = |modifier_type: &str| -> Vec<&Table> {
        TABLES
            .iter()
            .filter(|table| table.modifier_type == modifier_type && table.currency().is_some())
            .collect()
    };
    let maul = bases::spawn(Language::English, "Giant Maul").expect("a base");
    let trap = bases::spawn(Language::English, "Hook Trap").expect("a base");

    // The mark of the Essence of the Abyss, a prefix and a suffix of `default`, a tag of the
    // traps as of every base.
    let marks = of_a_currency("AbyssTargetMod");
    assert_eq!(marks.len(), 2);
    for mark in marks {
        assert!(mark.rolls_on(maul));
        assert!(!mark.rolls_on(trap));
    }
    // The accuracy with the attack speed of an alloy of before Path of Exile 2 1.0, on the
    // bases of `weapon`, a tag of the traps too, which the hybrid of today reaches.
    let [before] = of_a_currency("AccuracyAttackSpeedHybrid")[..] else {
        panic!("one table of the hybrid of before");
    };
    assert!(before.rolls_on(maul));
    assert!(!before.rolls_on(trap));
    let [today] = of_a_currency("AccuracyCritChanceHybrid")[..] else {
        panic!("one table of the hybrid of today");
    };
    assert!(today.rolls_on(maul));
    assert!(today.rolls_on(trap));
}

#[test]
fn the_tables_are_ordinary_then_of_the_genesis_tree_the_essences_and_the_alloys_then_desecrated() {
    // Of two tables that hold a copied modifier as well, the first is taken: the ordinary one,
    // then the minion one of the Genesis tree; but for a header written without tier, which
    // takes one whose tier the game doesn't write (an essence's).
    let order: Vec<_> = TABLES
        .iter()
        .map(|table| (table.domain == Domain::Desecrated, table.source))
        .collect();

    assert!(order.is_sorted());
    let genesis = Some(TableSource::Genesis);
    let essence = Some(TableSource::Essence);
    let alloy = Some(TableSource::Alloy);
    for modifier_type in [
        (false, genesis),
        (false, essence),
        (false, alloy),
        (true, None),
        (true, genesis),
    ] {
        assert!(order.contains(&modifier_type), "{modifier_type:?}");
    }
}

#[test]
fn no_line_in_doubt_can_be_the_modifier_of_two_lords_of_one_affix() {
    // A line in doubt names the lord of each affix it can be: the modifiers of two lords of one
    // affix that hold it as well name none, but show the range of the first; none on 2026-10-30
    // (the flask charges of Kurgal and Ulaman on the belts are prefixes only). Checked on every
    // pair of lords' tables with the same lines, a tag of a base in common and ranges that meet,
    // whose lines a table of the other affix holds too.
    let tags = |table: &Table| -> Vec<String> {
        table
            .spawn
            .iter()
            .filter(|(_, weight)| *weight > 0)
            .map(|(tag, _)| tag.clone())
            .collect()
    };
    let meet = |one: &[f64; 2], other: &[f64; 2]| {
        one[0].min(one[1]) <= other[0].max(other[1]) && other[0].min(other[1]) <= one[0].max(one[1])
    };
    let overlap = |one: &Table, other: &Table| {
        one.tiers.iter().any(|tier| {
            other.tiers.iter().any(|other| {
                tier.ranges.iter().zip(&other.ranges).all(|(line, other)| {
                    line.iter().zip(other).all(|(one, other)| meet(one, other))
                })
            })
        })
    };
    for (index, one) in TABLES.iter().enumerate() {
        let Some(lord) = one.lord else {
            continue;
        };
        let either = TABLES
            .iter()
            .any(|table| table.affix != one.affix && table.lines == one.lines);
        for other in TABLES.iter().skip(index + 1) {
            let two_lords = other.lord.is_some_and(|other| other != lord)
                && other.affix == one.affix
                && other.lines == one.lines;
            let on_one_base = tags(one).iter().any(|tag| tags(other).contains(tag));
            assert!(
                !(two_lords && on_one_base && overlap(one, other) && either),
                "{} and {}",
                one.modifier_type,
                other.modifier_type
            );
        }
    }
}

#[test]
fn a_line_with_a_divisor_has_one_value() {
    // The divisor is for the value of a line written without number, a single value.
    for table in TABLES.iter() {
        for (index, line) in table.lines.iter().enumerate() {
            if (line.divisor - 1.0).abs() > f64::EPSILON {
                for tier in &table.tiers {
                    assert_eq!(
                        tier.ranges.get(index).map(Vec::len),
                        Some(1),
                        "{}",
                        line.template
                    );
                }
            }
        }
    }
}

#[test]
fn every_template_of_the_tables_is_reached_by_a_french_stat() {
    // A table no French line reaches would leave that line of a French copy without tier,
    // whatever the game marks it: its English templates don't depend on its mark.
    let reached: std::collections::BTreeSet<&str> = Stats::of(Language::French)
        .all()
        .flat_map(Stats::english_references)
        .collect();
    let missed: std::collections::BTreeSet<&str> = TABLES
        .iter()
        .flat_map(|table| &table.lines)
        .map(|line| line.template.as_str())
        .filter(|template| !reached.contains(template))
        .collect();

    assert!(missed.is_empty(), "{missed:?}");
}

/// Whether `tier` rolls on its line `index` a value of `ranges`, the ranges of the values of a
/// line of another modifier.
fn shares_a_value(tier: &TableTier, index: usize, ranges: &[[f64; 2]]) -> bool {
    let ordered = |&[min, max]: &[f64; 2]| (min.min(max), min.max(max));
    tier.ranges.get(index).is_some_and(|own| {
        own.len() == ranges.len()
            && own
                .iter()
                .map(ordered)
                .zip(ranges.iter().map(ordered))
                .all(|((own_min, own_max), (min, max))| own_min <= max && min <= own_max)
    })
}

/// The templates of the lines of `alloy` a value of which `other` rolls too, in a tier of each.
fn shared_lines<'t>(alloy: &'t Table, other: &'t Table) -> impl Iterator<Item = &'t str> {
    let lines = alloy.lines.iter().enumerate();
    lines
        .filter(move |&(index, line)| {
            let Some(other_index) = other.lines.iter().position(|own| own == line) else {
                return false;
            };
            let mut ranges = alloy.tiers.iter().filter_map(|tier| tier.ranges.get(index));
            ranges.any(|ranges| {
                let mut tiers = other.tiers.iter();
                tiers.any(|tier| shares_a_value(tier, other_index, ranges))
            })
        })
        .map(|(_, line)| line.template.as_str())
}

/// The tags of the bases of the equipment, each set of tags once: the bases with the same tags
/// roll the same modifiers.
fn equipment_tags() -> Vec<BaseSpawn> {
    let tags: std::collections::BTreeSet<Vec<String>> =
        include_str!("../../../../assets/game-data/bases-en.ndjson")
            .lines()
            .map(|line| serde_json::from_str::<BaseSpawn>(line).expect("a base"))
            .filter(|base| base.domain == Domain::Item && !base.tags.is_empty())
            .map(|base| base.tags)
            .collect();
    let domain = Domain::Item;
    tags.into_iter()
        .map(|tags| BaseSpawn { domain, tags })
        .collect()
}

#[test]
fn the_lines_an_alloy_and_an_ordinary_modifier_both_hold_are_known() {
    let bases = equipment_tags();
    let alloys = TABLES
        .iter()
        .filter(|table| table.source == Some(TableSource::Alloy));
    let ordinary = |table: &&Table| table.domain == Domain::Item && table.source.is_none();

    // An alloy, a line of its modifier and an ordinary modifier that rolls a value of that
    // line on a base of the alloy.
    let mut found = std::collections::BTreeSet::new();
    for alloy in alloys {
        for base in bases.iter().filter(|base| alloy.rolls_on(base)) {
            let others = TABLES.iter().filter(ordinary);
            for other in others.filter(|other| other.rolls_on(base)) {
                let types = (alloy.modifier_type.as_str(), other.modifier_type.as_str());
                found.extend(shared_lines(alloy, other).map(|line| (types.0, line, types.1)));
            }
        }
    }

    // A crafted line of the in-game trade is an alloy's, or an ordinary modifier an essence
    // added: how each of these is read, in the tests of `trade_tiers` on the crafted lines. A
    // line more, after the game data are generated again, is read there first.
    let expected = [
        (
            "AccuracyAttackSpeedHybrid",
            "# to Accuracy Rating",
            "LocalAccuracyRating",
        ),
        (
            "AccuracyAttackSpeedHybrid",
            "#% increased Attack Speed",
            "LocalIncreasedAttackSpeed",
        ),
        (
            "AccuracyCritChanceHybrid",
            "# to Accuracy Rating",
            "LocalAccuracyRating",
        ),
        (
            "AttributeIncreasedLocalPhysicalDamageHybrid",
            "#% increased Physical Damage",
            "LocalIncreasedPhysicalDamagePercentAndAccuracyRating",
        ),
        (
            "CastSpeedDamageAsExtraColdHybrid",
            "#% increased Cast Speed",
            "IncreasedCastSpeed",
        ),
        (
            "ElementalExposureEffect",
            "#% increased Exposure Effect",
            "ElementalExposureEffect",
        ),
        (
            "ManaSpellLevelHybrid",
            "# to Level of all Spell Skills",
            "GlobalIncreaseSpellSkillGemLevelWeapon",
        ),
        ("ManaSpellLevelHybrid", "# to maximum Mana", "IncreasedMana"),
        (
            "MaximumElementalInfusion",
            "# to maximum number of Elemental Infusions",
            "MaximumElementalInfusion",
        ),
    ];
    assert_eq!(found.into_iter().collect::<Vec<_>>(), expected);
}
