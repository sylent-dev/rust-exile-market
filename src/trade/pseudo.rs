//! The pseudo stats of the trade site: a total it adds up from the modifier lines of an item
//! of every group (implicit, explicit, rune, enchantment…), such as the total elemental
//! resistance, or a count, such as the number of unrevealed modifiers or of the places open for
//! a prefix. A rare or magic item is searched by its totals in place of the lines they add up,
//! so that the offers found have the same total from other modifiers, like Exiled Exchange 2.
//!
//! The rules are those of Exiled Exchange 2, checked on the trade site on 2026-10-27: its
//! total maximum life counts each point of strength twice, its total maximum mana each point
//! of intelligence, also from `+# to all Attributes`.

use crate::filters::StatKey;
use crate::item::Affix;

/// The id on the trade site of the pseudo stat that counts the places an offer has open for
/// `affix`, the prefixes or the suffixes it can still take. It counts them as the application
/// does, with a rune or an implicit that adds or takes a place away, on a jewel, on a magic
/// item and with an unrevealed modifier (measured on 2026-12-25, `docs/trade-site-usage.md`).
#[must_use]
pub fn open_places_trade_id(affix: Affix) -> &'static str {
    match affix {
        Affix::Prefix => "pseudo.pseudo_number_of_empty_prefix_mods",
        Affix::Suffix => "pseudo.pseudo_number_of_empty_suffix_mods",
    }
}

/// A pseudo stat of the trade site that is a filter of a row of its own: a total it adds up,
/// or the number of unrevealed modifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pseudo {
    /// Fire, cold and lightning, each element of a line counted.
    ElementalResistance,
    ChaosResistance,
    Life,
    Mana,
    Strength,
    Dexterity,
    Intelligence,
    /// The `+# to all Attributes` lines alone.
    AllAttributes,
    /// The desecrated modifiers not revealed yet; no rule adds it up.
    UnrevealedModifiers,
}

impl Pseudo {
    /// A total of lines of the item, not the count of its unrevealed modifiers, which rules
    /// out nothing: any item may have one.
    #[must_use]
    pub fn is_total(self) -> bool {
        match self {
            Self::ElementalResistance
            | Self::ChaosResistance
            | Self::Life
            | Self::Mana
            | Self::Strength
            | Self::Dexterity
            | Self::Intelligence
            | Self::AllAttributes => true,
            Self::UnrevealedModifiers => false,
        }
    }

    /// Its id on the trade site.
    #[must_use]
    pub fn trade_id(self) -> &'static str {
        match self {
            Self::ElementalResistance => "pseudo.pseudo_total_elemental_resistance",
            Self::ChaosResistance => "pseudo.pseudo_total_chaos_resistance",
            Self::Life => "pseudo.pseudo_total_life",
            Self::Mana => "pseudo.pseudo_total_mana",
            Self::Strength => "pseudo.pseudo_total_strength",
            Self::Dexterity => "pseudo.pseudo_total_dexterity",
            Self::Intelligence => "pseudo.pseudo_total_intelligence",
            Self::AllAttributes => "pseudo.pseudo_total_all_attributes",
            Self::UnrevealedModifiers => "pseudo.pseudo_number_of_unrevealed_mods",
        }
    }
}

// The game stats the totals add up.
const FIRE: &str = "base_fire_damage_resistance_%";
const COLD: &str = "base_cold_damage_resistance_%";
const LIGHTNING: &str = "base_lightning_damage_resistance_%";
const FIRE_AND_COLD: &str = "fire_and_cold_damage_resistance_%";
const FIRE_AND_LIGHTNING: &str = "fire_and_lightning_damage_resistance_%";
const COLD_AND_LIGHTNING: &str = "cold_and_lightning_damage_resistance_%";
const ALL_ELEMENTS: &str = "base_resist_all_elements_%";
const CHAOS: &str = "base_chaos_damage_resistance_%";
const FIRE_AND_CHAOS: &str = "fire_and_chaos_damage_resistance_%";
const COLD_AND_CHAOS: &str = "cold_and_chaos_damage_resistance_%";
const LIGHTNING_AND_CHAOS: &str = "lightning_and_chaos_damage_resistance_%";
const LIFE: &str = "base_maximum_life";
const MANA: &str = "base_maximum_mana";
const STRENGTH: &str = "additional_strength";
const DEXTERITY: &str = "additional_dexterity";
const INTELLIGENCE: &str = "additional_intelligence";
const STRENGTH_AND_DEXTERITY: &str = "additional_strength_and_dexterity";
const STRENGTH_AND_INTELLIGENCE: &str = "additional_strength_and_intelligence";
const DEXTERITY_AND_INTELLIGENCE: &str = "additional_dexterity_and_intelligence";
const ALL_ATTRIBUTES: &str = "additional_all_attributes";

/// The lines of an attribute of its own, single or with another one.
const OWN_ATTRIBUTES: [&str; 6] = [
    STRENGTH,
    DEXTERITY,
    INTELLIGENCE,
    STRENGTH_AND_DEXTERITY,
    STRENGTH_AND_INTELLIGENCE,
    DEXTERITY_AND_INTELLIGENCE,
];

/// How a pseudo total adds up the lines of an item, and when it is a filter.
struct Rule {
    pseudo: Pseudo,
    /// The game stats it adds up, each times its multiplier: `+#% to Fire and Cold
    /// Resistances` counts twice in the total elemental resistance.
    stats: &'static [(&'static str, f64)],
    /// A filter only when the item has a line of one of these stats; of any of `stats` when
    /// empty.
    required: &'static [&'static str],
    /// Not a filter when the item has a line of one of these stats.
    excluded: &'static [&'static str],
}

/// The rules, in the order of the filters.
const RULES: [Rule; 8] = [
    Rule {
        pseudo: Pseudo::ElementalResistance,
        stats: &[
            (FIRE, 1.0),
            (COLD, 1.0),
            (LIGHTNING, 1.0),
            (FIRE_AND_COLD, 2.0),
            (FIRE_AND_LIGHTNING, 2.0),
            (COLD_AND_LIGHTNING, 2.0),
            (ALL_ELEMENTS, 3.0),
            (FIRE_AND_CHAOS, 1.0),
            (COLD_AND_CHAOS, 1.0),
            (LIGHTNING_AND_CHAOS, 1.0),
        ],
        required: &[],
        excluded: &[],
    },
    Rule {
        pseudo: Pseudo::ChaosResistance,
        stats: &[
            (CHAOS, 1.0),
            (FIRE_AND_CHAOS, 1.0),
            (COLD_AND_CHAOS, 1.0),
            (LIGHTNING_AND_CHAOS, 1.0),
        ],
        required: &[],
        excluded: &[],
    },
    // The attributes count without a line of life or mana, but don't make the total a filter.
    Rule {
        pseudo: Pseudo::Life,
        stats: &[
            (LIFE, 1.0),
            (STRENGTH, 2.0),
            (STRENGTH_AND_DEXTERITY, 2.0),
            (STRENGTH_AND_INTELLIGENCE, 2.0),
            (ALL_ATTRIBUTES, 2.0),
        ],
        required: &[LIFE],
        excluded: &[],
    },
    Rule {
        pseudo: Pseudo::Mana,
        stats: &[
            (MANA, 1.0),
            (INTELLIGENCE, 2.0),
            (STRENGTH_AND_INTELLIGENCE, 2.0),
            (DEXTERITY_AND_INTELLIGENCE, 2.0),
            (ALL_ATTRIBUTES, 2.0),
        ],
        required: &[MANA],
        excluded: &[],
    },
    // An attribute is a filter with a line of its own: `+# to all Attributes` alone doesn't
    // make three filters, but one of its own.
    Rule {
        pseudo: Pseudo::Strength,
        stats: &[
            (STRENGTH, 1.0),
            (STRENGTH_AND_DEXTERITY, 1.0),
            (STRENGTH_AND_INTELLIGENCE, 1.0),
            (ALL_ATTRIBUTES, 1.0),
        ],
        required: &[STRENGTH, STRENGTH_AND_DEXTERITY, STRENGTH_AND_INTELLIGENCE],
        excluded: &[],
    },
    Rule {
        pseudo: Pseudo::Dexterity,
        stats: &[
            (DEXTERITY, 1.0),
            (STRENGTH_AND_DEXTERITY, 1.0),
            (DEXTERITY_AND_INTELLIGENCE, 1.0),
            (ALL_ATTRIBUTES, 1.0),
        ],
        required: &[
            DEXTERITY,
            STRENGTH_AND_DEXTERITY,
            DEXTERITY_AND_INTELLIGENCE,
        ],
        excluded: &[],
    },
    Rule {
        pseudo: Pseudo::Intelligence,
        stats: &[
            (INTELLIGENCE, 1.0),
            (STRENGTH_AND_INTELLIGENCE, 1.0),
            (DEXTERITY_AND_INTELLIGENCE, 1.0),
            (ALL_ATTRIBUTES, 1.0),
        ],
        required: &[
            INTELLIGENCE,
            STRENGTH_AND_INTELLIGENCE,
            DEXTERITY_AND_INTELLIGENCE,
        ],
        excluded: &[],
    },
    Rule {
        pseudo: Pseudo::AllAttributes,
        stats: &[(ALL_ATTRIBUTES, 1.0)],
        required: &[],
        excluded: &OWN_ATTRIBUTES,
    },
];

/// A pseudo total of the item, a filter.
#[derive(Debug, Clone, PartialEq)]
pub struct PseudoTotal {
    pub pseudo: Pseudo,
    pub value: f64,
    /// The lines it adds up.
    pub lines: Vec<StatKey>,
}

/// A modifier line the trade site searches: its key, the game ids of the stats its stat may
/// be (two for a stat local on some items and global on others) and its value there, the value
/// of the game for a stat that isn't inverted, as those of the rules.
#[derive(Debug, Clone, Copy)]
pub struct CountedLine<'a> {
    pub key: StatKey,
    pub game_ids: &'a [String],
    pub value: f64,
}

impl CountedLine<'_> {
    /// Whether its stat may be the game stat `id`.
    fn may_be(&self, id: &str) -> bool {
        self.game_ids.iter().any(|own| own == id)
    }
}

/// The pseudo totals of the item of `lines` that are filters, in the order of the rules:
/// those of its rules whose lines it has, above zero.
#[must_use]
pub fn totals(lines: &[CountedLine<'_>]) -> Vec<PseudoTotal> {
    let has = |stats: &[&str]| {
        lines
            .iter()
            .any(|line| stats.iter().any(|stat| line.may_be(stat)))
    };
    RULES
        .iter()
        .filter_map(|rule| {
            let added: Vec<(StatKey, f64)> = lines
                .iter()
                .filter_map(|line| {
                    // Once, by the first stat of the rule it may be: one at most in the game
                    // data (`a_stat_of_the_game_data_is_one_stat_of_the_rules_at_most`).
                    let &(_, multiplier) = rule.stats.iter().find(|(stat, _)| line.may_be(stat))?;
                    Some((line.key, line.value * multiplier))
                })
                .collect();
            let value: f64 = added.iter().map(|(_, value)| value).sum();
            let required = rule.required.is_empty() || has(rule.required);
            (required && !has(rule.excluded) && value > 0.0).then(|| PseudoTotal {
                pseudo: rule.pseudo,
                value,
                lines: added.into_iter().map(|(key, _)| key).collect(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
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
}
