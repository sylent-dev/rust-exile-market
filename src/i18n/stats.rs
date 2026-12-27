//! The texts of the stats of the item and of their filters: the pill that unfolds them, the titles
//! and the tags of their groups, their lines and the tooltips of their fields.

use fluent_bundle::FluentArgs;

use super::ids::{
    ACTIVE_FILTERS, AFFIX_FILL, FILTER_ARMOUR, FILTER_BASE_TYPE, FILTER_BLOCK,
    FILTER_CATALYST_QUALITY, FILTER_ELEMENTAL_DPS, FILTER_ENERGY_SHIELD, FILTER_EVASION,
    FILTER_GEM_LEVEL, FILTER_ITEM_CLASS, FILTER_ITEM_LEVEL, FILTER_PHYSICAL_DPS, FILTER_QUALITY,
    FILTER_REQUIRED_LEVEL, FILTER_ROLLS, FILTER_RUNIC_WARD, FILTER_SHARE, FILTER_SOCKETS,
    FILTER_WAYSTONE_DROP_CHANCE, FILTER_WAYSTONE_ITEM_RARITY,
    FILTER_WAYSTONE_MONSTER_EFFECTIVENESS, FILTER_WAYSTONE_MONSTER_RARITY,
    FILTER_WAYSTONE_PACK_SIZE, FILTER_WAYSTONE_REVIVES, FILTER_WAYSTONE_TIER,
    GROUP_COMPARED_QUALITY, GROUP_COMPARED_QUALITY_TOOLTIP, HYBRID_LINES_AND, HYBRID_PART,
    HYBRID_WITH, LORD_PREFIX, LORD_SUFFIX, OPEN_PLACES, OPEN_PLACES_OR_MORE, OPEN_PLACES_UP_TO,
    OPEN_PREFIXES_OR_MORE, OPEN_SUFFIXES_OR_MORE, PSEUDO_ALL_ATTRIBUTES, PSEUDO_CHAOS_RESISTANCE,
    PSEUDO_DEXTERITY, PSEUDO_ELEMENTAL_RESISTANCE, PSEUDO_INTELLIGENCE, PSEUDO_ITEM_RARITY,
    PSEUDO_LIFE, PSEUDO_MANA, PSEUDO_STRENGTH, PSEUDO_UNREVEALED_MODIFIERS, RARITY, SHOW_STATS,
};
use super::{Translator, catalyst_id};
use crate::filters::Property;
use crate::item::{Affix, Defence, Lord, QualityKind, Rarity, WaystoneProperty};
use crate::trade::pseudo::Pseudo;

impl Translator {
    /// The pill that unfolds the stats of the item: "Show 6 stats".
    #[must_use]
    pub fn show_stats(&self, count: u32) -> String {
        self.format_with(SHOW_STATS, "count", count)
    }

    /// The number of active filters, beside the pill of the stats: "3 filters".
    #[must_use]
    pub fn active_filters(&self, count: u32) -> String {
        self.format_with(ACTIVE_FILTERS, "count", count)
    }

    /// After the title of a group of filters whose numbers were brought to `quality`, in
    /// percent, the quality the trade site compares them at: "at 20% quality".
    #[must_use]
    pub fn compared_quality(&self, quality: u32) -> String {
        self.format_with(GROUP_COMPARED_QUALITY, "quality", quality)
    }

    /// The tooltip of these words: "The trade site compares every offer at 20% quality, or at
    /// its own when higher."
    #[must_use]
    pub fn compared_quality_tooltip(&self, quality: u32) -> String {
        self.format_with(GROUP_COMPARED_QUALITY_TOOLTIP, "quality", quality)
    }

    /// The fill of the prefixes or suffixes of an item, before its open places: "2 of 3".
    #[must_use]
    pub fn affix_fill(&self, filled: u32, max: u32) -> String {
        let mut args = FluentArgs::new();
        args.set("filled", filled);
        args.set("max", max);
        self.format(AFFIX_FILL, Some(&args))
    }

    /// The places an item has open for a prefix, or for a suffix, after their fill: "1 open".
    #[must_use]
    pub fn open_places(&self, open: u32) -> String {
        self.format_with(OPEN_PLACES, "open", open)
    }

    /// The same on an item some of whose modifiers have no affix known, and take places the
    /// fill doesn't count: at most `open` are open, "up to 1 open".
    #[must_use]
    pub fn open_places_up_to(&self, open: u32) -> String {
        self.format_with(OPEN_PLACES_UP_TO, "open", open)
    }

    /// The tag of fewer open places than the item has, a filter of at least `least`: "1 or
    /// more".
    #[must_use]
    pub fn open_places_or_more(&self, least: u32) -> String {
        self.format_with(OPEN_PLACES_OR_MORE, "least", least)
    }

    /// What a tag of the open places of `affix` searches once lit, the offers with `least` of
    /// them at least: "2 open prefixes or more".
    #[must_use]
    pub fn open_affixes_or_more(&self, affix: Affix, least: u32) -> String {
        let id = match affix {
            Affix::Prefix => OPEN_PREFIXES_OR_MORE,
            Affix::Suffix => OPEN_SUFFIXES_OR_MORE,
        };
        self.format_with(id, "least", least)
    }

    /// The affix of a modifier of the lord `lord` after the ranges of its tier, in gray, when
    /// the line can be his or an ordinary modifier: "Amanamu Prefix".
    #[must_use]
    pub fn lord_affix(&self, affix: Affix, lord: Lord) -> String {
        let id = match affix {
            Affix::Prefix => LORD_PREFIX,
            Affix::Suffix => LORD_SUFFIX,
        };
        // The French messages select on the name: "de Kurgal", "d'Amanamu".
        self.format_with(id, "lord", lord.name())
    }

    /// The rolls a range field accepts, in its tooltip: "Rolls 40 to 60"; `low` and `high`
    /// written by [`crate::format::number`].
    #[must_use]
    pub fn filter_rolls(&self, low: &str, high: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("low", low);
        args.set("high", high);
        self.format(FILTER_ROLLS, Some(&args))
    }

    /// Where the number of a range field starts from, first in its tooltip: "90 % of 76", the
    /// `share` in per cent of the `value` of the item, written by [`crate::format::number`].
    #[must_use]
    pub fn filter_share(&self, share: u8, value: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("share", share.to_string());
        args.set("value", value);
        self.format(FILTER_SHARE, Some(&args))
    }

    /// The tooltip of "Hybrid" under the line that adds up the part of a hybrid: its other
    /// `lines`, "With +195 to Accuracy Rating", two of them joined by "and".
    #[must_use]
    pub fn hybrid_with(&self, lines: &[&str]) -> String {
        let lines = lines
            .iter()
            .map(|&line| line.to_owned())
            .reduce(|first, second| {
                let mut args = FluentArgs::new();
                args.set("first", first);
                args.set("second", second);
                self.format(HYBRID_LINES_AND, Some(&args))
            })
            .unwrap_or_default();
        self.format_with(HYBRID_WITH, "lines", lines)
    }

    /// The tooltip of "Hybrid" under the other lines of a hybrid: the `ranges` of its part in
    /// the `line` that adds it up, "With 75–79 of 258% increased Physical Damage".
    #[must_use]
    pub fn hybrid_part(&self, ranges: &str, line: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("ranges", ranges);
        args.set("line", line);
        self.format(HYBRID_PART, Some(&args))
    }

    /// The filter of the base type of an item: "Base: Gemini Bow".
    #[must_use]
    pub fn filter_base_type(&self, base_type: &str) -> String {
        self.format_with(FILTER_BASE_TYPE, "base", base_type)
    }

    /// Under the filter of the base type unchecked, the item class searched in its place:
    /// "Class searched: Bows".
    #[must_use]
    pub fn filter_item_class(&self, class: &str) -> String {
        self.format_with(FILTER_ITEM_CLASS, "class", class)
    }

    /// The name of `rarity`, as the game writes it: "Magic", French "Magique".
    #[must_use]
    pub fn rarity(&self, rarity: Rarity) -> String {
        let id = match rarity {
            Rarity::Normal => "normal",
            Rarity::Magic => "magic",
            Rarity::Rare => "rare",
            Rarity::Unique => "unique",
            Rarity::Currency => "currency",
            Rarity::Gem => "gem",
        };
        self.format_with(RARITY, "rarity", id)
    }

    /// The filter of a property of an item, with its `value` written by
    /// [`crate::format::number`]: "Item level: 81", "Quality: 24%", "Physical DPS: 245",
    /// "Armour: 399", "Block: 25%"; a percentage of a waystone with its sign, "Item rarity:
    /// +11%".
    #[must_use]
    pub fn filter_property(&self, property: Property, value: &str) -> String {
        let id = match property {
            Property::ItemLevel => FILTER_ITEM_LEVEL,
            Property::Sockets | Property::GemSockets => FILTER_SOCKETS,
            Property::GemLevel => FILTER_GEM_LEVEL,
            Property::Quality => FILTER_QUALITY,
            Property::RequiredLevel => FILTER_REQUIRED_LEVEL,
            Property::PhysicalDps => FILTER_PHYSICAL_DPS,
            Property::ElementalDps => FILTER_ELEMENTAL_DPS,
            Property::Defence(defence) => match defence {
                Defence::Armour => FILTER_ARMOUR,
                Defence::Evasion => FILTER_EVASION,
                Defence::EnergyShield => FILTER_ENERGY_SHIELD,
                Defence::Block => FILTER_BLOCK,
                Defence::RunicWard => FILTER_RUNIC_WARD,
            },
            Property::WaystoneTier => FILTER_WAYSTONE_TIER,
            Property::Waystone(property) => match property {
                WaystoneProperty::Revives => FILTER_WAYSTONE_REVIVES,
                WaystoneProperty::ItemRarity => FILTER_WAYSTONE_ITEM_RARITY,
                WaystoneProperty::PackSize => FILTER_WAYSTONE_PACK_SIZE,
                WaystoneProperty::MonsterRarity => FILTER_WAYSTONE_MONSTER_RARITY,
                WaystoneProperty::MonsterEffectiveness => FILTER_WAYSTONE_MONSTER_EFFECTIVENESS,
                WaystoneProperty::DropChance => FILTER_WAYSTONE_DROP_CHANCE,
            },
        };
        self.format_with(id, "value", value)
    }

    /// The filter of the quality of a catalyst, short with its kind, its `value` written by
    /// [`crate::format::number`]: "Mana quality: 40%"; a kind the application doesn't know
    /// with the words of the game, "Quality (Speed Modifiers): 20%".
    #[must_use]
    pub fn filter_catalyst_quality(&self, kind: &QualityKind, value: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("kind", kind.catalyst.map_or("other", catalyst_id));
        // Also for a known kind: a selector missing from a file falls back to the words.
        args.set("words", kind.words.as_str());
        args.set("value", value);
        self.format(FILTER_CATALYST_QUALITY, Some(&args))
    }

    /// The filter of a pseudo stat, with its `value` written by [`crate::format::number`]:
    /// "+83% total Elemental Resistance", "Unrevealed modifiers: 1".
    #[must_use]
    pub fn filter_pseudo(&self, pseudo: Pseudo, value: &str) -> String {
        let id = match pseudo {
            Pseudo::ElementalResistance => PSEUDO_ELEMENTAL_RESISTANCE,
            Pseudo::ChaosResistance => PSEUDO_CHAOS_RESISTANCE,
            Pseudo::Life => PSEUDO_LIFE,
            Pseudo::Mana => PSEUDO_MANA,
            Pseudo::Strength => PSEUDO_STRENGTH,
            Pseudo::Dexterity => PSEUDO_DEXTERITY,
            Pseudo::Intelligence => PSEUDO_INTELLIGENCE,
            Pseudo::AllAttributes => PSEUDO_ALL_ATTRIBUTES,
            Pseudo::ItemRarity => PSEUDO_ITEM_RARITY,
            Pseudo::UnrevealedModifiers => PSEUDO_UNREVEALED_MODIFIERS,
        };
        self.format_with(id, "value", value)
    }
}

#[cfg(test)]
mod tests;
