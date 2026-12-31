//! The pseudo stats of the trade site: a total it adds up from the modifier lines of an item
//! of every group (implicit, explicit, rune, enchantment…), such as the total elemental
//! resistance, or a count, such as the number of unrevealed modifiers or of the places open for
//! a prefix. A rare or magic item is searched by its totals in place of the lines they add up,
//! so that the offers found have the same total from other modifiers, like Exiled Exchange 2.
//!
//! The rules are those of Exiled Exchange 2, checked on the trade site on 2026-10-27: its
//! total maximum life counts each point of strength twice, its total maximum mana each point
//! of intelligence, also from `+# to all Attributes`. The rarity of the items found, which has
//! no pseudo stat, is a total of ours ([`Pseudo::ItemRarity`]).

use serde::{Deserialize, Serialize};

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

/// A filter of a row of its own that no line of the item gives alone: a total, by a pseudo stat
/// of the trade site or by an ordinary one ([`Pseudo::ItemRarity`]), or the number of unrevealed
/// modifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
    /// The rarity of the items found, from the modifiers alone: the trade site has no pseudo
    /// stat of it, but compares its ordinary stat by their sum, prefixes and suffixes,
    /// fractured and desecrated too (measured on 2026-12-27, `docs/trade-site-usage.md`).
    ItemRarity,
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
            | Self::AllAttributes
            | Self::ItemRarity => true,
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
            Self::ItemRarity => "explicit.stat_3917489142",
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
const ITEM_RARITY: &str = "base_item_found_rarity_+%";

/// The lines of an attribute of its own, single or with another one.
const OWN_ATTRIBUTES: [&str; 6] = [
    STRENGTH,
    DEXTERITY,
    INTELLIGENCE,
    STRENGTH_AND_DEXTERITY,
    STRENGTH_AND_INTELLIGENCE,
    DEXTERITY_AND_INTELLIGENCE,
];

/// The lines of an item a total adds up, among those of its stats.
enum Counted {
    /// Those of every group (implicit, explicit, rune, enchantment…), as a pseudo stat.
    EveryGroup,
    /// Those searched by the id of the total: an ordinary stat of the trade site adds up the
    /// modifiers of its id only. Another line counted would rule its own item out.
    SearchedByItsId,
}

/// How a pseudo total adds up the lines of an item, and when it is a filter.
struct Rule {
    pseudo: Pseudo,
    counted: Counted,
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
const RULES: [Rule; 9] = [
    Rule {
        pseudo: Pseudo::ElementalResistance,
        counted: Counted::EveryGroup,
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
        counted: Counted::EveryGroup,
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
        counted: Counted::EveryGroup,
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
        counted: Counted::EveryGroup,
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
        counted: Counted::EveryGroup,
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
        counted: Counted::EveryGroup,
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
        counted: Counted::EveryGroup,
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
        counted: Counted::EveryGroup,
        stats: &[(ALL_ATTRIBUTES, 1.0)],
        required: &[],
        excluded: &OWN_ATTRIBUTES,
    },
    Rule {
        pseudo: Pseudo::ItemRarity,
        counted: Counted::SearchedByItsId,
        stats: &[(ITEM_RARITY, 1.0)],
        required: &[],
        excluded: &[],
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

/// A modifier line the trade site searches: its key, the ids it is searched by, the game ids of
/// the stats its stat may be (two for a stat local on some items and global on others) and its
/// value there, the value of the game for a stat that isn't inverted, as those of the rules.
#[derive(Debug, Clone, Copy)]
pub struct CountedLine<'a> {
    pub key: StatKey,
    pub trade_ids: &'a [String],
    pub game_ids: &'a [String],
    pub value: f64,
}

impl CountedLine<'_> {
    /// Whether its stat may be the game stat `id`.
    fn may_be(&self, id: &str) -> bool {
        self.game_ids.iter().any(|own| own == id)
    }

    /// How many times its value counts in the total of `rule`; none for a line it doesn't add
    /// up. By the first stat of the rule it may be: one at most in the game data
    /// (`a_stat_of_the_game_data_is_one_stat_of_the_rules_at_most`).
    fn multiplier_in(&self, rule: &Rule) -> Option<f64> {
        let is_counted = match rule.counted {
            Counted::EveryGroup => true,
            Counted::SearchedByItsId => {
                let id = rule.pseudo.trade_id();
                self.trade_ids.iter().any(|own| own == id)
            }
        };
        let (_, multiplier) = rule.stats.iter().find(|(stat, _)| self.may_be(stat))?;
        is_counted.then_some(*multiplier)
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
                .filter_map(|line| Some((line.key, line.value * line.multiplier_in(rule)?)))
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
mod tests;
