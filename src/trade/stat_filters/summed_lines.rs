//! The filters of the lines the player checked. The trade site compares a stat by the sum of the
//! modifiers of the offer that give it (measured on 2026-12-27, `docs/trade-site-usage.md`): two
//! filters on it would let through an offer with one of the two modifiers of the item, and the
//! filter of one line may rule the item out for what another line takes away. The lines of one
//! stat are then one filter, their sum, but only where two lines written the same are one stat
//! for sure ([`is_added_up`]): any other line keeps a filter of its own.

use super::written;
use crate::filters::Half;
use crate::item::{Item, Modifier, ModifierKind, ModifierOrigin, Rarity};
use crate::trade::query::StatFilter;

/// A line of the item the trade site searches, and what the player asks of it.
#[derive(Debug)]
pub(super) struct AskedLine<'a> {
    /// The ids of its stat.
    pub ids: &'a [String],
    /// Its value on the trade site; none for a line without number.
    pub value: Option<f64>,
    /// Its own filter; none for a line the player left unchecked.
    pub filter: Option<StatFilter>,
    /// It is added up with the other lines of its stat ([`is_added_up`]).
    pub is_added_up: bool,
}

impl AskedLine<'_> {
    /// The two lines are parts of one sum; a line added up is a part of its own.
    fn is_of_the_sum_of(&self, other: &Self) -> bool {
        self.is_added_up && other.is_added_up && self.ids == other.ids
    }
}

/// The lines of `modifier`, on `item`, are added up with the others of their stat: those of the
/// prefixes and suffixes of a magic or rare item, fractured and desecrated too, no two of which
/// write two stats the same way (every pair of modifiers a base can have, read in the game data
/// of 1.0 on 2026-12-27). Any other two lines may be two stats:
///
/// - of a tablet, the spirits of the map and those of its boss (a waystone, whose lines change a
///   map too, goes with it);
/// - crafted, the global accuracy an alloy gives a weapon and a local one; the sum of the crafted
///   lines isn't measured either;
/// - of a unique, whose lines the game data don't list;
/// - implicits, runes, enchantments or those of a corruption, whose pairs weren't read.
pub(super) fn is_added_up(item: &Item, modifier: &Modifier) -> bool {
    let has_affixes = match item.rarity() {
        Rarity::Magic | Rarity::Rare => !item.changes_a_map(),
        Rarity::Normal | Rarity::Unique | Rarity::Currency | Rarity::Gem => false,
    };
    let is_an_affix = match modifier.kind {
        ModifierKind::Explicit(_) => true,
        ModifierKind::Implicit
        | ModifierKind::Enchant
        | ModifierKind::Rune
        | ModifierKind::Corruption => false,
    };
    let is_ordinary = match modifier.origin {
        None | Some(ModifierOrigin::Desecrated | ModifierOrigin::Fractured) => true,
        Some(ModifierOrigin::Crafted | ModifierOrigin::Vaal) => false,
    };
    has_affixes && is_an_affix && is_ordinary
}

/// The filters of the lines checked among `lines`, in their order: that of each line, but one for
/// the lines of a sum, at the place of the first. The lines of the sum left unchecked, which the
/// trade site adds up all the same, only widen its limits, so that the item always passes it.
pub(super) fn checked_filters(lines: &[AskedLine<'_>]) -> Vec<StatFilter> {
    let mut filters = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some(filter) = &line.filter else {
            continue;
        };
        if !line.is_added_up {
            filters.push(filter.clone());
            continue;
        }
        let is_searched = lines[..index]
            .iter()
            .any(|before| before.filter.is_some() && before.is_of_the_sum_of(line));
        if is_searched {
            continue;
        }
        let sum: Vec<&AskedLine<'_>> = lines
            .iter()
            .filter(|other| other.is_of_the_sum_of(line))
            .collect();
        filters.push(StatFilter {
            minimum: limit_of_sum(&sum, Half::Minimum),
            maximum: limit_of_sum(&sum, Half::Maximum),
            ..filter.clone()
        });
    }
    filters
}

/// The limit `half` of the sum of `lines`; none when no line checked has it, or when one of the
/// lines may take the sum to any value.
fn limit_of_sum(lines: &[&AskedLine<'_>], half: Half) -> Option<f64> {
    let limit_of = |filter: &StatFilter| match half {
        Half::Minimum => filter.minimum,
        Half::Maximum => filter.maximum,
    };
    if !lines
        .iter()
        .filter_map(|line| line.filter.as_ref())
        .any(|filter| limit_of(filter).is_some())
    {
        return None;
    }
    lines
        .iter()
        .map(|line| match &line.filter {
            // A line checked without this limit may have any value: zero alone may bound it.
            Some(filter) => {
                limit_of(filter).or_else(|| zero_bounds(line.value?, half).then_some(0.0))
            }
            // A line left unchecked has the value of the item, left out where it would narrow
            // the search.
            None => line
                .value
                .map(|value| if zero_bounds(value, half) { 0.0 } else { value }),
        })
        .sum::<Option<f64>>()
        .map(written)
}

/// Zero bounds, on the side of `half`, a line of this `value`: an increase gives zero at least,
/// a reduction zero at most.
fn zero_bounds(value: f64, half: Half) -> bool {
    match half {
        Half::Minimum => value > 0.0,
        Half::Maximum => value < 0.0,
    }
}
