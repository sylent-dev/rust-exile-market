//! What any item of the base of the copied item reaches on the trade site, which the filter of
//! a total or of a DPS must go beyond to compare the item
//! ([`super::LineStats::pseudo_rules_out`], [`super::LineStats::property_rules_out`]): what
//! each line gives it ([`line_reach`]), an implicit at its best roll ([`ImplicitRolls`]), and
//! the DPS of a weapon ([`base_dps`]).

use super::{Line, SearchedLine, Source, TradeValue};
use crate::item::{BaseDps, Item, Range, USUAL_QUALITY, WeaponLines};

/// The stat of the game of the increased physical damage of a weapon, which its physical DPS
/// counts.
const INCREASED_PHYSICAL: &str = "local_physical_damage_+%";
/// The stat of the game of the physical damage added to a weapon, which its physical DPS
/// counts.
const ADDED_PHYSICAL: &str = "local_minimum_added_physical_damage";
/// The stat of the game of the attack speed of a weapon, which both its DPS count.
const ATTACK_SPEED: &str = "local_attack_speed_+%";
/// The stats of the game of the fire, cold and lightning damage added to a weapon, which its
/// elemental DPS counts.
const ADDED_ELEMENTAL: [&str; 3] = [
    "local_minimum_added_fire_damage",
    "local_minimum_added_cold_damage",
    "local_minimum_added_lightning_damage",
];

/// The stats of the game of the lines the physical DPS of a weapon counts.
pub(super) const PHYSICAL_DPS: [&str; 3] = [INCREASED_PHYSICAL, ADDED_PHYSICAL, ATTACK_SPEED];
/// The stats of the game of the lines the elemental DPS of a weapon counts.
pub(super) const ELEMENTAL_DPS: [&str; 4] = [
    ADDED_ELEMENTAL[0],
    ADDED_ELEMENTAL[1],
    ADDED_ELEMENTAL[2],
    ATTACK_SPEED,
];

/// The DPS the base of `item`, a weapon whose modifier lines are `lines`, reaches with its
/// runes, which any item of the base may have, and without its modifiers; the physical one
/// at the usual quality ([`Weapon::base_dps`](crate::item::Weapon::base_dps)). None for
/// another item.
pub(super) fn base_dps(item: &Item, lines: &[Line]) -> Option<BaseDps> {
    let weapon = item.weapon()?;
    // What the lines from one of `sources` add; never those of an implicit, which the
    // properties count as the base's.
    let sum = |sources: &[Source]| {
        let of = |ids: &[&str]| -> f64 {
            lines
                .iter()
                .filter(|line| sources.contains(&line.source) && line.is_one_of(ids))
                .filter_map(|line| Some(line.trade_value()?.trade))
                .sum()
        };
        WeaponLines {
            increased_physical: of(&[INCREASED_PHYSICAL]),
            added_physical: of(&[ADDED_PHYSICAL]),
            added_elemental: of(&ADDED_ELEMENTAL),
            attack_speed: of(&[ATTACK_SPEED]),
        }
    };
    let quality = f64::from(item.quality().unwrap_or(0));
    Some(weapon.base_dps(
        quality,
        sum(&[Source::Modifier, Source::Added]),
        sum(&[Source::Added]),
    ))
}

/// What tells the best roll of an implicit of the copied item on any item of its base.
#[derive(Debug, Clone, Copy)]
pub(super) struct ImplicitRolls {
    /// The item was read from the advanced copy, where a number written without range is a
    /// fixed value; a copy from the in-game trade writes no range, its rolls unknown.
    is_headed: bool,
    /// What the quality of a catalyst may multiply an implicit by: the usual quality, or that
    /// of the item when higher, on a ring, an amulet or a jewel, whose quality raises the
    /// modifiers of its kind, an implicit too (the advanced copy writes the range of the
    /// implicit without it: `+10(7-10)%` at 20 %); nothing on another item.
    pub(super) catalyst: f64,
}

impl ImplicitRolls {
    /// What `item` tells of the rolls of its implicits: how it was copied, and its catalyst.
    pub(super) fn of(item: &Item) -> Self {
        let quality = if item.takes_catalysts() {
            item.quality().unwrap_or(0).max(USUAL_QUALITY)
        } else {
            0
        };
        Self {
            is_headed: item.is_headed(),
            catalyst: 1.0 + f64::from(quality) / 100.0,
        }
    }

    /// The most `searched`, a line of an implicit, gives on the trade site to any item of the
    /// base: its best roll ([`Self::best_roll`]) under a catalyst, infinite when its rolls are
    /// unknown. `value` is its value there.
    fn best(self, value: TradeValue, searched: SearchedLine<'_>) -> f64 {
        // A catalyst raises it away from zero: no higher when it counts against a total.
        self.best_roll(value, searched)
            .map_or(f64::INFINITY, |best| best.max(best * self.catalyst))
    }

    /// The value on the trade site of `searched`, of the trade `value`, at its best roll: the
    /// end of the ranges of its numbers that gives the most. A number written without range is
    /// a fixed value in the advanced copy ([`Self::is_headed`]); in a copy from the in-game
    /// trade, which writes no range, its best roll is unknown: none.
    fn best_roll(self, value: TradeValue, searched: SearchedLine<'_>) -> Option<f64> {
        let SearchedLine { line, numbers } = searched;
        let field = |end: fn(&Range) -> f64| -> Option<f64> {
            let ends: Vec<f64> = numbers
                .iter()
                .map(|&number| {
                    let roll = line.rolls.get(number)?;
                    match &roll.range {
                        Some(range) => Some(end(range)),
                        None => self.is_headed.then_some(roll.value),
                    }
                })
                .collect::<Option<_>>()?;
            #[expect(clippy::cast_precision_loss, reason = "a few numbers in a line")]
            let count = ends.len() as f64;
            Some(ends.iter().sum::<f64>() / count)
        };
        let (highest, lowest) = (field(|range| range.max)?, field(|range| range.min)?);
        Some(value.of(highest).max(value.of(lowest)))
    }
}

/// What `searched`, a line from `source`, gives on the trade site to any item of the base
/// ([`Line::reach`]): `value` is its value there.
pub(super) fn line_reach(
    source: Source,
    value: TradeValue,
    searched: SearchedLine<'_>,
    implicits: ImplicitRolls,
) -> f64 {
    match source {
        Source::Modifier => 0.0,
        Source::Added => value.trade,
        Source::Implicit => implicits.best(value, searched),
    }
}
