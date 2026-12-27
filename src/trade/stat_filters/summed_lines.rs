//! The lines of one stat searched together: the trade site compares a stat by the sum of the
//! modifiers of the offer that give it (measured on 2026-12-27, `docs/trade-site-usage.md`), so
//! that two filters on it let through an offer with one of the two modifiers of the item.

use std::iter;

use super::written;
use crate::filters::Half;
use crate::trade::query::{RulesOut, StatFilter};

/// A line the player checked: its filter, and its value on the trade site; none for a line
/// without number.
#[derive(Debug)]
pub(super) struct CheckedLine {
    pub filter: StatFilter,
    pub value: Option<f64>,
}

/// A line the player left unchecked: the ids of its stat, and its value on the trade site.
#[derive(Debug)]
pub(super) struct UncheckedLine<'a> {
    pub ids: &'a [String],
    pub value: Option<f64>,
}

/// The filters of the lines `checked`, those of one stat made one, at the place of the first.
/// The lines `unchecked` of that stat, which the trade site adds up too, only widen its limits,
/// so that the item always passes its own filter.
pub(super) fn one_filter_per_stat(
    checked: Vec<CheckedLine>,
    unchecked: &[UncheckedLine<'_>],
) -> Vec<StatFilter> {
    let mut stats: Vec<StatLines> = Vec::new();
    for line in checked {
        match stats
            .iter_mut()
            .find(|stat| stat.first.filter.ids == line.filter.ids)
        {
            Some(stat) => stat.others.push(line),
            None => stats.push(StatLines {
                unchecked: unchecked
                    .iter()
                    .filter(|other| other.ids == line.filter.ids)
                    .map(|other| other.value)
                    .collect(),
                first: line,
                others: Vec::new(),
            }),
        }
    }
    stats.iter().map(StatLines::filter).collect()
}

/// The lines of the item that give one stat.
struct StatLines {
    /// The first line checked.
    first: CheckedLine,
    /// The other lines checked.
    others: Vec<CheckedLine>,
    /// The values of the lines left unchecked.
    unchecked: Vec<Option<f64>>,
}

impl StatLines {
    fn checked(&self) -> impl Iterator<Item = &CheckedLine> {
        iter::once(&self.first).chain(&self.others)
    }

    /// The one filter of the lines: it compares the item when one of those checked does.
    fn filter(&self) -> StatFilter {
        let first = &self.first.filter;
        let compares = self
            .checked()
            .any(|line| line.filter.rules_out == RulesOut::OfTheBase);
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

    /// The limit `half` of the sum of the lines; none when no line checked has it, or when
    /// nothing bounds one of them.
    fn limit(&self, half: Half) -> Option<f64> {
        if self.checked().all(|line| line.limit(half).is_none()) {
            return None;
        }
        // Without the limit, a line checked may take any value: nothing bounds it but zero.
        let checked = self.checked().map(|line| {
            let is_kept_by_zero = line.value.is_some_and(|value| stays_within(value, half));
            line.limit(half).or(is_kept_by_zero.then_some(0.0))
        });
        let unchecked = self.unchecked.iter().map(|&value| {
            let value = value?;
            Some(if stays_within(value, half) {
                0.0
            } else {
                value
            })
        });
        checked.chain(unchecked).sum::<Option<f64>>().map(written)
    }
}

impl CheckedLine {
    fn limit(&self, half: Half) -> Option<f64> {
        match half {
            Half::Minimum => self.filter.minimum,
            Half::Maximum => self.filter.maximum,
        }
    }
}

/// A line of this `value` never takes the sum beyond the limit `half`: an increase gives zero
/// at least, a reduction zero at most.
fn stays_within(value: f64, half: Half) -> bool {
    match half {
        Half::Minimum => value > 0.0,
        Half::Maximum => value < 0.0,
    }
}
