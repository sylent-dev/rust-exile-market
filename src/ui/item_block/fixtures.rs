//! What the tests of the item block share.

use crate::item::Item;
use crate::roll_difference::CopiedLines;
use crate::settings::FilterSettings;
use crate::tier_rolls::TierRolls;
use crate::trade::stat_filters::LineStats;
use crate::ui::item_stats::{LineFacts, Stats};

/// The stats of `item`, of whose lines nothing is known, its search looking for `base_type`.
pub(super) fn bare_stats<'a>(item: &'a Item, base_type: Option<&'a str>) -> Stats<'a> {
    Stats::new(
        item,
        LineFacts {
            copied_lines: &CopiedLines::default(),
            line_stats: &LineStats::default(),
            tier_rolls: &TierRolls::default(),
        },
        base_type,
        FilterSettings::default(),
    )
}
