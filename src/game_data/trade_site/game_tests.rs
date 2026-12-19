//! The measure of the rule of the ids the trade site lists ([`ListedIds`]) on the names the
//! application downloaded: two ignored tests, to run by hand in the days after a patch of the
//! game and once the game data are generated again, on the file of its cache:
//!
//! ```text
//! EXILE_MARKET_NAMES=~/.cache/exile-market/item-names.json \
//!     cargo test --release on_the_names_downloaded -- --ignored --nocapture
//! ```
//!
//! Without the file they measure nothing. Each string of a stat is looked up as a modifier of
//! its own, in each group a line is searched in, and only where the game data alone find the
//! stat by it (the others are counted as skipped). Its `#` are written 7, a number no string
//! writes: a stat that writes its number (`100% of Armour…`) is met by its own string only. A
//! string whose stat isn't listed must keep its lines and its stat, or take a stat the trade
//! site searches, written the same; anything else fails the test: a shorter run of lines, a
//! stat of another group, an id found that the names don't list. The counts are printed, to
//! compare with those the tests record.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::Deserialize;

use super::*;
use crate::game_data::lines::{LineMatch, StatMatch, StatSource, modifier_stats};
use crate::item::{Modifier, ModifierKind, ModifierOrigin, StatLine};
use crate::item_names::ItemNames;

/// The file of the cache of the application, read for its names alone.
#[derive(Deserialize)]
struct NamesFile {
    value: ItemNames,
}

/// The stats of the trade site of the file `EXILE_MARKET_NAMES` names; none without it.
fn downloaded_stats() -> Option<TradeStats> {
    let Some(path) = std::env::var_os("EXILE_MARKET_NAMES").map(PathBuf::from) else {
        println!("EXILE_MARKET_NAMES isn't set: nothing measured");
        return None;
    };
    let json = std::fs::read_to_string(&path).expect("the file of the names");
    let mut file: NamesFile = serde_json::from_str(&json).expect("names the application reads");
    let PerLanguage { english, french } = file.value.take_stat_templates();
    println!(
        "{}: {} templates in English, {} in French",
        path.display(),
        english.len(),
        french.len()
    );
    Some(TradeStats::new(&english, &french))
}

/// The kind and the origin of a modifier whose lines are searched in `group`; none for a
/// group no line is searched in ([`TradeGroup::of`]).
fn searched_in(group: TradeGroup) -> Option<(ModifierKind, Option<ModifierOrigin>)> {
    match group {
        TradeGroup::Explicit => Some((ModifierKind::Explicit(None), None)),
        TradeGroup::Crafted => Some((ModifierKind::Explicit(None), Some(ModifierOrigin::Crafted))),
        TradeGroup::Implicit => Some((ModifierKind::Implicit, None)),
        TradeGroup::Enchant => Some((ModifierKind::Enchant, None)),
        TradeGroup::Rune => Some((ModifierKind::Rune, None)),
        // Searched by their explicit id, or not of the modifier lines.
        TradeGroup::Fractured | TradeGroup::Desecrated | TradeGroup::Pseudo | TradeGroup::Skill => {
            None
        }
    }
}

/// A modifier of the lines of `text`, searched in `group`; none for a group no line is
/// searched in.
fn modifier(group: TradeGroup, text: &str) -> Option<Modifier> {
    let (kind, origin) = searched_in(group)?;
    let modifier = Modifier {
        kind,
        origin,
        name: None,
        tier: None,
        tags: Vec::new(),
        is_unrevealed: false,
        lines: text.lines().map(StatLine::parse).collect(),
        tier_from_values: None,
    };
    assert_eq!(TradeGroup::of(&modifier), group);
    Some(modifier)
}

/// What became of the strings of the stats that aren't listed.
#[derive(Debug, Default)]
struct Measure {
    /// The stats that have a string measured.
    stats: usize,
    /// The strings measured, once per group.
    strings: usize,
    /// Those left out: the game data alone don't find the stat by them.
    skipped: usize,
    /// Those that keep their stat: not searched, or by its other id.
    kept: usize,
    /// Those found among the templates of the trade site, under another id.
    on_the_trade_site: Vec<String>,
    /// Those that take another stat of the game data, written the same and listed.
    another_stat: Vec<String>,
    /// Those that take anything else, or a stat with an id the names don't list: none
    /// expected.
    wrong: Vec<String>,
}

impl Measure {
    /// Measures the strings of `stat`, a stat of the game data in `language`, in each group a
    /// line is searched in where `trade` doesn't list one of its ids.
    fn take_in(&mut self, language: Language, stat: &Stat, trade: &TradeStats) {
        let strings = self.strings;
        let listed = &trade.of(language).ids;
        // The lines of one run, whose stat is `stat` itself.
        let is_the_stat = |found: &[LineMatch]| {
            let [found] = found else {
                return false;
            };
            let found = found.stat.as_ref();
            found.is_some_and(|found| std::ptr::eq(found.stat, stat))
        };
        for (&group, ids) in &stat.ids {
            if ids.iter().all(|id| listed.holds(id)) {
                continue;
            }
            for matcher in &stat.matchers {
                let text = matcher.string.replace('#', "7");
                let Some(modifier) = modifier(group, &text) else {
                    continue;
                };
                // Only a string by which the game data alone find the stat.
                if !is_the_stat(&modifier_stats(language, &modifier, None)) {
                    self.skipped += 1;
                    continue;
                }
                self.strings += 1;
                let found = modifier_stats(language, &modifier, Some(trade));
                let told = format!("{group:?} {:?}", text.replace('\n', " / "));
                // Whatever is found, a search sends no id the names don't list.
                let sent = found.iter().filter_map(|line| line.stat.as_ref());
                for id in sent.flat_map(StatMatch::searched_ids) {
                    if !listed.holds(id) {
                        self.wrong.push(format!("{told}: {id} isn't listed"));
                    }
                }
                match found.as_slice() {
                    _ if is_the_stat(&found) => self.kept += 1,
                    [line] => match &line.stat {
                        Some(other) if other.can_be_searched() => {
                            let ids: Vec<&str> = other.searched_ids().collect();
                            let told = format!("{told} by {}", ids.join(", "));
                            match other.source {
                                StatSource::TradeSite => self.on_the_trade_site.push(told),
                                StatSource::GameData => self.another_stat.push(told),
                            }
                        }
                        other => self.wrong.push(format!("{told}: {other:?}")),
                    },
                    lines => self
                        .wrong
                        .push(format!("{told}: {} runs of lines", lines.len())),
                }
            }
        }
        self.stats += usize::from(self.strings > strings);
    }

    /// Prints the counts in `language`, and fails on a string that took anything else.
    fn tell(&self, language: Language) {
        println!(
            "{language:?}: {} stats, {} strings ({} skipped): {} keep their stat, {} found on \
             the trade site, {} take another stat written the same",
            self.stats,
            self.strings,
            self.skipped,
            self.kept,
            self.on_the_trade_site.len(),
            self.another_stat.len()
        );
        for told in self.on_the_trade_site.iter().chain(&self.another_stat) {
            println!("  {told}");
        }
        assert!(self.wrong.is_empty(), "{language:?}: {:#?}", self.wrong);
    }
}

/// Prints how many ids of the modifier lines of the game data in `language` the names
/// downloaded don't list, and how many options of its option stats whose id they list, each
/// once, as the stats write them, with those of the groups a line is searched in and the
/// count of each group.
fn tell_what_isnt_listed(language: Language, listed: &ListedIds) {
    let (mut ids, mut options) = (BTreeSet::new(), BTreeSet::new());
    for stat in Stats::of(language).all() {
        for (&group, of_the_group) in &stat.ids {
            // The names keep the ids of the modifier lines alone.
            if matches!(group, TradeGroup::Pseudo | TradeGroup::Skill) {
                continue;
            }
            for id in of_the_group {
                if !listed.holds(id) {
                    ids.insert((group, id.clone()));
                } else if stat.option {
                    let written = stat.matchers.iter().filter_map(|matcher| matcher.value);
                    options.extend(written.map(|option| (group, format!("{id}|{option}"))));
                }
            }
        }
    }
    let options_not_listed = options.iter().filter(|(_, id)| !listed.holds(id));
    let options_not_listed: BTreeSet<_> = options_not_listed.cloned().collect();
    for (what, all) in [
        ("ids not listed", &ids),
        ("options of the ids listed", &options),
        ("of these options not listed", &options_not_listed),
    ] {
        let searched = all
            .iter()
            .filter(|(group, _)| searched_in(*group).is_some());
        let mut by_group = BTreeMap::new();
        for (group, _) in all {
            *by_group.entry(group).or_insert(0) += 1;
        }
        println!(
            "{language:?}: {} {what}, {} in a group a line is searched in: {by_group:?}",
            all.len(),
            searched.count()
        );
    }
}

/// The ids the names downloaded list in `language`, to take some out of them.
fn listed_mut(trade: &mut TradeStats, language: Language) -> &mut HashSet<String> {
    match language {
        Language::English => &mut trade.stats.english.ids.0,
        Language::French => &mut trade.stats.french.ids.0,
    }
}

/// The stats of the game data with an id the names downloaded don't list, each of their
/// strings looked up with these names. On the names of 2026-12-14 (step 1.0c3), the game data
/// generated before Path of Exile 2 1.0: in English, 29 stats and 41 strings, 37 that keep
/// their stat and 4 found on the trade site (the three stats renumbered, one of them as a
/// rune too); in French, 29 and 41, 36 and 5 (`Les Touches critiques Empalent` too, reworded
/// in English alone). In both languages, 44 ids not listed, 32 of them in a group a line is
/// searched in (22 explicit, 10 of the runes, 8 desecrated, 4 fractured); 3,844 options of
/// the ids listed, 2,963 in such a group; 290 of these options not listed, 59 in such a group
/// (230 fractured, 20 explicit, 20 crafted, 19 of the enchantments, one desecrated).
#[test]
#[ignore = "a measure on the names the application downloaded, run by hand"]
fn on_the_names_downloaded_a_stat_not_listed_keeps_its_lines_or_takes_a_searched_stat() {
    let Some(trade) = downloaded_stats() else {
        return;
    };
    for language in [Language::English, Language::French] {
        tell_what_isnt_listed(language, &trade.of(language).ids);
        let mut measure = Measure::default();
        for stat in Stats::of(language).all() {
            measure.take_in(language, stat, &trade);
        }
        measure.tell(language);
    }
}

/// Each stat of the game data in turn as if the trade site no longer listed it, its ids taken
/// out of those of the names downloaded: what the next patch of the game may do to any of
/// them. Its templates stay, so that an id written with its option is still found by them (the
/// eight tributes of a timeless jewel), which a real patch would take out too.
///
/// On the names of 2026-12-14 (step 1.0c3): in English, 2,198 stats and 7,262 strings (9
/// skipped), 7,233 that keep their stat, 20 found on the trade site and 9 that take another
/// stat of the game data; in French, 2,202 and 7,310 (one skipped), 7,294 and 16, none. Apart from the stats renumbered and
/// the tributes, they are the strings of a stat that another id of the trade site writes too,
/// taken for the same stat (`docs/game-data.md`, How they fit together): 17 in English, the
/// Charm Slot and the keystones among them, and 11 in French. Before the lookup told a stat
/// not listed from a stat of another group, six strings failed here: the two of the rarity
/// written on two lines, `100% of Armour also applies to Lightning Damage` and three
/// keystones as a rune.
#[test]
#[ignore = "a measure on the names the application downloaded, run by hand"]
fn on_the_names_downloaded_a_stat_no_longer_listed_keeps_its_lines_or_takes_a_searched_stat() {
    let Some(mut trade) = downloaded_stats() else {
        return;
    };
    for language in [Language::English, Language::French] {
        let mut measure = Measure::default();
        for stat in Stats::of(language).all() {
            let listed = listed_mut(&mut trade, language);
            let taken_out: Vec<String> = stat
                .ids
                .values()
                .flatten()
                .filter_map(|id| listed.take(id))
                .collect();
            measure.take_in(language, stat, &trade);
            listed_mut(&mut trade, language).extend(taken_out);
        }
        measure.tell(language);
    }
}
