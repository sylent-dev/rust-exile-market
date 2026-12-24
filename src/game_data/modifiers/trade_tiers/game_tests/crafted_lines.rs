//! The lines the in-game trade marks crafted, on the tables of the game: where a modifier of an
//! alloy of Verisium and an ordinary one, which an essence adds crafted too, hold the same
//! line with the same values (`the_lines_an_alloy_and_an_ordinary_modifier_both_hold_are_known`
//! lists them, in the tests of the tables).

use super::*;
use crate::game_data::modifiers::fixtures::{AffixTiers, trade_lines};
use crate::item::{Currency, ModifierOrigin, NoTier};

/// A modifier read: its lines, the tier number of each affix it can be, the currency named.
type Read = (Vec<String>, AffixTiers, Option<Currency>);

/// How `lines`, each marked crafted, are read on a rare `base_type` of item level 82, which
/// rolls every tier: the modifiers read, and the lines left without tier.
fn read(base_type: &str, lines: &[&str]) -> (Vec<Read>, Vec<(usize, NoTier)>) {
    read_at(base_type, 82, lines)
}

/// How `lines`, each marked crafted, are read on a rare `base_type` of `item_level`: the
/// modifiers read, and the lines left without tier.
fn read_at(base_type: &str, item_level: u32, lines: &[&str]) -> (Vec<Read>, Vec<(usize, NoTier)>) {
    let modifiers: Vec<Modifier> = trade_lines(lines)
        .into_iter()
        .map(|modifier| Modifier {
            origin: Some(ModifierOrigin::Crafted),
            ..modifier
        })
        .collect();
    let item = english_item(base_type, item_level, AffixLimits::new(3, 3));
    let TradeTiers {
        found,
        without_tier,
    } = trade_tiers(&item, &modifiers);
    let currencies: Vec<Option<Currency>> = found
        .iter()
        .map(|found| found.affixes.first().and_then(|(_, tiers)| tiers.currency))
        .collect();
    let read = lines_read(&modifiers, &found)
        .into_iter()
        .zip(currencies)
        .map(|((lines, affixes), currency)| (lines, affixes, currency))
        .collect();
    (read, without_tier)
}

/// The lines of `lines` read as one modifier of `affix` and tier `tier`, of `currency`.
fn one(lines: &[&str], affix: Affix, tier: u32, currency: Option<Currency>) -> Vec<Read> {
    let lines = lines.iter().map(|&line| line.to_owned()).collect();
    vec![(lines, vec![(affix, tier)], currency)]
}

#[test]
fn a_crafted_line_of_an_ordinary_modifier_alone_isnt_the_line_of_an_alloy() {
    // Each is also a line of a hybrid of an alloy, which needs its other line: the accuracy
    // (`327–427`) and the mana (`142–188`) of the Celestial Alloy, the cast speed of the
    // Transcendent Alloy (`26–31` on a wand).
    let cases = [
        ("Warmonger Bow", "+350 to Accuracy Rating", Affix::Prefix, 3),
        ("Acrid Wand", "28% increased Cast Speed", Affix::Suffix, 1),
        ("Acrid Wand", "+150 to maximum Mana", Affix::Prefix, 1),
    ];

    for (base_type, line, affix, tier) in cases {
        let expected = (one(&[line], affix, tier, None), Vec::new());
        assert_eq!(read(base_type, &[line]), expected, "{line}");
    }
}

#[test]
fn crafted_lines_one_of_which_only_an_alloy_holds_are_its_hybrid() {
    let alloy = Some(Currency::Alloy);
    // The other line of each is an ordinary modifier's as well: the accuracy, the cast speed
    // (the staves have their own values, the T1 of the two a wand shows) and the physical
    // damage, of the ordinary hybrid with the accuracy.
    let cases: [(&str, [&str; 2], Affix, u32); 3] = [
        (
            "Warmonger Bow",
            [
                "+350 to Accuracy Rating",
                "6% increased Critical Hit Chance",
            ],
            Affix::Prefix,
            1,
        ),
        (
            "Acrid Wand",
            [
                "28% increased Cast Speed",
                "Gain 9% of Elemental Damage as Extra Cold Damage",
            ],
            Affix::Suffix,
            2,
        ),
        (
            "Warmonger Bow",
            ["+8 to all Attributes", "17% increased Physical Damage"],
            Affix::Suffix,
            1,
        ),
    ];

    for (base_type, lines, affix, tier) in cases {
        let expected = (one(&lines, affix, tier, alloy), Vec::new());
        assert_eq!(read(base_type, &lines), expected, "{lines:?}");
    }
}

#[test]
fn crafted_lines_a_hybrid_of_an_alloy_or_two_ordinary_modifiers_hold_have_no_tier() {
    // The hybrid of before 1.0 of the Celestial Alloy, kept listed (the accuracy with the
    // attack speed), or the accuracy and the attack speed an essence adds each; its hybrid of
    // the staves and the wands, or the mana and the level of the spell skills: nothing tells
    // which, and no currency is named. Under the level of the ordinary tiers too (20), since
    // a currency adds its modifier above the level of the item.
    let cases = [
        (
            "Warmonger Bow",
            ["+350 to Accuracy Rating", "6% increased Attack Speed"],
        ),
        (
            "Acrid Wand",
            ["+150 to maximum Mana", "+1 to Level of all Spell Skills"],
        ),
    ];

    for (base_type, lines) in cases {
        for item_level in [20, 82] {
            let in_doubt = vec![(0, NoTier::InDoubt), (1, NoTier::InDoubt)];
            assert_eq!(
                read_at(base_type, item_level, &lines),
                (Vec::new(), in_doubt),
                "{lines:?} at {item_level}"
            );
        }
    }
}

#[test]
fn crafted_lines_a_hybrid_of_an_alloy_holds_with_another_crafted_modifier_added_up_have_no_tier() {
    // The two hybrids of the Celestial Alloy. The mana with `+1` and the `+2` of an essence
    // added up, or the ordinary mana and the `+3` suffix of an essence of before 1.0; the
    // accuracy with the critical hit chance and an ordinary critical hit chance added up, or
    // the ordinary accuracy and the ordinary critical hit chance alone.
    // At the level 1, not 20 as the two hybrids above: while the level bound a crafted line,
    // the hybrid and the modifier added were the reading of the wand under the level 35, and
    // of the bow at the lowest levels only (read so at 5, in doubt at 10 already); at 82 both
    // were in doubt then too.
    let cases = [
        (
            "Acrid Wand",
            ["+150 to maximum Mana", "+3 to Level of all Spell Skills"],
        ),
        (
            "Warmonger Bow",
            [
                "+350 to Accuracy Rating",
                "15% increased Critical Hit Chance",
            ],
        ),
    ];

    for (base_type, lines) in cases {
        for item_level in [1, 82] {
            let in_doubt = vec![(0, NoTier::InDoubt), (1, NoTier::InDoubt)];
            assert_eq!(
                read_at(base_type, item_level, &lines),
                (Vec::new(), in_doubt),
                "{lines:?} at {item_level}"
            );
        }
    }
}

#[test]
fn a_crafted_line_two_modifiers_of_the_level_add_up_to_is_one_tier_above_the_level() {
    use Affix::{Prefix, Suffix};
    // A whole tier above the level comes before a sum of the level. The ordinary T1 `+4`, of
    // level 78, not the ordinary `+1`, of level 5, with the `+3` of an essence, which the
    // game keeps off one item (`backlog.md`: two modifiers of one group).
    let spell_skills = "+4 to Level of all Spell Skills";
    for item_level in [5, 54, 77, 78] {
        assert_eq!(
            read_at("Voltaic Staff", item_level, &[spell_skills]),
            (one(&[spell_skills], Prefix, 1, None), Vec::new()),
            "at {item_level}"
        );
    }

    // The prefix T2 `12–15`, of level 29, or the suffix T1 `15–18`, of level 40, not the
    // prefix `8–11` and the suffix `6–10` added up; from the level 29 on the prefix alone is
    // of the level, and no tier above it is looked at.
    let rarity = "15% increased Rarity of Items found";
    let read_rarity = |item_level| read_at("Gold Amulet", item_level, &[rarity]);
    let lines = vec![rarity.to_owned()];
    let either_affix = vec![(lines.clone(), vec![(Prefix, 2), (Suffix, 1)], None)];
    assert_eq!(read_rarity(28), (either_affix, Vec::new()));
    assert_eq!(
        read_rarity(29),
        (one(&[rarity], Prefix, 2, None), Vec::new())
    );
}

#[test]
fn crafted_lines_one_of_which_a_modifier_of_the_level_holds_alone_are_their_hybrid_above_it() {
    // The ordinary hybrid T7 `20–24` with `21–46`, of level 14, on both lines, where the
    // accuracy alone is of the level 13 (the damage was left without tier, and the accuracy
    // read alone, while the level bound a crafted line): a run one of whose lines is read
    // alone has no whole reading of the level.
    let lines = ["20% increased Physical Damage", "+21 to Accuracy Rating"];
    for item_level in [13, 14] {
        assert_eq!(
            read_at("Warmonger Bow", item_level, &lines),
            (one(&lines, Affix::Prefix, 7, None), Vec::new()),
            "at {item_level}"
        );
    }
}

#[test]
fn a_crafted_line_a_currency_holds_is_its_own_under_the_level_of_the_ordinary_tier() {
    use Affix::{Prefix, Suffix};
    let (essence, alloy) = (Some(Currency::Essence), Some(Currency::Alloy));
    // The modifier of a currency, of level 1, is the only one of the level of the item up
    // to the level before the ordinary tier of the same value: it is the one read, by its
    // name, and no tier above the level is looked at. From that level on the ordinary tier
    // holds the line as well, the first of the file, without the name of a currency: for the
    // two last lines, an alloy's alone under it, the ordinary T1 `41–55` where the alloy
    // rolls `40–50`, and the ordinary T2 `+1` (`backlog.md`: two modifiers of one affix that
    // hold a line with other ranges).
    let cases = [
        (
            "Acrid Wand",
            "+2 to Level of all Spell Skills",
            35,
            (Prefix, essence, 2),
        ),
        (
            "Voltaic Staff",
            "+3 to Level of all Spell Skills",
            55,
            (Prefix, essence, 2),
        ),
        (
            "Acrid Wand",
            "40% increased Exposure Effect",
            40,
            (Suffix, alloy, 2),
        ),
        (
            "Acrid Wand",
            "45% increased Exposure Effect",
            70,
            (Suffix, alloy, 1),
        ),
        (
            "Acrid Wand",
            "+1 to maximum number of Elemental Infusions",
            65,
            (Suffix, alloy, 2),
        ),
    ];

    for (base_type, line, ordinary_level, (affix, currency, ordinary_tier)) in cases {
        let of_the_currency = (one(&[line], affix, 1, currency), Vec::new());
        assert_eq!(
            read_at(base_type, ordinary_level - 1, &[line]),
            of_the_currency,
            "{line} under {ordinary_level}"
        );
        let ordinary = (one(&[line], affix, ordinary_tier, None), Vec::new());
        assert_eq!(
            read_at(base_type, ordinary_level, &[line]),
            ordinary,
            "{line} at {ordinary_level}"
        );
    }
}

#[test]
fn a_crafted_line_is_read_in_a_tier_above_the_level_of_its_item() {
    // The owner's boots of item level 29, crafted with an essence: the advanced copy writes
    // the cold resistance `Artisanat Suffixe … (Palier : 3)`, the tier of level 60.
    let item = parse(include_str!(
        "../../../../item/test-items/fr-1-0-rare-boots-essence.txt"
    ));
    assert_eq!(item.item_level(), Some(29));
    let (modifiers, _) = as_in_game_trade(&item, item.base_type());
    let cold = "+31% à la Résistance au froid";
    // The tier number of each affix the cold resistance can be, marked of `origin`.
    let read = |origin| {
        let modifiers: Vec<Modifier> = modifiers
            .iter()
            .cloned()
            .map(|modifier| {
                if modifier.lines[0].text == cold {
                    Modifier { origin, ..modifier }
                } else {
                    modifier
                }
            })
            .collect();
        let found = found_tiers(&item, &modifiers, (3, 3));
        lines_read(&modifiers, &found)
            .into_iter()
            .find(|(lines, _)| lines == &[cold])
            .map(|(_, affixes)| affixes)
    };

    assert_eq!(
        read(Some(ModifierOrigin::Crafted)),
        Some(vec![(Affix::Suffix, 3)])
    );
    // Unmarked, the same line would be a modifier the item rolled: no tier of its level
    // holds `31%`.
    assert_eq!(read(None), None);
}
