//! The lines of one stat searched together: the trade site compares a stat by the sum of the
//! modifiers of the offer that give it (measured on 2026-12-27, `docs/trade-site-usage.md`), so
//! that two filters on it let through an offer with one of the two modifiers of the item.

use super::written;
use crate::trade::query::{RulesOut, StatFilter};

/// The filter of a line the player checked, and the value of the line on the trade site; none
/// for a line without number.
#[derive(Debug)]
pub(super) struct LineFilter {
    pub filter: StatFilter,
    pub value: Option<f64>,
}

/// The filters of `lines`, those of one stat made one, from the sum of their minimums to that
/// of their maximums, at the place of the first.
pub(super) fn one_filter_per_stat(lines: Vec<LineFilter>) -> Vec<StatFilter> {
    let mut stats: Vec<Vec<LineFilter>> = Vec::new();
    for line in lines {
        match stats
            .iter_mut()
            .find(|stat| stat[0].filter.ids == line.filter.ids)
        {
            Some(stat) => stat.push(line),
            None => stats.push(vec![line]),
        }
    }
    stats.into_iter().map(|stat| summed(&stat)).collect()
}

/// The one filter of the `lines` of a stat: it compares the item when one of them does.
fn summed(lines: &[LineFilter]) -> StatFilter {
    let first = &lines[0].filter;
    let compares = lines
        .iter()
        .any(|line| line.filter.rules_out == RulesOut::OfTheBase);
    StatFilter {
        ids: first.ids.clone(),
        // An increase gives zero at least, a reduction zero at most.
        minimum: sum(lines, |filter| filter.minimum, |value| value > 0.0),
        maximum: sum(lines, |filter| filter.maximum, |value| value < 0.0),
        rules_out: if compares {
            RulesOut::OfTheBase
        } else {
            first.rules_out
        },
    }
}

/// The sum of a `limit` of the filters of `lines`; none when none of them has it. A line
/// without it counts for zero when its value `stays_beyond_zero` on the side of the limit;
/// otherwise nothing bounds the sum, which has no limit.
fn sum(
    lines: &[LineFilter],
    limit: fn(&StatFilter) -> Option<f64>,
    stays_beyond_zero: fn(f64) -> bool,
) -> Option<f64> {
    if lines.iter().all(|line| limit(&line.filter).is_none()) {
        return None;
    }
    lines
        .iter()
        .map(|line| {
            let is_beyond_zero = line.value.is_some_and(stays_beyond_zero);
            limit(&line.filter).or(is_beyond_zero.then_some(0.0))
        })
        .sum::<Option<f64>>()
        .map(written)
}
