//! The lines of one stat searched together: the trade site compares a stat by the sum of the
//! modifiers of the offer that give it (measured on 2026-12-27, `docs/trade-site-usage.md`).
//! Two filters on it would let through an offer with one of the two modifiers of the item, and
//! the filter of one line may rule the item out for what another line takes away.

use super::written;
use crate::filters::Half;
use crate::item::{Item, Rarity};
use crate::trade::query::{RulesOut, StatFilter};

/// A line of the item the trade site searches, and what the player asks of it.
#[derive(Debug)]
pub(super) struct AskedLine<'a> {
    /// The ids of its stat.
    pub ids: &'a [String],
    /// Its value on the trade site; none for a line without number.
    pub value: Option<f64>,
    /// Its own filter; none for a line the player left unchecked.
    pub filter: Option<StatFilter>,
}

/// What two lines of an item with the same ids are.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum SameIds {
    /// One stat, which the trade site adds up: on a magic or rare item, no two ordinary
    /// modifiers give one a stat and the other its twin of the same text (local and global).
    OneStat,
    /// One stat or two: a tablet holds the spirits of the map and those of its boss, two stats
    /// of one text, and the game data don't tell the lines of the uniques.
    #[default]
    OneStatOrTwo,
}

impl SameIds {
    pub fn on(item: &Item) -> Self {
        let has_affixes = matches!(item.rarity(), Rarity::Magic | Rarity::Rare);
        if has_affixes && !item.changes_a_map() {
            Self::OneStat
        } else {
            Self::OneStatOrTwo
        }
    }
}

/// The stat filters of the `lines` checked, in their order: those of one stat made one, at the
/// place of the first, when the `same_ids` tell it for sure, one each otherwise. Every other
/// line of the same ids only widens the limits, so that the item always passes its own filter.
pub(super) fn one_filter_per_stat(lines: &[AskedLine<'_>], same_ids: SameIds) -> Vec<StatFilter> {
    let mut filters: Vec<StatFilter> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some(filter) = &line.filter else {
            continue;
        };
        if same_ids == SameIds::OneStat && filters.iter().any(|found| found.ids == filter.ids) {
            continue;
        }
        let (added_up, others): (Vec<_>, Vec<_>) = lines
            .iter()
            .enumerate()
            .filter(|(_, other)| other.ids == line.ids)
            .partition(|&(other_index, other)| match same_ids {
                SameIds::OneStat => other.filter.is_some(),
                SameIds::OneStatOrTwo => other_index == index,
            });
        let sum = Sum {
            added_up: added_up
                .into_iter()
                .filter_map(|(_, line)| Some((line.filter.as_ref()?, line.value)))
                .collect(),
            others: others.into_iter().map(|(_, line)| line.value).collect(),
        };
        filters.push(sum.filter(filter));
    }
    filters
}

/// The lines of the item behind one filter.
struct Sum<'a> {
    /// The lines checked it adds up: the filter and the value of each.
    added_up: Vec<(&'a StatFilter, Option<f64>)>,
    /// The values of the other lines of the same ids.
    others: Vec<Option<f64>>,
}

impl Sum<'_> {
    /// The one filter of the lines, `first` being that of the first of them: it compares the
    /// item when one of those added up does.
    fn filter(&self, first: &StatFilter) -> StatFilter {
        let compares = self
            .added_up
            .iter()
            .any(|(filter, _)| filter.rules_out == RulesOut::OfTheBase);
        StatFilter {
            ids: first.ids.clone(),
            minimum: self.limit(Half::Minimum),
            maximum: self.limit(Half::Maximum),
            rules_out: if compares {
                RulesOut::OfTheBase
            } else {
                first.rules_out
            },
        }
    }

    /// The limit `half` of the sum; none when no line added up has it, or when one of the lines
    /// may take the sum to any value.
    fn limit(&self, half: Half) -> Option<f64> {
        let limit_of = |filter: &StatFilter| match half {
            Half::Minimum => filter.minimum,
            Half::Maximum => filter.maximum,
        };
        if self
            .added_up
            .iter()
            .all(|(filter, _)| limit_of(filter).is_none())
        {
            return None;
        }
        // A line checked without this limit may have any value: zero alone may bound it.
        let added_up = self.added_up.iter().map(|&(filter, value)| {
            limit_of(filter).or_else(|| zero_bounds(value?, half).then_some(0.0))
        });
        // Another line has the value of the item, left out where it would narrow the search.
        let others = self
            .others
            .iter()
            .map(|&value| value.map(|value| if zero_bounds(value, half) { 0.0 } else { value }));
        added_up.chain(others).sum::<Option<f64>>().map(written)
    }
}

/// Zero bounds, on the side of `half`, a line of this `value`: an increase gives zero at least,
/// a reduction zero at most.
fn zero_bounds(value: f64, half: Half) -> bool {
    match half {
        Half::Minimum => value > 0.0,
        Half::Maximum => value < 0.0,
    }
}
