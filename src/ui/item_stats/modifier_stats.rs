//! What the stats of the modifier lines of a unique and of an affixed item share: how a line is
//! read beyond its text, whether it starts checked, the filter of a line added by a rune or an
//! enchantment and the limit that finds comparable items, and the stats gathered by kind of
//! modifier, the ones that vary first.

use super::model::{Filtering, Limit, Stat, StatFilter, StatText};
use super::rolls::{comparable_limit, decimals, searched_value};
use crate::filters::{FilterKey, Half, StatKey};
use crate::item::{Item, Modifier, ModifierKind, PartTier, Range, StatLine, TierFromValues};
use crate::roll_difference::CopiedLines;
use crate::settings::{CheckedTiers, FilterStart};
use crate::tier_rolls::TierRolls;
use crate::trade::stat_filters::LineStats;

/// How the stats read the modifier lines of the item, beyond their text.
pub(super) struct LineContext<'r> {
    /// They tell the lines better lower.
    pub(super) copied_lines: &'r CopiedLines,
    /// They tell the numbers of each line its stat counts, and the lines a DPS or a pseudo
    /// total counts.
    pub(super) line_stats: &'r LineStats,
    /// They tell the rolls of every tier of a line of a prefix or suffix.
    pub(super) tier_rolls: &'r TierRolls,
    /// The DPS and the pseudo totals checked at first, which count lines of the item.
    pub(super) checked_totals: Vec<FilterKey>,
    /// How the lines none of them counts start.
    pub(super) lines_start: LinesStart,
    /// The share of the values of a rare, magic or normal item the filters of its lines start
    /// at; not those of a unique, which start at its values.
    pub(super) start: FilterStart,
}

/// How the modifier lines of an item start, but those a DPS or a pseudo total checked at first
/// counts, unchecked on every item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LinesStart {
    /// A magic or normal item, a unique.
    Checked,
    /// The item has an unrevealed modifier, which can change it, or is a waystone of any rarity,
    /// whose buyer pays for its properties, not for its monsters (like Exiled Exchange 2).
    Unchecked,
    /// A rare, whose value lies in the few modifiers its buyer needs: unchecked (like Exiled
    /// Exchange 2), but the lines of a prefix or of a suffix whose tier is among those the
    /// setting checks, none at first (`specs.md`, Rare and magic items).
    ByTier(CheckedTiers),
}

impl LineContext<'_> {
    /// The line `key`, outside the prefixes and the suffixes, starts checked: never when a DPS
    /// or a pseudo total checked at first counts it already (a line a total adds up), nor on an
    /// item whose lines start unchecked or by their tier, which such a line hasn't.
    pub(super) fn starts_checked(&self, key: StatKey) -> bool {
        match self.lines_start {
            LinesStart::Checked => !self.is_counted(key),
            LinesStart::Unchecked | LinesStart::ByTier(_) => false,
        }
    }

    /// The line `key` of `modifier`, a prefix or a suffix, starts checked: never when a DPS or
    /// a pseudo total checked at first counts it already (the damage and the attack speed of a
    /// weapon, a line a total adds up); on a rare, when the worst tier written under it is among
    /// those the setting checks.
    pub(super) fn affix_starts_checked(&self, key: StatKey, modifier: &Modifier) -> bool {
        let by_its_item = match self.lines_start {
            LinesStart::Checked => true,
            LinesStart::Unchecked => false,
            LinesStart::ByTier(tiers) => {
                let hides_number = self.tier_rolls.hides_number(key.modifier);
                worst_tier(modifier, key.line, hides_number).is_some_and(|tier| tiers.holds(tier))
            }
        };
        by_its_item && !self.is_counted(key)
    }

    /// A DPS or a pseudo total checked at first counts the line `key`.
    fn is_counted(&self, key: StatKey) -> bool {
        self.checked_totals
            .iter()
            .any(|&total| self.line_stats.counts_in(key, total))
    }

    /// The half of the range field the stat `key` fills: the maximum for a line better lower.
    pub(super) fn half(&self, key: StatKey) -> Half {
        if self.copied_lines.is_better_lower(key) {
            Half::Maximum
        } else {
            Half::Minimum
        }
    }

    /// `line`, the line `key`, with the numbers its stat counts only: not those its string
    /// writes (the 3 of `20% chance to gain Onslaught for 3 seconds`), which never vary.
    pub(super) fn counted(&self, key: StatKey, line: &StatLine) -> StatLine {
        StatLine {
            text: line.text.clone(),
            rolls: self.counted_numbers(key, &line.rolls),
        }
    }

    /// The limit of the filter of `line`, the line `key` of a rare, magic or normal item, that
    /// varies: a minimum at the share the filters start at of the copied value (90 % by
    /// default), or a maximum as far above it for a line better lower, within its `bounds`;
    /// none for a line without a number the trade site searches. Its field tells the share it
    /// starts at, but not once brought back within the rolls, which its tooltip writes under it.
    pub(super) fn limit_of_line(
        &self,
        key: StatKey,
        line: &StatLine,
        bounds: Option<Range>,
    ) -> Option<Limit> {
        let value = searched_value(line)?;
        let half = self.half(key);
        let written = line.rolls.iter().map(|roll| decimals(roll.value)).max();
        let limit = comparable_limit(value, written.unwrap_or(0), half, self.start);
        let filter = Limit::new(value, half, bounds, line);
        let is_within = filter
            .bounds
            .is_none_or(|bounds| (bounds.min..=bounds.max).contains(&limit));
        let filter = filter.at(limit);
        Some(if is_within {
            filter.with_share_of(self.start, value)
        } else {
            filter
        })
    }

    /// Among `items`, one for each number of the line `key`, those of the numbers its stat
    /// counts; all of them when its stat isn't known.
    pub(super) fn counted_numbers<T: Clone>(&self, key: StatKey, items: &[T]) -> Vec<T> {
        let picked = self.line_stats.numbers(key).and_then(|numbers| {
            numbers
                .iter()
                .map(|&number| items.get(number).cloned())
                .collect::<Option<Vec<T>>>()
        });
        picked.unwrap_or_else(|| items.to_vec())
    }
}

/// The worst tier the line `line` of `modifier`, a prefix or a suffix, may be, 1 being the best:
/// the number written under it, the worst of two for a line that can be a prefix or a suffix,
/// for a part in two neighbouring tiers, and for a line that adds up two modifiers (the other
/// lines of its hybrid are of the hybrid alone). None when no number is written: a line without
/// tier, and a tier whose number isn't shown (`hides_number` for a modifier of one tier of one
/// affix: one tier only on the base of the item, or a tier the game doesn't write), which tells
/// nothing of the roll.
fn worst_tier(modifier: &Modifier, line: usize, hides_number: bool) -> Option<u32> {
    match &modifier.tier_from_values {
        None => modifier.tier.filter(|_| !hides_number),
        Some(TierFromValues::EitherAffix { prefix, suffix }) => {
            let are_numbered = !prefix.hides_number && !suffix.hides_number;
            are_numbered.then(|| prefix.tier.max(suffix.tier))
        }
        Some(TierFromValues::Split {
            line: summed,
            whole,
            added,
        }) => {
            let hybrid = worst_tier_of_part(whole)?;
            if line == *summed {
                Some(hybrid.max(worst_tier_of_part(added)?))
            } else {
                Some(hybrid)
            }
        }
        Some(TierFromValues::NoTier(_)) => None,
    }
}

/// The worst tier `part` of a line that adds up two modifiers may be; none when the number of
/// its tiers isn't written.
fn worst_tier_of_part(part: &PartTier) -> Option<u32> {
    if part.hides_number {
        return None;
    }
    part.tiers.iter().copied().max()
}

/// A line of an enchantment or a rune: a filter, since the trade site searches them, without
/// a roll; unchecked, a rune being easy to change.
pub(super) fn added_stat<'a>(
    key: StatKey,
    line: &'a StatLine,
    context: &LineContext<'_>,
) -> Stat<'a> {
    let half = context.half(key);
    let counted = context.counted(key, line);
    Stat {
        key: FilterKey::Stat(key),
        text: StatText::line(&line.text),
        filtering: Filtering::Filter(StatFilter {
            checked: false,
            limit: searched_value(&counted).map(|value| Limit::new(value, half, None, &counted)),
        }),
        roll: None,
    }
}

/// The stats of the modifiers of `item` whose kind passes `keep`, made by `stat`: the
/// modifiers with a stat that `varies` first, each with its lines together.
pub(super) fn stats_of_kind<'a>(
    item: &'a Item,
    keep: impl Fn(ModifierKind) -> bool,
    stat: impl Fn(StatKey, &'a StatLine) -> Stat<'a>,
    varies: impl Fn(&StatLine, &Stat<'_>) -> bool,
) -> Vec<Stat<'a>> {
    let mut modifiers: Vec<(bool, Vec<Stat<'a>>)> = item
        .modifiers()
        .iter()
        .enumerate()
        .filter(|(_, modifier)| keep(modifier.kind))
        .map(|(index, modifier)| {
            let stats: Vec<Stat<'a>> = modifier
                .lines
                .iter()
                .enumerate()
                .map(|(line, text)| {
                    let key = StatKey {
                        modifier: index,
                        line,
                    };
                    stat(key, text)
                })
                .collect();
            let fixed = !modifier
                .lines
                .iter()
                .zip(&stats)
                .any(|(line, stat)| varies(line, stat));
            (fixed, stats)
        })
        .collect();
    modifiers.sort_by_key(|&(fixed, _)| fixed);
    modifiers.into_iter().flat_map(|(_, stats)| stats).collect()
}

/// A line with a number whose range isn't known, or is wider than one value: not `Loads
/// an additional bolt`, nor `5(5-5)% increased Movement Speed`.
pub(super) fn varies(line: &StatLine) -> bool {
    line.rolls
        .iter()
        .any(|roll| roll.range.is_none_or(|range| range.max > range.min))
}

/// Whether a modifier of `kind` is an enchantment, or added by the corruption of the item: both
/// shown among the enchantments.
pub(super) fn is_enchant(kind: ModifierKind) -> bool {
    matches!(kind, ModifierKind::Enchant | ModifierKind::Corruption)
}

/// Whether a modifier of `kind` is added by a rune or a soul core in a socket.
pub(super) fn is_rune(kind: ModifierKind) -> bool {
    kind == ModifierKind::Rune
}

/// Whether a modifier of `kind` is an implicit modifier.
pub(super) fn is_implicit(kind: ModifierKind) -> bool {
    kind == ModifierKind::Implicit
}

#[cfg(test)]
mod tests;
