//! The stat of each line on the trade site and its limits, in English and French: its ids,
//! the sign of a reduced or inverted stat, the lines of several numbers or on two lines, the
//! damage of a weapon, the pseudo totals and the affixes a rune or an implicit allows.

use super::base_reach::DefenceStats;
use super::*;
use crate::filters::Property;
use crate::item::{CopiedItem, Item, ModifierOrigin, Range, WaystoneProperty};
use crate::language::Language;
use crate::trade::pseudo::Pseudo;
use crate::trade::query::{ItemQuery, SearchedBase, Sellers, StateFilters};
use serde_json::json;

fn parse(text: &str) -> Item {
    Item::parse(&CopiedItem::from_text(text).expect("an item")).expect("read")
}

/// `lines`, each under the `header` of the advanced copy: a modifier of one line each.
fn headed(header: &str, lines: &str) -> String {
    lines
        .lines()
        .map(|line| format!("{{ {header} }}\n{line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A unique with the explicit modifier `lines`: one modifier each, or as their own
/// `{ … }` headers group them.
fn unique(lines: &str) -> Item {
    let modifiers = if lines.starts_with('{') {
        lines.to_owned()
    } else {
        headed("Unique Modifier", lines)
    };
    parse(&format!(
        "Item Class: Rings\nRarity: Unique\nTest Loop\nGold Ring\n--------\n\
         Item Level: 80\n--------\n{modifiers}"
    ))
}

fn line_stats(item: &Item) -> LineStats {
    LineStats::new(item, item.modifiers(), None)
}

fn key(modifier: usize, line: usize) -> StatKey {
    StatKey { modifier, line }
}

/// The filters `filters`, as `LineStats::stat_filters` takes them.
fn refs(filters: &[(StatKey, Filter)]) -> impl Iterator<Item = (StatKey, &Filter)> {
    filters.iter().map(|(key, filter)| (*key, filter))
}

fn filter(minimum: &str, maximum: &str) -> Filter {
    Filter {
        checked: true,
        minimum: minimum.to_owned(),
        maximum: maximum.to_owned(),
        bounds: None,
    }
}

/// The stat filter of the first line of `lines`, with the limits `minimum` and `maximum`.
fn searched(lines: &str, minimum: &str, maximum: &str) -> StatFilter {
    let item = unique(lines);
    let filters = line_stats(&item).stat_filters(refs(&[(key(0, 0), filter(minimum, maximum))]));
    filters.into_iter().next().expect("a stat filter")
}

fn stat(id: &str, minimum: Option<f64>, maximum: Option<f64>) -> StatFilter {
    StatFilter {
        ids: vec![id.to_owned()],
        minimum,
        maximum,
        rules_out: RulesOut::OfTheBase,
    }
}

#[test]
fn a_line_is_searched_by_the_id_of_its_stat_with_its_limits() {
    assert_eq!(
        searched("+52 to maximum Life", "45", "60"),
        stat("explicit.stat_3299347043", Some(45.0), Some(60.0))
    );
    assert_eq!(
        searched("+52 to maximum Life", "", ""),
        stat("explicit.stat_3299347043", None, None)
    );
}

#[test]
fn a_desecrated_fractured_or_vaal_line_is_searched_by_its_explicit_id() {
    let ids_of = |text: &str| -> Vec<Vec<String>> {
        let item = parse(text);
        let stats = line_stats(&item);
        item.modifiers()
            .iter()
            .enumerate()
            .filter(|(_, modifier)| {
                matches!(
                    modifier.origin,
                    Some(
                        ModifierOrigin::Desecrated
                            | ModifierOrigin::Fractured
                            | ModifierOrigin::Vaal
                    )
                )
            })
            .map(|(index, _)| match stats.get(key(index, 0)) {
                Some(LineStat::Searched(stat)) => stat.ids.clone(),
                other => panic!("searched: {other:?}"),
            })
            .collect()
    };

    assert_eq!(
        ids_of(include_str!(
            "../../item/test-items/en-rare-crossbow-all-modifiers.txt"
        )),
        [["explicit.stat_3336890334"], ["explicit.stat_1368271171"]],
        "a fractured, then a desecrated line"
    );
    assert_eq!(
        ids_of(include_str!(
            "../../item/test-items/fr-rare-body-armour.txt"
        )),
        [["explicit.stat_378817135"]],
        "a desecrated line written in French"
    );
    assert_eq!(
        ids_of(include_str!(
            "../../item/test-items/fr-unique-belt-vaal.txt"
        )),
        [["explicit.stat_3470876581"]],
        "the Vaal modifier of a corrupted unique"
    );
}

#[test]
fn a_reduced_line_of_an_increased_stat_swaps_its_limits() {
    // At most 18% reduced: at least -18% increased.
    assert_eq!(
        searched("18% reduced Movement Speed", "", "18"),
        stat("explicit.stat_2250533757", Some(-18.0), None)
    );
    assert_eq!(
        searched("18% reduced Movement Speed", "15", "25"),
        stat("explicit.stat_2250533757", Some(-25.0), Some(-15.0))
    );
    assert_eq!(
        searched("10% increased Movement Speed", "8", ""),
        stat("explicit.stat_2250533757", Some(8.0), None)
    );
}

#[test]
fn an_inverted_stat_has_the_other_sign_on_the_trade_site() {
    // The trade site counts the reduced charges used: an increase is a negative value.
    assert_eq!(
        searched("20% increased Charm Charges used", "", "20"),
        stat("explicit.stat_1570770415", Some(-20.0), None)
    );
    // Its minimum and its maximum swap.
    assert_eq!(
        searched("20% increased Charm Charges used", "15", "25"),
        stat("explicit.stat_1570770415", Some(-25.0), Some(-15.0))
    );
    // A reduced line of an inverted stat keeps its sign and its limits.
    assert_eq!(
        searched("20% reduced Charm Charges used", "15", ""),
        stat("explicit.stat_1570770415", Some(15.0), None)
    );
}

#[test]
fn a_line_of_several_numbers_is_searched_at_their_average() {
    let item = parse(
        "Item Class: One Hand Maces\nRarity: Unique\nTest Mace\nWooden Club\n--------\n\
         Item Level: 80\n--------\n{ Unique Modifier }\nAdds 24 to 51 Physical Damage",
    );
    let stats = line_stats(&item);

    assert_eq!(
        stats.stat_filters(refs(&[(key(0, 0), filter("37.5", ""))])),
        [stat("explicit.stat_1940865751", Some(37.5), None)]
    );
}

#[test]
fn a_number_written_in_the_string_of_a_stat_isnt_searched() {
    // The field holds the 5 only, the number the stat counts.
    assert_eq!(
        searched("1% more Unarmed Damage per 5 Strength", "5", "7"),
        stat("explicit.stat_3452816629", Some(5.0), Some(7.0))
    );
}

#[test]
fn an_option_stat_is_searched_by_its_option() {
    assert_eq!(
        searched("+2 to Level of all Arc Skills", "2", ""),
        stat("explicit.stat_448592698|98", Some(2.0), None)
    );
}

#[test]
fn a_stat_of_the_trade_site_is_searched_as_its_template_writes_it() {
    let trade = game_data::trade_stats();
    let item = unique(
        "20% reduced Damage per Patch\n\
         Sacrifice up to 10 Chaos Orbs to receive double on Trial completion",
    );
    let stats = LineStats::new(&item, item.modifiers(), Some(&trade));

    assert_eq!(
        stats.stat_filters(refs(&[
            (key(0, 0), filter("", "20")),
            (key(1, 0), filter("10", "")),
        ])),
        [
            // Its value is written as its template: 20, not -20.
            stat("explicit.stat_1000000001", None, Some(20.0)),
            // An option of the trade site, its number written in its template.
            stat("explicit.stat_3076483222|49977", None, None),
        ]
    );
}

/// Once the trade site gave its stats, a search sends the ids it lists only, since it refuses
/// whole a search with another one (`docs/game-data.md`, Checks on the copied items): here it
/// lists the maximum Life under a new id, one of the two ids of the Accuracy Rating, and
/// nothing for the maximum Mana.
#[test]
fn a_search_sends_the_ids_the_trade_site_lists_only() {
    let trade = game_data::english_trade_stats(&[
        ("explicit.stat_1000000009", "# to maximum Life"),
        ("explicit.stat_803737631", "# to Accuracy Rating"),
    ]);
    let item = unique("+42 to maximum Life\n+30 to maximum Mana\n+150 to Accuracy Rating");
    let filters = |trade| {
        LineStats::new(&item, item.modifiers(), trade).stat_filters(refs(&[
            (key(0, 0), filter("42", "")),
            (key(1, 0), filter("30", "")),
            (key(2, 0), filter("150", "")),
        ]))
    };
    let both = |ids: [&str; 2], minimum| StatFilter {
        ids: ids.map(str::to_owned).to_vec(),
        ..stat("", Some(minimum), None)
    };

    assert_eq!(
        filters(Some(&trade)),
        [
            stat("explicit.stat_1000000009", Some(42.0), None),
            stat("explicit.stat_803737631", Some(150.0), None),
        ]
    );
    assert_eq!(
        LineStats::new(&item, item.modifiers(), Some(&trade)).get(key(1, 0)),
        Some(&LineStat::Unsearchable)
    );
    // Until then, every id of the game data.
    assert_eq!(
        filters(None),
        [
            stat("explicit.stat_3299347043", Some(42.0), None),
            stat("explicit.stat_1050105434", Some(30.0), None),
            both(
                ["explicit.stat_691932474", "explicit.stat_803737631"],
                150.0
            ),
        ]
    );
}

#[test]
fn a_local_and_a_global_stat_are_both_searched() {
    assert_eq!(
        searched("+150 to Accuracy Rating", "150", "").ids,
        ["explicit.stat_691932474", "explicit.stat_803737631"]
    );
}

/// The stat filters of a French ring of the explicit modifiers `lines`, one modifier each, its
/// lines checked with the limits `limits`, in their order.
fn searched_together(lines: &str, limits: &[(&str, &str)]) -> Vec<StatFilter> {
    let item = parse(&format!(
        "Classe d'objet: Bagues\nRareté: Rare\nNœud apocalyptique\nBague prismatique\n\
         --------\nNiveau de l'objet: 82\n--------\n{lines}"
    ));
    let filters: Vec<(StatKey, Filter)> = limits
        .iter()
        .enumerate()
        .map(|(modifier, (minimum, maximum))| (key(modifier, 0), filter(minimum, maximum)))
        .collect();
    line_stats(&item).stat_filters(refs(&filters))
}

/// The rarity of a prefix and that of a suffix, two lines of one stat.
const TWO_RARITIES: &str = "{ Préfixe }\n15% d'Augmentation de la Rareté des Objets cédés\n\
     { Suffixe }\n17% d'Augmentation de la Rareté des Objets cédés\n\
     { Préfixe }\n+204 au Score de Précision";
const RARITY: &str = "explicit.stat_3917489142";

#[test]
fn two_lines_of_one_stat_are_searched_as_one_filter_of_their_sum() {
    // The trade site compares a stat by the sum of its modifiers (measured on 2026-12-27): two
    // filters, from 14 and from 15, found the rings of one of the two.
    let found = searched_together(TWO_RARITIES, &[("14", ""), ("15", ""), ("184", "")]);
    assert_eq!(found[0], stat(RARITY, Some(29.0), None));
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[1].minimum, Some(184.0));

    // A fractured one too, searched by the same id; a crafted one has an id of its own.
    let marked = |mark: &str| {
        let lines = TWO_RARITIES.replacen("cédés\n", &format!("cédés ({mark})\n"), 1);
        searched_together(&lines, &[("14", ""), ("15", "")])
    };
    assert_eq!(marked("fractured"), [stat(RARITY, Some(29.0), None)]);
    assert_eq!(
        marked("crafted"),
        [
            stat("crafted.stat_3917489142", Some(14.0), None),
            stat(RARITY, Some(15.0), None),
        ]
    );

    // On a magic item too, whose lines start checked.
    let magic = parse(
        "Item Class: Rings\nRarity: Magic\nMagpie's Gold Ring of Raiding\n--------\n\
         Item Level: 80\n--------\n\
         { Prefix Modifier }\n15% increased Rarity of Items found\n\
         { Suffix Modifier }\n17% increased Rarity of Items found",
    );
    assert_eq!(
        limits_of_two(&magic, [("14", ""), ("15", "")]),
        [(Some(29.0), None)]
    );
}

#[test]
fn the_sum_of_two_lines_never_rules_their_own_item_out() {
    let limits = |first, second| {
        let found = searched_together(TWO_RARITIES, &[first, second]);
        assert_eq!(found.len(), 1, "{found:?}");
        (found[0].minimum, found[0].maximum)
    };
    assert_eq!(limits(("14", "16"), ("15", "18")), (Some(29.0), Some(34.0)));
    // An increase gives zero at least: an empty minimum adds nothing. It has no most: an empty
    // maximum leaves the sum without one.
    assert_eq!(limits(("14", ""), ("", "")), (Some(14.0), None));
    assert_eq!(limits(("14", "16"), ("15", "")), (Some(29.0), None));
    assert_eq!(limits(("", ""), ("", "")), (None, None));

    // A reduction takes away: 15% and -5% are 10%, which a search from 14 would rule out.
    let reduced = TWO_RARITIES.replace("17% d'Augmentation", "5% de Réduction");
    let limits = |first, second| {
        let found = searched_together(&reduced, &[first, second]);
        assert_eq!(found.len(), 1, "{found:?}");
        (found[0].minimum, found[0].maximum)
    };
    assert_eq!(limits(("14", ""), ("", "")), (None, None));
    // At most 6% of reduction, as its field writes it.
    assert_eq!(limits(("14", ""), ("", "6")), (Some(8.0), None));
    // And it never adds: an empty minimum of its field is a maximum of zero.
    assert_eq!(limits(("14", "16"), ("", "6")), (Some(8.0), Some(16.0)));
}

#[test]
fn a_line_left_unchecked_only_widens_the_limits_of_its_stat() {
    // The trade site adds up every modifier of a stat, checked here or not: 20% increased and
    // 25% reduced are -5 there, which a search from 18 would rule out (923 jewels between -9
    // and -1 on 2026-12-27, which no modifier gives alone).
    let jewel = parse(
        "Item Class: Jewels\nRarity: Rare\nViper Glimmer\nTime-Lost Sapphire\n--------\n\
         Item Level: 80\n--------\n{ Prefix Modifier }\nUpgrades Radius to Large\n\
         25% reduced Effect of Small Passive Skills in Radius\n{ Suffix Modifier }\n\
         20% increased Effect of Small Passive Skills in Radius",
    );
    let limits_of = |checked: StatKey, minimum: &str, maximum: &str| {
        let found = line_stats(&jewel).stat_filters(refs(&[(checked, filter(minimum, maximum))]));
        assert_eq!(found.len(), 1, "{found:?}");
        (found[0].minimum, found[0].maximum)
    };
    let (reduced, increased) = (key(0, 1), key(1, 0));
    assert_eq!(limits_of(increased, "18", ""), (Some(-7.0), None));
    // A maximum already lets the reduction through.
    assert_eq!(limits_of(increased, "18", "24"), (Some(-7.0), Some(24.0)));
    // The increase, left unchecked, widens the maximum of the reduction alone: a minimum of 22
    // in its field is a maximum of -22.
    assert_eq!(limits_of(reduced, "22", ""), (None, Some(-2.0)));
    assert_eq!(limits_of(reduced, "", ""), (None, None));

    // The ring of 15% and 17%: the line unchecked never narrows the minimum.
    let alone = |minimum, maximum| {
        let found = searched_together(TWO_RARITIES, &[(minimum, maximum)]);
        (found[0].minimum, found[0].maximum)
    };
    assert_eq!(alone("14", ""), (Some(14.0), None));
    assert_eq!(alone("14", "16"), (Some(14.0), Some(33.0)));
}

#[test]
fn a_forged_number_too_long_to_be_read_leaves_its_limit_out_of_the_search() {
    // More digits than a number holds: read as infinite, which JSON can't write.
    let endless = "9".repeat(400);
    let sent = |forged: &str| {
        let lines = TWO_RARITIES.replace("17% d'Augmentation", forged);
        let query = ItemQuery {
            name: None,
            base: SearchedBase::Any,
            rarity: None,
            states: StateFilters::default(),
            properties: Vec::new(),
            stats: searched_together(&lines, &[("14", "16")]),
            sellers: Sellers::default(),
            seller_account: None,
        };
        query.to_json()["query"]["stats"][0]["filters"].clone()
    };

    // The line left unchecked widens one limit of its stat without end; the other stays.
    assert_eq!(
        sent(&format!("{endless}% de Réduction")),
        json!([{ "id": RARITY, "value": { "max": 16.0 } }])
    );
    assert_eq!(
        sent(&format!("{endless}% d'Augmentation")),
        json!([{ "id": RARITY, "value": { "min": 14.0 } }])
    );
}

/// A rare bow whose three accuracies, of a prefix, of a hybrid and of a suffix, aren't next to
/// each other, and are searched by two ids, local and global.
const THREE_ACCURACIES: &str = "Item Class: Bows\nRarity: Rare\nGale Thirst\nGemini Bow\n\
     --------\nItem Level: 82\n--------\n{ Prefix Modifier }\n+204 to Accuracy Rating\n\
     { Prefix Modifier }\n20% increased Physical Damage\n+67 to Accuracy Rating\n\
     { Suffix Modifier }\n15% increased Light Radius\n+50 to Accuracy Rating";

#[test]
fn the_lines_of_one_stat_are_added_up_wherever_they_are_on_the_item() {
    let bow = parse(THREE_ACCURACIES);
    let accuracy = |minimum| StatFilter {
        ids: ["explicit.stat_691932474", "explicit.stat_803737631"]
            .map(str::to_owned)
            .to_vec(),
        ..stat("", Some(minimum), None)
    };
    let checked = [
        (key(0, 0), filter("184", "")),
        (key(1, 0), filter("18", "")),
        (key(1, 1), filter("60", "")),
        (key(2, 1), filter("45", "")),
    ];

    // The prefix and the hybrid, the example of `specs.md`, its physical damage between them;
    // at the place of the first.
    let two = line_stats(&bow).stat_filters(refs(&checked[..3]));
    assert_eq!(two.len(), 2, "{two:?}");
    assert_eq!(two[0], accuracy(244.0));
    assert_eq!(two[1].minimum, Some(18.0));
    let three = line_stats(&bow).stat_filters(refs(&checked));
    assert_eq!(three.len(), 2, "{three:?}");
    assert_eq!(three[0], accuracy(289.0));
}

/// The limits of the filters of the two lines of one text of `item`, each the first of its
/// modifier, checked with the limits `limits`.
fn limits_of_two(item: &Item, limits: [(&str, &str); 2]) -> Vec<(Option<f64>, Option<f64>)> {
    let [first, second] = limits.map(|(minimum, maximum)| filter(minimum, maximum));
    let checked = [(key(0, 0), first), (key(1, 0), second)];
    let found = line_stats(item).stat_filters(refs(&checked));
    found
        .iter()
        .map(|found| (found.minimum, found.maximum))
        .collect()
}

#[test]
fn two_lines_that_are_no_ordinary_affix_keep_a_filter_each() {
    let ring = |lines: &str| {
        parse(&format!(
            "Item Class: Rings\nRarity: Rare\nWoe Loop\nGold Ring\n--------\n\
             Item Level: 80\n--------\n{lines}"
        ))
    };
    // The sum of two crafted lines isn't measured, and they may be two stats: an alloy gives a
    // weapon the global accuracy, an ordinary modifier the local one.
    for lines in [
        "{ Implicit Modifier }\n+6 to Dexterity\n{ Implicit Modifier }\n+7 to Dexterity",
        "+6 to Dexterity (rune)\n+7 to Dexterity (rune)",
        "+6 to Dexterity (enchant)\n+7 to Dexterity (enchant)",
        "{ Prefix Modifier }\n+6 to Dexterity (crafted)\n\
         { Suffix Modifier }\n+7 to Dexterity (crafted)",
    ] {
        assert_eq!(
            limits_of_two(&ring(lines), [("5", "6"), ("4", "")]),
            [(Some(5.0), Some(6.0)), (Some(4.0), None)],
            "{lines}"
        );
    }

    // What a corruption added is searched as an enchantment, but no other ring has it: each
    // filter keeps what it rules out.
    let corrupted =
        ring("+6 to Dexterity (enchant)\n--------\n{ Corruption Enhancement }\n+7 to Dexterity");
    let both = [(key(0, 0), filter("5", "")), (key(1, 0), filter("5", ""))];
    let found = line_stats(&corrupted).stat_filters(refs(&both));
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0].ids, found[1].ids);
    assert_eq!(
        [found[0].rules_out, found[1].rules_out],
        [RulesOut::OfTheLeague, RulesOut::OfTheBase]
    );
}

#[test]
fn two_lines_of_a_tablet_keep_a_filter_each() {
    // One line of the game data for two stats of the trade site, that of the map and that of
    // its boss, which an Overseer Tablet holds both: no tablet has three spirits of one. Written
    // from the game data, no such tablet being copied yet.
    let tablet = |of_the_map: &str, of_the_boss: &str| {
        parse(&format!(
            "Item Class: Tablet\nRarity: Magic\nOverseer Tablet\n--------\nItem Level: 80\n\
             --------\n{{ Prefix Modifier }}\n{of_the_map}\n{{ Suffix Modifier }}\n{of_the_boss}"
        ))
    };
    let spirits = tablet(
        "Map contains 1 additional Azmeri Spirit",
        "Map contains 2 additional Azmeri Spirits",
    );
    assert_eq!(
        limits_of_two(&spirits, [("1", ""), ("2", "")]),
        [(Some(1.0), None), (Some(2.0), None)]
    );
    // The line of the map writes no number: that of the boss keeps its minimum.
    let essences = tablet(
        "Map contains an additional Essence",
        "Map contains 2 additional Essences",
    );
    assert_eq!(
        limits_of_two(&essences, [("", ""), ("2", "")]),
        [(None, None), (Some(2.0), None)]
    );
}

#[test]
fn two_lines_of_a_unique_keep_a_filter_each() {
    // Whether a unique holds the local accuracy, the global one or both isn't in the game data.
    for (lines, second) in [
        ("+150 to Accuracy Rating\n+50 to Accuracy Rating", 40.0),
        ("+150 to Accuracy Rating\n-50 to Accuracy Rating", -60.0),
    ] {
        assert_eq!(
            limits_of_two(&unique(lines), [("150", "160"), (&second.to_string(), "")]),
            [(Some(150.0), Some(160.0)), (Some(second), None)],
            "{lines}"
        );
    }
}

/// The test items with two prefixes or suffixes of one stat, read on each copy, and how many
/// such pairs.
const TWO_AFFIXES_OF_ONE_STAT: [(&str, usize); 11] = [
    ("en-owner-rare-focus-kurgal.txt", 1),
    ("en-owner-rare-helmet-ulaman.txt", 1),
    ("en-owner-trade-rare-helmet-fractured.txt", 1),
    ("en-rare-bow-fractured.txt", 1),
    ("fr-1-0-rare-ring-item-rarity.txt", 1),
    ("fr-1-0-rare-staff.txt", 1),
    // Its life and its armour and evasion; the life of its implicit stays apart.
    ("fr-rare-body-armour-two-hybrids.txt", 2),
    ("fr-rare-focus-kurgal.txt", 1),
    ("fr-rare-helmet-ulaman.txt", 1),
    ("fr-trade-rare-bow-mirrored.txt", 1),
    ("fr-trade-rare-helmet-fractured.txt", 1),
];

#[test]
fn every_line_of_the_test_items_keeps_its_own_filter_but_two_affixes_of_one_stat() {
    let mut summed = Vec::new();
    for (file, text) in crate::item::test_items::ALL {
        let item = parse(text);
        let stats = line_stats(&item);
        // Each line the trade site searches, from its value to its value, and its own filter.
        let lines: Vec<((StatKey, Filter), StatFilter)> = stats
            .lines
            .iter()
            .filter_map(|line| {
                let stat = line.trade_stat()?;
                let value = stat
                    .value
                    .map_or(String::new(), |value| value.copied.to_string());
                let filter = filter(&value, &value);
                let own = stat.filter(&filter, stats.line_rules_out(line.key));
                Some(((line.key, filter), own))
            })
            .collect();
        let (checked, own): (Vec<_>, Vec<_>) = lines.into_iter().unzip();
        let alone: Vec<StatFilter> = checked
            .iter()
            .flat_map(|(key, filter)| stats.stat_filters([(*key, filter)]))
            .collect();
        let together = stats.stat_filters(refs(&checked));
        if together != own || alone != own {
            summed.push((file, own.len() - together.len()));
        }
    }
    assert_eq!(summed, TWO_AFFIXES_OF_ONE_STAT);
}

#[test]
fn a_line_without_number_leaves_the_sum_of_its_stat_without_limit() {
    let crossbow = parse(
        "Item Class: Crossbows\nRarity: Rare\nGale Thirst\nTense Crossbow\n--------\n\
         Item Level: 82\n--------\n{ Suffix Modifier }\nLoads an additional bolt\n\
         { Suffix Modifier }\nLoads 2 additional bolts",
    );
    // One bolt more, a number its line doesn't write: nothing bounds the sum, that line checked
    // or not.
    let found = line_stats(&crossbow).stat_filters(refs(&[(key(1, 0), filter("2", "2"))]));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].minimum, found[0].maximum), (None, None));
    assert_eq!(
        limits_of_two(&crossbow, [("", ""), ("2", "2")]),
        [(None, None)]
    );
}

#[test]
fn a_minimum_above_the_maximum_is_never_searched() {
    assert_eq!(
        searched("+52 to maximum Life", "55", "50"),
        stat("explicit.stat_3299347043", Some(55.0), Some(55.0))
    );
    assert_eq!(
        searched("18% reduced Movement Speed", "20", "16"),
        stat("explicit.stat_2250533757", Some(-20.0), Some(-20.0))
    );
}

#[test]
fn the_limits_are_searched_within_the_range_of_the_stat() {
    let item = unique("+52 to maximum Life");
    let mut life = filter("10", "90");
    life.bounds = Some(Range {
        min: 40.0,
        max: 60.0,
    });

    assert_eq!(
        line_stats(&item).stat_filters(refs(&[(key(0, 0), life)])),
        [stat("explicit.stat_3299347043", Some(40.0), Some(60.0))]
    );
}

#[test]
fn a_stat_written_on_two_lines_is_searched_by_its_first_line() {
    let item = unique(
        "{ Unique Modifier — Speed }\n\
         20(15-25)% chance to gain Onslaught for 3 seconds when you kill an\n\
         enemy affected by Abyssal Wasting",
    );
    let stats = line_stats(&item);

    assert_eq!(stats.get(key(0, 1)), Some(&LineStat::Continued));
    assert_eq!(stats.searched_line(key(0, 1)), key(0, 0));
    assert_eq!(stats.numbers(key(0, 0)), Some(&[0][..]));
    // The field holds the 20 only, not the 3 its string writes.
    let searched = stats.stat_filters(refs(&[
        (key(0, 0), filter("15", "25")),
        (key(0, 1), filter("", "")),
    ]));
    assert_eq!(searched.len(), 1, "{searched:?}");
    assert_eq!(searched[0].minimum, Some(15.0));
    assert_eq!(searched[0].maximum, Some(25.0));
}

#[test]
fn a_stat_whose_numbers_are_on_its_second_line_is_searched_by_it() {
    let item = unique(
        "{ Unique Modifier — Life }\n\
         Life that would be lost by taking Damage is instead Reserved\n\
         until you take no Damage to Life for 5(4-6) seconds",
    );
    let stats = line_stats(&item);

    assert_eq!(stats.get(key(0, 0)), Some(&LineStat::Continued));
    assert_eq!(stats.searched_line(key(0, 0)), key(0, 1));
    assert_eq!(
        stats.stat_filters(refs(&[(key(0, 1), filter("", "5"))])),
        [stat("explicit.stat_1777740627", None, Some(5.0))]
    );
}

#[test]
fn a_stat_is_searched_by_its_first_line_with_one_of_its_numbers() {
    let item = unique(
        "{ Unique Modifier — Damage }\n\
         Alternating every 5 seconds:\n\
         Take 20% more Damage from Hits\n\
         Take 20% more Damage over time",
    );
    let stats = line_stats(&item);

    // The 5 is written by the string of the stat.
    assert_eq!(stats.get(key(0, 0)), Some(&LineStat::Continued));
    assert_eq!(stats.numbers(key(0, 0)), Some(&[][..]));
    assert_eq!(stats.numbers(key(0, 1)), Some(&[0][..]));
    assert_eq!(stats.get(key(0, 2)), Some(&LineStat::Continued));
    assert_eq!(stats.searched_line(key(0, 2)), key(0, 1));
}

#[test]
fn every_line_of_a_stat_the_trade_site_cant_search_shares_its_searched_line() {
    // The stat of a unique as an implicit: no implicit id.
    let item = unique(
        "{ Implicit Modifier }\n\
         20(15-25)% chance to gain Onslaught for 3 seconds when you kill an\n\
         enemy affected by Abyssal Wasting",
    );
    let stats = line_stats(&item);

    assert_eq!(stats.get(key(0, 0)), Some(&LineStat::Unsearchable));
    assert_eq!(stats.get(key(0, 1)), Some(&LineStat::Unsearchable));
    assert_eq!(stats.searched_line(key(0, 0)), key(0, 0));
    assert_eq!(stats.searched_line(key(0, 1)), key(0, 0));
}

#[test]
fn an_unknown_line_is_its_own_searched_line() {
    // Two unknown lines of one modifier are never one stat.
    let item = unique(
        "Gain 3 Unknown Charges when you Dance\n\
         Gain 4 Other Charges when you Sing",
    );
    let stats = line_stats(&item);

    assert_eq!(stats.get(key(0, 0)), Some(&LineStat::Unsearchable));
    assert_eq!(stats.searched_line(key(0, 0)), key(0, 0));
    assert_eq!(stats.searched_line(key(0, 1)), key(0, 1));
    // A line it doesn't hold.
    assert_eq!(stats.searched_line(key(5, 2)), key(5, 2));
}

#[test]
fn a_line_the_trade_site_cant_search_isnt_a_stat_filter() {
    let item = unique("+52 to maximum Life\nGain 3 Unknown Charges when you Dance");
    let stats = line_stats(&item);

    assert!(matches!(stats.get(key(0, 0)), Some(LineStat::Searched(_))));
    assert_eq!(stats.get(key(1, 0)), Some(&LineStat::Unsearchable));
    // Found nowhere: all its numbers count.
    assert_eq!(stats.numbers(key(1, 0)), None);
    assert_eq!(
        stats.stat_filters(refs(&[(key(1, 0), filter("3", ""))])),
        Vec::new()
    );
}

/// The modifier `lines` of a rare weapon, one prefix each (the stats don't depend on the
/// affix), in `language`.
fn weapon(language: Language, lines: &str) -> Item {
    let (item, prefix) = match language {
        Language::English => (
            "Item Class: Bows\nRarity: Rare\nDoom Song\nGemini Bow\n--------\nItem Level: 80",
            "Prefix Modifier",
        ),
        Language::French => (
            "Classe d'objet: Arcs\nRareté: Rare\nChant funeste\nArc jumelé\n--------\n\
             Niveau de l'objet: 80",
            "Préfixe",
        ),
    };
    parse(&format!("{item}\n--------\n{}", headed(prefix, lines)))
}

#[test]
fn the_damage_and_the_attack_speed_of_a_weapon_are_known_in_every_language() {
    let english = weapon(
        Language::English,
        "152% increased Physical Damage\nAdds 3 to 71 Lightning Damage\n\
         14% increased Attack Speed\n109% increased Elemental Damage with Attacks\n\
         Adds 5 to 9 Chaos Damage",
    );
    let french = weapon(
        Language::French,
        "152% d'Augmentation des Dégâts Physiques\nAjoute 21 à 38 Dégâts Physiques",
    );

    // For each modifier, whether the physical DPS counts it, then the elemental one.
    let damage = |item: &Item| {
        let stats = line_stats(item);
        let counted =
            |modifier, property| stats.counts_in(key(modifier, 0), FilterKey::Property(property));
        (0..item.modifiers().len())
            .map(|modifier| {
                (
                    counted(modifier, Property::PhysicalDps),
                    counted(modifier, Property::ElementalDps),
                )
            })
            .collect::<Vec<_>>()
    };
    // The attack speed counts in both. Not the elemental damage of its attacks, which any
    // item gives; nor its chaos damage, which neither DPS filter counts.
    assert_eq!(
        damage(&english),
        [
            (true, false),
            (false, true),
            (true, true),
            (false, false),
            (false, false)
        ]
    );
    assert_eq!(damage(&french), [(true, false), (true, false)]);
}

/// A rare ring with resistances, life and strength in several groups, in `language`.
fn rare_ring(language: Language) -> Item {
    parse(match language {
        Language::English => {
            "Item Class: Rings\nRarity: Rare\nStorm Spiral\nSapphire Ring\n--------\n\
             Item Level: 77\n--------\n+10% to Lightning Resistance (rune)\n--------\n\
             { Implicit Modifier }\n+22% to Cold Resistance\n--------\n\
             { Prefix Modifier }\n+65 to maximum Life\n\
             { Suffix Modifier }\n+38% to Fire Resistance\n\
             { Suffix Modifier }\n+10% to all Elemental Resistances\n\
             { Suffix Modifier }\n+12 to Strength\n\
             { Suffix Modifier }\n+23% to Chaos Resistance"
        }
        Language::French => {
            "Classe d'objet: Anneaux\nRareté: Rare\nSpirale\nAnneau de saphir\n--------\n\
             Niveau de l'objet: 77\n--------\n+10% à la Résistance à la foudre (rune)\n\
             --------\n{ Modificateur Implicite }\n+22% à la Résistance au froid\n\
             --------\n{ Préfixe }\n+65 de Vie maximale\n\
             { Suffixe }\n+38% à la Résistance au feu\n\
             { Suffixe }\n+10% à toutes les Résistances Élémentaires\n\
             { Suffixe }\n+12 de Force\n\
             { Suffixe }\n+23% à la Résistance au chaos"
        }
    })
}

#[test]
fn the_pseudo_totals_add_up_the_lines_of_every_group_in_every_language() {
    for language in [Language::English, Language::French] {
        let item = rare_ring(language);
        let stats = line_stats(&item);
        let totals: Vec<(Pseudo, f64)> = stats
            .pseudo_totals()
            .iter()
            .map(|total| (total.pseudo, total.value))
            .collect();

        assert_eq!(
            totals,
            [
                // The rune, the implicit, and each element of all of them.
                (Pseudo::ElementalResistance, 100.0),
                (Pseudo::ChaosResistance, 23.0),
                // Each point of strength twice.
                (Pseudo::Life, 89.0),
                (Pseudo::Strength, 12.0),
            ],
            "{language:?}"
        );
        // Each of its lines counts in one of them.
        for modifier in 0..item.modifiers().len() {
            let counted = stats
                .pseudo_totals()
                .iter()
                .any(|total| stats.counts_in(key(modifier, 0), FilterKey::Pseudo(total.pseudo)));
            assert!(counted, "{language:?} {modifier}");
        }
    }
}

/// `# to all Attributes` is one stat of two stats of the game since Path of Exile 2 1.0
/// (`base_all_attributes`, then `additional_all_attributes`, the one the rules name): the line
/// counts in the totals by every game stat of its stat, not by the first alone. On an amulet
/// written by hand: no copied item has the line yet.
#[test]
fn a_line_of_a_stat_merged_from_two_game_stats_counts_in_the_totals() {
    for (language, text) in [
        (
            Language::English,
            "Item Class: Amulets\nRarity: Rare\nDoom Idol\nGold Amulet\n--------\n\
             Item Level: 80\n--------\n{ Prefix Modifier }\n+65 to maximum Life\n\
             { Suffix Modifier }\n+10 to all Attributes\n\
             { Suffix Modifier }\n+20 to Dexterity",
        ),
        (
            Language::French,
            "Classe d'objet: Amulettes\nRareté: Rare\nIdole funeste\nAmulette en or\n\
             --------\nNiveau de l'objet: 80\n--------\n{ Préfixe }\n+65 de Vie maximale\n\
             { Suffixe }\n+10 à tous les Attributs\n\
             { Suffixe }\n+20 de Dextérité",
        ),
    ] {
        let item = parse(text);
        assert_eq!(item.language(), language);
        let stats = line_stats(&item);
        let totals: Vec<(Pseudo, f64)> = stats
            .pseudo_totals()
            .iter()
            .map(|total| (total.pseudo, total.value))
            .collect();

        assert_eq!(
            totals,
            [
                // The life, and twice the strength of all the attributes.
                (Pseudo::Life, 85.0),
                (Pseudo::Dexterity, 30.0),
            ],
            "{language:?}"
        );
        // The line of all the attributes counts in both.
        for pseudo in [Pseudo::Life, Pseudo::Dexterity] {
            assert!(
                stats.counts_in(key(1, 0), FilterKey::Pseudo(pseudo)),
                "{language:?} {pseudo:?}"
            );
        }
    }
}

#[test]
fn a_negative_line_counts_against_its_total() {
    let item = parse(
        "Item Class: Rings\nRarity: Rare\nVile Loop\nAmethyst Ring\n--------\n\
         Item Level: 77\n--------\n{ Implicit Modifier }\n-13% to Chaos Resistance\n\
         --------\n{ Suffix Modifier }\n+17% to Fire and Chaos Resistances",
    );
    let totals: Vec<(Pseudo, f64)> = line_stats(&item)
        .pseudo_totals()
        .iter()
        .map(|total| (total.pseudo, total.value))
        .collect();

    assert_eq!(
        totals,
        [
            (Pseudo::ElementalResistance, 17.0),
            (Pseudo::ChaosResistance, 4.0),
        ]
    );
}

/// The totals of the item `text`, with the modifiers of the lines each adds up.
fn totals_of(text: &str) -> Vec<(Pseudo, f64, Vec<usize>)> {
    line_stats(&parse(text))
        .pseudo_totals()
        .iter()
        .map(|total| {
            let modifiers = total.lines.iter().map(|key| key.modifier).collect();
            (total.pseudo, total.value, modifiers)
        })
        .collect()
}

/// A rare ring of these `lines`, from its implicit on.
fn gold_ring(lines: &str) -> String {
    format!(
        "Item Class: Rings\nRarity: Rare\nDoom Knot\nGold Ring\n--------\n\
         Item Level: 82\n--------\n{lines}"
    )
}

#[test]
fn the_total_of_the_item_rarity_adds_up_the_modifiers_the_trade_site_adds_up() {
    // The implicit, the rune and the crafted modifier have ids of their own on the trade site,
    // which its explicit stat doesn't add up: counted, they would rule their own ring out.
    let marked = |mark: &str| {
        totals_of(&gold_ring(&format!(
            "8% increased Rarity of Items found (rune)\n--------\n\
             {{ Implicit Modifier }}\n12(6-15)% increased Rarity of Items found\n--------\n\
             {{ Prefix Modifier }}\n15% increased Rarity of Items found{mark}\n\
             {{ Suffix Modifier }}\n17% increased Rarity of Items found"
        )))
    };
    let both = [(Pseudo::ItemRarity, 32.0, vec![2, 3])];
    assert_eq!(marked(""), both);
    assert_eq!(marked(" (fractured)"), both);
    assert_eq!(marked(" (desecrated)"), both);
    assert_eq!(marked(" (crafted)"), [(Pseudo::ItemRarity, 17.0, vec![3])]);

    // One modifier is a total too, as the mana; the implicit alone isn't.
    assert_eq!(
        totals_of(&gold_ring(
            "{ Prefix Modifier }\n15% increased Rarity of Items found"
        )),
        [(Pseudo::ItemRarity, 15.0, vec![0])]
    );
    assert_eq!(
        totals_of(&gold_ring(
            "{ Implicit Modifier }\n12(6-15)% increased Rarity of Items found"
        )),
        []
    );
}

#[test]
fn the_rarity_of_a_map_isnt_a_total() {
    // The English data write it as one stat with the rarity of the equipment, whose id finds no
    // tablet: the total would rule the tablet itself out. The item class alone tells it: the
    // base of a magic item isn't known before the names of the trade site.
    for class in ["Tablet", "Waystones"] {
        for rarity in ["Rarity: Magic", "Rarity: Rare\nDread Sigil"] {
            assert_eq!(
                totals_of(&format!(
                    "Item Class: {class}\n{rarity}\nBountiful Unknown\n--------\n\
                     Item Level: 80\n--------\n{{ Prefix Modifier }}\n\
                     9% increased Rarity of Items found in Map"
                )),
                [],
                "{class} {rarity}"
            );
        }
    }
}

#[test]
fn the_total_of_the_item_rarity_is_searched_apart_from_its_lines() {
    let item = parse(crate::item::test_items::text(
        "fr-1-0-rare-ring-item-rarity.txt",
    ));
    let stats = line_stats(&item);
    let total = (FilterKey::Pseudo(Pseudo::ItemRarity), filter("29", ""));
    let prefix = (FilterKey::Stat(key(2, 0)), filter("14", ""));
    let suffix = (FilterKey::Stat(key(5, 0)), filter("15", ""));

    assert_eq!(
        stats.search_filters(std::slice::from_ref(&total)).stats,
        [stat(RARITY, Some(29.0), None)]
    );
    // Its lines checked by hand too: their sum, never added to the total that counts them.
    assert_eq!(
        stats.search_filters(&[total, prefix, suffix]).stats,
        [
            stat(RARITY, Some(29.0), None),
            stat(RARITY, Some(29.0), None),
        ]
    );
}

#[test]
fn a_pseudo_stat_is_searched_by_its_id_before_the_lines() {
    let item = rare_ring(Language::English);
    let stats = line_stats(&item);
    let filters = [
        (FilterKey::Stat(key(2, 0)), filter("60", "")),
        (
            FilterKey::Pseudo(Pseudo::ElementalResistance),
            filter("90", "120"),
        ),
        (FilterKey::Pseudo(Pseudo::Life), filter("", "")),
        (
            FilterKey::Pseudo(Pseudo::UnrevealedModifiers),
            filter("1", ""),
        ),
        (
            FilterKey::Pseudo(Pseudo::Strength),
            Filter {
                checked: false,
                ..filter("11", "")
            },
        ),
    ];

    assert_eq!(
        stats.search_filters(&filters).stats,
        [
            // Beyond what its base reaches: its implicit, fixed in the advanced copy, with a
            // catalyst (26.4), and its rune (10).
            stat(
                "pseudo.pseudo_total_elemental_resistance",
                Some(90.0),
                Some(120.0)
            ),
            stat("pseudo.pseudo_total_life", None, None),
            // It narrows the items of the base only: it compares no stat.
            StatFilter {
                rules_out: RulesOut::Nothing,
                ..stat("pseudo.pseudo_number_of_unrevealed_mods", Some(1.0), None)
            },
            stat("explicit.stat_3299347043", Some(60.0), None),
        ]
    );
}

#[test]
fn the_open_places_are_searched_by_their_pseudo_stat_and_rule_nothing_out() {
    let item = rare_ring(Language::English);
    let filters = [
        (FilterKey::OpenPlaces(Affix::Prefix), filter("2", "")),
        (FilterKey::OpenPlaces(Affix::Suffix), filter("1", "")),
    ];
    let open = |id: &str, minimum| StatFilter {
        rules_out: RulesOut::Nothing,
        ..stat(id, Some(minimum), None)
    };

    let search = line_stats(&item).search_filters(&filters);

    assert_eq!(
        search.stats,
        [
            open("pseudo.pseudo_number_of_empty_prefix_mods", 2.0),
            open("pseudo.pseudo_number_of_empty_suffix_mods", 1.0),
        ]
    );
    // Any item of any base may have a place open: neither a stat that compares the item, nor
    // a filter that narrows the search of a base unchecked.
    assert!(!search.compares_stats());
    assert!(!search.narrows());
    // Unchecked, nothing is asked.
    let unchecked = filters.map(|(key, filter)| {
        let filter = Filter {
            checked: false,
            ..filter
        };
        (key, filter)
    });
    assert_eq!(line_stats(&item).search_filters(&unchecked).stats, []);
}

#[test]
fn the_filters_of_a_search_are_those_checked_and_any_base_when_it_is_unchecked() {
    let item = unique("+52 to maximum Life\n+12 to Strength");
    let stats = line_stats(&item);
    let unchecked = |minimum| Filter {
        checked: false,
        ..filter(minimum, "")
    };
    let mut filters = vec![
        (FilterKey::BaseType, filter("", "")),
        (FilterKey::Property(Property::ItemLevel), unchecked("80")),
        (
            FilterKey::Property(Property::PhysicalDps),
            filter("220", ""),
        ),
        (FilterKey::Stat(key(0, 0)), filter("47", "")),
        (FilterKey::Stat(key(1, 0)), unchecked("11")),
    ];

    let searched = stats.search_filters(&filters);
    assert!(!searched.any_base);
    assert_eq!(
        searched.properties,
        [PropertyFilter {
            property: Property::PhysicalDps,
            minimum: Some(220.0),
            maximum: None,
            // Not a weapon: no DPS of its base to go beyond, items of the league only.
            rules_out: RulesOut::OfTheLeague,
        }]
    );
    assert_eq!(
        searched.stats,
        [stat("explicit.stat_3299347043", Some(47.0), None)]
    );
    filters[0].1.checked = false;
    assert!(stats.search_filters(&filters).any_base);
    // An item without filter of its base type, a unique, is searched by it.
    assert!(!stats.search_filters(&filters[1..]).any_base);
}

#[test]
fn the_rarity_is_searched_while_its_filter_is_checked_and_neither_narrows_nor_compares() {
    let item = rare_ring(Language::English);
    let stats = line_stats(&item);
    let rarity = |checked| {
        let filters = [(
            FilterKey::Rarity,
            Filter {
                checked,
                ..filter("", "")
            },
        )];
        stats.search_filters(&filters)
    };

    assert_eq!(
        rarity(true),
        SearchFilters {
            searches_rarity: true,
            ..SearchFilters::default()
        }
    );
    assert_eq!(rarity(false), SearchFilters::default());
    // It neither compares the item nor narrows a search of any base (`specs.md`).
    assert!(!rarity(true).narrows());
    assert!(!rarity(true).compares_stats());
}

#[test]
fn counts_the_affixes_a_rune_or_an_implicit_allows() {
    for text in [
        include_str!("../../item/test-items/en-owner-trade-rare-bow-mirrored.txt"),
        include_str!("../../item/test-items/fr-trade-rare-bow-mirrored.txt"),
    ] {
        let bow = parse(text);
        let stats = LineStats::new(&bow, bow.modifiers(), None);
        assert_eq!(stats.affixes_allowed(Affix::Suffix), 1);
        assert_eq!(stats.affixes_allowed(Affix::Prefix), 0);
    }

    let amulet = parse(
        "Item Class: Amulets\nRarity: Rare\nDoom Idol\nGloam Amulet\n--------\n\
         Item Level: 79\n--------\n+2 Suffix Modifiers allowed (rune)\n--------\n\
         { Implicit Modifier }\n-1 Prefix Modifier allowed\n\
         --------\n{ Prefix Modifier \"Hale\" (Tier: 9) }\n+12(10-14) to maximum Life",
    );
    let stats = LineStats::new(&amulet, amulet.modifiers(), None);
    assert_eq!(stats.affixes_allowed(Affix::Prefix), -1);
    assert_eq!(stats.affixes_allowed(Affix::Suffix), 2, "the plural");
}

#[test]
fn the_affixes_two_lines_allow_add_up() {
    // A rune that adds two suffixes and an implicit that takes one away: one, neither the
    // first line alone nor the last.
    let amulet = parse(
        "Item Class: Amulets\nRarity: Rare\nDoom Idol\nGloam Amulet\n--------\n\
         Item Level: 79\n--------\n+2 Suffix Modifiers allowed (rune)\n--------\n\
         { Implicit Modifier }\n-1 Suffix Modifier allowed",
    );
    let stats = LineStats::new(&amulet, amulet.modifiers(), None);
    assert_eq!(stats.affixes_allowed(Affix::Suffix), 1);
    assert_eq!(stats.affixes_allowed(Affix::Prefix), 0);
}

#[test]
fn a_forged_line_allows_ten_affixes_at_most() {
    // The first saturates the count of the affixes, the second reads as an infinite number.
    for number in ["2147483647", &"9".repeat(400)] {
        let ring = parse(&format!(
            "Item Class: Rings\nRarity: Rare\nGale Loop\nRuby Ring\n--------\n\
             Item Level: 80\n--------\n+{number} Prefix Modifiers allowed (rune)\n\
             -{number} Suffix Modifiers allowed (rune)"
        ));
        let stats = LineStats::new(&ring, ring.modifiers(), None);
        assert_eq!(stats.affixes_allowed(Affix::Prefix), 10, "{number}");
        assert_eq!(stats.affixes_allowed(Affix::Suffix), -10, "{number}");
    }
}

#[test]
fn forged_lines_allow_ten_affixes_at_most_together() {
    let suffixes = |rune: &str, implicit: &str| {
        let amulet = parse(&format!(
            "Item Class: Amulets\nRarity: Rare\nDoom Idol\nGloam Amulet\n--------\n\
             Item Level: 79\n--------\n{rune} Suffix Modifiers allowed (rune)\n--------\n\
             {{ Implicit Modifier }}\n{implicit} Suffix Modifiers allowed"
        ));
        LineStats::new(&amulet, amulet.modifiers(), None).affixes_allowed(Affix::Suffix)
    };
    let endless = "9".repeat(400);

    // Each line under the bound, their total over it.
    assert_eq!(suffixes("+8", "+8"), 10);
    // An infinite number added, the same taken away: not a number, no affix.
    assert_eq!(suffixes(&format!("+{endless}"), &format!("-{endless}")), 0);
}

#[test]
fn a_tablet_and_a_corrupted_waystone_have_their_own_affix_limits() {
    let limits = |text: &str| {
        let item = parse(text);
        let limits = LineStats::new(&item, item.modifiers(), None).affix_limits(&item);
        (limits.prefixes, limits.suffixes, limits.counted_only)
    };
    let waystone = "Item Class: Waystones\nRarity: Rare\nGrim Path\nWaystone (Tier 15)\n\
                    --------\nItem Level: 82";
    let tablet = "Item Class: Tablet\nRarity: Rare\nDread Sigil\nIrradiated Tablet\n\
                  --------\nItem Level: 80";

    // Seen on the trade site on 2026-10-31: three of each on a waystone, up to six of one
    // affix once corrupted, its fill its count alone; two of each on a rare tablet.
    assert_eq!(limits(waystone), (3, 3, false));
    assert_eq!(
        limits(&format!("{waystone}\n--------\nCorrupted")),
        (6, 6, true)
    );
    assert_eq!(limits(tablet), (2, 2, false));
    // Told by its item class: the base may be of a patch the game data don't know yet.
    let unknown = tablet.replace("Irradiated", "Unknown");
    assert_eq!(limits(&unknown), (2, 2, false));
    assert_eq!(
        limits(include_str!(
            "../../item/test-items/en-owner-magic-tablet.txt"
        )),
        (1, 1, false)
    );
    // Only a rare waystone is counted so once corrupted.
    let magic = "Item Class: Waystones\nRarity: Magic\nBurning Waystone (Tier 15)\n\
                 --------\nItem Level: 82\n--------\nCorrupted";
    assert_eq!(limits(magic), (1, 1, false));
    let ring = "Item Class: Rings\nRarity: Rare\nWoe Loop\nGold Ring\n--------\n\
                Item Level: 80\n--------\nCorrupted";
    assert_eq!(limits(ring), (3, 3, false));
}

#[test]
fn counts_the_affixes_allowed_by_a_line_the_trade_site_finds() {
    // Exiled Exchange 2 has no rune id for the prefixes allowed: the template of the
    // trade site finds the line once it is known, its stat without game id.
    let amulet = parse(
        "Item Class: Amulets\nRarity: Rare\nDoom Idol\nGloam Amulet\n--------\n\
         Item Level: 79\n--------\n+1 Prefix Modifier allowed (rune)",
    );
    let trade = game_data::trade_stats();
    for (trade, source) in [
        (None, game_data::StatSource::GameData),
        (Some(&trade), game_data::StatSource::TradeSite),
    ] {
        let found = game_data::modifier_stats(amulet.language(), &amulet.modifiers()[0], trade);
        assert_eq!(found[0].stat.as_ref().map(|stat| stat.source), Some(source));
        let stats = LineStats::new(&amulet, amulet.modifiers(), trade);
        assert_eq!(stats.affixes_allowed(Affix::Prefix), 1);
    }
}

/// The DPS of a base adds up the lines of the game stats `base_reach` names, each in its own
/// part of the damage: each is a stat of the game data in every language, and none may be two
/// of them, which a patch of the game that merged two would count twice without a word.
#[test]
fn the_stats_of_the_dps_are_stats_of_the_game_data_each_one_of_them_only() {
    let mut named: Vec<&str> = PHYSICAL_DPS.iter().chain(&ELEMENTAL_DPS).copied().collect();
    named.sort_unstable();
    named.dedup();
    assert_eq!(named.len(), 6);

    for language in [Language::English, Language::French] {
        for &stat in &named {
            let game_ids = game_data::stat_game_ids(language, stat)
                .unwrap_or_else(|| panic!("{stat} in the {language:?} game data"));
            let also: Vec<&str> = game_ids
                .into_iter()
                .filter(|&id| id != stat && named.contains(&id))
                .collect();
            assert!(
                also.is_empty(),
                "{stat} may also be {also:?} in the {language:?} game data"
            );
        }
    }
}

#[test]
fn two_copies_of_one_base_reach_the_physical_dps_of_that_base_with_their_runes() {
    // Two Warmonger Bows at 30 % quality, of other lines: 56-84 at their base, a hit of 70,
    // if the quality multiplies apart from the increased physical damage (the only reading
    // that gives both a whole base); at 30 % and 1.20 attacks per second, 109.2. The English
    // one keeps its rune, 40 % increased physical damage, which any bow may have: 152.9.
    for (text, reach) in [
        (
            include_str!("../../item/test-items/fr-trade-rare-bow-mirrored.txt"),
            109.2,
        ),
        (
            include_str!("../../item/test-items/en-owner-trade-rare-bow-mirrored.txt"),
            152.9,
        ),
    ] {
        let bow = parse(text);
        let found = line_stats(&bow).dps_reach.expect("a weapon").physical;
        assert!((found - reach).abs() < 1.0, "{found}");
    }
}

/// The modifier `lines` of a rare armour piece, one prefix each (the stats don't depend on the
/// affix), in `language`.
fn armour_piece(language: Language, lines: &str) -> Item {
    let (item, prefix) = match language {
        Language::English => (
            "Item Class: Helmets\nRarity: Rare\nGale Crest\nDivine Crown\n--------\n\
             Item Level: 80",
            "Prefix Modifier",
        ),
        Language::French => (
            "Classe d'objet: Casques\nRareté: Rare\nCrête du vent\nCouronne divine\n--------\n\
             Niveau de l'objet: 80",
            "Préfixe",
        ),
    };
    parse(&format!("{item}\n--------\n{}", headed(prefix, lines)))
}

#[test]
fn the_lines_that_raise_a_defence_of_an_armour_piece_are_known_in_every_language() {
    use Defence::{Armour, Block, EnergyShield, Evasion, RunicWard};

    // For each modifier, the defences whose filter counts it.
    let counted_by = |item: &Item| -> Vec<Vec<Defence>> {
        let stats = line_stats(item);
        (0..item.modifiers().len())
            .map(|modifier| {
                [Armour, Evasion, EnergyShield, Block, RunicWard]
                    .into_iter()
                    .filter(|&defence| {
                        let sum = FilterKey::Property(Property::Defence(defence));
                        stats.counts_in(key(modifier, 0), sum)
                    })
                    .collect()
            })
            .collect()
    };
    let english = armour_piece(
        Language::English,
        "+23 to Armour\n30% increased Armour\n\
         +19 to Evasion Rating\n42% increased Evasion Rating\n\
         +69 to maximum Energy Shield\n41% increased Energy Shield\n\
         24% increased Armour and Evasion\n\
         69% increased Armour and Energy Shield\n\
         30% increased Evasion and Energy Shield\n\
         20% increased Armour, Evasion and Energy Shield\n\
         +25 to maximum Runic Ward\n40% increased Runic Ward\n\
         24% increased Block chance\n\
         18% increased Energy Shield Recharge Rate\n\
         +28% to Cold Resistance",
    );
    // A hybrid is counted by each of its defences. Nothing counts the block of a shield, which
    // never starts checked; nor what a line gives beyond the defence of the item itself.
    assert_eq!(
        counted_by(&english),
        [
            vec![Armour],
            vec![Armour],
            vec![Evasion],
            vec![Evasion],
            vec![EnergyShield],
            vec![EnergyShield],
            vec![Armour, Evasion],
            vec![Armour, EnergyShield],
            vec![Evasion, EnergyShield],
            vec![Armour, Evasion, EnergyShield],
            vec![RunicWard],
            vec![RunicWard],
            vec![],
            vec![],
            vec![],
        ]
    );
    let french = armour_piece(
        Language::French,
        "+23 à l'Armure\n+19 au Score d'Évasion\n+36 de Bouclier d'énergie maximal\n\
         38% d'Augmentation du Bouclier d'énergie\n\
         42% d'Augmentation du Score d'Évasion\n\
         23% d'Augmentation de l'Armure et de l'Évasion\n\
         69% d'Augmentation de l'Armure et du Bouclier d'énergie\n\
         36% d'Augmentation de l'Armure, de l'Évasion et du Bouclier d'énergie\n\
         30% d'Augmentation de l'Armure\n\
         30% d'Augmentation de l'Évasion et du Bouclier d'énergie\n\
         +25 à la Sauvegarde runique maximale\n40% d'Augmentation de Sauvegarde runique\n\
         18% d'Augmentation du Taux de recharge du Bouclier d'énergie",
    );
    assert_eq!(
        counted_by(&french),
        [
            vec![Armour],
            vec![Evasion],
            vec![EnergyShield],
            vec![EnergyShield],
            vec![Evasion],
            vec![Armour, Evasion],
            vec![Armour, EnergyShield],
            vec![Armour, Evasion, EnergyShield],
            vec![Armour],
            vec![Evasion, EnergyShield],
            vec![RunicWard],
            vec![RunicWard],
            vec![],
        ]
    );
}

/// A defence of a base adds up the lines of the game stats `base_reach` names, those that add
/// to it apart from those that increase it: each is a stat of the game data in every language,
/// and none may be two of them, which a patch of the game that merged two would count twice
/// without a word.
#[test]
fn the_stats_of_a_defence_are_stats_of_the_game_data_each_one_of_them_only() {
    for defence in [
        Defence::Armour,
        Defence::Evasion,
        Defence::EnergyShield,
        Defence::RunicWard,
    ] {
        let stats = DefenceStats::of(defence).expect("the stats of its lines");
        let named: Vec<&str> = [stats.added]
            .into_iter()
            .chain(stats.increased.iter().copied())
            .collect();
        for language in [Language::English, Language::French] {
            for &stat in &named {
                let game_ids = game_data::stat_game_ids(language, stat)
                    .unwrap_or_else(|| panic!("{stat} in the {language:?} game data"));
                let also: Vec<&str> = game_ids
                    .into_iter()
                    .filter(|&id| id != stat && named.contains(&id))
                    .collect();
                assert!(
                    also.is_empty(),
                    "{stat} may also be {also:?} in the {language:?} game data"
                );
            }
        }
    }
    // The block of a shield compares nothing: no line is counted for it.
    assert!(DefenceStats::of(Defence::Block).is_none());
}

/// What the base of the item copied as `text` reaches of each of its defences.
fn defence_reach(text: &str) -> Vec<(Defence, f64)> {
    line_stats(&parse(text)).defence_reach
}

#[test]
fn an_armour_piece_reaches_the_defences_of_its_base_without_its_modifiers() {
    use Defence::{Armour, EnergyShield, Evasion, RunicWard};

    // A crown of 333 and 93, with 69 % increased armour and energy shield: 197 and 55 at its
    // base, as the bare Divine Crowns of the trade site, at 20 % of quality.
    assert_eq!(
        defence_reach(include_str!(
            "../../item/test-items/en-owner-rare-helmet-amanamu.txt"
        )),
        [(Armour, 236.45), (EnergyShield, 66.036)]
    );
    // The same runeforged, 314, 88 and 56: its Runic Ward is the one of its base.
    assert_eq!(
        defence_reach(include_str!(
            "../../item/test-items/en-owner-rare-helmet-runeforged.txt"
        )),
        [(Armour, 222.959), (EnergyShield, 62.485), (RunicWard, 67.2)]
    );
    // A French body armour of 479 and 434, two hybrids of 23 % and 24 % increased armour and
    // evasion, one adding 23 and 19 first.
    assert_eq!(
        defence_reach(include_str!(
            "../../item/test-items/fr-rare-body-armour-two-hybrids.txt"
        )),
        [(Armour, 363.42), (Evasion, 331.486)]
    );
    // A tiara from the in-game trade, 511 at 20 % of quality: +69, then 41 % and 98 %
    // increased, the quality apart.
    assert_eq!(
        defence_reach(include_str!(
            "../../item/test-items/en-owner-trade-rare-helmet-fractured.txt"
        )),
        [(EnergyShield, 131.008)]
    );
    // Boots without a line of defence, and a normal shield: what they show, at 20 %; the
    // block of the shield isn't reached by anything.
    assert_eq!(
        defence_reach(include_str!("../../item/test-items/fr-1-0-rare-boots.txt")),
        [(EnergyShield, 69.6)]
    );
    assert_eq!(
        defence_reach(include_str!(
            "../../item/test-items/fr-normal-exceptional-shield.txt"
        )),
        [(Armour, 134.4), (Evasion, 122.4)]
    );
}

/// A rare Divine Crown, 197 of armour at its base, as the in-game trade copies it: its
/// `armour` and its modifier `lines`.
fn crown(armour: u32, lines: &str) -> String {
    format!(
        "Item Class: Helmets\nRarity: Rare\nGale Crest\nDivine Crown\n--------\n\
         Armour: {armour} (augmented)\n--------\nItem Level: 80\n--------\n{lines}"
    )
}

#[test]
fn an_armour_piece_reaches_the_defences_of_its_base_with_its_runes() {
    // A rune of 20 % and a prefix of 69 %, added up: 197 × 1.89. Any crown may have the
    // rune: 197 × 1.2, then the usual quality apart.
    let rune = "20% increased Armour, Evasion and Energy Shield (rune)";
    let runed = crown(372, &format!("{rune}\n--------\n69% increased Armour"));
    assert_eq!(defence_reach(&runed), [(Defence::Armour, 283.429)]);
    // The rune alone, on a crown of 197 × 1.2: nothing but what any crown may have.
    let rune_alone = crown(236, &format!("{rune}\n--------\n+30 to maximum Mana"));
    assert_eq!(defence_reach(&rune_alone), [(Defence::Armour, 283.2)]);
    // Without the rune, the prefix alone.
    let plain = crown(333, "69% increased Armour");
    assert_eq!(defence_reach(&plain), [(Defence::Armour, 236.45)]);
    // A French robe of 567 at 20 % of quality, a rune of 36 %, a prefix of 76 % and one that
    // adds 70: 153 at its base, with its rune and its quality then.
    assert_eq!(
        defence_reach(include_str!(
            "../../item/test-items/fr-rare-body-armour.txt"
        )),
        [(Defence::EnergyShield, 249.496)]
    );
}

#[test]
fn a_defence_compares_the_item_beyond_what_its_base_reaches() {
    let stats = line_stats(&parse(&crown(333, "69% increased Armour")));
    let armour = |minimum| stats.property_rules_out(Property::Defence(Defence::Armour), minimum);
    // Its base reaches 236.45.
    assert_eq!(armour(Some(236.0)), RulesOut::OfTheLeague);
    assert_eq!(armour(Some(237.0)), RulesOut::OfTheBase);
    // Without a minimum, any crown passes.
    assert_eq!(armour(None), RulesOut::OfTheLeague);
    // A defence the crown doesn't have has no base to go beyond.
    assert_eq!(
        stats.property_rules_out(Property::Defence(Defence::Evasion), Some(1000.0)),
        RulesOut::OfTheLeague
    );
}

#[test]
fn a_defence_the_base_reaches_exactly_compares_nothing() {
    // A crown at the usual quality whose lines leave its armour alone: its base reaches the
    // 100 it shows, to the unit.
    let crown = parse(
        "Item Class: Helmets\nRarity: Rare\nGale Crest\nDivine Crown\n--------\n\
         Quality: +20% (augmented)\nArmour: 100 (augmented)\n--------\nItem Level: 80\n\
         --------\n+30 to maximum Mana",
    );
    let stats = line_stats(&crown);
    assert_eq!(stats.defence_reach, [(Defence::Armour, 100.0)]);
    let armour = |minimum| stats.property_rules_out(Property::Defence(Defence::Armour), minimum);
    assert_eq!(armour(Some(100.0)), RulesOut::OfTheLeague);
    assert_eq!(armour(Some(101.0)), RulesOut::OfTheBase);
}

#[test]
fn the_block_of_a_shield_never_compares_the_item() {
    // A shield whose block a line raised: any minimum, any shield of the league.
    let shield = parse(
        "Item Class: Shields\nRarity: Rare\nGale Bastion\nMammoth Targe\n--------\n\
         Block chance: 31% (augmented)\nArmour: 112\n--------\nItem Level: 82\n--------\n\
         24% increased Block chance",
    );
    assert_eq!(shield.defences().block, Some(31));
    let stats = line_stats(&shield);
    for minimum in [None, Some(1.0), Some(31.0), Some(90.0)] {
        assert_eq!(
            stats.property_rules_out(Property::Defence(Defence::Block), minimum),
            RulesOut::OfTheLeague,
            "{minimum:?}"
        );
    }
}

#[test]
fn what_a_corruption_added_compares_the_item_not_what_any_item_of_its_base_may_have() {
    // The first line of the modifier of `kind` of `item`, as a filter without limit.
    let rules_out = |item: &Item, kind: ModifierKind| {
        let modifier = item
            .modifiers()
            .iter()
            .position(|modifier| modifier.kind == kind)
            .expect("a modifier of that kind");
        line_stats(item).line_rules_out(key(modifier, 0))
    };
    let ring = parse(include_str!(
        "../../item/test-items/en-owner-rare-ring-catalyst.txt"
    ));
    // Rolled by its corruption: no other Prismatic Ring has its Dexterity.
    assert_eq!(
        rules_out(&ring, ModifierKind::Corruption),
        RulesOut::OfTheBase
    );
    assert_eq!(
        rules_out(&ring, ModifierKind::Implicit),
        RulesOut::OfTheLeague
    );
    // An enchantment and a rune go on any item of the base.
    let amulet = parse(include_str!(
        "../../item/test-items/en-owner-rare-amulet-catalyst.txt"
    ));
    assert_eq!(
        rules_out(&amulet, ModifierKind::Enchant),
        RulesOut::OfTheLeague
    );
    let bow = parse(include_str!(
        "../../item/test-items/en-owner-trade-rare-bow-mirrored.txt"
    ));
    assert_eq!(rules_out(&bow, ModifierKind::Rune), RulesOut::OfTheLeague);
}

#[test]
fn the_dexterity_a_corruption_added_isnt_what_the_base_reaches() {
    // 14 from its corruption and 28 from a suffix: a total of 42, which no line of its base
    // gives; its minimum compares the ring.
    let ring = parse(include_str!(
        "../../item/test-items/en-owner-rare-ring-catalyst.txt"
    ));
    let stats = line_stats(&ring);
    let dexterity = Pseudo::Dexterity;
    assert_eq!(
        stats.pseudo_rules_out(dexterity, Some(1.0)),
        RulesOut::OfTheBase
    );
    // Its elemental resistance is its implicit alone, +10(7-10)% to all: no modifier adds to
    // it, so that even a minimum beyond the 36 it reaches with its catalyst compares nothing.
    let elemental = Pseudo::ElementalResistance;
    assert_eq!(
        stats.pseudo_rules_out(elemental, Some(40.0)),
        RulesOut::OfTheLeague
    );
}

#[test]
fn a_minimum_the_base_reaches_exactly_compares_nothing() {
    // A rune of 12 and a suffix of 20: a helmet of the base with the rune alone has 12, and
    // passes a minimum of 12; none passes 13.
    let helmet = parse(
        "Item Class: Helmets\nRarity: Rare\nGale Crest\nHunter Hood\n--------\n\
         Item Level: 80\n--------\n+12% to Fire Resistance (rune)\n--------\n\
         +20% to Fire Resistance",
    );
    let stats = line_stats(&helmet);
    let elemental = Pseudo::ElementalResistance;
    assert_eq!(
        stats.pseudo_rules_out(elemental, Some(12.0)),
        RulesOut::OfTheLeague
    );
    assert_eq!(
        stats.pseudo_rules_out(elemental, Some(13.0)),
        RulesOut::OfTheBase
    );
}

#[test]
fn a_total_without_minimum_compares_only_what_the_base_never_has() {
    let helmet = |rune: &str| {
        parse(&format!(
            "Item Class: Helmets\nRarity: Rare\nGale Crest\nHunter Hood\n--------\n\
             Item Level: 80\n--------\n{rune}+20% to Fire Resistance"
        ))
    };
    let elemental = Pseudo::ElementalResistance;
    // Any helmet of the base with the rune has the total: an empty field rules none out.
    let runed = helmet("+12% to Fire Resistance (rune)\n--------\n");
    assert_eq!(
        line_stats(&runed).pseudo_rules_out(elemental, None),
        RulesOut::OfTheLeague
    );
    assert_eq!(
        line_stats(&helmet("")).pseudo_rules_out(elemental, None),
        RulesOut::OfTheBase
    );
}

#[test]
fn a_total_the_base_takes_from_reads_as_one_it_never_has() {
    // Written by hand: -13 from its implicit, +17 from a suffix. Whether the trade site rules
    // the other rings of the base out of a total without limits is an open question
    // (`backlog.md`, Edge cases).
    let ring = parse(
        "Item Class: Rings\nRarity: Rare\nVile Loop\nAmethyst Ring\n--------\n\
         Item Level: 77\n--------\n{ Implicit Modifier }\n-13% to Chaos Resistance\n\
         --------\n{ Suffix Modifier }\n+17% to Fire and Chaos Resistances",
    );
    let stats = line_stats(&ring);
    // A sum of zero or below is no total (`pseudo::totals`): the -13 isn't kept.
    assert!(stats.pseudo_reach.is_empty(), "{:?}", stats.pseudo_reach);
    assert_eq!(
        stats.pseudo_rules_out(Pseudo::ChaosResistance, None),
        RulesOut::OfTheBase
    );
}

#[test]
fn a_dps_without_minimum_compares_nothing() {
    let bow = parse(include_str!(
        "../../item/test-items/en-owner-trade-rare-bow-mirrored.txt"
    ));
    let stats = line_stats(&bow);
    let physical = |minimum| stats.property_rules_out(Property::PhysicalDps, minimum);
    // Its base reaches 152.9 with its rune.
    assert_eq!(physical(Some(150.0)), RulesOut::OfTheLeague);
    assert_eq!(physical(Some(155.0)), RulesOut::OfTheBase);
    assert_eq!(physical(None), RulesOut::OfTheLeague);
}

#[test]
fn the_dps_of_the_base_keeps_the_implicit_of_the_weapon() {
    // An attack speed of its base, implicit: every Temple Maul has it, so the property counts
    // it as the base's. A hit of 22.5 without its 10 % of physical damage, at the usual
    // quality and the 1.10 attacks shown: 22.5 / 1.1 × 1.2 × 1.10 = 27, where the implicit
    // taken for a line of the item would leave 24.545 (22.5 / 1.1 × 1.2), under the minimum
    // of 25.
    let maul = parse(
        "Item Class: Two Hand Maces\nRarity: Rare\nDoom Bane\nTemple Maul\n--------\n\
         Physical Damage: 17-28 (augmented)\nAttacks per Second: 1.10 (augmented)\n--------\n\
         Item Level: 80\n--------\n10% increased Attack Speed (implicit)\n--------\n\
         10% increased Physical Damage",
    );
    let stats = line_stats(&maul);
    assert_eq!(stats.dps_reach.expect("a weapon").physical, 27.0);
    assert_eq!(
        stats.property_rules_out(Property::PhysicalDps, Some(25.0)),
        RulesOut::OfTheLeague
    );
}

#[test]
fn a_property_of_a_waystone_or_of_a_gem_compares_the_item_the_others_dont() {
    // Neither a weapon nor an armour piece: no DPS nor defence of its base to go beyond.
    let stats = LineStats::default();
    for (property, expected) in [
        (Property::GemLevel, RulesOut::OfTheBase),
        (Property::GemSockets, RulesOut::OfTheBase),
        (
            Property::Waystone(WaystoneProperty::ItemRarity),
            RulesOut::OfTheBase,
        ),
        // Its tier is searched in place of its base type.
        (Property::WaystoneTier, RulesOut::OfTheLeague),
        (Property::ItemLevel, RulesOut::OfTheLeague),
        (Property::Sockets, RulesOut::OfTheLeague),
        (Property::Quality, RulesOut::OfTheLeague),
        (Property::RequiredLevel, RulesOut::OfTheLeague),
        (Property::PhysicalDps, RulesOut::OfTheLeague),
        (Property::ElementalDps, RulesOut::OfTheLeague),
        (Property::Defence(Defence::Armour), RulesOut::OfTheLeague),
        (Property::Defence(Defence::Block), RulesOut::OfTheLeague),
    ] {
        assert_eq!(
            stats.property_rules_out(property, Some(1.0)),
            expected,
            "{property:?}"
        );
    }
}

#[test]
fn a_catalyst_raises_the_implicits_of_a_ring_an_amulet_or_a_jewel_only() {
    let catalyst = |item: &str| ImplicitRolls::of(&parse(item)).catalyst;
    let rare = |class: &str, base: &str, quality: &str| {
        catalyst(&format!(
            "Item Class: {class}\nRarity: Rare\nGale Coil\n{base}\n--------\n\
             {quality}Item Level: 80"
        ))
    };
    let close = |found: f64, expected: f64| (found - expected).abs() < 1e-9;

    // The usual quality, which any item of the base may have; its own when higher.
    assert!(close(rare("Rings", "Prismatic Ring", ""), 1.2));
    assert!(close(rare("Amulets", "Gold Amulet", ""), 1.2));
    assert!(close(rare("Jewels", "Ruby", ""), 1.2));
    let cold = "Quality (Cold Modifiers): +40% (augmented)\n--------\n";
    assert!(close(rare("Rings", "Prismatic Ring", cold), 1.4));
    // The quality of an armour raises its defences, not its implicit.
    let armour = "Quality: +30% (augmented)\n--------\n";
    assert!(close(rare("Body Armours", "Ancestral Mail", armour), 1.0));
    // By its item class, which every copy writes: a base the game data doesn't know, a
    // magic item, whose name alone doesn't tell its base, and in French.
    assert!(close(rare("Rings", "Mystery Ring", ""), 1.2));
    let magic = |class: &str, name: &str| {
        catalyst(&format!(
            "Item Class: {class}\nRarity: Magic\n{name}\n--------\nItem Level: 80"
        ))
    };
    assert!(close(
        magic("Rings", "Hale Prismatic Ring of the Seal"),
        1.2
    ));
    assert!(close(magic("Body Armours", "Hale Ancestral Mail"), 1.0));
    let french = "Classe d'objet: Bagues\nRareté: Rare\nBoucle de tempête\n\
                  Bague prismatique\n--------\nNiveau de l'objet: 80";
    assert!(close(catalyst(french), 1.2));
}

#[test]
fn the_rings_the_amulets_and_the_jewels_of_the_test_items_take_catalysts() {
    // By their item class, in both languages: the copies whose file is named after one of
    // the three, and no other.
    for (file, text) in crate::item::test_items::ALL {
        let named = ["ring", "amulet", "jewel"]
            .iter()
            .any(|kind| file.contains(kind));
        assert_eq!(parse(text).takes_catalysts(), named, "{file}");
    }
}

#[test]
fn a_catalyst_doesnt_raise_an_implicit_that_counts_against_a_total() {
    // -13 of chaos resistance, fixed in the advanced copy: a catalyst would make it -15.6,
    // further from what the best ring of the base has.
    let ring = parse(
        "Item Class: Rings\nRarity: Rare\nVile Loop\nAmethyst Ring\n--------\n\
         Item Level: 77\n--------\n{ Implicit Modifier }\n-13% to Chaos Resistance\n\
         --------\n{ Suffix Modifier }\n+17% to Fire and Chaos Resistances",
    );
    let stats = line_stats(&ring);
    let implicit = stats
        .lines
        .iter()
        .find(|line| line.source == Source::Implicit)
        .expect("its implicit");
    assert!((implicit.reach + 13.0).abs() < 1e-9, "{}", implicit.reach);
}
