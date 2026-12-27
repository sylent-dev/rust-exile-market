//! The stat of each modifier line of the copied item on the trade site, read once when it is
//! copied: its ids, and how the value of its range field is written there; then the filters
//! of a search, from the filters the player checked, and the pseudo totals of the item.
//!
//! The value of a range field is the average of the numbers of its line the stat counts, its
//! `#` ([`LineStats::numbers`]), not those its string writes (the 3 of `#% chance to gain
//! Onslaught for 3 seconds`); the trade site reads the average of the numbers of the stat,
//! with the sign of the stat: a `reduced` line of an `increased` stat, or an inverted stat
//! (`#% less Damage`), has the other sign there, its minimum and its maximum swapped.
//!
//! Each filter of a search also tells what it rules out of the offers ([`RulesOut`]), by its
//! kind ([`LineStats::line_rules_out`], [`LineStats::pseudo_rules_out`] and
//! [`LineStats::property_rules_out`]): it compares the item only when it rules out items of its
//! base, those that have nothing but what the base gives, read once with the lines: its
//! implicits at their best roll, its runes and its enchantments ([`Line::reach`]), and the
//! damage of its base ([`base_reach::base_dps`]) and its defences
//! ([`base_reach::base_defences`]). A rare or magic item is estimated only from a search with
//! such a filter, and a pseudo total, a DPS or a defence the base reaches starts unchecked.

mod base_reach;
mod summed_lines;

use base_reach::{
    DefenceStats, ELEMENTAL_DPS, ImplicitRolls, PHYSICAL_DPS, base_defences, base_dps, line_reach,
};
use summed_lines::{AskedLine, checked_filters, is_added_up};

use super::pseudo::{self, CountedLine, Pseudo, PseudoTotal};
use super::query::{PropertyFilter, RulesOut, SearchFilters, StatFilter};
use crate::filters::{Filter, FilterKey, Property, StatKey};
use crate::game_data::{self, AffixLimits, LineMatch, TradeStats};
use crate::item::{Affix, BaseDps, Defence, Item, Modifier, ModifierKind, Rarity, StatLine};

/// The stats of the trade site of the lines that add prefixes or suffixes to those an item
/// can have, or take some away: `+1 Suffix Modifier allowed` of a rune, `-1 Prefix Modifier
/// allowed` of an implicit (`local_maximum_prefixes_allowed_+` and
/// `local_maximum_suffixes_allowed_+` in the game data). By their trade stat, which a line
/// found by the templates of the trade site has too, not by their game id.
const AFFIXES_ALLOWED: [(&str, Affix); 2] = [
    ("stat_3182714256", Affix::Prefix),
    ("stat_718638445", Affix::Suffix),
];

/// How a line is searched on the trade site.
#[derive(Debug, Clone, PartialEq)]
pub enum LineStat {
    Searched(TradeStat),
    /// Another line of a stat written on several lines: the first line with a number of the
    /// stat searches it, or else the first line ([`LineStats::searched_line`]).
    Continued,
    /// A line without trade id in its group, or none the trade site lists: a modifier a
    /// patch added, which the game data don't know yet, or reworded or took out, or a line
    /// the parser read wrong.
    Unsearchable,
}

/// The stat of a line on the trade site.
#[derive(Debug, Clone, PartialEq)]
pub struct TradeStat {
    /// Its id, with the option of an option stat (`explicit.stat_448592698|98`); or a local
    /// and a global one written the same (`# to Accuracy Rating`).
    ids: Vec<String>,
    /// None for a line without number: its stat alone is searched.
    value: Option<TradeValue>,
}

/// The line of a modifier that holds the filter of its stat, and the indexes of its numbers
/// the stat counts.
#[derive(Debug, Clone, Copy)]
struct SearchedLine<'a> {
    line: &'a StatLine,
    numbers: &'a [usize],
}

/// The value of a line on the trade site, from the value of its range field.
#[derive(Debug, Clone, Copy, PartialEq)]
struct TradeValue {
    /// The value of the range field when copied.
    copied: f64,
    /// The value of the copied line on the trade site.
    trade: f64,
    /// How much the value on the trade site changes with the value of the field: -1 for a
    /// `reduced` line of an `increased` stat; a share when the stat has numbers on other lines
    /// too (`Take #% more Damage from Hits` / `Take #% more Damage over time`).
    slope: f64,
}

impl TradeValue {
    /// The value on the trade site of `field`, a value of the range field.
    fn of(self, field: f64) -> f64 {
        self.trade + self.slope * (field - self.copied)
    }
}

impl TradeStat {
    /// The stat `found` of `searched`; none when the trade site can't search it in the group
    /// of its line (no id there, or none it lists: `StatMatch::searched_ids`), or for an option
    /// stat whose option isn't known.
    fn new(found: &game_data::StatMatch, searched: SearchedLine<'_>) -> Option<Self> {
        let ids: Vec<String> = if found.stat.option {
            let option = found.matcher_value?;
            found
                .searched_ids()
                .map(|id| format!("{id}|{option}"))
                .collect()
        } else {
            found.searched_ids().map(str::to_owned).collect()
        };
        if ids.is_empty() {
            return None;
        }
        Some(Self {
            ids,
            value: trade_value(found, searched),
        })
    }

    /// The filter of the search with the limits of `filter`, the minimum never above the
    /// maximum.
    fn filter(&self, filter: &Filter, rules_out: RulesOut) -> StatFilter {
        let (minimum, maximum) = match (self.value, filter.limits()) {
            (Some(value), (minimum, maximum)) => {
                let minimum = minimum.map(|field| written(value.of(field)));
                let maximum = maximum.map(|field| written(value.of(field)));
                if value.slope < 0.0 {
                    (maximum, minimum)
                } else {
                    (minimum, maximum)
                }
            }
            (None, _) => (None, None),
        };
        StatFilter {
            ids: self.ids.clone(),
            minimum,
            maximum,
            rules_out,
        }
    }
}

/// The value of `searched` on the trade site, given its stat `found`; none for a line or a
/// stat without number.
fn trade_value(found: &game_data::StatMatch, searched: SearchedLine<'_>) -> Option<TradeValue> {
    let SearchedLine { line, numbers } = searched;
    let rolls: Vec<f64> = numbers
        .iter()
        .filter_map(|&number| Some(line.rolls.get(number)?.value))
        .collect();
    let values = found.values.len();
    if rolls.is_empty() || values == 0 {
        return None;
    }
    let sign = |minus: bool| if minus { -1.0 } else { 1.0 };
    let inverted = sign(found.stat.inverted);
    // The values of the stat, written as the line writes them.
    let written_sign = sign(found.negate);
    #[expect(clippy::cast_precision_loss, reason = "a few numbers in a line")]
    let (numbers, values) = (rolls.len() as f64, values as f64);
    Some(TradeValue {
        copied: rolls.iter().sum::<f64>() / numbers,
        trade: inverted * found.values.iter().sum::<f64>() / values,
        // The field moves the numbers of the stat on its line by as much.
        slope: inverted * written_sign * numbers / values,
    })
}

/// What a filter that may compare the item rules out of the offers: items of its base when it
/// `compares`, else items of the league only.
fn of_the_base_if(compares: bool) -> RulesOut {
    if compares {
        RulesOut::OfTheBase
    } else {
        RulesOut::OfTheLeague
    }
}

/// The most prefixes or suffixes the lines of an item add or take away: far more than on the items
/// copied so far (one), so that a forged number brings a few open places, each with its tag, not
/// two billion (security audit of 2026-12-27).
const MOST_AFFIXES_ALLOWED: f64 = 10.0;

/// A number of affixes added up from the values of lines, rounded, [`MOST_AFFIXES_ALLOWED`] at
/// most either way.
fn affixes(total: f64) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "bounded to a few affixes just before"
    )]
    let affixes = total
        .round()
        .clamp(-MOST_AFFIXES_ALLOWED, MOST_AFFIXES_ALLOWED) as i32;
    affixes
}

/// A limit as the search writes it, without the noise of the calculation (`37.500000001`).
fn written(value: f64) -> f64 {
    (value * 1e6).round() / 1e6
}

/// A modifier line of the copied item.
#[derive(Debug)]
struct Line {
    key: StatKey,
    /// The line of its modifier that searches its stat, which every line of the stat shares,
    /// also for a stat the trade site can't search; a line whose stat is unknown is its own:
    /// `game_data::modifier_stats` gives an unknown stat one line only.
    searched: usize,
    stat: LineStat,
    /// The indexes of its numbers its stat counts; none when its stat isn't known.
    numbers: Option<Vec<usize>>,
    /// The ids in the files of the game of the stats its stat may be (`base_maximum_life`;
    /// two for a stat local on some items and global on others), none when it isn't known.
    game_ids: Vec<String>,
    source: Source,
    /// What the line gives on the trade site to any item of the base, which a filter must go
    /// beyond to compare the item: nothing for a line of a modifier; for an implicit, its best
    /// roll, raised by a catalyst on a ring, an amulet or a jewel, infinite when unknown (a
    /// copy from the in-game trade); for a rune or an enchantment, its value.
    reach: f64,
}

impl Line {
    /// Its stat on the trade site, on the line that searches it.
    fn trade_stat(&self) -> Option<&TradeStat> {
        match &self.stat {
            LineStat::Searched(stat) => Some(stat),
            LineStat::Continued | LineStat::Unsearchable => None,
        }
    }

    /// Its value on the trade site, on the line that searches its stat.
    fn trade_value(&self) -> Option<TradeValue> {
        self.trade_stat()?.value
    }

    /// Its stat may be one of the game stats `ids`.
    fn is_one_of(&self, ids: &[&str]) -> bool {
        self.game_ids.iter().any(|id| ids.contains(&id.as_str()))
    }
}

/// Where a line comes from, which tells whether it compares the item with the other items of
/// its base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    /// A modifier rolled on this item, which no other item of its base has: a prefix, a
    /// suffix (fractured, desecrated, crafted too), or what its corruption added.
    Modifier,
    /// An implicit modifier, which comes with the base.
    Implicit,
    /// A rune or an enchantment, which goes on any item of the base.
    Added,
}

impl Source {
    /// The source of the lines of a modifier of `kind`: by its kind on the item, not by its
    /// group on the trade site, which lists what a corruption added with the enchantments.
    fn of(kind: ModifierKind) -> Self {
        match kind {
            ModifierKind::Explicit(_) | ModifierKind::Corruption => Self::Modifier,
            ModifierKind::Implicit => Self::Implicit,
            ModifierKind::Rune | ModifierKind::Enchant => Self::Added,
        }
    }
}

/// The lines of `modifier`, the modifier `index` of the item, of one match (`matched`), those
/// one stat writes or a line found nowhere: their stat on the trade site, if any, searched on
/// one of them, and what they give any item of the base, whose implicits roll as `implicits`
/// tells.
fn matched_lines(
    index: usize,
    modifier: &Modifier,
    matched: &LineMatch<'_>,
    implicits: ImplicitRolls,
) -> Vec<Line> {
    let source = Source::of(modifier.kind);
    let found = matched.stat.as_ref();
    let numbers = matched.counted_numbers(modifier);
    // The first line with a number of the stat holds its filter: `Life that would be lost… is
    // instead Reserved` / `until you take no Damage to Life for # seconds`.
    let offset = numbers
        .iter()
        .position(|line| !line.is_empty())
        .unwrap_or(0);
    let searched_index = matched.lines.start + offset;
    let counted = numbers.get(offset).map_or(&[][..], Vec::as_slice);
    let searched = modifier.lines.get(searched_index).map(|line| SearchedLine {
        line,
        numbers: counted,
    });
    let stat = found
        .zip(searched)
        .and_then(|(found, searched)| TradeStat::new(found, searched));
    // A line without number gives a total nothing.
    let reach = stat
        .as_ref()
        .and_then(|stat| stat.value)
        .zip(searched)
        .map_or(0.0, |(value, searched)| {
            line_reach(source, value, searched, implicits)
        });
    let known = found.is_some();
    let game_ids: Vec<String> = found
        .into_iter()
        .flat_map(|found| found.stat.game_ids())
        .map(str::to_owned)
        .collect();
    matched
        .lines
        .clone()
        .zip(numbers)
        .map(|(line, numbers)| Line {
            key: StatKey {
                modifier: index,
                line,
            },
            searched: searched_index,
            stat: match &stat {
                Some(stat) if line == searched_index => LineStat::Searched(stat.clone()),
                Some(_) => LineStat::Continued,
                None => LineStat::Unsearchable,
            },
            numbers: known.then_some(numbers),
            game_ids: game_ids.clone(),
            source,
            reach,
        })
        .collect()
}

/// The prefixes or suffixes the stat `found` adds to those an item can have, negative when it
/// takes some away ([`AFFIXES_ALLOWED`]); none for another stat.
fn affixes_allowed_by(found: &game_data::StatMatch) -> Option<(Affix, f64)> {
    let &(_, affix) = AFFIXES_ALLOWED
        .iter()
        .find(|(trade, _)| found.stat.is_trade_stat(trade))?;
    Some((affix, *found.values.first()?))
}

/// The lines of `lines` a pseudo total may add up, each with the value `value` gives it: those
/// that search a stat with a number and a game id, by which a total counts its lines.
fn counted_lines(lines: &[Line], value: fn(&Line, TradeValue) -> f64) -> Vec<CountedLine<'_>> {
    lines
        .iter()
        .filter_map(|line| {
            let stat = line.trade_stat()?;
            let trade = stat.value?;
            (!line.game_ids.is_empty()).then(|| CountedLine {
                key: line.key,
                trade_ids: &stat.ids,
                game_ids: &line.game_ids,
                value: value(line, trade),
            })
        })
        .collect()
}

/// The stats of the modifier lines of the copied item, and its pseudo totals.
#[derive(Debug, Default)]
pub struct LineStats {
    lines: Vec<Line>,
    /// The indexes of the modifiers whose lines are added up with the others of their stat
    /// ([`is_added_up`]).
    added_up: Vec<usize>,
    pseudo: Vec<PseudoTotal>,
    /// What each pseudo total reaches with the lines of the item that any item of its base may
    /// have ([`Line::reach`]), the others left out; a total they give nothing to or take from
    /// isn't listed (`pseudo::totals` keeps a total above zero only).
    pseudo_reach: Vec<(Pseudo, f64)>,
    /// The DPS the base of a weapon reaches with them, the physical one at the usual quality.
    dps_reach: Option<BaseDps>,
    /// What the base of an armour piece reaches with them of each defence the item has but its
    /// block, at the usual quality.
    defence_reach: Vec<(Defence, f64)>,
    /// The prefixes the lines of [`AFFIXES_ALLOWED`] add, negative when they take some away.
    prefixes_allowed: i32,
    /// The suffixes they add.
    suffixes_allowed: i32,
}

impl LineStats {
    /// The stats of the lines of `modifiers`, those of `item` or another reading of them, in
    /// the language of `item`; `trade` holds the stats of the trade site, once it gave them.
    #[must_use]
    pub fn new(item: &Item, modifiers: &[Modifier], trade: Option<&TradeStats>) -> Self {
        let implicits = ImplicitRolls::of(item);
        let mut lines = Vec::new();
        let mut allowed_by_stats = Vec::new();
        for (index, modifier) in modifiers.iter().enumerate() {
            for matched in game_data::modifier_stats(item.language(), modifier, trade) {
                allowed_by_stats.extend(matched.stat.as_ref().and_then(affixes_allowed_by));
                lines.extend(matched_lines(index, modifier, &matched, implicits));
            }
        }
        let allowed = |affix: Affix| {
            affixes(
                allowed_by_stats
                    .iter()
                    .filter(|&&(of, _)| of == affix)
                    .map(|&(_, value)| value)
                    .sum(),
            )
        };
        let totals = |value: fn(&Line, TradeValue) -> f64| {
            // The lines of a waystone and of a tablet give to the map, none to the player: no
            // total adds them up. The rarity of its items would pass for that of the equipment,
            // one stat with it in the English data, but not on the trade site.
            if item.changes_a_map() {
                return Vec::new();
            }
            pseudo::totals(&counted_lines(&lines, value))
        };
        let pseudo = totals(|_, trade| trade.trade);
        let pseudo_reach = totals(|line, _| line.reach)
            .into_iter()
            .map(|total| (total.pseudo, total.value))
            .collect();
        let dps_reach = base_dps(item, &lines);
        let defence_reach = base_defences(item, &lines);
        Self {
            lines,
            added_up: (0..)
                .zip(modifiers)
                .filter(|(_, modifier)| is_added_up(item, modifier))
                .map(|(index, _)| index)
                .collect(),
            pseudo,
            pseudo_reach,
            dps_reach,
            defence_reach,
            prefixes_allowed: allowed(Affix::Prefix),
            suffixes_allowed: allowed(Affix::Suffix),
        }
    }

    /// The stat of the line `key`; none for a line that isn't of the copied item.
    #[must_use]
    pub fn get(&self, key: StatKey) -> Option<&LineStat> {
        self.line(key).map(|line| &line.stat)
    }

    /// The indexes of the numbers of the line `key` its stat counts, also on a line it doesn't
    /// search; none when its stat isn't known, and all its numbers count.
    #[must_use]
    pub fn numbers(&self, key: StatKey) -> Option<&[usize]> {
        self.line(key)?.numbers.as_deref()
    }

    /// The filter `sum` counts the line `key`: a DPS of a weapon, its damage and its attack
    /// speed; a defence of an armour piece, the lines that add to it or increase it, but its
    /// block; a pseudo total, the lines it adds up, also on an item that doesn't show it.
    #[must_use]
    pub fn counts_in(&self, key: StatKey, sum: FilterKey) -> bool {
        let has = |ids: &[&str]| self.line(key).is_some_and(|line| line.is_one_of(ids));
        match sum {
            FilterKey::Property(Property::PhysicalDps) => has(&PHYSICAL_DPS),
            FilterKey::Property(Property::ElementalDps) => has(&ELEMENTAL_DPS),
            FilterKey::Property(Property::Defence(defence)) => DefenceStats::of(defence)
                .zip(self.line(key))
                .is_some_and(|(stats, line)| stats.counts(line)),
            FilterKey::Pseudo(pseudo) => self
                .pseudo
                .iter()
                .any(|total| total.pseudo == pseudo && total.lines.contains(&key)),
            FilterKey::Property(
                Property::ItemLevel
                | Property::Sockets
                | Property::Quality
                | Property::RequiredLevel
                | Property::WaystoneTier
                | Property::Waystone(_)
                | Property::GemLevel
                | Property::GemSockets,
            )
            | FilterKey::Stat(_)
            | FilterKey::BaseType
            | FilterKey::Rarity
            | FilterKey::OpenPlaces(_) => false,
        }
    }

    /// The pseudo totals of the item that are filters, none for a waystone or a tablet; the
    /// stats show them for a rare or magic item only.
    #[must_use]
    pub fn pseudo_totals(&self) -> &[PseudoTotal] {
        &self.pseudo
    }

    /// The prefixes or suffixes (`affix`) the lines of the item add to those it can have,
    /// negative when they take some away: a rune or an implicit, e.g. `+1 Suffix Modifier
    /// allowed`.
    #[must_use]
    pub fn affixes_allowed(&self, affix: Affix) -> i32 {
        match affix {
            Affix::Prefix => self.prefixes_allowed,
            Affix::Suffix => self.suffixes_allowed,
        }
    }

    /// How many prefixes and suffixes `item`, whose lines these are, can have: one of each
    /// for a magic item, two for a jewel or a rare tablet, three otherwise, with those its
    /// lines add or take away ([`Self::affixes_allowed`]). A corrupted rare waystone has no
    /// fixed limit of each: the corruption adds one of each (4 and 4) or makes them all of one
    /// affix (6 and none), 8 at most (40 offers of the trade site on 2026-10-31); six of
    /// each, its fill its count alone, nothing open, since nothing can change it any more.
    #[must_use]
    pub fn affix_limits(&self, item: &Item) -> AffixLimits {
        let corrupted_waystone =
            item.rarity() == Rarity::Rare && item.is_corrupted() && item.is_waystone();
        let usual = match item.rarity() {
            Rarity::Magic => 1,
            Rarity::Normal | Rarity::Rare | Rarity::Unique | Rarity::Currency | Rarity::Gem => {
                if item.is_jewel() || item.is_tablet() {
                    2
                } else if corrupted_waystone {
                    6
                } else {
                    3
                }
            }
        };
        let limit = |affix| u32::saturating_add_signed(usual, self.affixes_allowed(affix));
        AffixLimits {
            prefixes: limit(Affix::Prefix),
            suffixes: limit(Affix::Suffix),
            counted_only: corrupted_waystone,
        }
    }

    /// The line that searches the stat of the line `key`, the same for every line of a stat
    /// written on several lines, even when the trade site can't search it: the first line
    /// with a number of the stat, or else its first line; `key` itself when it is unknown.
    #[must_use]
    pub fn searched_line(&self, key: StatKey) -> StatKey {
        self.line(key).map_or(key, |line| StatKey {
            line: line.searched,
            ..key
        })
    }

    /// The line `key` of the copied item.
    fn line(&self, key: StatKey) -> Option<&Line> {
        self.lines.iter().find(|line| line.key == key)
    }

    /// Whether the line `key` is of a modifier rolled on the item, which no other item of its
    /// base has ([`Source::Modifier`]).
    fn is_of_a_modifier(&self, key: StatKey) -> bool {
        self.line(key)
            .is_some_and(|line| line.source == Source::Modifier)
    }

    /// What the filter of the line `key` rules out of the offers: items of the base of the item
    /// for a line of a modifier; items of the league only for a line of the base, an implicit,
    /// a rune or an enchantment, which any item of the base may have.
    fn line_rules_out(&self, key: StatKey) -> RulesOut {
        of_the_base_if(self.is_of_a_modifier(key))
    }

    /// What the filter of `pseudo` with the `minimum` rules out of the offers: items of the base
    /// of the item for a total that adds up a line of a modifier, with a minimum beyond what
    /// the lines of the base reach ([`Line::reach`]), or without minimum when they give it
    /// nothing or take from it; items of the league only for another total; nothing for the
    /// count of the unrevealed modifiers, which any base may have, so that no item of the league
    /// is ruled out by it alone.
    fn pseudo_rules_out(&self, pseudo: Pseudo, minimum: Option<f64>) -> RulesOut {
        if !pseudo.is_total() {
            return RulesOut::Nothing;
        }
        let reach = self
            .pseudo_reach
            .iter()
            .find(|(total, _)| *total == pseudo)
            .map_or(0.0, |&(_, reach)| reach);
        let adds_a_modifier = self
            .pseudo
            .iter()
            .find(|total| total.pseudo == pseudo)
            .is_some_and(|total| total.lines.iter().any(|&key| self.is_of_a_modifier(key)));
        let beyond = minimum.map_or(reach <= 0.0, |minimum| minimum > reach);
        of_the_base_if(adds_a_modifier && beyond)
    }

    /// What the filter of `property` with the `minimum` rules out of the offers: items of the
    /// base of the item for a DPS or a defence with a minimum beyond what the base reaches with
    /// its runes, at the usual quality ([`base_dps`], [`base_defences`]), and for a property of
    /// a waystone or of a gem; items of the league only for the others (the item level, the
    /// sockets, the block of a shield, the tier of a waystone, searched in place of its base
    /// type…). The base is that of the item, also when its base type is unchecked and the
    /// search spans its category, whose other bases may reach more: the damage and the defences
    /// of the bases aren't in the game data.
    fn property_rules_out(&self, property: Property, minimum: Option<f64>) -> RulesOut {
        // Without a minimum, any item of the base passes; so does it without a reach known.
        let beyond = |reach: Option<f64>| {
            of_the_base_if(
                reach
                    .zip(minimum)
                    .is_some_and(|(reach, minimum)| minimum > reach),
            )
        };
        match property {
            Property::PhysicalDps => beyond(self.dps_reach.map(|base| base.physical)),
            Property::ElementalDps => beyond(self.dps_reach.map(|base| base.elemental)),
            Property::Defence(defence) => beyond(
                self.defence_reach
                    .iter()
                    .find(|(reached, _)| *reached == defence)
                    .map(|&(_, reach)| reach),
            ),
            Property::Waystone(_) | Property::GemLevel | Property::GemSockets => {
                RulesOut::OfTheBase
            }
            Property::ItemLevel
            | Property::Sockets
            | Property::Quality
            | Property::RequiredLevel
            | Property::WaystoneTier => RulesOut::OfTheLeague,
        }
    }

    /// The filter of the pseudo total `pseudo` with the `minimum` compares a stat of the item:
    /// it rules out items of its base ([`Self::pseudo_rules_out`]).
    #[must_use]
    pub fn pseudo_compares(&self, pseudo: Pseudo, minimum: f64) -> bool {
        self.pseudo_rules_out(pseudo, Some(minimum)) == RulesOut::OfTheBase
    }

    /// The filter of `property` with the `minimum` compares a stat of the item: it rules out
    /// items of its base ([`Self::property_rules_out`]).
    #[must_use]
    pub fn property_compares(&self, property: Property, minimum: f64) -> bool {
        self.property_rules_out(property, Some(minimum)) == RulesOut::OfTheBase
    }

    /// The filters of the search, from every filter of the item as the player set it: those
    /// checked, any base type when the filter of the base type is unchecked, and the rarity of
    /// the item when its filter is checked.
    #[must_use]
    pub fn search_filters(&self, filters: &[(FilterKey, Filter)]) -> SearchFilters {
        let checked = || filters.iter().filter(|(_, filter)| filter.checked);
        let stats = checked().filter_map(|(key, filter)| match key {
            FilterKey::Stat(key) => Some((*key, filter)),
            FilterKey::BaseType
            | FilterKey::Rarity
            | FilterKey::Property(_)
            | FilterKey::Pseudo(_)
            | FilterKey::OpenPlaces(_) => None,
        });
        // A pseudo stat is written as the trade site writes it.
        let pseudo = checked().filter_map(|(key, filter)| {
            let (minimum, maximum) = filter.limits();
            let (id, rules_out) = match key {
                FilterKey::Pseudo(pseudo) => {
                    (pseudo.trade_id(), self.pseudo_rules_out(*pseudo, minimum))
                }
                // Any item of any base may have a place open.
                FilterKey::OpenPlaces(affix) => {
                    (pseudo::open_places_trade_id(*affix), RulesOut::Nothing)
                }
                FilterKey::Stat(_)
                | FilterKey::BaseType
                | FilterKey::Rarity
                | FilterKey::Property(_) => return None,
            };
            Some(StatFilter {
                ids: vec![id.to_owned()],
                minimum: minimum.map(written),
                maximum: maximum.map(written),
                rules_out,
            })
        });
        SearchFilters {
            any_base: filters
                .iter()
                .any(|(key, filter)| *key == FilterKey::BaseType && !filter.checked),
            searches_rarity: checked().any(|(key, _)| *key == FilterKey::Rarity),
            properties: checked()
                .filter_map(|(key, filter)| match key {
                    FilterKey::Property(property) => {
                        let (minimum, maximum) = filter.limits();
                        Some(PropertyFilter {
                            property: *property,
                            minimum,
                            maximum,
                            rules_out: self.property_rules_out(*property, minimum),
                        })
                    }
                    FilterKey::Stat(_)
                    | FilterKey::BaseType
                    | FilterKey::Rarity
                    | FilterKey::Pseudo(_)
                    | FilterKey::OpenPlaces(_) => None,
                })
                .collect(),
            stats: pseudo.chain(self.stat_filters(stats)).collect(),
            // The state tags aren't lines: the item block lights them.
            states: Vec::new(),
        }
    }

    /// The stat filters of the search, from the filters the player `checked`: the lines the
    /// trade site can't search are left out, and those it adds up are one filter, which the
    /// lines left unchecked widen ([`checked_filters`]).
    fn stat_filters<'f>(
        &self,
        checked: impl IntoIterator<Item = (StatKey, &'f Filter)>,
    ) -> Vec<StatFilter> {
        let checked: Vec<(StatKey, &Filter)> = checked.into_iter().collect();
        let left_unchecked = self
            .lines
            .iter()
            .filter(|line| checked.iter().all(|&(key, _)| key != line.key))
            .map(|line| (line.key, None));
        let lines: Vec<AskedLine<'_>> = checked
            .iter()
            .map(|&(key, filter)| (key, Some(filter)))
            .chain(left_unchecked)
            .filter_map(|(key, filter)| {
                let stat = self.line(key)?.trade_stat()?;
                Some(AskedLine {
                    ids: &stat.ids,
                    value: stat.value.map(|value| value.trade),
                    filter: filter.map(|filter| stat.filter(filter, self.line_rules_out(key))),
                    is_added_up: self.added_up.contains(&key.modifier),
                })
            })
            .collect();
        checked_filters(&lines)
    }
}

#[cfg(test)]
mod tests;
