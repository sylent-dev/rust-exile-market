//! The reading of an item copied from the in-game trade on tables written by hand: what it
//! does whatever the patch of the game. The tests of `game_tests` read the tables and the
//! items of the game, and are the ones to look at when the game data are generated again.

use super::*;
use crate::game_data::modifiers::best_reading::MAX_READINGS;
use crate::game_data::modifiers::fixtures::{
    Added, AffixTiers, ENERGY_SHIELD, LIFE, MANA, RARITY, added, english_item, equipment, modifier,
    read_tables, summary, table_json,
};
use crate::game_data::modifiers::tables::Table;

/// The base type of the helmet of these tests, which the game doesn't know: its tables are
/// given to the search.
const HELMET: &str = "Helmet of the tests";

/// What [`read_in`] gives: for each modifier read, how many lines it has and the tier number
/// of each affix it can be; and the text of each line split with the affix and tier number of
/// its pure modifier.
type ReadIn = (Vec<(usize, AffixTiers)>, Added);

/// The tiers of the lines `texts` of an item of `item_level` copied from the in-game trade,
/// found among `tables` on a helmet with at most `limits` prefixes and suffixes. The tables
/// are written by hand, but the lines find their stat in the embedded stats of the game: the
/// templates of these tests ([`LIFE`], [`ENERGY_SHIELD`], [`RARITY`]) must stay among them.
fn read_in(tables: &[Table], item_level: u32, texts: &[&str], limits: (u32, u32)) -> ReadIn {
    let modifiers: Vec<Modifier> = texts.iter().map(|text| modifier(None, &[text])).collect();
    read_modifiers(tables, item_level, &modifiers, limits).0
}

/// [`read_in`] for `modifiers`, with what the search took and how it ended.
fn read_modifiers(
    tables: &[Table],
    item_level: u32,
    modifiers: &[Modifier],
    limits: (u32, u32),
) -> (ReadIn, Effort) {
    let (tiers, effort) = searched(tables, item_level, modifiers, limits);
    let TradeTiers { found, .. } = &tiers;
    ((summary(modifiers, found), added(modifiers, found)), effort)
}

/// What the search tells of `modifiers`, among `tables` on a helmet of `item_level` with at
/// most `limits` prefixes and suffixes, and what it took.
fn searched(
    tables: &[Table],
    item_level: u32,
    modifiers: &[Modifier],
    (prefixes, suffixes): (u32, u32),
) -> (TradeTiers, Effort) {
    let tables = ItemTables {
        all: tables,
        base: &equipment(&["helmet"]),
        item_level: Some(item_level),
    };
    let item = english_item(HELMET, item_level, AffixLimits::new(prefixes, suffixes));
    trade_tiers_in(&tables, &item, modifiers).expect("an item that isn't sanctified is searched")
}

/// The lines `texts` of an item of level 60 left without tier among `tables`, each with why,
/// on a helmet with at most `limits` prefixes and suffixes.
fn left_without_tier(tables: &[Table], texts: &[&str], limits: (u32, u32)) -> Vec<(usize, NoTier)> {
    let modifiers: Vec<Modifier> = texts.iter().map(|text| modifier(None, &[text])).collect();
    searched(tables, 60, &modifiers, limits).0.without_tier
}

#[test]
fn a_line_copied_from_the_in_game_trade_takes_the_worst_tier_its_item_level_allows() {
    use Affix::Prefix;
    let tables = read_tables(&[table_json(
        "Life",
        "prefix",
        &[LIFE],
        &[(1, &[(1, 10)]), (50, &[(5, 15)])],
    )]);
    let read = |item_level, text| read_in(&tables, item_level, &[text], (3, 3)).0;

    // In both tiers: the worst.
    assert_eq!(read(60, "+7 to maximum Life"), [(1, vec![(Prefix, 2)])]);
    assert_eq!(read(60, "+12 to maximum Life"), [(1, vec![(Prefix, 1)])]);
    // A tier above the level of the item can't have rolled.
    assert_eq!(read(40, "+12 to maximum Life"), []);
    // No tier holds the value.
    assert_eq!(read(60, "+16 to maximum Life"), []);
}

#[test]
fn a_sanctified_item_gets_no_tier_from_its_values() {
    let tables = read_tables(&[table_json("Life", "prefix", &[LIFE], &[(1, &[(1, 10)])])]);
    let tables = ItemTables {
        all: &tables,
        base: &equipment(&["helmet"]),
        item_level: Some(60),
    };
    let modifiers = [modifier(None, &["+7 to maximum Life"])];
    let found = |is_sanctified| {
        let item = TradeItem {
            is_sanctified,
            ..english_item(HELMET, 60, AffixLimits::new(3, 3))
        };
        trade_tiers_in(&tables, &item, &modifiers).map(|(tiers, _)| tiers)
    };

    assert_eq!(
        found(false).map(|tiers| summary(&modifiers, &tiers.found)),
        Some(vec![(1, vec![(Affix::Prefix, 1)])])
    );
    // Its values can each have left their tier, for the one next to it as well: its lines
    // aren't searched, and none is told without tier.
    assert_eq!(found(true), None);
}

#[test]
fn the_base_and_the_level_of_an_item_are_those_of_its_tables() {
    // The T1 `5–15` needs the item level 50.
    let tables = read_tables(&[table_json(
        "Life",
        "prefix",
        &[LIFE],
        &[(1, &[(1, 10)]), (50, &[(5, 15)])],
    )]);
    let tables = ItemTables {
        all: &tables,
        base: &equipment(&["helmet"]),
        item_level: Some(60),
    };
    let modifiers = [modifier(None, &["+12 to maximum Life"])];
    // The item tells a base type the game doesn't know and a level below the T1: the search
    // reads neither, its tables hold both.
    let item = english_item(HELMET, 10, AffixLimits::new(3, 3));

    let found = trade_tiers_in(&tables, &item, &modifiers).map(|(tiers, _)| tiers.found);

    assert_eq!(
        found.map(|found| summary(&modifiers, &found)),
        Some(vec![(1, vec![(Affix::Prefix, 1)])])
    );
}

#[test]
fn lines_pure_modifiers_and_their_hybrid_hold_have_no_tier_while_the_item_has_room() {
    use Affix::Prefix;
    let tables = pure_and_hybrid_tables();
    let lines = ["25% increased Energy Shield", "+25 to maximum Life"];

    // Two pure prefixes or their hybrid, the item having room for either: nothing tells which
    // rolled.
    let (read, split) = read_in(&tables, 60, &lines, (2, 0));
    assert_eq!(read, []);
    assert_eq!(split, []);
    // One prefix only: the hybrid, in its tier 1.
    let (read, split) = read_in(&tables, 60, &lines, (1, 0));
    assert_eq!(read, [(2, vec![(Prefix, 1)])]);
    assert_eq!(split, []);
    // In the other order of its lines too.
    let (read, _) = read_in(&tables, 60, &[lines[1], lines[0]], (1, 0));
    assert_eq!(read, [(2, vec![(Prefix, 1)])]);
    // Values no tier of the hybrid holds: two pure prefixes.
    let pure = ["30% increased Energy Shield", "+30 to maximum Life"];
    let (read, _) = read_in(&tables, 60, &pure, (2, 0));
    assert_eq!(read, [(1, vec![(Prefix, 1)]), (1, vec![(Prefix, 1)])]);
    // The tier of the hybrid that holds them above the level of the item: two pure prefixes.
    let (read, _) = read_in(&tables, 15, &lines, (2, 0));
    assert_eq!(read, [(1, vec![(Prefix, 1)]), (1, vec![(Prefix, 1)])]);
    // A life above its pure tier adds up the hybrid and the pure modifier, after the other
    // line of the hybrid.
    let lines = ["25% increased Energy Shield", "+45 to maximum Life"];
    let (read, split) = read_in(&tables, 60, &lines, (2, 0));
    assert_eq!(read, [(2, vec![(Prefix, 1)])]);
    assert_eq!(split, [("+45 to maximum Life".to_owned(), Prefix, 1)]);
}

/// The tables of [`pure_and_hybrid_tables`], with a rarity that rolls as a suffix.
fn pure_hybrid_and_rarity_tables() -> Vec<Table> {
    let mut tables = pure_and_hybrid_tables();
    tables.extend(read_tables(&[table_json(
        "Rarity",
        "suffix",
        &[RARITY],
        &[(1, &[(10, 20)])],
    )]));
    tables
}

#[test]
fn the_lines_of_a_hybrid_apart_are_in_doubt_too() {
    use Affix::Suffix;
    let tables = pure_hybrid_and_rarity_tables();
    // The in-game trade sorts its lines by stat: the rarity between the lines of the hybrid.
    let lines = [
        "25% increased Energy Shield",
        "15% increased Rarity of Items found",
        "+25 to maximum Life",
    ];

    let modifiers = lines.map(|text| modifier(None, &[text]));

    // Two pure prefixes or their hybrid; the rarity, which no other reading touches, keeps
    // its tier.
    let ((read, split), effort) = read_modifiers(&tables, 60, &modifiers, (2, 1));
    assert_eq!(read, [(1, vec![(Suffix, 1)])]);
    assert_eq!(split, []);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));
    // One prefix only: the hybrid is the only reading that fits, which the lines apart
    // don't let read, a modifier being read on consecutive lines; no tier rather than two
    // pure prefixes the item has no room for.
    let ((read, _), effort) = read_modifiers(&tables, 60, &modifiers, (1, 1));
    assert_eq!(read, [(1, vec![(Suffix, 1)])]);
    assert_eq!(
        effort.ending,
        Ending::OtherReadings(Outcome::OnlyAnotherFits)
    );
}

#[test]
fn a_line_read_alone_is_in_doubt_when_its_hybrid_reads_a_line_left_without_tier() {
    use Affix::{Prefix, Suffix};
    // No pure life: its line has no tier alone.
    let tables = read_tables(&[
        table_json(
            "EnergyShield",
            "prefix",
            &[ENERGY_SHIELD],
            &[(1, &[(21, 30)])],
        ),
        table_json(
            "Hybrid",
            "prefix",
            &[ENERGY_SHIELD, LIFE],
            &[(1, &[(20, 29), (10, 19)])],
        ),
        table_json("Rarity", "suffix", &[RARITY], &[(1, &[(10, 20)])]),
    ]);
    let (shield, rarity, life) = (
        "25% increased Energy Shield",
        "15% increased Rarity of Items found",
        "+15 to maximum Life",
    );

    // The lines of the hybrid following each other: the reading that reads the most lines.
    let (read, _) = read_in(&tables, 60, &[shield, life, rarity], (3, 3));
    assert_eq!(read, [(2, vec![(Prefix, 1)]), (1, vec![(Suffix, 1)])]);
    // Apart, the life is left without tier and the energy shield read alone, a pure prefix:
    // in doubt, since the hybrid reads both.
    let (read, _) = read_in(&tables, 60, &[shield, rarity, life], (3, 3));
    assert_eq!(read, [(1, vec![(Suffix, 1)])]);
    // Both are told in doubt: the energy shield a candidate holds, and the life, which only
    // that other reading reads.
    assert_eq!(
        left_without_tier(&tables, &[shield, rarity, life], (3, 3)),
        [(0, NoTier::InDoubt), (2, NoTier::InDoubt)]
    );
    // A life the hybrid doesn't hold: the energy shield is the pure prefix, and no modifier
    // holds the life.
    let unheld = [shield, rarity, "+25 to maximum Life"];
    let (read, _) = read_in(&tables, 60, &unheld, (3, 3));
    assert_eq!(read, [(1, vec![(Prefix, 1)]), (1, vec![(Suffix, 1)])]);
    assert_eq!(
        left_without_tier(&tables, &unheld, (3, 3)),
        [(2, NoTier::NoModifier)]
    );
}

#[test]
fn a_line_read_alone_is_in_doubt_when_its_hybrid_adds_up_on_a_line_left_without_tier() {
    use Affix::{Prefix, Suffix};
    let tables = pure_hybrid_and_rarity_tables();
    // The life is above its pure tier, and apart from the energy shield: no candidate splits
    // it with the hybrid, and it is left without tier.
    let lines = [
        "25% increased Energy Shield",
        "15% increased Rarity of Items found",
        "+45 to maximum Life",
    ];

    // The hybrid and the pure life add up to 45: the energy shield may be the hybrid's.
    let (read, split) = read_in(&tables, 60, &lines, (2, 1));
    assert_eq!(read, [(1, vec![(Suffix, 1)])]);
    assert_eq!(split, []);
    // No room for the hybrid and the pure life with a pure energy shield in doubt: with one
    // prefix only, nothing adds up to the life, and the energy shield is the pure prefix.
    let (read, _) = read_in(&tables, 60, &lines, (1, 1));
    assert_eq!(read, [(1, vec![(Prefix, 1)]), (1, vec![(Suffix, 1)])]);
}

#[test]
fn a_hybrid_in_doubt_leaves_its_room_to_a_line_that_can_be_a_prefix_or_a_suffix() {
    use Affix::{Prefix, Suffix};
    let mut tables = pure_hybrid_and_rarity_tables();
    tables.extend(read_tables(&[table_json(
        "RarityPrefix",
        "prefix",
        &[RARITY],
        &[(1, &[(10, 20)])],
    )]));
    let lines = [
        "25% increased Energy Shield",
        "+25 to maximum Life",
        "15% increased Rarity of Items found",
    ];

    // Two pure prefixes would leave the rarity the suffix only, their hybrid a prefix too.
    let (read, _) = read_in(&tables, 60, &lines, (2, 1));
    assert_eq!(read, [(1, vec![(Prefix, 1), (Suffix, 1)])]);
    // Values only the pure modifiers hold: the prefixes are full, the rarity is the suffix.
    let pure = [
        "30% increased Energy Shield",
        "+30 to maximum Life",
        lines[2],
    ];
    let (read, _) = read_in(&tables, 60, &pure, (2, 1));
    assert_eq!(
        read,
        [
            (1, vec![(Prefix, 1)]),
            (1, vec![(Prefix, 1)]),
            (1, vec![(Suffix, 1)])
        ]
    );
}

#[test]
fn a_line_no_tier_holds_alone_adds_up_a_pure_modifier_and_its_hybrid() {
    use Affix::Prefix;
    let tables = read_tables(&[
        table_json(
            "EnergyShield",
            "prefix",
            &[ENERGY_SHIELD],
            &[(1, &[(10, 20)]), (30, &[(21, 30)])],
        ),
        table_json(
            "Hybrid",
            "prefix",
            &[ENERGY_SHIELD, LIFE],
            &[(1, &[(10, 19), (20, 29)])],
        ),
    ]);
    let lines = ["45% increased Energy Shield", "+25 to maximum Life"];

    // 45% is above the pure tier 1: the 26 to 30 of that tier, with the 15 to 19 of the hybrid.
    let (read, split) = read_in(&tables, 60, &lines, (2, 0));
    assert_eq!(read, [(2, vec![(Prefix, 1)])]);
    assert_eq!(
        split,
        [("45% increased Energy Shield".to_owned(), Prefix, 1)]
    );
    // The two modifiers of a split take two places: without them, no tier.
    let (read, split) = read_in(&tables, 60, &lines, (1, 0));
    assert_eq!(read, []);
    assert_eq!(split, []);
    // The pure tier 1 above the level of the item: no way to add up 45%.
    let (read, _) = read_in(&tables, 25, &lines, (2, 0));
    assert_eq!(read, []);
}

#[test]
fn a_line_a_prefix_and_a_suffix_hold_keeps_the_affix_the_room_leaves() {
    use Affix::{Prefix, Suffix};
    let tables = read_tables(&[
        table_json("Life", "prefix", &[LIFE], &[(1, &[(1, 30)])]),
        table_json("RarityPrefix", "prefix", &[RARITY], &[(1, &[(10, 20)])]),
        table_json(
            "RaritySuffix",
            "suffix",
            &[RARITY],
            &[(1, &[(6, 12)]), (40, &[(13, 18)])],
        ),
    ]);
    let rarity = "15% increased Rarity of Items found";

    // Room for either.
    let (read, _) = read_in(&tables, 60, &[rarity], (1, 1));
    assert_eq!(read, [(1, vec![(Prefix, 1), (Suffix, 1)])]);
    // The life takes the only prefix.
    let (read, _) = read_in(&tables, 60, &["+25 to maximum Life", rarity], (1, 1));
    assert_eq!(read, [(1, vec![(Prefix, 1)]), (1, vec![(Suffix, 1)])]);
    // A value no tier holds alone adds up the prefix and the suffix, the prefix first.
    let (read, split) = read_in(
        &tables,
        60,
        &["38% increased Rarity of Items found"],
        (1, 1),
    );
    assert_eq!(read, [(1, vec![(Prefix, 1)])]);
    assert_eq!(
        split,
        [("38% increased Rarity of Items found".to_owned(), Suffix, 1)]
    );
}

#[test]
fn a_modifier_whose_header_tells_its_affix_isnt_read_and_takes_its_room() {
    use Affix::{Prefix, Suffix};
    let tables = read_tables(&[
        table_json("Life", "prefix", &[LIFE], &[(1, &[(21, 30)])]),
        table_json("RarityPrefix", "prefix", &[RARITY], &[(1, &[(10, 20)])]),
        table_json("RaritySuffix", "suffix", &[RARITY], &[(1, &[(10, 20)])]),
    ]);
    // What is read next to `other` on an item with room for one prefix and one suffix.
    let read_with = |other: Modifier| {
        let rarity = modifier(None, &["15% increased Rarity of Items found"]);
        read_modifiers(&tables, 60, &[other, rarity], (1, 1)).0.0
    };
    let life = "+25 to maximum Life";
    let either = [(1, vec![(Prefix, 1), (Suffix, 1)])];

    // A prefix by its header: no line to read, though the life of the tables holds it, and
    // the only prefix of the item, which leaves the rarity the suffix.
    let prefix = modifier(Some(Prefix), &[life]);
    assert_eq!(read_with(prefix), [(1, vec![(Suffix, 1)])]);
    // An implicit isn't read either, and is neither a prefix nor a suffix.
    let implicit = Modifier {
        kind: ModifierKind::Implicit,
        ..modifier(None, &[life])
    };
    assert_eq!(read_with(implicit), either);
    // Nor does a line no tier holds take the room of one.
    let unheld = modifier(None, &["+35 to maximum Life"]);
    assert_eq!(read_with(unheld), either);
}

#[test]
fn a_line_left_without_tier_is_in_doubt_or_held_by_no_modifier() {
    use NoTier::{InDoubt, NoModifier};
    let tables = pure_and_hybrid_tables();
    let lines = [
        "25% increased Energy Shield",
        "+25 to maximum Life",
        "+34 to maximum Mana",
        "+41 to the Rating of no Stat",
    ];

    // Two pure prefixes or their hybrid: in doubt. The mana, a stat no table has, and a line
    // no stat of the game data writes: held by no modifier.
    assert_eq!(
        left_without_tier(&tables, &lines, (2, 0)),
        [(0, InDoubt), (1, InDoubt), (2, NoModifier), (3, NoModifier)]
    );
    // One prefix only: the hybrid, found, isn't told without tier.
    assert_eq!(
        left_without_tier(&tables, &lines, (1, 0)),
        [(2, NoModifier), (3, NoModifier)]
    );
    // A value between two tiers, then one in a tier above the level of the item.
    let life = read_tables(&[table_json(
        "Life",
        "prefix",
        &[LIFE],
        &[(1, &[(21, 30)]), (70, &[(40, 50)])],
    )]);
    let unheld = ["+35 to maximum Life", "+45 to maximum Life"];
    assert_eq!(
        left_without_tier(&life, &unheld, (3, 3)),
        [(0, NoModifier), (1, NoModifier)]
    );
}

#[test]
fn a_line_only_a_modifier_out_of_the_room_holds_is_in_doubt_when_it_is_a_candidate() {
    use NoTier::{InDoubt, NoModifier};
    // The life alone is a suffix; the energy shield has no tier but in their hybrid, a prefix.
    let tables = read_tables(&[
        table_json("Life", "suffix", &[LIFE], &[(1, &[(21, 30)])]),
        table_json(
            "Hybrid",
            "prefix",
            &[ENERGY_SHIELD, LIFE],
            &[(1, &[(10, 19), (20, 29)])],
        ),
        table_json("Rarity", "suffix", &[RARITY], &[(1, &[(10, 20)])]),
    ]);
    let (shield, life, rarity) = (
        "15% increased Energy Shield",
        "+25 to maximum Life",
        "15% increased Rarity of Items found",
    );

    // No prefix: the life is read alone, and the hybrid, a candidate, stays out of the room.
    // It holds the energy shield all the same, which no other reading reads: in doubt.
    assert_eq!(
        left_without_tier(&tables, &[shield, life], (0, 1)),
        [(0, InDoubt)]
    );
    // Its lines apart, the hybrid is no candidate, and no reading in the room reads the energy
    // shield: held by no modifier, as far as the search tells.
    assert_eq!(
        left_without_tier(&tables, &[shield, rarity, life], (0, 2)),
        [(0, NoModifier)]
    );
    // The same for the second line of the hybrid: the energy shield alone is a suffix here,
    // and the life has no tier but in their hybrid.
    let tables = read_tables(&[
        table_json(
            "EnergyShield",
            "suffix",
            &[ENERGY_SHIELD],
            &[(1, &[(21, 30)])],
        ),
        table_json(
            "Hybrid",
            "prefix",
            &[ENERGY_SHIELD, LIFE],
            &[(1, &[(20, 29), (10, 19)])],
        ),
    ]);
    let lines = ["25% increased Energy Shield", "+15 to maximum Life"];
    assert_eq!(left_without_tier(&tables, &lines, (0, 1)), [(1, InDoubt)]);
}

#[test]
fn a_modifier_that_isnt_searched_isnt_told_without_tier() {
    let tables = pure_and_hybrid_tables();
    let life = "+35 to maximum Life";
    let unsearched = [
        // Its header tells its affix.
        modifier(Some(Affix::Prefix), &[life]),
        Modifier {
            kind: ModifierKind::Implicit,
            ..modifier(None, &[life])
        },
        // Not revealed yet, it has no line.
        Modifier {
            is_unrevealed: true,
            ..modifier(Some(Affix::Suffix), &[])
        },
    ];

    let (tiers, _) = searched(&tables, 60, &unsearched, (3, 3));

    assert_eq!(tiers, TradeTiers::default());
}

/// Two pure prefixes of one tier, `21–30`, and their hybrid of two tiers, `10–19` and
/// `20–29` on each line.
fn pure_and_hybrid_tables() -> Vec<Table> {
    read_tables(&[
        table_json("Life", "prefix", &[LIFE], &[(1, &[(21, 30)])]),
        table_json(
            "EnergyShield",
            "prefix",
            &[ENERGY_SHIELD],
            &[(1, &[(21, 30)])],
        ),
        table_json(
            "Hybrid",
            "prefix",
            &[ENERGY_SHIELD, LIFE],
            &[(1, &[(10, 19), (10, 19)]), (20, &[(20, 29), (20, 29)])],
        ),
    ])
}

#[test]
fn two_fractured_lines_are_one_hybrid_whatever_the_room() {
    use Affix::Prefix;
    let tables = pure_and_hybrid_tables();
    let fractured = |text: &str| Modifier {
        origin: Some(ModifierOrigin::Fractured),
        ..modifier(None, &[text])
    };
    let lines = [
        fractured("25% increased Energy Shield"),
        fractured("+25 to maximum Life"),
    ];

    // An item has one fractured modifier: not two pure ones, even with room for them.
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines, (3, 3));
    assert_eq!(read, [(2, vec![(Prefix, 1)])]);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));
    // A fractured line and another aren't the lines of one modifier, even when the item has
    // room for one prefix only: no reading fits, and both stay pure.
    let lines = [
        fractured("25% increased Energy Shield"),
        modifier(None, &["+25 to maximum Life"]),
    ];
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines, (1, 3));
    assert_eq!(read, [(1, vec![(Prefix, 1)]), (1, vec![(Prefix, 1)])]);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::NoneFits));
}

#[test]
fn the_lines_another_reading_adds_up_in_as_many_modifiers_have_no_tier() {
    use Affix::{Prefix, Suffix};
    // Two pure prefixes from 1: with the life of the hybrid, `10–19`, the pure life adds up
    // to 25 as well, two modifiers as the two pure ones; the hybrid alone doesn't hold 25.
    let tables = read_tables(&[
        table_json("Life", "prefix", &[LIFE], &[(1, &[(1, 30)])]),
        table_json(
            "EnergyShield",
            "prefix",
            &[ENERGY_SHIELD],
            &[(1, &[(1, 30)])],
        ),
        table_json(
            "Hybrid",
            "prefix",
            &[ENERGY_SHIELD, LIFE],
            &[(1, &[(20, 29), (10, 19)])],
        ),
        table_json("Rarity", "suffix", &[RARITY], &[(1, &[(10, 20)])]),
    ]);
    let rarity = "15% increased Rarity of Items found";

    // Both lines in doubt; the rarity, which no other reading touches, keeps its tier.
    let lines = ["25% increased Energy Shield", "+25 to maximum Life", rarity];
    let (read, split) = read_in(&tables, 60, &lines, (2, 1));
    assert_eq!(read, [(1, vec![(Suffix, 1)])]);
    assert_eq!(split, []);
    // At 30, the hybrid adds up with a pure energy shield and a pure life only, three
    // modifiers for the two pure ones: a modifier holding a line alone is the likelier.
    let lines = ["30% increased Energy Shield", "+30 to maximum Life", rarity];
    let (read, _) = read_in(&tables, 60, &lines, (3, 1));
    assert_eq!(
        read,
        [
            (1, vec![(Prefix, 1)]),
            (1, vec![(Prefix, 1)]),
            (1, vec![(Suffix, 1)])
        ]
    );
}

#[test]
fn another_reading_of_a_split_line_leaves_it_without_tier_whatever_it_makes() {
    use Affix::Prefix;
    let tables = read_tables(&[
        table_json(
            "EnergyShield",
            "prefix",
            &[ENERGY_SHIELD],
            &[(1, &[(10, 20)]), (30, &[(21, 30)])],
        ),
        table_json(
            "Hybrid",
            "prefix",
            &[ENERGY_SHIELD, LIFE],
            &[(1, &[(10, 19), (1, 9)]), (30, &[(15, 24), (20, 29)])],
        ),
        table_json("Life", "prefix", &[LIFE], &[(1, &[(10, 24)])]),
    ]);
    let lines = ["45% increased Energy Shield", "+25 to maximum Life"];

    // Two prefixes: the hybrid T1 and the pure energy shield T1 add up to 45, the only
    // reading.
    let (read, split) = read_in(&tables, 60, &lines, (2, 0));
    assert_eq!(read, [(2, vec![(Prefix, 1)])]);
    assert_eq!(
        split,
        [("45% increased Energy Shield".to_owned(), Prefix, 1)]
    );
    // A third prefix: the hybrid T2 with the same pure energy shield and a pure life, one
    // modifier more, which a line read alone would rule out and a split line doesn't.
    let (read, split) = read_in(&tables, 60, &lines, (3, 0));
    assert_eq!(read, []);
    assert_eq!(split, []);
}

#[test]
fn a_doubt_stays_in_the_part_of_the_item_it_is_about() {
    use Affix::Prefix;
    let mut tables = pure_and_hybrid_tables();
    tables.extend(read_tables(&[table_json(
        "Mana",
        "prefix",
        &[MANA],
        &[(1, &[(10, 25)]), (30, &[(20, 40)])],
    )]));
    let lines = [
        "25% increased Energy Shield",
        "+25 to maximum Life",
        "+22 to maximum Mana",
    ];

    // The energy shield and the life, two pure prefixes or their hybrid, are in doubt; the
    // mana, in two tiers of its modifier whichever reads them, keeps the worst.
    let (read, _) = read_in(&tables, 60, &lines, (3, 0));
    assert_eq!(read, [(1, vec![(Prefix, 2)])]);
}

#[test]
fn two_hybrids_that_share_a_line_leave_it_without_tier_when_both_follow_it() {
    use Affix::{Prefix, Suffix};
    let hybrid = |modifier_type, affix, other| {
        table_json(
            modifier_type,
            affix,
            &[ENERGY_SHIELD, other],
            &[(1, &[(20, 29), (10, 19)])],
        )
    };
    // No pure modifier: the energy shield is a hybrid with the life or with the mana, the
    // other line then without tier.
    let tables = read_tables(&[
        hybrid("HybridLife", "prefix", LIFE),
        hybrid("HybridMana", "prefix", MANA),
    ]);
    let (life, shield, mana) = (
        "+15 to maximum Life",
        "25% increased Energy Shield",
        "+15 to maximum Mana",
    );

    // Two readings as good: the order of the lines doesn't choose one.
    let (read, _) = read_in(&tables, 60, &[life, shield, mana], (3, 3));
    assert_eq!(read, []);
    let (read, _) = read_in(&tables, 60, &[mana, shield, life], (3, 3));
    assert_eq!(read, []);
    // The energy shield first, the lines of one hybrid are apart, which no candidate reads:
    // the other one is shown as sure (an entry of the backlog).
    let (read, _) = read_in(&tables, 60, &[shield, life, mana], (3, 3));
    assert_eq!(read, [(2, vec![(Prefix, 1)])]);
    // The hybrid with the mana a suffix: a rarity that rolls as both keeps both affixes,
    // each reading leaving it another one.
    let tables = read_tables(&[
        hybrid("HybridLife", "prefix", LIFE),
        hybrid("HybridMana", "suffix", MANA),
        table_json("RarityPrefix", "prefix", &[RARITY], &[(1, &[(10, 20)])]),
        table_json("RaritySuffix", "suffix", &[RARITY], &[(1, &[(10, 20)])]),
    ]);
    let rarity = "15% increased Rarity of Items found";
    let both = [(1, vec![(Prefix, 1), (Suffix, 1)])];
    let (read, _) = read_in(&tables, 60, &[life, shield, mana, rarity], (1, 1));
    assert_eq!(read, both);
    let (read, _) = read_in(&tables, 60, &[mana, shield, life, rarity], (1, 1));
    assert_eq!(read, both);
}

#[test]
fn a_line_split_in_two_ways_as_good_has_no_tier_and_keeps_its_room() {
    use Affix::Prefix;
    // The rarity, 30, adds up a prefix and a suffix in two ways: T1 and T2, or T2 and T1.
    let rarity = |modifier_type, affix| {
        table_json(
            modifier_type,
            affix,
            &[RARITY],
            &[(1, &[(10, 14)]), (30, &[(16, 20)])],
        )
    };
    let mut tables = pure_and_hybrid_tables();
    tables.extend(read_tables(&[
        rarity("RarityPrefix", "prefix"),
        rarity("RaritySuffix", "suffix"),
    ]));
    let lines = [
        "30% increased Rarity of Items found",
        "25% increased Energy Shield",
        "+25 to maximum Life",
    ];

    // Two prefixes: the rarity, without tier, still takes one, so that the other lines are
    // their hybrid, where two pure prefixes would be as likely without it.
    let (read, split) = read_in(&tables, 60, &lines, (2, 1));
    assert_eq!(read, [(2, vec![(Prefix, 1)])]);
    assert_eq!(split, []);
    // The rarity is told in doubt, two readings as good splitting it otherwise.
    assert_eq!(
        left_without_tier(&tables, &lines, (2, 1)),
        [(0, NoTier::InDoubt)]
    );
    // A third prefix: two pure prefixes fit too, and nothing tells which rolled.
    let (read, _) = read_in(&tables, 60, &lines, (3, 1));
    assert_eq!(read, []);
}

#[test]
fn a_best_reading_out_of_the_room_keeps_only_the_tiers_every_reading_in_the_room_gives() {
    use Affix::Prefix;
    let prefixes = [
        table_json("LifePrefix", "prefix", &[LIFE], &[(1, &[(40, 60)])]),
        table_json("ManaPrefix", "prefix", &[MANA], &[(1, &[(25, 35)])]),
        table_json("RarityPrefix", "prefix", &[RARITY], &[(1, &[(10, 20)])]),
    ];
    let with = |suffixes: &[String]| read_tables(&[prefixes.as_slice(), suffixes].concat());
    let (life, mana, rarity) = (
        "+50 to maximum Life",
        "+30 to maximum Mana",
        "15% increased Rarity of Items found",
    );
    let pure = (1, vec![(Prefix, 1)]);

    // A hybrid suffix and a pure suffix of each stat add up to the life and to the mana.
    let adding_up = [
        table_json(
            "HybridSuffix",
            "suffix",
            &[LIFE, MANA],
            &[(1, &[(20, 29), (10, 19)])],
        ),
        table_json("LifeSuffix", "suffix", &[LIFE], &[(1, &[(20, 29)])]),
        table_json("ManaSuffix", "suffix", &[MANA], &[(1, &[(10, 19)])]),
    ];
    let tables = with(&adding_up);
    let lines = [life, mana].map(|text| modifier(None, &[text]));
    // Room for both prefixes: three suffixes for two prefixes, which a modifier holding its
    // line alone rules out.
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines, (2, 3));
    assert_eq!(read, [pure.clone(), pure.clone()]);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));
    // Room for one prefix only: the two prefixes can't be, and the three suffixes, the only
    // reading in the room, read neither line as they do.
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines, (1, 3));
    assert_eq!(read, []);
    assert_eq!(
        effort.ending,
        Ending::OtherReadings(Outcome::OnlyAnotherFits)
    );
    // No room for three suffixes either: no reading fits, and the lines keep their tiers.
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines, (1, 2));
    assert_eq!(read, [pure.clone(), pure.clone()]);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::NoneFits));
    // A rarity every reading in the room reads as the prefix keeps its tier.
    let lines = [life, mana, rarity].map(|text| modifier(None, &[text]));
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines, (2, 3));
    assert_eq!(read, std::slice::from_ref(&pure));
    assert_eq!(
        effort.ending,
        Ending::OtherReadings(Outcome::OnlyAnotherFits)
    );
    // A rarity that two tiers of its prefix hold takes the worst one while the best reading
    // fits the room, a reading a tier apart being no doubt.
    let mut two_tiers = prefixes.clone();
    two_tiers[2] = table_json(
        "RarityPrefix",
        "prefix",
        &[RARITY],
        &[(1, &[(10, 16)]), (1, &[(14, 20)])],
    );
    let tables = read_tables(&[two_tiers.as_slice(), &adding_up].concat());
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines, (3, 3));
    assert_eq!(read, [pure.clone(), pure.clone(), (1, vec![(Prefix, 2)])]);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));
    // Out of the room, it has none: of the readings in the room, one reads it in the worst
    // tier, as the best reading does, and one in the other, so that they don't all give it.
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines, (2, 3));
    assert_eq!(read, []);
    assert_eq!(
        effort.ending,
        Ending::OtherReadings(Outcome::OnlyAnotherFits)
    );

    // Three pure suffixes of each stat: two readings in the room, each with one of the
    // prefixes and the suffixes of the other stat. Each prefix has a reading that gives
    // it, none gives both.
    let suffix = |modifier_type: &str, template, range| {
        table_json(modifier_type, "suffix", &[template], &[(1, &[range])])
    };
    let tables = with(&[
        suffix("LifeA", LIFE, (15, 18)),
        suffix("LifeB", LIFE, (15, 18)),
        suffix("LifeC", LIFE, (15, 18)),
        suffix("ManaA", MANA, (9, 11)),
        suffix("ManaB", MANA, (9, 11)),
        suffix("ManaC", MANA, (9, 11)),
    ]);
    let lines = [life, mana].map(|text| modifier(None, &[text]));
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines, (1, 3));
    assert_eq!(read, []);
    assert_eq!(
        effort.ending,
        Ending::OtherReadings(Outcome::OnlyAnotherFits)
    );
}

#[test]
fn a_line_only_a_reading_in_the_room_reads_changes_no_tier_but_those_of_its_modifier() {
    use Affix::Suffix;
    // No pure life, and a hybrid that is a suffix.
    let tables = read_tables(&[
        table_json(
            "EnergyShield",
            "prefix",
            &[ENERGY_SHIELD],
            &[(1, &[(21, 30)])],
        ),
        table_json(
            "Hybrid",
            "suffix",
            &[ENERGY_SHIELD, LIFE],
            &[(1, &[(20, 29), (10, 19)])],
        ),
        table_json("Rarity", "suffix", &[RARITY], &[(1, &[(10, 20)])]),
    ]);
    // The rarity between the lines of the hybrid, which no candidate reads then: the best
    // reading takes the energy shield for the pure prefix and leaves the life without tier.
    let lines = [
        "25% increased Energy Shield",
        "15% increased Rarity of Items found",
        "+15 to maximum Life",
    ]
    .map(|text| modifier(None, &[text]));

    // No room for a prefix: the hybrid and the rarity are the only reading in the room. The
    // life it reads, which had no tier to lose, leaves without tier the energy shield, the
    // other line of its hybrid, and no other line: the rarity, read the same, keeps its own.
    let ((read, split), effort) = read_modifiers(&tables, 60, &lines, (0, 2));
    assert_eq!(read, [(1, vec![(Suffix, 1)])]);
    assert_eq!(split, []);
    assert_eq!(
        effort.ending,
        Ending::OtherReadings(Outcome::OnlyAnotherFits)
    );
}

/// The modifier of the line `text`, marked `origin` by the game.
fn marked_line(origin: ModifierOrigin, text: &str) -> Modifier {
    Modifier {
        origin: Some(origin),
        ..modifier(None, &[text])
    }
}

#[test]
fn a_stat_on_two_lines_is_its_pure_modifier_and_a_hybrid_whichever_is_marked() {
    use ModifierOrigin::{Desecrated, Fractured};
    let tables = pure_and_hybrid_tables();
    let pure = (1, vec![(Affix::Prefix, 1)]);
    let hybrid = (2, vec![(Affix::Prefix, 1)]);
    // A stat on two lines, of two marks: read alone, the two lives would be two modifiers of
    // one type, which the game can't roll, and three modifiers, more than any other reading.
    let lines = [
        marked_line(Desecrated, "25% increased Energy Shield"),
        marked_line(Desecrated, "+25 to maximum Life"),
        modifier(None, &["+26 to maximum Life"]),
    ];

    let ((read, split), effort) = read_modifiers(&tables, 60, &lines, (3, 3));

    // The marked lines are their hybrid, the other life the pure modifier: no other reading,
    // a hybrid never joining lines of two marks.
    assert_eq!(read, [hybrid.clone(), pure.clone()]);
    assert_eq!(split, []);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));

    // The unmarked lines their hybrid, the marked life the pure modifier, as well.
    let lines = [
        marked_line(Fractured, "+26 to maximum Life"),
        modifier(None, &["25% increased Energy Shield"]),
        modifier(None, &["+25 to maximum Life"]),
    ];
    let ((read, split), effort) = read_modifiers(&tables, 60, &lines, (3, 3));
    assert_eq!(read, [pure, hybrid]);
    assert_eq!(split, []);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));
}

#[test]
fn a_line_alone_and_a_sum_that_takes_its_type_are_ranked_as_any_two_readings() {
    let tables = pure_and_hybrid_tables();
    // The life of 55 is in no tier alone: the pure modifier, `21–30`, and the hybrid with the
    // energy shield add up to it, a sum that takes the type of the pure life the fractured
    // line is by its value. One of the two is read, never both: an item the tables can't
    // explain.
    let lines = |shield| {
        [
            marked_line(ModifierOrigin::Fractured, "+25 to maximum Life"),
            modifier(None, &[shield]),
            modifier(None, &["+55 to maximum Life"]),
        ]
    };
    let pure = (1, vec![(Affix::Prefix, 1)]);
    let hybrid = (2, vec![(Affix::Prefix, 1)]);

    // The energy shield a pure modifier too: two lines read either way, and the reading
    // that splits no line is the best, the life of 55 without tier.
    let alone = lines("25% increased Energy Shield");
    let (tiers, effort) = searched(&tables, 60, &alone, (3, 3));
    assert_eq!(summary(&alone, &tiers.found), [pure.clone(), pure]);
    assert_eq!(added(&alone, &tiers.found), []);
    assert_eq!(tiers.without_tier, [(2, NoTier::InDoubt)]);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));

    // The energy shield in no pure tier: the sum reads two lines against one, and it is the
    // fractured line that stays without tier (an entry of the backlog).
    let summed = lines("20% increased Energy Shield");
    let (tiers, effort) = searched(&tables, 60, &summed, (3, 3));
    assert_eq!(summary(&summed, &tiers.found), [hybrid]);
    assert_eq!(
        added(&summed, &tiers.found),
        [("+55 to maximum Life".to_owned(), Affix::Prefix, 1)]
    );
    assert_eq!(tiers.without_tier, [(0, NoTier::InDoubt)]);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));
}

#[test]
fn two_lines_only_the_modifier_of_one_type_holds_are_in_doubt_and_the_others_read() {
    let tables = read_tables(&[
        table_json("Life", "prefix", &[LIFE], &[(1, &[(21, 30)])]),
        table_json("Rarity", "suffix", &[RARITY], &[(1, &[(10, 20)])]),
    ]);
    // Two lines of one stat written apart, one fractured, each the pure life by its value:
    // one of them at most, and nothing tells which.
    let lines = [
        marked_line(ModifierOrigin::Fractured, "+25 to maximum Life"),
        modifier(None, &["+26 to maximum Life"]),
        modifier(None, &["15% increased Rarity of Items found"]),
    ];

    let (tiers, effort) = searched(&tables, 60, &lines, (3, 3));

    // The rarity, which has nothing to do with it, keeps its tier.
    assert_eq!(
        summary(&lines, &tiers.found),
        [(1, vec![(Affix::Suffix, 1)])]
    );
    assert_eq!(
        tiers.without_tier,
        [(0, NoTier::InDoubt), (1, NoTier::InDoubt)]
    );
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));
}

#[test]
fn a_best_reading_the_other_readings_dont_meet_leaves_every_line_without_tier() {
    let tables = read_tables(&[
        table_json("Life", "prefix", &[LIFE], &[(1, &[(21, 30)])]),
        table_json("OtherLife", "prefix", &[LIFE], &[(1, &[(20, 31)])]),
        table_json("Rarity", "suffix", &[RARITY], &[(1, &[(10, 20)])]),
    ]);
    // Two lines of one stat written apart, one fractured, that the modifiers of two types
    // hold: nothing tells the candidates their type, and the best reading takes each for the
    // first of the file, two modifiers of one type, which the other readings don't make.
    let lines = [
        marked_line(ModifierOrigin::Fractured, "+25 to maximum Life"),
        modifier(None, &["+26 to maximum Life"]),
        modifier(None, &["15% increased Rarity of Items found"]),
    ];

    let (tiers, effort) = searched(&tables, 60, &lines, (3, 3));

    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestNotMet));
    // Every line in doubt, the rarity too: the search can't vouch for the reading it would
    // show (an entry of the backlog).
    let every_line_in_doubt = TradeTiers {
        found: Vec::new(),
        without_tier: (0..3).map(|line| (line, NoTier::InDoubt)).collect(),
    };
    assert_eq!(tiers, every_line_in_doubt);

    // Two types with the same tiers show the same: the best reading is met, and its tiers
    // stay, right in their numbers.
    let tables = read_tables(&[
        table_json("Life", "prefix", &[LIFE], &[(1, &[(21, 30)])]),
        table_json("OtherLife", "prefix", &[LIFE], &[(1, &[(21, 30)])]),
        table_json("Rarity", "suffix", &[RARITY], &[(1, &[(10, 20)])]),
    ]);
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines, (3, 3));
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));
    let life = (1, vec![(Affix::Prefix, 1)]);
    assert_eq!(read, [life.clone(), life, (1, vec![(Affix::Suffix, 1)])]);
}

#[test]
fn a_search_whose_readings_stop_at_their_bound_reads_no_line() {
    let tables = pure_and_hybrid_tables();
    let lines = |count: usize| -> Vec<Modifier> {
        ["25% increased Energy Shield", "+25 to maximum Life"]
            .iter()
            .cycle()
            .take(count)
            .map(|text| modifier(None, &[text]))
            .collect()
    };

    // Two lines, alone or their hybrid, the only reading that fits one prefix.
    let ((read, _), effort) = read_modifiers(&tables, 60, &lines(2), (1, 0));
    assert_eq!(effort.readings, 2);
    assert_eq!(effort.ending, Ending::OtherReadings(Outcome::BestMet));
    assert_eq!(read, [(2, vec![(Affix::Prefix, 1)])]);
    // Each line a hybrid with the one before or after: more choices to look at than the
    // bound, those that hold the hybrid twice counted, and no line read, the best of the
    // readings looked at being maybe not the best of all.
    let mut cut = lines(24);
    cut.push(modifier(None, &["+41 to the Rating of no Stat"]));
    let (tiers, effort) = searched(&tables, 60, &cut, (12, 0));
    assert_eq!(effort.readings, MAX_READINGS);
    assert_eq!(effort.ending, Ending::ReadingsCut);
    // Every line to read in doubt; the last one, which no stat of the game data writes, held
    // by no modifier, as in any search.
    let mut without_tier: Vec<(usize, NoTier)> =
        (0..24).map(|line| (line, NoTier::InDoubt)).collect();
    without_tier.push((24, NoTier::NoModifier));
    let no_line_read = TradeTiers {
        found: Vec::new(),
        without_tier,
    };
    assert_eq!(tiers, no_line_read);
}
