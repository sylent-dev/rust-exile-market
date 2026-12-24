//! The lookup of a copied modifier in the tables: the modifier with its lines that holds it
//! best, and the tier taken when several hold it (`find`, for a modifier of either copy);
//! then the tiers of a modifier as the advanced copy writes it (`modifier_tiers`,
//! `lacks_table`).

use super::copied::{Copied, CopiedTier, Fit};
use super::item_tables::{Held, ItemBase, ItemTables};
use super::split_lines::split_tiers;
use super::tables::{Table, TableAffix};
use super::{ModifierTiers, Tier};
use crate::game_data::lines::LineMatch;
use crate::item::{Affix, Lord, Modifier, ModifierKind, TierFromValues};

/// Every tier of `modifier`, a prefix or suffix of the item of `base`, its lines matched with
/// their stats in `matches` ([`crate::game_data::modifier_stats`]).
///
/// None for a modifier the tables don't hold: an implicit, a rune, an enchantment, a modifier
/// whose header doesn't tell its affix, a line without stat, a base without tags; or whose
/// ranges are in no tier, e.g. a line copied before a patch changed them.
///
/// For a line that adds up two modifiers ([`TierFromValues::Split`]), the tiers of the modifier of
/// every line ([`split_tiers`]), among those the item allows.
///
/// With the ranges of the advanced copy, only a tier with those ranges: the tier that holds the
/// copied values first, then the one that holds them give or take the rounding of the game, then
/// the one whose values left it (any value out of its tier, e.g. on a sanctified item). Without
/// them (a line without number has no range), only a tier that holds the values, within its
/// ranges first, then give or take the rounding of the game. When several tiers fit as well,
/// the one of the number the advanced copy wrote is taken, or, for a header written without
/// tier, one of a modifier whose tier the game doesn't write (the Genesis tree, an essence, an
/// alloy: the `+2 to Level of all Spell Skills` of an essence on a wand, not the ordinary T2);
/// then the best one; when several modifiers do, the first of the file, an ordinary one before
/// one of the Genesis tree, of an essence or of an alloy, before a desecrated one.
#[must_use]
pub fn modifier_tiers(
    base: ItemBase<'_>,
    modifier: &Modifier,
    matches: &[LineMatch<'_>],
) -> Option<ModifierTiers> {
    let tables = ItemTables::of_game(base)?;
    if let Some(TierFromValues::Split { line, whole, .. }) = &modifier.tier_from_values {
        return split_tiers(&tables, modifier, matches, (*line, whole));
    }
    let (affix, copied) = affix_and_copied(modifier, matches)?;
    find(&tables, affix, &copied, Tie::Best).map(|found| found.tiers)
}

/// What the tables are searched with for `modifier`: its affix, and its lines as copied; none
/// for a modifier that isn't a prefix or suffix, or a line without its stat.
fn affix_and_copied<'a>(
    modifier: &'a Modifier,
    matches: &'a [LineMatch<'_>],
) -> Option<(TableAffix, Copied<'a>)> {
    let affix = match modifier.kind {
        ModifierKind::Explicit(Some(Affix::Prefix)) => TableAffix::Prefix,
        ModifierKind::Explicit(Some(Affix::Suffix)) => TableAffix::Suffix,
        ModifierKind::Explicit(None)
        | ModifierKind::Implicit
        | ModifierKind::Enchant
        | ModifierKind::Rune
        | ModifierKind::Corruption => return None,
    };
    Some((affix, Copied::of(modifier, matches)?))
}

/// Whether the tables should hold `modifier`, of the item of `base`, and don't: a prefix or
/// suffix the advanced copy writes with its tier, on a base the data know, each of its lines
/// with its stat, and no table with these ranges, whatever the level of the item, which isn't
/// read: the copy wrote the tier. The advanced copy tells the truth: either the data are
/// behind the game, after a patch, or the item kept the ranges of an older patch (in Standard),
/// which this can't tell apart; worth a line in the log ([`modifier_tiers`] gives nothing).
#[must_use]
pub fn lacks_table(base: ItemBase<'_>, modifier: &Modifier, matches: &[LineMatch<'_>]) -> bool {
    if modifier.tier.is_none() || modifier.tier_from_values.is_some() {
        return false;
    }
    let Some(tables) = ItemTables::of_game(base) else {
        return false;
    };
    affix_and_copied(modifier, matches)
        .is_some_and(|(affix, copied)| find(&tables, affix, &copied, Tie::Best).is_none())
}

/// Which tier is taken when the copied values are in several tiers of a modifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tie {
    /// The best, whatever the level of the item: the advanced copy wrote the ranges of the
    /// tier, which tell it.
    Best,
    /// Without the ranges of the copy, the worst tier that could have rolled the values,
    /// among those the level of the item lets it roll ([`ItemTables::level_allows`]).
    Worst,
    /// The worst as well, whatever the level of the item: for a modifier that may exceed it
    /// and that no tier of its level holds
    /// ([`may_exceed_level`](super::item_tables::may_exceed_level)).
    WorstOfAnyLevel,
}

/// What [`find`] found for a copied modifier.
pub(super) struct FoundModifier<'a> {
    /// The tiers of the modifier that holds it best.
    pub(super) tiers: ModifierTiers,
    /// The type of the modifiers that hold it, in a tier that could be its own; none when
    /// modifiers of two types do (a desecrated line a lord's modifier and an ordinary one both
    /// hold): nothing then tells the type of the one that rolled.
    pub(super) modifier_type: Option<&'a str>,
}

/// The tiers of `copied` among `tables`, on the base of the item: those of the modifier of
/// `affix` that holds it best, the tier taken on a `tie`, with the type of the modifiers that
/// hold it ([`FoundModifier::modifier_type`]). Of two tiers that hold it as well,
/// the one of the number the advanced copy wrote, maybe of another modifier: a modifier of one
/// tier only, a lord's, can't hide a T3 of an ordinary one with the same lines and ranges;
/// when the copy wrote the header without tier, one whose tier the game doesn't write: the `+2
/// to Level of all Spell Skills` of an essence on a wand isn't the ordinary T2 of the same
/// value.
pub(super) fn find<'a>(
    tables: &ItemTables<'a>,
    affix: TableAffix,
    copied: &Copied<'_>,
    tie: Tie,
) -> Option<FoundModifier<'a>> {
    let values = copied.values();
    let mut best: Option<(TierRank, ModifierTiers)> = None;
    let mut modifier_type: Option<&str> = None;
    let mut is_of_one_type = true;
    for held in tables.holding_as(copied, affix) {
        let Some((rank, found)) = taken_tier(tables, &held, (copied, &values), tie) else {
            continue;
        };
        let table = held.table;
        is_of_one_type &= modifier_type.is_none_or(|earlier| earlier == table.modifier_type);
        modifier_type = Some(&table.modifier_type);
        if best.as_ref().is_none_or(|(best_rank, _)| rank < *best_rank) {
            best = Some((rank, held.into_tiers(found, copied)));
        } else if let Some((best_rank, best_tiers)) = &mut best
            && rank == *best_rank
        {
            forget_tied_names(best_tiers, table);
        }
    }
    best.map(|(_, tiers)| FoundModifier {
        tiers,
        modifier_type: modifier_type.filter(|_| is_of_one_type),
    })
}

/// The tier taken among those of the modifier `held`, the one that holds `copied` and its
/// `values` ([`Copied::values`]) best, as its rank and its index among the tiers of the
/// modifier; none when no tier holds them. Of two tiers of one rank, the one `tie` takes; with
/// [`Tie::Worst`], only a tier the level of the item lets it roll is looked at.
///
/// Run for each modifier at each lookup, and left to the compiler to inline, as
/// [`TierRank::of`] and [`forget_tied_names`]: the draw of `random_items.rs` takes 13.81 s,
/// for 13.72 s while `find` held the code of the three; 13.90 s with `#[inline]` on the
/// three, and 13.89 s with `#[inline(always)]` on this one alone (the medians of six runs,
/// the binaries of each run in turn, 2026-12-05). Since the copied values are read once for a
/// lookup, in place of once for each modifier held, and a third tie looks at every tier, the
/// draw of seventeen bases takes 15.89 s, for 16.27 s before both (the medians of five runs,
/// 2026-12-24).
fn taken_tier(
    tables: &ItemTables<'_>,
    held: &Held<'_>,
    (copied, values): (&Copied<'_>, &[f64]),
    tie: Tie,
) -> Option<(TierRank, usize)> {
    let tiers = held.tiers.iter().enumerate();
    tiers
        .filter(|(_, tier)| match tie {
            Tie::Best | Tie::WorstOfAnyLevel => true,
            Tie::Worst => tables.level_allows(tier),
        })
        .filter_map(|(index, tier)| Some((TierRank::of((copied, values), held, tier)?, index)))
        .min_by(|&(rank, index), &(other_rank, other_index)| {
            let by_tie = match tie {
                Tie::Best => index.cmp(&other_index),
                Tie::Worst | Tie::WorstOfAnyLevel => other_index.cmp(&index),
            };
            rank.cmp(&other_rank).then(by_tie)
        })
}

/// The place of a tier among those that hold a copied modifier, the first one taken: by how
/// well it holds the values ([`Fit`]), then by whether it is the tier the header of the copy
/// tells. Its fields are in the order they are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct TierRank {
    /// How well the tier holds the copied values.
    fit: Fit,
    /// Whether the tier isn't the one the header of the copy tells ([`CopiedTier`]): of two
    /// tiers that hold the values as well, the one that is comes first.
    differs_from_copied_tier: bool,
}

impl TierRank {
    /// The rank of `tier`, a tier of the modifier `held`, for `copied` and its `values`
    /// ([`Copied::values`]); none when it doesn't hold them ([`Copied::fit`]).
    fn of((copied, values): (&Copied<'_>, &[f64]), held: &Held<'_>, tier: &Tier) -> Option<Self> {
        Some(Self {
            fit: copied.fit(values, tier)?,
            differs_from_copied_tier: match copied.tier {
                CopiedTier::Written(number) => tier.number != number,
                CopiedTier::Unwritten => !held.table.tier_unwritten(),
                CopiedTier::Unknown => false,
            },
        })
    }
}

/// Forgets the names of `best`, the tiers of the modifier found, that `table` doesn't share:
/// the modifier of `table` holds the copied one as well, and nothing tells which of both
/// rolled.
fn forget_tied_names(best: &mut ModifierTiers, table: &Table) {
    // The modifiers of two lords: neither is named (the flask charges of Kurgal, `10–15`,
    // and of Ulaman, `10–18`, on the belts). An ordinary table comes before them, so a lord
    // never takes its place; the desecrated tables of the Genesis tree come after them, but
    // share no line and base with a lord's in a range of both (the exposure of the rings,
    // `10–15` of Kurgal, `25–35` of the tree).
    if best.lord != table.lord.map(Lord::from) {
        best.lord = None;
    }
    // A modifier of a currency and another one: the currency isn't named. An ordinary table
    // comes first, so a tie with a tier written keeps none (the `+5 to Level of all Spell
    // Skills` of a staff written T1, the essence's as well).
    if best.currency != table.currency() {
        best.currency = None;
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod game_tests;
