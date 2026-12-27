use super::*;
use crate::game_data;
use crate::language::Language;

/// The game stats the line of each modifier may be, and its value: what [`lines`] borrows.
type LineGameIds = Vec<(Vec<String>, f64)>;

/// A line for each of `stats`, which may be this game stat only.
fn each(stats: &[(&str, f64)]) -> LineGameIds {
    let merged: Vec<(&[&str], f64)> = stats
        .iter()
        .map(|(stat, value)| (std::slice::from_ref(stat), *value))
        .collect();
    merged_stats(&merged)
}

/// A line for each of `stats`, which may be any of its game stats.
fn merged_stats(stats: &[(&[&str], f64)]) -> LineGameIds {
    stats
        .iter()
        .map(|&(game_ids, value)| {
            let game_ids = game_ids.iter().map(|&id| id.to_owned()).collect();
            (game_ids, value)
        })
        .collect()
}

/// The lines of `stats`, one per modifier.
fn lines(stats: &LineGameIds) -> Vec<CountedLine<'_>> {
    stats
        .iter()
        .enumerate()
        .map(|(modifier, (game_ids, value))| CountedLine {
            key: StatKey { modifier, line: 0 },
            trade_ids: &[],
            game_ids,
            value: *value,
        })
        .collect()
}

/// The totals of the item of `stats`, with their values.
fn values_of(stats: &LineGameIds) -> Vec<(Pseudo, f64)> {
    totals(&lines(stats))
        .into_iter()
        .map(|total| (total.pseudo, total.value))
        .collect()
}

/// The totals of the item whose lines are each one of `stats`, with their values.
fn values(stats: &[(&str, f64)]) -> Vec<(Pseudo, f64)> {
    values_of(&each(stats))
}

#[test]
fn the_elemental_resistances_count_each_element_of_a_line() {
    assert_eq!(
        values(&[
            (FIRE, 38.0),
            (COLD, 22.0),
            (FIRE_AND_LIGHTNING, 10.0),
            (ALL_ELEMENTS, 5.0),
        ]),
        [(Pseudo::ElementalResistance, 95.0)]
    );
}

#[test]
fn a_resistance_to_an_element_and_chaos_counts_in_both_totals() {
    assert_eq!(
        values(&[(COLD_AND_CHAOS, 12.0), (CHAOS, 9.0)]),
        [
            (Pseudo::ElementalResistance, 12.0),
            (Pseudo::ChaosResistance, 21.0),
        ]
    );
}

#[test]
fn the_life_and_the_mana_count_their_attribute_twice_with_a_line_of_their_own() {
    assert_eq!(
        values(&[(LIFE, 65.0), (STRENGTH, 12.0), (ALL_ATTRIBUTES, 5.0)]),
        [(Pseudo::Life, 99.0), (Pseudo::Strength, 17.0)]
    );
    assert_eq!(
        values(&[(MANA, 40.0), (STRENGTH_AND_INTELLIGENCE, 10.0)]),
        [
            (Pseudo::Mana, 60.0),
            (Pseudo::Strength, 10.0),
            (Pseudo::Intelligence, 10.0),
        ]
    );
    // Without a line of life, the strength isn't a total of life.
    assert_eq!(values(&[(STRENGTH, 16.0)]), [(Pseudo::Strength, 16.0)]);
}

#[test]
fn all_attributes_alone_are_one_total() {
    assert_eq!(
        values(&[(ALL_ATTRIBUTES, 10.0)]),
        [(Pseudo::AllAttributes, 10.0)]
    );
    // With an attribute of its own, they count in it only.
    assert_eq!(
        values(&[(ALL_ATTRIBUTES, 10.0), (DEXTERITY, 20.0)]),
        [(Pseudo::Dexterity, 30.0)]
    );
}

#[test]
fn a_line_that_may_be_two_game_stats_counts_once_by_the_one_a_rule_names() {
    // `# to all Attributes`, local on a weapon and global elsewhere: the rules name the
    // second of its stats.
    let attributes: &[&str] = &["base_all_attributes", ALL_ATTRIBUTES];

    assert_eq!(
        values_of(&merged_stats(&[(attributes, 10.0)])),
        [(Pseudo::AllAttributes, 10.0)]
    );
    assert_eq!(
        values_of(&merged_stats(&[
            (&[LIFE], 65.0),
            (&[STRENGTH], 12.0),
            (attributes, 5.0)
        ])),
        [(Pseudo::Life, 99.0), (Pseudo::Strength, 17.0)]
    );
    // The first of its stats alone, which no rule names, adds up nothing.
    assert_eq!(
        values_of(&merged_stats(&[(&["base_all_attributes"], 10.0)])),
        []
    );
    // What rules a total out is asked of each game stat of a line too.
    assert_eq!(
        values_of(&merged_stats(&[
            (attributes, 10.0),
            (&["local_dexterity", DEXTERITY], 20.0)
        ])),
        [(Pseudo::Dexterity, 30.0)]
    );
}

#[test]
fn a_total_of_zero_or_below_isnt_a_filter() {
    assert_eq!(values(&[(CHAOS, -10.0)]), []);
    assert_eq!(
        values(&[(CHAOS, -10.0), (FIRE_AND_CHAOS, 15.0)]),
        [
            (Pseudo::ElementalResistance, 15.0),
            (Pseudo::ChaosResistance, 5.0),
        ]
    );
    assert_eq!(values(&[(LIFE, 0.0)]), []);
}

#[test]
fn a_total_knows_the_lines_it_adds_up() {
    let stats = each(&[(FIRE, 38.0), (LIFE, 65.0), (COLD, 22.0), (STRENGTH, 12.0)]);
    let lines = lines(&stats);
    let added: Vec<(Pseudo, Vec<usize>)> = totals(&lines)
        .into_iter()
        .map(|total| {
            let modifiers = total.lines.iter().map(|key| key.modifier).collect();
            (total.pseudo, modifiers)
        })
        .collect();

    assert_eq!(
        added,
        [
            (Pseudo::ElementalResistance, vec![0, 2]),
            (Pseudo::Life, vec![1, 3]),
            (Pseudo::Strength, vec![3]),
        ]
    );
}

/// A line counts once in a total, by the first stat of the rule it may be, and makes or
/// rules out a filter by any of them: a stat of the game data that were two stats the rules
/// name, merged by a patch of the game, would be counted by one of them without a word, or
/// in the totals of two rules.
#[test]
fn a_stat_of_the_game_data_is_one_stat_of_the_rules_at_most() {
    let mut named: Vec<&str> = RULES
        .iter()
        .flat_map(|rule| {
            rule.stats
                .iter()
                .map(|&(stat, _)| stat)
                .chain(rule.required.iter().copied())
                .chain(rule.excluded.iter().copied())
        })
        .collect();
    named.sort_unstable();
    named.dedup();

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

/// The totals add up the values of the trade site, which are those of the game: no stat of
/// the rules has the other sign there.
#[test]
fn the_stats_of_the_rules_are_stats_of_the_game_not_inverted() {
    let mut stats: Vec<&str> = RULES
        .iter()
        .flat_map(|rule| rule.stats.iter().map(|&(stat, _)| stat))
        .collect();
    stats.sort_unstable();
    stats.dedup();
    for language in [Language::English, Language::French] {
        for stat in &stats {
            assert_eq!(
                game_data::stat_inverted(language, stat),
                Some(false),
                "{stat} in the {language:?} game data"
            );
        }
    }
}

#[test]
fn the_item_rarity_counts_the_lines_searched_by_its_own_id_alone() {
    let ids = |ids: &[&str]| -> Vec<String> { ids.iter().map(|&id| id.to_owned()).collect() };
    let game_ids = ids(&[ITEM_RARITY]);
    let line = |modifier, trade_ids, value| CountedLine {
        key: StatKey { modifier, line: 0 },
        trade_ids,
        game_ids: &game_ids,
        value,
    };
    let explicit = ids(&["explicit.stat_3917489142"]);
    // As the English data write it, one stat with the rarity of a map.
    let merged = ids(&["explicit.stat_2306002879", "explicit.stat_3917489142"]);
    let implicit = ids(&["implicit.stat_3917489142"]);

    let found = totals(&[
        line(0, &implicit, 12.0),
        line(1, &explicit, 15.0),
        line(2, &merged, 17.0),
    ]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].pseudo, Pseudo::ItemRarity);
    assert!((found[0].value - 32.0).abs() < f64::EPSILON);
    let counted: Vec<usize> = found[0].lines.iter().map(|key| key.modifier).collect();
    assert_eq!(counted, [1, 2]);
    assert_eq!(totals(&[line(0, &implicit, 12.0)]).len(), 0);
}
