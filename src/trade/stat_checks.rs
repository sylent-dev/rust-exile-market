//! Whether the filters of the copied item, as the player left them, compare its stats: what its
//! price needs to be estimated from a search. Its three answers are pinned on real items in
//! `src/ui/item_stats/tests.rs`, which reads the filters an item starts with.

use super::query::SearchFilters;
use super::stat_filters::LineStats;
use crate::filters::{Filter, FilterKey};

/// Whether the filters of the item, as the player left them, compare its stats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatChecks {
    /// A filter that compares the item is checked: a line of a modifier, a pseudo total, a
    /// DPS or a defence beyond what its base reaches, a property of a waystone or of a gem.
    Checked,
    /// Some can be checked, none is.
    Unchecked,
    /// None can be: an unidentified item, or lines the trade site can't search.
    NoneToCheck,
}

impl StatChecks {
    /// The checks of `search`, the filters of the search made of `all` the filters of the item,
    /// checked or not, whose lines have the `stats`: by the one rule of the estimate
    /// ([`SearchFilters::compares_stats`]), on the filters as they are, then on all of them
    /// checked.
    #[must_use]
    pub fn of(search: &SearchFilters, stats: &LineStats, all: &[(FilterKey, Filter)]) -> Self {
        if search.compares_stats() {
            return Self::Checked;
        }
        let everything: Vec<(FilterKey, Filter)> = all
            .iter()
            .map(|(key, filter)| {
                let filter = Filter {
                    checked: true,
                    ..filter.clone()
                };
                (*key, filter)
            })
            .collect();
        if stats.search_filters(&everything).compares_stats() {
            Self::Unchecked
        } else {
            Self::NoneToCheck
        }
    }
}
