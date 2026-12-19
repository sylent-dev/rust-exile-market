//! What the tests of the lines share: the modifiers they read, and the readers of the stat
//! found.

use super::{LineMatch, StatMatch, modifier_stats};
use crate::game_data::trade_site::TradeStats;
use crate::item::{Modifier, ModifierKind, ModifierOrigin, StatLine};
use crate::language::Language;

/// A modifier of `kind` and `origin`, of `lines`.
pub(super) fn modifier(
    kind: ModifierKind,
    origin: Option<ModifierOrigin>,
    lines: &[&str],
) -> Modifier {
    Modifier {
        kind,
        origin,
        name: None,
        tier: None,
        tags: Vec::new(),
        is_unrevealed: false,
        lines: lines.iter().map(|line| StatLine::parse(line)).collect(),
        tier_from_values: None,
    }
}

/// An explicit modifier of `lines`.
pub(super) fn explicit(lines: &[&str]) -> Modifier {
    modifier(ModifierKind::Explicit(None), None, lines)
}

/// The stat of a modifier of one line.
pub(super) fn stat(language: Language, modifier: &Modifier) -> StatMatch<'static> {
    stat_with(language, modifier, None)
}

/// The stat of a modifier of one line, with the stats of the trade site `trade`.
pub(super) fn stat_with<'a>(
    language: Language,
    modifier: &Modifier,
    trade: Option<&'a TradeStats>,
) -> StatMatch<'a> {
    match modifier_stats(language, modifier, trade).as_slice() {
        [
            LineMatch {
                stat: Some(stat), ..
            },
        ] => stat.clone(),
        other => panic!("{modifier:?}: {other:?}"),
    }
}

/// The ids `found` is searched by.
pub(super) fn searched_ids<'a>(found: &StatMatch<'a>) -> Vec<&'a str> {
    found.trade_ids().collect()
}

/// The ids of `found` the trade site doesn't list.
pub(super) fn unlisted_ids<'a>(found: &StatMatch<'a>) -> Vec<&'a str> {
    found.unlisted_trade_ids().collect()
}
