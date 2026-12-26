//! The stats of the item, unfolded under the item block: for a rare, magic or normal item,
//! first the filters of the item itself ([`properties::item_filters`]), of the defences of an
//! armour piece ([`properties::defence_group`]) and of the DPS of a weapon, then of its pseudo
//! totals for a rare or magic one, then its modifiers in the color of the game, grouped, the
//! stats that vary first. A unique, or an implicit modifier of a rare, shows
//! a bar of where its value falls in its range; a line of a prefix or a suffix, a bar over
//! every tier of its modifier on the base of the item, from the modifier tables, and its range
//! field stays within them; under the last line of its modifier, its tier and the range of that
//! tier.
//!
//! A waystone has the filters of its tier and of its properties in a group of their own, and no
//! filter of its base: its tier checked, from that tier to that tier, a bar of the tier under
//! it, and the tier, in its color; the item rarity and the drop chance checked, its modifiers
//! unchecked: a buyer pays for its bonuses, not for its monsters.
//!
//! A stat that is a filter of the search starts with its checkbox and keeps the column of its
//! range field on the right, also when it has no limit; a stat of a unique that never varies
//! isn't a filter and starts at the left edge; a line the trade site can't search shows the
//! "not allowed" sign in place of its checkbox. A line better lower is searched with a
//! maximum, any other with a minimum.
//!
//! The DPS of a weapon, the defences of an armour piece and the pseudo totals start checked:
//! the physical DPS, the elemental one when it is at least the physical one or in its place;
//! the armour, the evasion and the energy shield, never the block nor the Runic Ward. On a rare
//! or magic item, those any item of its base reaches start unchecked, since they compare
//! nothing ([`LineStats::pseudo_compares`], [`LineStats::property_compares`]): its implicits at
//! their best roll, with a catalyst on a ring, an amulet or a jewel, its runes and its
//! enchantments, its damage and its defences at the usual quality. A line that a DPS, a
//! defence or a total checked at first counts starts unchecked (the damage and the attack
//! speed of a weapon, what adds to a defence of an armour piece or increases it, a line a total
//! adds up). Every modifier of a rare starts unchecked, like Exiled Exchange 2: its value lies
//! in the few modifiers the buyer needs, which the application can't tell, and several checked
//! at once leave few offers; but, when the player sets it so, the lines of its prefixes and
//! suffixes whose tier is among the best ([`CheckedTiers`]).
//!
//! A desecrated modifier not revealed yet is a line of its group without filter, on a band of
//! the desecrated green; its item gets a filter of its number of unrevealed modifiers, and
//! its other stats start unchecked, with a note under them. A line of a Time-Lost jewel is
//! written without the words of its radius, a tag of the passive skills they name after its
//! range.
//!
//! The rows are decided apart from the drawing ([`rows`]), and tested, one file per rule: the
//! `model` of a row; the filters of the `properties` of the item; what the stats of its
//! modifier lines share (`modifier_stats`), the rows of a unique (`uniques`) or of a rare, magic
//! or normal item (`affixes`); the tiers under a line that adds up two modifiers
//! (`split_lines`); a stat on several lines in one row (`joined_lines`); the arithmetic of the
//! `rolls`; the filter of the `open_places` of its prefixes and suffixes, in the title of their
//! group. The `view` draws them.

use affixes::affix_rows;
use joined_lines::join_stat_lines;
use model::{Filtering, Group, Row, Stat};
use modifier_stats::{LineContext, LinesStart};
use open_places::OpenPlaces;
use properties::{
    defence_group, dps_filters, gem_filters, item_filters, pseudo_filter, waystone_filters,
};
use uniques::unique_rows;

use crate::filters::{Filter, FilterKey, Filters, Property};
use crate::format;
use crate::item::{Item, ItemState, ModifierKind, NoTier, Rarity, TierFromValues};
use crate::roll_difference::CopiedLines;
use crate::settings::{CheckedTiers, FilterSettings, PseudoTotals};
use crate::tier_rolls::TierRolls;
use crate::trade::stat_filters::{LineStat, LineStats};

mod affixes;
#[cfg(test)]
mod fixtures;
mod joined_lines;
mod model;
mod modifier_stats;
mod open_places;
mod properties;
mod rolls;
mod split_lines;
mod uniques;
mod view;

/// The number of stats of `item`, for the pill that unfolds them.
#[must_use]
pub fn count(item: &Item) -> u32 {
    count_of(item.modifiers())
}

/// What the application knows of the modifier lines of an item: its `copied_lines` tell which
/// are better lower, its `line_stats` which the trade site can search, and its `tier_rolls` the
/// rolls of every tier of a prefix or suffix.
#[derive(Clone, Copy)]
pub struct LineFacts<'r> {
    pub copied_lines: &'r CopiedLines,
    pub line_stats: &'r LineStats,
    pub tier_rolls: &'r TierRolls,
}

/// The stats and filters of an item, decided once for a frame: the item block draws them, and
/// its search reads them.
pub struct Stats<'a> {
    item: &'a Item,
    /// The base type its search looks for, a filter.
    base_type: Option<&'a str>,
    rows: Vec<Row<'a>>,
}

impl<'a> Stats<'a> {
    /// The stats of `item`, of whose lines the application knows the `facts`; `base_type` is
    /// the base type its search looks for, a filter; its filters shaped by the `settings`.
    #[must_use]
    pub fn new(
        item: &'a Item,
        facts: LineFacts<'_>,
        base_type: Option<&'a str>,
        settings: FilterSettings,
    ) -> Self {
        Self {
            item,
            base_type,
            rows: rows(item, facts, base_type, settings),
        }
    }

    /// The item of these stats.
    #[must_use]
    pub fn item(&self) -> &'a Item {
        self.item
    }

    /// The base type its search looks for, a filter.
    #[must_use]
    pub fn base_type(&self) -> Option<&'a str> {
        self.base_type
    }

    /// Nothing to unfold: no stat, no filter.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The number of filters checked for the search, beside the pill of the stats, with the
    /// state tags of the item lit.
    #[must_use]
    pub fn active_filters(&self, filters: &Filters) -> u32 {
        let lit: Vec<_> = filters.lit_states_of(self.item).collect();
        count_of(&self.checked(filters)).saturating_add(count_of(&lit))
    }

    /// The filters of the search, checked or not, as the player set them or else by default:
    /// those of the stats, and of the open places in the title of the prefixes and suffixes.
    #[must_use]
    pub fn filters(&self, filters: &Filters) -> Vec<(FilterKey, Filter)> {
        self.rows
            .iter()
            .filter_map(|row| match row {
                Row::Stat(Stat { key, filtering, .. }) => filtering
                    .filter()
                    .map(|filter| (*key, filters.get(*key, || filter.default_choice()))),
                Row::Group(group) => {
                    OpenPlaces::of_group(*group).map(|open| (open.key(), open.choice(filters)))
                }
                Row::UnrevealedNote
                | Row::TradeCopyNote
                | Row::UncertainTierNote
                | Row::SanctifiedNote
                | Row::UniqueRollsNote => None,
            })
            .collect()
    }

    /// The filters checked for the search, as the player set them or else by default.
    #[must_use]
    pub fn checked(&self, filters: &Filters) -> Vec<(FilterKey, Filter)> {
        let mut checked = self.filters(filters);
        checked.retain(|(_, filter)| filter.checked);
        checked
    }

    /// A stat of the item is checked, which [`Self::uncheck_stats`] would uncheck: never on a
    /// skill gem, nor on a normal item without a line, a DPS nor a defence, which have none.
    #[must_use]
    pub fn has_checked_stats(&self, filters: &Filters) -> bool {
        !self.checked_stats(filters).is_empty()
    }

    /// Unchecks every stat of the item in `filters`, its numbers kept: its modifiers, its
    /// totals, its DPS, its defences, the properties of a waystone, its open prefixes and
    /// suffixes. What the item is stays as it was ([`FilterKey::tells_what_the_item_is`]), its
    /// state tags too.
    pub fn uncheck_stats(&self, filters: &mut Filters) {
        for (key, filter) in self.checked_stats(filters) {
            filters.uncheck(key, filter);
        }
    }

    /// The stats of the item checked for the search, what it is left apart.
    fn checked_stats(&self, filters: &Filters) -> Vec<(FilterKey, Filter)> {
        let mut stats = self.checked(filters);
        stats.retain(|(key, _)| !key.tells_what_the_item_is());
        stats
    }

    /// A filter shown isn't how the item started, its checkbox or a number, or a state tag of
    /// the item is lit: [`Filters::reset`] would bring it back.
    #[must_use]
    pub fn differs_from_start(&self, filters: &Filters) -> bool {
        // The same rows give both lists, in the same order.
        let start = self.filters(&Filters::default());
        filters.lit_states_of(self.item).next().is_some()
            || self
                .filters(filters)
                .iter()
                .zip(&start)
                .any(|((_, filter), (_, start))| !filter.is_set_like(start))
    }
}

/// The length of `list` as a count, `u32::MAX` past it.
fn count_of<T>(list: &[T]) -> u32 {
    u32::try_from(list.len()).unwrap_or(u32::MAX)
}

/// The value of `property` in its filter: a percentage of a waystone with its sign, as the
/// game writes it (`+11`), a zero without.
pub(super) fn property_value(property: Property, value: f64) -> String {
    match property {
        Property::Waystone(waystone) if waystone.is_percent() && value > 0.0 => {
            format!("+{}", format::number(value))
        }
        Property::Waystone(_)
        | Property::WaystoneTier
        | Property::ItemLevel
        | Property::Sockets
        | Property::Quality
        | Property::RequiredLevel
        | Property::PhysicalDps
        | Property::ElementalDps
        | Property::Defence(_)
        | Property::GemLevel
        | Property::GemSockets => format::number(value),
    }
}

/// The rows of the stats of `item`, of whose lines the application knows the `facts`;
/// `base_type` is the base type its search looks for, a filter. The `settings` shape the filters
/// it starts with ([`FilterSettings`]); its pseudo totals hidden by them, no pseudo total counts
/// its lines.
fn rows<'a>(
    item: &'a Item,
    facts: LineFacts<'_>,
    base_type: Option<&'a str>,
    settings: FilterSettings,
) -> Vec<Row<'a>> {
    let LineFacts {
        copied_lines,
        line_stats,
        tier_rolls,
    } = facts;
    let mut rows = Vec::new();
    // The groups of the sums of the item, which count lines of its modifiers.
    let mut sums = Vec::new();
    if item.rarity().has_item_filters() {
        push_group(&mut rows, Group::Item, item_filters(item, base_type));
        push_group(
            &mut rows,
            Group::Waystone,
            waystone_filters(item, base_type, settings.start),
        );
        sums.push(defence_group(item, line_stats, settings.start));
        sums.push((Group::Weapon, dps_filters(item, line_stats, settings.start)));
    } else {
        push_group(&mut rows, Group::Gem, gem_filters(item));
    }
    if settings.pseudo_totals == PseudoTotals::Shown
        && matches!(item.rarity(), Rarity::Magic | Rarity::Rare)
    {
        let pseudo = line_stats
            .pseudo_totals()
            .iter()
            .map(|total| pseudo_filter(total, line_stats, settings.start))
            .collect();
        sums.push((Group::Pseudo, pseudo));
    }
    // An unrevealed modifier can change the item: its other stats start unchecked.
    if item.has_unrevealed_modifiers() {
        for (_, filters) in &mut sums {
            uncheck(filters);
        }
    }
    let context = LineContext {
        copied_lines,
        line_stats,
        tier_rolls,
        checked_totals: checked_keys(sums.iter().flat_map(|(_, filters)| filters)),
        lines_start: lines_start(item, settings.checked_tiers),
        start: settings.start,
    };
    for (group, filters) in sums {
        push_group(&mut rows, group, filters);
    }
    if item.rarity() == Rarity::Unique {
        rows.extend(unique_rows(item, &context));
    } else {
        rows.extend(affix_rows(item, &context));
    }
    remove_unsearchable_filters(&mut rows, line_stats);
    let mut rows = join_stat_lines(item, line_stats, rows);
    rows.extend(notes(item));
    rows
}

/// How the modifier lines of `item` start, the tiers of a rare the setting checks being
/// `checked_tiers`: the lines of an item with an unrevealed modifier and of a waystone
/// unchecked, whatever its rarity; those of a rare by their tier; the others checked.
fn lines_start(item: &Item, checked_tiers: CheckedTiers) -> LinesStart {
    if item.has_unrevealed_modifiers() || item.is_waystone() {
        return LinesStart::Unchecked;
    }
    match item.rarity() {
        Rarity::Rare => LinesStart::ByTier(checked_tiers),
        Rarity::Normal | Rarity::Magic | Rarity::Unique | Rarity::Currency | Rarity::Gem => {
            LinesStart::Checked
        }
    }
}

/// Unchecks the filters of the `stats`.
fn uncheck(stats: &mut [Stat<'_>]) {
    for stat in stats {
        if let Filtering::Filter(filter) = &mut stat.filtering {
            filter.checked = false;
        }
    }
}

/// The keys of the `stats` checked at first.
fn checked_keys<'s>(stats: impl Iterator<Item = &'s Stat<'s>>) -> Vec<FilterKey> {
    stats
        .filter(|stat| stat.filtering.filter().is_some_and(|filter| filter.checked))
        .map(|stat| stat.key)
        .collect()
}

/// Takes the filter away from each stat of the `rows` that the trade site can't search as its
/// line ([`remove_unsearchable_filter`]).
fn remove_unsearchable_filters(rows: &mut [Row<'_>], line_stats: &LineStats) {
    for row in rows {
        if let Row::Stat(stat) = row
            && let FilterKey::Stat(key) = stat.key
        {
            remove_unsearchable_filter(stat, line_stats.get(key));
        }
    }
}

/// The notes under the stats of `item`: its modifiers not revealed yet; the tiers of its
/// values ([`value_tier_notes`]); its ranges from the prices, once one comes: none before
/// they arrive.
fn notes(item: &Item) -> Vec<Row<'static>> {
    let unrevealed = item
        .has_unrevealed_modifiers()
        .then_some(Row::UnrevealedNote);
    let unique_rolls =
        (item.has_rolls_from_prices() && has_range(item)).then_some(Row::UniqueRollsNote);
    unrevealed
        .into_iter()
        .chain(value_tier_notes(item))
        .chain(unique_rolls)
        .collect()
}

/// The notes of an item copied from the in-game trade whose tiers are found from its values,
/// none for another item: sanctified, why none is found, its values being able to leave their
/// tier; otherwise that they are found so, once one is ([`has_tier_found`]) or a line is in
/// doubt, which adds when a tier is uncertain.
fn value_tier_notes(item: &Item) -> Vec<Row<'static>> {
    if !item.has_tiers_from_values() {
        return Vec::new();
    }
    if item.has_state(ItemState::Sanctified) {
        return vec![Row::SanctifiedNote];
    }
    let in_doubt = has_line_in_doubt(item);
    let trade_copy = (has_tier_found(item) || in_doubt).then_some(Row::TradeCopyNote);
    let uncertain_tier = in_doubt.then_some(Row::UncertainTierNote);
    trade_copy.into_iter().chain(uncertain_tier).collect()
}

/// A line of `item`, searched from its values, is left without tier in doubt: modifiers hold
/// it, and nothing tells which rolled.
fn has_line_in_doubt(item: &Item) -> bool {
    item.modifiers()
        .iter()
        .any(|modifier| modifier.tier_from_values == Some(TierFromValues::NoTier(NoTier::InDoubt)))
}

/// A tier is found on `item`, also for a line that can be a prefix or a suffix, or that adds up
/// two modifiers, or one of the Genesis tree, read with the ranges of its tier but without its
/// number, which the game doesn't write: none before the names of the trade site tell the base
/// of a magic item, nor on a base the game data doesn't know, nor on a sanctified item, whose
/// values find no tier.
fn has_tier_found(item: &Item) -> bool {
    item.modifiers().iter().any(|modifier| {
        let ranged = modifier
            .lines
            .iter()
            .flat_map(|line| &line.rolls)
            .any(|roll| roll.range.is_some());
        let read = matches!(modifier.kind, ModifierKind::Explicit(Some(_)))
            && (modifier.tier.is_some() || ranged);
        match &modifier.tier_from_values {
            Some(TierFromValues::EitherAffix { .. } | TierFromValues::Split { .. }) => true,
            Some(TierFromValues::NoTier(_)) | None => read,
        }
    })
}

/// A value of an implicit or explicit modifier of `item` has a range.
fn has_range(item: &Item) -> bool {
    item.modifiers()
        .iter()
        .filter(|modifier| {
            matches!(
                modifier.kind,
                ModifierKind::Implicit | ModifierKind::Explicit(_)
            )
        })
        .flat_map(|modifier| &modifier.lines)
        .flat_map(|line| &line.rolls)
        .any(|roll| roll.range.is_some())
}

/// Takes the filter away from `stat` when the trade site can't search it as its `line`:
/// a line it can't search shows the "not allowed" sign instead, and another line of a stat
/// written on several lines is searched by its first line with a number of the stat.
fn remove_unsearchable_filter(stat: &mut Stat<'_>, line: Option<&LineStat>) {
    match line {
        Some(LineStat::Searched(_)) => {}
        Some(LineStat::Continued) => stat.filtering = Filtering::None,
        Some(LineStat::Unsearchable) | None => {
            stat.filtering = match stat.filtering {
                Filtering::Filter(_) | Filtering::Unsearchable => Filtering::Unsearchable,
                Filtering::None => Filtering::None,
            };
        }
    }
}

/// Adds the title of `group` and its stats, when it has some.
fn push_group<'a>(rows: &mut Vec<Row<'a>>, group: Group, stats: Vec<Stat<'a>>) {
    if !stats.is_empty() {
        rows.push(Row::Group(group));
        rows.extend(stats.into_iter().map(Row::Stat));
    }
}

#[cfg(test)]
mod tests;
