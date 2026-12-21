//! The stats of Exiled Exchange 2 (`renderer/public/data/<language>/stats.ndjson`), reduced to
//! the fields and the groups of the trade site the application reads, the stats of a group
//! that share a text as one stat.

use std::collections::{BTreeMap, BTreeSet};
use std::iter;

use serde::{Deserialize, Serialize};

use crate::Result;
use crate::modifiers;
use crate::report::Report;

/// A string as the application looks it up, by the file of the application itself: two
/// strings the same once written so are one string for it.
#[path = "../../../src/game_data/stats/normalized.rs"]
mod normalized;
use normalized::normalize;

/// The groups of the trade site that the application can search.
const GROUPS: [&str; 9] = [
    "explicit",
    "implicit",
    "fractured",
    "desecrated",
    "crafted",
    "enchant",
    "rune",
    "pseudo",
    "skill",
];
/// The groups left out: the relics of the Sanctum aren't priced by the application.
const LEFT_OUT_GROUPS: [&str; 1] = ["sanctum"];

/// A stat of `renderer/public/data/<language>/stats.ndjson`, with the fields the application
/// reads; the others (`oils`, `dp`, `fromAreaMods`) are left out.
#[derive(Deserialize)]
struct SourceStat {
    #[serde(rename = "ref")]
    template: String,
    id: Option<String>,
    better: i8,
    matchers: Vec<SourceMatcher>,
    trade: SourceTrade,
}

/// What tells a group from a stat among the lines of `stats.ndjson`: a group alone says how
/// its stats are told apart. Read first, so that the error of a line is the one of its kind.
#[derive(Deserialize)]
struct LineKind {
    resolve: Option<serde::de::IgnoredAny>,
}

/// A group of `stats.ndjson`: stats that share a text, which Exiled Exchange 2 writes apart
/// since Path of Exile 2 1.0, where one stat held the trade ids of them all before.
#[derive(Deserialize)]
struct SourceGroup {
    resolve: Resolve,
    stats: Vec<SourceStat>,
}

/// How the stats of a group are told apart: a strategy, and its `test` (the categories or the
/// names of the items each member is picked by), left out with the choice it makes.
#[derive(Deserialize)]
struct Resolve {
    #[serde(rename = "strat")]
    strategy: Strategy,
}

/// How Exiled Exchange 2 picks the stat of a copied line among those of a group
/// (`_resolveTranslation` in `renderer/src/parser/stat-translations.ts`, read at its commit
/// `a025aeb` of 2026-12-17); another one stops the generator until it is decided.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "kebab-case")]
enum Strategy {
    /// One member, by the category or the rarity of the item: the local armour of an armour,
    /// the global one of a ring.
    Select,
    /// The members of the category of the item, then the one written as the line: on a jewel
    /// the keystone a unique gives at random, elsewhere the keystone itself.
    Filter,
    /// One member, by the group of the line and the category of the item.
    OnlyType,
    /// One member, by the name of the unique item.
    WithRef,
    /// Every member written as the line, as one stat.
    TrivialMerge,
}

impl SourceGroup {
    /// The stats of the group as the application reads them, which knows no strategy: the
    /// members that share a string as one stat with the trade ids of them all
    /// ([`merged_by_string`]), searched together as before 1.0; but the members of a
    /// [`Strategy::Filter`], stats of their own as before 1.0 too, since one of them holds
    /// the strings of all the others, each as another option.
    fn reduce(self) -> Result<Vec<Stat>> {
        let members = self
            .stats
            .into_iter()
            .map(reduce_one)
            .collect::<Result<Vec<_>>>()?;
        match self.resolve.strategy {
            Strategy::Filter => Ok(members),
            Strategy::Select | Strategy::OnlyType | Strategy::WithRef | Strategy::TrivialMerge => {
                merged_by_string(members)
            }
        }
    }
}

/// A string of a stat of `stats.ndjson` that a copied line matches, with the fields the
/// generator reads.
#[derive(Deserialize)]
struct SourceMatcher {
    string: String,
    value: Option<serde_json::Number>,
    #[serde(default)]
    negate: bool,
    /// The string of the advanced copy, when it differs.
    advanced: Option<String>,
}

/// What the trade site knows of a stat: its ids by group, and how it searches it.
#[derive(Deserialize)]
struct SourceTrade {
    ids: Option<BTreeMap<String, Vec<String>>>,
    #[serde(default)]
    option: bool,
    #[serde(default)]
    inverted: bool,
}

/// A stat as the application reads it (`src/game_data/stats.rs`).
#[derive(Serialize)]
pub struct Stat {
    /// Its English template, the `ref` of Exiled Exchange 2.
    #[serde(rename = "ref")]
    template: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    /// The game ids of the stats merged into it ([`Stat::merge`]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    merged_game_ids: Vec<String>,
    better: i8,
    matchers: Vec<Matcher>,
    /// Its ids on the trade site, by group.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    ids: BTreeMap<String, Vec<String>>,
    #[serde(skip_serializing_if = "is_false")]
    option: bool,
    #[serde(skip_serializing_if = "is_false")]
    inverted: bool,
}

impl Stat {
    /// Whether the trade site lists it in a group the application reads: not a stat of the
    /// Sanctum alone.
    fn can_be_searched(&self) -> bool {
        !self.ids.is_empty()
    }

    /// Whether a string of `other` is one of its own, for the application.
    fn shares_a_string_with(&self, other: &Self) -> bool {
        other
            .matchers
            .iter()
            .any(|matcher| self.matcher_written_as(matcher).is_some())
    }

    /// Its matcher written as `other`, for the application.
    fn matcher_written_as(&self, other: &Matcher) -> Option<&Matcher> {
        let string = normalize(&other.string);
        self.matchers
            .iter()
            .find(|matcher| normalize(&matcher.string) == string)
    }

    /// The stat and `other`, a member of its group written the same, as one stat: the strings
    /// of both, with the template, the better side and the game id of the first of the two the
    /// trade site lists in a group the application reads, and the trade ids of both. It keeps
    /// the game id of the other one too: no place in a group tells the one the application
    /// names (`additional_all_attributes` is the last of its group, `local_attack_speed_+%`
    /// the first of its own). A stat of the Sanctum alone gives its strings only (those of the
    /// other one already, in every group of Exiled Exchange 2 at `a025aeb`), neither its game
    /// id nor its better side, which isn't compared (`map_player_base_slow_potency_+%`). An
    /// error when the application can't read both as one: another better side, option or
    /// sign, or a string that gives another value or negates in one of them only.
    fn merge(self, other: Self) -> Result<Self> {
        let (mut stat, other) = if other.can_be_searched() && !self.can_be_searched() {
            (other, self)
        } else {
            (self, other)
        };
        if other.can_be_searched() {
            let reading = |stat: &Self| (stat.better, stat.option, stat.inverted);
            if reading(&stat) != reading(&other) {
                return Err(format!(
                    "{} is written as {} with another better side, option or sign",
                    other.template, stat.template
                )
                .into());
            }
            stat.add_trade_ids(other.ids);
            stat.add_game_ids(other.id.into_iter().chain(other.merged_game_ids));
        }
        stat.add_strings(other.matchers)?;
        Ok(stat)
    }

    /// Adds `ids`, the ids of another stat on the trade site by group, each once, after its
    /// own.
    fn add_trade_ids(&mut self, ids: BTreeMap<String, Vec<String>>) {
        for (group, ids) in ids {
            let own = self.ids.entry(group).or_default();
            for id in ids {
                if !own.contains(&id) {
                    own.push(id);
                }
            }
        }
    }

    /// Adds `ids`, the game ids of another stat, each once, after its own.
    fn add_game_ids(&mut self, ids: impl Iterator<Item = String>) {
        for id in ids {
            if self.id.as_ref() != Some(&id) && !self.merged_game_ids.contains(&id) {
                self.merged_game_ids.push(id);
            }
        }
    }

    /// Adds `matchers`, the strings of another stat, each once: one it hasn't, or has but for
    /// a no-break space, which a copied line may write. An error for a string it reads another
    /// way.
    fn add_strings(&mut self, matchers: Vec<Matcher>) -> Result<()> {
        for matcher in matchers {
            match self.matcher_written_as(&matcher) {
                Some(same) if !same.reads_as(&matcher) => {
                    return Err(format!(
                        "{} is read two ways by the stats written as {}",
                        matcher.string, self.template
                    )
                    .into());
                }
                _ if self.matchers.contains(&matcher) => {}
                _ => self.matchers.push(matcher),
            }
        }
        Ok(())
    }
}

/// A string of a stat as the application reads it.
#[derive(Serialize, PartialEq)]
struct Matcher {
    string: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<serde_json::Number>,
    #[serde(skip_serializing_if = "is_false")]
    negate: bool,
}

impl Matcher {
    /// Whether a line written as both gives the same value with the same sign.
    fn reads_as(&self, other: &Self) -> bool {
        self.value == other.value && self.negate == other.negate
    }
}

/// Whether a flag is off, left unwritten.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "the signature serde asks for"
)]
fn is_false(value: &bool) -> bool {
    !value
}

/// The English templates of `stats`, the English stats of Exiled Exchange 2, by each of their
/// strings.
pub fn templates(stats: &[Stat]) -> modifiers::Templates {
    let mut templates = modifiers::Templates::new();
    for stat in stats {
        templates.insert(stat.template.clone(), stat.template.clone());
    }
    // A template is its own first: a string of another stat can be written the same.
    for stat in stats {
        for matcher in &stat.matchers {
            templates
                .entry(matcher.string.clone())
                .or_insert_with(|| stat.template.clone());
        }
    }
    templates
}

/// The stats of a `stats.ndjson`, with only the fields and the groups the application reads;
/// an error names its line.
pub fn reduce(source: &str) -> Result<Vec<Stat>> {
    let mut stats = Vec::new();
    for (index, line) in source.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let read = stats_of_line(line).map_err(|error| format!("line {}: {error}", index + 1))?;
        stats.extend(read);
    }
    Ok(stats)
}

/// The stats of a line of `stats.ndjson`: its stat, or those of its group.
fn stats_of_line(line: &str) -> Result<Vec<Stat>> {
    let kind: LineKind = serde_json::from_str(line)?;
    if kind.resolve.is_some() {
        serde_json::from_str::<SourceGroup>(line)?.reduce()
    } else {
        Ok(vec![reduce_one(serde_json::from_str(line)?)?])
    }
}

/// `members` of a group, those that share a string as one stat ([`Stat::merge`]), in the place
/// of the first of them. A member written as none of the others stays a stat of its own: a
/// group of the French file holds stats of other texts (the stun threshold `if you've been`
/// and `if you haven't been Stunned Recently`, 2026-12-21), whose ids searched together would
/// find the offers of the other stat.
fn merged_by_string(members: Vec<Stat>) -> Result<Vec<Stat>> {
    let mut merged: Vec<Stat> = Vec::new();
    for member in members {
        let written_the_same = |stat: &Stat| stat.shares_a_string_with(&member);
        let Some(place) = merged.iter().position(written_the_same) else {
            merged.push(member);
            continue;
        };
        // A member written as two stats that share no string joins them.
        let later: Vec<Stat> = merged
            .extract_if(place + 1.., |stat| written_the_same(stat))
            .collect();
        let first = merged.remove(place);
        let stat = later
            .into_iter()
            .chain(iter::once(member))
            .try_fold(first, Stat::merge)?;
        merged.insert(place, stat);
    }
    Ok(merged)
}

/// `stat` with only the fields and the groups the application reads; an error for a group of
/// the trade site it doesn't know.
fn reduce_one(stat: SourceStat) -> Result<Stat> {
    let mut ids = BTreeMap::new();
    for (group, group_ids) in stat.trade.ids.unwrap_or_default() {
        if LEFT_OUT_GROUPS.contains(&group.as_str()) {
            continue;
        }
        // A new group of the trade site is decided before it is embedded.
        if !GROUPS.contains(&group.as_str()) {
            return Err(format!("unknown group {group} in {}", stat.template).into());
        }
        ids.insert(group, group_ids);
    }
    let mut matchers = Vec::new();
    for matcher in stat.matchers {
        let strings = iter::once(matcher.string).chain(matcher.advanced);
        for string in strings {
            let reduced = Matcher {
                string,
                value: matcher.value.clone(),
                negate: matcher.negate,
            };
            if !matchers.contains(&reduced) {
                matchers.push(reduced);
            }
        }
    }
    Ok(Stat {
        template: stat.template,
        id: stat.id,
        merged_game_ids: Vec::new(),
        better: stat.better,
        matchers,
        ids,
        option: stat.trade.option,
        inverted: stat.trade.inverted,
    })
}

/// Notes the stats of one language only, and those whose trade ids differ between the
/// languages, to look at after a patch: the application reads each language on its own.
pub fn report_differences(english: &[Stat], french: &[Stat], report: &mut Report) {
    let (english, french) = (trade_ids(english), trade_ids(french));
    let templates: BTreeSet<&str> = english.keys().chain(french.keys()).copied().collect();
    for template in templates {
        match (english.get(template), french.get(template)) {
            (Some(_), None) => report.note("Stats in English only", template),
            (None, Some(_)) => report.note("Stats in French only", template),
            (Some(english), Some(french)) if english != french => {
                report.note("Stats with other trade ids in French", template);
            }
            _ => {}
        }
    }
}

/// The ids on the trade site of the stats of `stats` it lists in a group the application
/// reads, by their template, in any order: a template may be that of several stats, such as a
/// member of the Sanctum alone written as no other member of its group, a stat of its own
/// without id.
fn trade_ids(stats: &[Stat]) -> BTreeMap<&str, Vec<&BTreeMap<String, Vec<String>>>> {
    let mut by_template: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for stat in stats {
        let listed = by_template.entry(stat.template.as_str()).or_default();
        if stat.can_be_searched() {
            listed.push(&stat.ids);
        }
    }
    for listed in by_template.values_mut() {
        listed.sort();
    }
    by_template
}

#[cfg(test)]
mod tests;
