//! The filters of the properties of the item: those of the item itself ([`item_filters`]), the
//! properties of a waystone or a gem, the DPS of a weapon, the defences of an armour piece and
//! the pseudo totals; with the values of the game they stay within.

use super::model::{Filtering, Group, Limit, Stat, StatFilter, StatRoll, StatText};
use super::rolls::{comparable_limit, decimals, floored_minimum};
use crate::filters::{FilterKey, Half, Property};
use crate::game_data::{self, Category};
use crate::item::{
    Defence, Item, MAX_GEM_LEVEL, MAX_GEM_QUALITY, MAX_GEM_SOCKETS, MAX_WAYSTONE_TIER, Range,
    Rarity, USUAL_QUALITY, WaystoneProperty, whole_dps,
};
use crate::settings::FilterStart;
use crate::trade::link;
use crate::trade::pseudo::{Pseudo, PseudoTotal};
use crate::trade::quality::ComparedQuality;
use crate::trade::query::RarityFilter;
use crate::trade::stat_filters::LineStats;

/// The quality from which the quality of a charm is checked, in percent.
const CHARM_QUALITY: u32 = 10;

/// The highest required level and item level of a rare for leveling.
const LEVELING_LEVEL: u32 = 75;

/// The item levels: the field of the item level stays within them. Checked on the trade site
/// on 2026-10-28: 262 offers of item level 100 in Forbidden Rites, none above.
const ITEM_LEVELS: Range = Range {
    min: 1.0,
    max: 100.0,
};

/// The tiers of a waystone: the field of the tier stays within them.
const WAYSTONE_TIERS: Range = Range {
    min: 1.0,
    max: MAX_WAYSTONE_TIER as f64,
};

/// The augmentable sockets an item can have: the field of the sockets stays within them. No
/// offer had 7 or more on the trade site on 2026-10-28.
const SOCKETS: Range = Range { min: 0.0, max: 6.0 };

/// The highest quality of an item whose base the game data doesn't know: the highest of any
/// item, the 75 % of a Refined Breach Ring (checked on the trade site on 2026-10-31). The field
/// of the quality stays within the highest quality of the base ([`Category::max_quality`]), or
/// within this one.
const MAX_QUALITY: u32 = 75;

/// The quality from which the quality of a gem is checked, like Exiled Exchange 2, in percent.
const GEM_QUALITY: u32 = 16;

/// The sockets from which the sockets of a gem are checked: every gem has 2.
const GEM_SOCKETS: u32 = 3;

/// The required levels: the field of the required level stays within them. Checked on the
/// trade site on 2026-10-28: offers requiring level 90, none above.
const REQUIRED_LEVELS: Range = Range {
    min: 1.0,
    max: 90.0,
};

/// The unrevealed modifiers an item can have: three prefixes and three suffixes.
const UNREVEALED_MODIFIERS: Range = Range { min: 0.0, max: 6.0 };

/// The filters of the properties of a rare, magic or normal item, like Exiled Exchange 2: its
/// base type, checked (unchecked, its item class is searched in its place), but for a
/// waystone searched by its tier ([`link::searched_tier`], [`waystone_filters`]); its rarity,
/// checked, the offers of its rarity alone ([`RarityFilter::of`]); its item level, checked on
/// a normal item only (a player who checks it on another usually looks for a level of
/// crafting), with the level of the item as its minimum; then its sockets, its quality and its
/// required level when they are filters, and the number of its unrevealed modifiers, checked
/// with that number as its minimum.
pub(super) fn item_filters<'a>(item: &'a Item, base_type: Option<&'a str>) -> Vec<Stat<'a>> {
    let base_type_filter = base_type
        .filter(|&base_type| link::searched_tier(item, base_type).is_none())
        .map(|base_type| Stat {
            key: FilterKey::BaseType,
            text: StatText::BaseType {
                base_type,
                class: link::searched_category(item, base_type)
                    .is_some()
                    .then(|| item.class()),
            },
            filtering: Filtering::Filter(StatFilter {
                checked: true,
                limit: None,
            }),
            roll: None,
        });
    let rarity = RarityFilter::of(item.rarity()).map(|_| Stat {
        key: FilterKey::Rarity,
        text: StatText::Rarity(item.rarity()),
        filtering: Filtering::Filter(StatFilter {
            checked: true,
            limit: None,
        }),
        roll: None,
    });
    let item_level = item.item_level().map(|level| {
        let level = f64::from(level);
        let checked = item.rarity() == Rarity::Normal;
        let limit = Limit::minimum(level).within(ITEM_LEVELS);
        property_filter(Property::ItemLevel, level, limit, checked)
    });
    let category = base_type.and_then(|base_type| game_data::category(item.language(), base_type));
    base_type_filter
        .into_iter()
        .chain(rarity)
        .chain(item_level)
        .chain(sockets_filter(item, category))
        .chain(quality_filter(item, category))
        .chain(required_level_filter(item))
        .chain(unrevealed_filter(item))
        .collect()
}

/// The filters of a waystone: first its tier, read from its `base_type` when it is searched by
/// it ([`link::searched_tier`]), checked, from that tier to that tier, which the player widens,
/// a bar of the tier under it; then its properties, in the order of the item: the item rarity
/// and the drop chance checked, what the players run a map for, the others unchecked; a
/// percentage with a minimum at the share `start` of its value (90 % by default), rounded down
/// to a whole number ([`floored_minimum`]), the revives with their number; none for a property
/// of zero or below, which searches nothing.
pub(super) fn waystone_filters(
    item: &Item,
    base_type: Option<&str>,
    start: FilterStart,
) -> Vec<Stat<'static>> {
    let tier = base_type
        .and_then(|base_type| link::searched_tier(item, base_type))
        .map(|tier| Stat {
            roll: Some(StatRoll::WaystoneTier(tier)),
            ..property_filter(
                Property::WaystoneTier,
                f64::from(tier),
                Limit::exactly(f64::from(tier)).within(WAYSTONE_TIERS),
                true,
            )
        });
    let properties = item
        .waystone_properties()
        .into_iter()
        .filter(|found| found.value > 0)
        .map(|found| {
            let value = f64::from(found.value);
            let limit = if found.property.is_percent() {
                Limit::minimum(floored_minimum(value, start)).with_share_of(start, value)
            } else {
                Limit::minimum(value)
            };
            let checked = matches!(
                found.property,
                WaystoneProperty::ItemRarity | WaystoneProperty::DropChance
            );
            property_filter(Property::Waystone(found.property), value, limit, checked)
        });
    tier.into_iter().chain(properties).collect()
}

/// The filters of a skill gem, each with its value as its minimum: its level, always checked, so
/// that a gem of level 15 isn't compared with gems of level 1 sold for nothing; its quality,
/// checked from 16 %, like Exiled Exchange 2; its sockets, checked from 3, every gem having 2.
/// None for a support gem, which has no level.
pub(super) fn gem_filters(item: &Item) -> Vec<Stat<'static>> {
    let Some(level) = item.skill_gem_level() else {
        return Vec::new();
    };
    // Within the values a gem can take, from `min` to `max`.
    let filter = |property, value: u32, (min, max): (u32, u32), checked| {
        let value = f64::from(value);
        let bounds = Range {
            min: f64::from(min),
            max: f64::from(max),
        };
        property_filter(
            property,
            value,
            Limit::minimum(value).within(bounds),
            checked,
        )
    };
    let quality = item
        .quality()
        .filter(|&quality| quality > 0)
        .map(|quality| {
            let checked = quality >= GEM_QUALITY;
            filter(Property::Quality, quality, (0, MAX_GEM_QUALITY), checked)
        });
    let sockets = item
        .sockets()
        .filter(|&sockets| sockets > 0)
        .map(|sockets| {
            let checked = sockets >= GEM_SOCKETS;
            filter(Property::GemSockets, sockets, (0, MAX_GEM_SOCKETS), checked)
        });
    [filter(Property::GemLevel, level, (1, MAX_GEM_LEVEL), true)]
        .into_iter()
        .chain(quality)
        .chain(sockets)
        .collect()
}

/// The filter of the number of unrevealed modifiers of an item that has some, checked with
/// that number as its minimum.
fn unrevealed_filter(item: &Item) -> Option<Stat<'static>> {
    let count = item.unrevealed_modifiers();
    (count > 0).then(|| {
        let count = f64::from(count);
        Stat {
            key: FilterKey::Pseudo(Pseudo::UnrevealedModifiers),
            text: StatText::Pseudo(Pseudo::UnrevealedModifiers, count),
            filtering: Filtering::Filter(StatFilter {
                checked: true,
                limit: Some(Limit::minimum(count).within(UNREVEALED_MODIFIERS)),
            }),
            roll: None,
        }
    })
}

/// The filter of the augmentable sockets of an item that has some, with their number as its
/// minimum: checked on a normal item, or when the item has more than its base usually has (an
/// exceptional base; never for a base of an unknown `category`), or is corrupted (no socket can
/// be added any more).
fn sockets_filter(item: &Item, category: Option<Category>) -> Option<Stat<'static>> {
    let sockets = item.sockets().filter(|&sockets| sockets > 0)?;
    let more = category.is_some_and(|category| sockets > category.usual_sockets());
    let checked = item.rarity() == Rarity::Normal || more || item.is_corrupted();
    let sockets = f64::from(sockets);
    Some(property_filter(
        Property::Sockets,
        sockets,
        Limit::minimum(sockets).within(SOCKETS),
        checked,
    ))
}

/// The filter of the quality of an item of the base `category`, with its value as its minimum,
/// within the highest quality of the base: the quality of a catalyst, with its kind, unchecked
/// (the trade site doesn't tell the kinds apart); like Exiled Exchange 2, for a charm, checked
/// from 10 %; for a flask from 20 %, checked above; for any other item above 20 % (an
/// exceptional quality), checked except on a rare, whose craft is usually done; and on a normal
/// item that has quality, unchecked.
fn quality_filter(item: &Item, category: Option<Category>) -> Option<Stat<'_>> {
    let quality = item.quality().filter(|&quality| quality > 0)?;
    let max = category.map_or(MAX_QUALITY, Category::max_quality);
    let limit = Limit::minimum(f64::from(quality)).within(Range {
        min: 0.0,
        max: f64::from(max),
    });
    if let Some(kind) = item.quality_kind() {
        return Some(Stat {
            key: FilterKey::Property(Property::Quality),
            text: StatText::CatalystQuality(kind, f64::from(quality)),
            filtering: Filtering::Filter(StatFilter {
                checked: false,
                limit: Some(limit),
            }),
            roll: None,
        });
    }
    let checked = match category {
        Some(Category::Charm) => quality >= CHARM_QUALITY,
        Some(Category::Flask) if quality >= USUAL_QUALITY => quality > USUAL_QUALITY,
        _ if quality > USUAL_QUALITY => item.rarity() != Rarity::Rare,
        _ if item.rarity() == Rarity::Normal => false,
        _ => return None,
    };
    Some(property_filter(
        Property::Quality,
        f64::from(quality),
        limit,
        checked,
    ))
}

/// The filter of the required level of a rare for leveling (required level and item level of
/// 75 or under), unchecked, with the required level as its maximum: the offers a character of
/// that level can use.
fn required_level_filter(item: &Item) -> Option<Stat<'static>> {
    let leveling = |level: u32| level <= LEVELING_LEVEL;
    let level = item.requirements().level.filter(|&level| {
        item.rarity() == Rarity::Rare && leveling(level) && item.item_level().is_some_and(leveling)
    })?;
    let level = f64::from(level);
    Some(property_filter(
        Property::RequiredLevel,
        level,
        Limit::maximum(level).within(REQUIRED_LEVELS),
        false,
    ))
}

/// The group of the DPS of a weapon, its title and its filters: each kind it deals, as the
/// trade site compares it ([`ComparedQuality::compared_dps`]), shown whole as the item block
/// shows a DPS ([`whole_dps`]), with a minimum at the share `start` of it (90 % by default)
/// rounded down ([`floored_minimum`]): the physical one checked, the elemental one when it is
/// at least the physical one, so that a weapon mostly elemental is compared with elemental
/// ones, or in its place. On a rare or magic item, a DPS whose minimum any weapon of its base
/// reaches compares nothing ([`LineStats::property_compares`]): unchecked. Its title says the
/// quality its physical DPS was brought to: none on a weapon compared at its own quality, nor
/// on one without a physical DPS to show.
pub(super) fn weapon_group(
    item: &Item,
    line_stats: &LineStats,
    start: FilterStart,
) -> (Group, Vec<Stat<'static>>) {
    let quality = ComparedQuality::of(item);
    let dps = item
        .weapon()
        .map(|weapon| quality.compared_dps(weapon))
        .unwrap_or_default();
    let starting = |property, dps| StartingMinimum::of(item, line_stats, (property, dps), start);
    let physical = starting(Property::PhysicalDps, dps.physical);
    let elemental = starting(Property::ElementalDps, dps.elemental);
    let is_elemental_checked =
        elemental.compares && (dps.elemental >= dps.physical || !physical.compares);
    let filter = |dps, minimum: &StartingMinimum, checked| {
        Some(minimum.filter(f64::from(whole_dps(dps)?), checked))
    };
    let filters = [
        filter(dps.physical, &physical, physical.compares),
        filter(dps.elemental, &elemental, is_elemental_checked),
    ]
    .into_iter()
    .flatten()
    .collect();
    let raised_to_quality = quality
        .raised_to()
        .filter(|_| whole_dps(dps.physical).is_some());
    (Group::Weapon { raised_to_quality }, filters)
}

/// The group of the defences of an armour piece or a shield, its title and its filters: each
/// defence the item has at the number the trade site compares
/// ([`ComparedQuality::compared_defence`]), with a minimum at the share `start` of that
/// number (90 % by default), rounded down ([`floored_minimum`]). Its armour, its evasion and
/// its energy shield start checked ([`may_start_checked`]), but, on a rare or magic item, one
/// whose minimum any item of its base reaches, which compares nothing
/// ([`LineStats::property_compares`]). Its title says the quality its numbers were brought to:
/// none on an item compared at its own quality, nor on a shield with its block alone.
pub(super) fn defence_group(
    item: &Item,
    line_stats: &LineStats,
    start: FilterStart,
) -> (Group, Vec<Stat<'static>>) {
    let quality = ComparedQuality::of(item);
    let defences: Vec<_> = item.defences().listed().collect();
    let raised_to_quality = quality.raised_to().filter(|_| {
        defences
            .iter()
            .any(|(defence, _)| defence.is_raised_by_quality())
    });
    let filters = defences
        .into_iter()
        .map(|(defence, shown)| {
            let compared = f64::from(quality.compared_defence(defence, shown));
            let property = Property::Defence(defence);
            let minimum = StartingMinimum::of(item, line_stats, (property, compared), start);
            minimum.filter(compared, may_start_checked(defence) && minimum.compares)
        })
        .collect();
    (Group::Defences { raised_to_quality }, filters)
}

/// The minimum the filter of a DPS or of a defence starts at, worked out once: the one its field
/// holds is the one that decides its check.
struct StartingMinimum {
    property: Property,
    /// The share `start` of the number the trade site compares, rounded down
    /// ([`floored_minimum`]).
    minimum: f64,
    start: FilterStart,
    /// Whether that minimum compares the item: not when any item of its base reaches it
    /// ([`LineStats::property_compares`]); always on a normal item, priced by its base, whose
    /// numbers are those of that base.
    compares: bool,
}

impl StartingMinimum {
    /// The minimum of `property` at the share `start` of `number`, the one the trade site
    /// compares `item` by.
    fn of(
        item: &Item,
        line_stats: &LineStats,
        (property, number): (Property, f64),
        start: FilterStart,
    ) -> Self {
        let minimum = floored_minimum(number, start);
        Self {
            property,
            minimum,
            start,
            compares: !item.is_priced_by_stats() || line_stats.property_compares(property, minimum),
        }
    }

    /// The filter from that minimum, its row and the tooltip of its field telling the number
    /// `shown`.
    fn filter(&self, shown: f64, checked: bool) -> Stat<'static> {
        let limit = Limit::minimum(self.minimum).with_share_of(self.start, shown);
        property_filter(self.property, shown, limit, checked)
    }
}

/// Whether the filter of `defence` may start checked: the armour, the evasion and the energy
/// shield, which the modifiers of an armour piece roll on; neither the block of a shield nor
/// the Runic Ward of a runeforged base (owner, 2026-12-26).
fn may_start_checked(defence: Defence) -> bool {
    match defence {
        Defence::Armour | Defence::Evasion | Defence::EnergyShield => true,
        Defence::Block | Defence::RunicWard => false,
    }
}

/// The filter of `property`, of the value `value`, with the limit `limit`.
fn property_filter(property: Property, value: f64, limit: Limit, checked: bool) -> Stat<'static> {
    Stat {
        key: FilterKey::Property(property),
        text: StatText::Property(property, value),
        filtering: Filtering::Filter(StatFilter {
            checked,
            limit: Some(limit),
        }),
        roll: None,
    }
}

/// The filter of a pseudo total, with a minimum at the share `start` of its value (90 % by
/// default), checked if it compares the item ([`LineStats::pseudo_compares`]): not when the
/// lines of its base (its implicits at their best roll, its runes, its enchantments) reach its
/// minimum, which any item of its base may then pass.
pub(super) fn pseudo_filter(
    total: &PseudoTotal,
    line_stats: &LineStats,
    start: FilterStart,
) -> Stat<'static> {
    let minimum = comparable_limit(total.value, decimals(total.value), Half::Minimum, start);
    let compares = line_stats.pseudo_compares(total.pseudo, minimum);
    Stat {
        key: FilterKey::Pseudo(total.pseudo),
        text: StatText::Pseudo(total.pseudo, total.value),
        filtering: Filtering::Filter(StatFilter {
            checked: compares,
            limit: Some(Limit::minimum(minimum).with_share_of(start, total.value)),
        }),
        roll: None,
    }
}

#[cfg(test)]
mod tests;
