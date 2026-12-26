//! The rows of a rare, magic or normal item: its enchantments, runes and implicits, then its
//! prefixes and suffixes with a bar over every tier of their modifier on the base, their tier
//! and the ranges of that tier; the title of an affix without a modifier too, when its open
//! places are a filter.

use super::model::{
    AffixFill, AffixRoom, Filtering, Group, Limit, ModifierTier, Origin, Row, Stat, StatFilter,
    StatRoll, StatText, TierRow,
};
use super::modifier_stats::{
    LineContext, added_stat, is_enchant, is_implicit, is_rune, stats_of_kind, varies,
};
use super::open_places::{self, OpenPlaces};
use super::push_group;
use super::rolls::{bar, copied_ranges, magnitudes, value_bounds, varying_share};
use super::split_lines::{hybrid_tier_row, other_lines, split_tier_rows};
use crate::filters::{FilterKey, StatKey};
use crate::item::{
    Affix, Item, Modifier, ModifierKind, ModifierOrigin, NoTier, Range, StatLine, TierFromValues,
};
use crate::tier_rolls::LineRolls;

/// The rows of a rare, magic or normal item: its enchantments, its runes, its implicit
/// modifiers, then its prefixes and suffixes.
pub(super) fn affix_rows<'a>(item: &'a Item, context: &LineContext<'_>) -> Vec<Row<'a>> {
    let line_varies = |line: &StatLine, _: &Stat<'_>| varies(line);
    let prefixes = affix_stats(item, Some(Affix::Prefix), context);
    let suffixes = affix_stats(item, Some(Affix::Suffix), context);
    let (prefix_fill, suffix_fill) = affix_fills(item, context);
    let mut rows = Vec::new();
    push_group(
        &mut rows,
        Group::Enchant,
        stats_of_kind(
            item,
            is_enchant,
            |key, line| added_stat(key, line, context),
            line_varies,
        ),
    );
    push_group(
        &mut rows,
        Group::Runes,
        stats_of_kind(
            item,
            is_rune,
            |key, line| added_stat(key, line, context),
            line_varies,
        ),
    );
    push_group(
        &mut rows,
        Group::Implicit,
        stats_of_kind(
            item,
            is_implicit,
            |key, line| implicit_stat(key, line, context),
            line_varies,
        ),
    );
    push_affixes(&mut rows, Group::Prefixes(prefix_fill), prefixes);
    push_affixes(&mut rows, Group::Suffixes(suffix_fill), suffixes);
    push_group(&mut rows, Group::Explicit, affix_stats(item, None, context));
    rows
}

/// Adds the title of the prefixes or of the suffixes, `group`, and their stats; without a
/// modifier, the title alone when its open places are a filter, which would show nowhere else
/// ("Prefixes 0 of 1 · 1 open" over the suffix of a magic ring).
fn push_affixes<'a>(rows: &mut Vec<Row<'a>>, group: Group, stats: Vec<Stat<'a>>) {
    if stats.is_empty() && OpenPlaces::of_group(group).is_some() {
        rows.push(Row::Group(group));
    } else {
        push_group(rows, group, stats);
    }
}

/// The fill of the prefixes of `item`, then of its suffixes: how many it has of the most it can
/// have, which a rune or an implicit can change (`+1 Suffix Modifier allowed`).
///
/// While a modifier has no affix known ([`takes_uncounted_place`]), the places open are a most:
/// each affix has at most the places it has left, and at most the places both have left less
/// one, these modifiers making one modifier at least (two prefixes and no suffix left, two
/// lines in doubt: one prefix open at most).
///
/// The places open are a filter of the search on an item that can still take a modifier
/// ([`open_places::are_searched_on`]).
fn affix_fills(item: &Item, context: &LineContext<'_>) -> (AffixFill, AffixFill) {
    let limits = context.line_stats.affix_limits(item);
    let filled = |affix| -> u32 {
        item.modifiers()
            .iter()
            .map(|modifier| affix_count(modifier, affix))
            .sum()
    };
    let (prefixes, suffixes) = (filled(Affix::Prefix), filled(Affix::Suffix));
    let prefixes_left = limits.prefixes.saturating_sub(prefixes);
    let suffixes_left = limits.suffixes.saturating_sub(suffixes);
    let is_room_shared = item.modifiers().iter().any(takes_uncounted_place);
    let left_for_one = (prefixes_left + suffixes_left).saturating_sub(1);
    let can_search_open = open_places::are_searched_on(item);
    let fill = |filled: u32, limit: u32, left: u32| AffixFill {
        filled,
        room: (!limits.counted_only).then_some(AffixRoom {
            max: limit,
            open_at_most: is_room_shared.then_some(left.min(left_for_one)),
        }),
        can_search_open,
    };
    (
        fill(prefixes, limits.prefixes, prefixes_left),
        fill(suffixes, limits.suffixes, suffixes_left),
    )
}

/// Whether `modifier` takes a place among the prefixes or the suffixes of its item that the
/// fill of neither counts ([`affix_count`]): explicit, its affix unknown (a line in doubt or
/// without tier found, a prefix or a suffix, a header that doesn't tell it), but a line that
/// adds up a prefix and a suffix, counted in both.
fn takes_uncounted_place(modifier: &Modifier) -> bool {
    modifier.kind == ModifierKind::Explicit(None)
        && !matches!(
            modifier.tier_from_values,
            Some(TierFromValues::Split { .. })
        )
}

/// The prefixes or suffixes of `affix` that `modifier` counts in the room of its item: one of
/// its affix, two for a line that adds up two modifiers of that affix, one for a line that adds
/// up a prefix and a suffix; none for a modifier whose affix is unknown.
fn affix_count(modifier: &Modifier, affix: Affix) -> u32 {
    match &modifier.tier_from_values {
        Some(TierFromValues::Split { whole, added, .. }) => {
            u32::from(whole.affix == affix) + u32::from(added.affix == affix)
        }
        // The affix its kind tells: none while it may be either affix, explicit without affix,
        // nor for a line without tier.
        Some(TierFromValues::EitherAffix { .. } | TierFromValues::NoTier(_)) | None => {
            u32::from(modifier.kind == ModifierKind::Explicit(Some(affix)))
        }
    }
}

/// The explicit modifiers of `affix` (`None`: a header that doesn't tell it), those with a
/// line that varies first and those not revealed yet last: each line with its bar over every
/// tier of its modifier, and its tier and the ranges of that tier under its last line; the
/// tier of each affix for a modifier copied from the in-game trade that can be either, and
/// the tier of each part under a line that adds up two modifiers.
fn affix_stats<'a>(
    item: &'a Item,
    affix: Option<Affix>,
    context: &LineContext<'_>,
) -> Vec<Stat<'a>> {
    sorted_modifiers(item, affix, context)
        .into_iter()
        .flat_map(|(index, modifier)| stats_of_modifier(index, modifier, context))
        .collect()
}

/// The explicit modifiers of `affix` with their indexes, those with a line that varies first
/// and those not revealed yet last.
fn sorted_modifiers<'a>(
    item: &'a Item,
    affix: Option<Affix>,
    context: &LineContext<'_>,
) -> Vec<(usize, &'a Modifier)> {
    let mut modifiers: Vec<(usize, &Modifier)> = item
        .modifiers()
        .iter()
        .enumerate()
        .filter(|(_, modifier)| modifier.kind == ModifierKind::Explicit(affix))
        .collect();
    let line_varies = |modifier: usize, (line, text): (usize, &StatLine)| {
        let key = StatKey { modifier, line };
        let counted = context.counted(key, text);
        affix_varies(&counted, rolls_over_tiers(key, context).as_ref())
    };
    modifiers.sort_by_key(|&(index, modifier)| {
        let fixed = !modifier
            .lines
            .iter()
            .enumerate()
            .any(|line| line_varies(index, line));
        (modifier.is_unrevealed, fixed)
    });
    modifiers
}

/// The stats of the lines of the prefix or suffix `index`, `modifier`: its tier under its last
/// line, or the tier of the hybrid under the last of its other lines for a line that adds up
/// two modifiers, whose origin goes under the tiers of that line; the tiers of each affix or
/// of each part in place of the roll of their line; one stat for a modifier not revealed yet.
fn stats_of_modifier<'a>(
    index: usize,
    modifier: &'a Modifier,
    context: &LineContext<'_>,
) -> Vec<Stat<'a>> {
    if modifier.is_unrevealed
        && let ModifierKind::Explicit(Some(affix)) = modifier.kind
    {
        return vec![unrevealed_stat(index, affix)];
    }
    let last = modifier.lines.len().saturating_sub(1);
    let origin = Origin::of_modifier(modifier, context.tier_rolls.currency(index));
    let (origin_line, tier_line) = match &modifier.tier_from_values {
        Some(TierFromValues::Split { line, .. }) => (
            *line,
            other_lines(modifier, *line)
                .next_back()
                .map(|(index, _)| index),
        ),
        Some(TierFromValues::EitherAffix { .. } | TierFromValues::NoTier(_)) | None => {
            (last, Some(last))
        }
    };
    modifier
        .lines
        .iter()
        .enumerate()
        .map(|(line_index, line)| {
            let key = StatKey {
                modifier: index,
                line: line_index,
            };
            let facts = ModifierFacts {
                starts_checked: context.affix_starts_checked(key, modifier),
                tier: (tier_line == Some(line_index))
                    .then(|| modifier_tier_row(index, modifier, context))
                    .flatten(),
                origin: origin.filter(|_| line_index == origin_line),
            };
            let origin = facts.origin;
            let mut stat = affix_stat(key, line, facts, context);
            if let Some(rows) = tier_rows_from_values(modifier, line_index) {
                stat.roll = Some(StatRoll::Tiers { rows, origin });
            }
            stat
        })
        .collect()
}

/// A modifier of `affix` not revealed yet, the modifier `index`: no line yet, so the key of its
/// first one, which no filter has.
fn unrevealed_stat<'a>(index: usize, affix: Affix) -> Stat<'a> {
    Stat {
        key: FilterKey::Stat(StatKey {
            modifier: index,
            line: 0,
        }),
        text: StatText::Unrevealed(affix),
        filtering: Filtering::None,
        roll: None,
    }
}

/// The tier under the line of the prefix or suffix `index`, `modifier`, that holds it: the tier
/// of the hybrid of a line that adds up two modifiers; why a line searched from its values has
/// no tier, but a crafted line no modifier holds; else its tier and the ranges of that tier, or
/// of a modifier of one tier only the ranges without its number, also when the copy writes no
/// tier; nothing when its value is fixed.
fn modifier_tier_row<'a>(
    index: usize,
    modifier: &'a Modifier,
    context: &LineContext<'_>,
) -> Option<TierRow<'a>> {
    match &modifier.tier_from_values {
        Some(TierFromValues::Split {
            line, whole, added, ..
        }) => return hybrid_tier_row(modifier, *line, whole, added),
        // The game data hold the crafts of the alloys only: under a crafted line no modifier
        // holds, its origin alone says why its tier isn't found.
        Some(TierFromValues::NoTier(NoTier::NoModifier))
            if modifier.origin == Some(ModifierOrigin::Crafted) =>
        {
            return None;
        }
        Some(TierFromValues::NoTier(why)) => return Some(TierRow::no_tier(*why)),
        // The tier of each affix is under its last line, in place of its roll.
        Some(TierFromValues::EitherAffix { .. }) | None => {}
    }
    let number = context.written_tier(index, modifier);
    let ranges = tier_ranges(modifier);
    let hides_number = context.tier_rolls.hides_number(index);
    (number.is_some() || (hides_number && !ranges.is_empty()))
        .then(|| TierRow::plain(ModifierTier { number, ranges }))
}

/// The tiers in place of the roll of the line `line_index` of `modifier`, when its values tell
/// several ([`TierFromValues`]): the tier of each affix under the last line of a modifier
/// copied from the in-game trade that can be either, the tier of each part under a line that
/// adds up two modifiers.
fn tier_rows_from_values(modifier: &Modifier, line_index: usize) -> Option<Vec<TierRow<'_>>> {
    match &modifier.tier_from_values {
        Some(TierFromValues::EitherAffix { prefix, suffix })
            if line_index + 1 == modifier.lines.len() =>
        {
            Some(vec![TierRow::affix(prefix), TierRow::affix(suffix)])
        }
        Some(TierFromValues::Split {
            line, whole, added, ..
        }) if line_index == *line => {
            let others: Vec<&str> = other_lines(modifier, *line)
                .map(|(_, other)| other.text.as_str())
                .collect();
            Some(split_tier_rows(whole, added, &others))
        }
        // The tiers go under one line of the modifier; one without tier says why in its own
        // tier row (`modifier_tier_row`).
        Some(
            TierFromValues::EitherAffix { .. }
            | TierFromValues::Split { .. }
            | TierFromValues::NoTier(_),
        )
        | None => None,
    }
}

/// What its modifier decides of a line of a prefix or suffix: whether it starts checked, and
/// what it shows after its bar, the tier of the modifier and the ranges of that tier, then its
/// origin, under the line that holds them.
struct ModifierFacts<'a> {
    starts_checked: bool,
    tier: Option<TierRow<'a>>,
    origin: Option<Origin>,
}

/// The line `key` of a prefix or suffix, `line`: a filter that stays within the rolls of every
/// tier of its modifier, its bar over them, checked at first and followed by what the `facts`
/// of its modifier say.
fn affix_stat<'a>(
    key: StatKey,
    line: &'a StatLine,
    facts: ModifierFacts<'a>,
    context: &LineContext<'_>,
) -> Stat<'a> {
    let ModifierFacts {
        starts_checked,
        tier,
        origin,
    } = facts;
    let counted = context.counted(key, line);
    let over = rolls_over_tiers(key, context);
    let bounds = over
        .as_ref()
        .and_then(|over| value_bounds(&counted, &over.ranges));
    let limit = affix_varies(&counted, over.as_ref())
        .then(|| context.limit_of_line(key, &counted, bounds))
        .flatten()
        .map(|limit| Limit {
            tiers: over
                .as_ref()
                .and_then(|over| over.tiers)
                .filter(|_| limit.rolls.is_some()),
            ..limit
        });
    let share = over
        .as_ref()
        .and_then(|over| varying_share(&magnitudes(&counted, &over.ranges)));
    Stat {
        key: FilterKey::Stat(key),
        text: StatText::line(&line.text),
        filtering: Filtering::Filter(StatFilter {
            checked: starts_checked,
            limit,
        }),
        roll: (share.is_some() || tier.is_some() || origin.is_some()).then_some(StatRoll::Affix {
            share,
            tier: tier.map(Box::new),
            origin,
        }),
    }
}

/// A line of an implicit modifier of a rare, magic or normal item: a filter, rolled in the
/// range its base gives it.
fn implicit_stat<'a>(key: StatKey, line: &'a StatLine, context: &LineContext<'_>) -> Stat<'a> {
    let counted = context.counted(key, line);
    let ranges = copied_ranges(&counted);
    Stat {
        key: FilterKey::Stat(key),
        text: StatText::line(&line.text),
        filtering: Filtering::Filter(StatFilter {
            checked: context.implicit_starts_checked(key),
            limit: varies(&counted)
                .then(|| context.limit_of_line(key, &counted, value_bounds(&counted, &ranges)))
                .flatten(),
        }),
        roll: bar(magnitudes(&counted, &ranges), None),
    }
}

/// The rolls over every tier of the line `key`, for the numbers its stat counts; none when
/// the modifier tables don't know them.
fn rolls_over_tiers(key: StatKey, context: &LineContext<'_>) -> Option<LineRolls> {
    let rolls = context.tier_rolls.get(key)?;
    let ranges = context.counted_numbers(key, &rolls.ranges);
    ranges.iter().any(Option::is_some).then_some(LineRolls {
        ranges,
        tiers: rolls.tiers,
    })
}

/// A line of a prefix or suffix varies over the tiers of its modifier when they are known (a
/// line fixed in its tier, `+3 to Level of all Projectile Skills` of tier 2, varies when the
/// other tiers roll other values), or else in its range.
fn affix_varies(counted: &StatLine, over: Option<&LineRolls>) -> bool {
    over.map_or_else(
        || varies(counted),
        |over| {
            over.ranges
                .iter()
                .flatten()
                .any(|range| range.max > range.min)
        },
    )
}

/// The ranges written under the last line of a prefix or suffix, those the copy writes, in their
/// order; none for a fixed value ([`Range::unless_fixed`]: `50(50)% reduced Amount Recovered`, or
/// the range the tables put on a line of the in-game trade, `+2 to Level of all Minion Skills`).
fn tier_ranges(modifier: &Modifier) -> Vec<Range> {
    Range::unless_fixed(
        modifier
            .lines
            .iter()
            .flat_map(|line| magnitudes(line, &copied_ranges(line))),
    )
}

#[cfg(test)]
mod tests;
