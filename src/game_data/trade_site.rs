//! The stats of the trade site (`/api/trade2/data/stats`), the second lookup of a line: a line
//! the stats of Exiled Exchange 2 don't know yet (a modifier added by a patch of the game)
//! finds its trade id by its template on the trade site of its language.
//!
//! A template writes one side of its stat only (`#% reduced Charm Charges used`, without the
//! `increased` one), and some end with a note the copied text never writes (`# to Accuracy
//! Rating (Local)`). A template is looked up without its note, and with it in case a line
//! writes it; the stats of the same template are one stat with all their ids, like a local and
//! a global stat in Exiled Exchange 2.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;

use super::stats::{Better, Matcher, Stat, Stats, TradeGroup, normalize};
use crate::item_names::StatTemplate;
use crate::language::{Language, PerLanguage};

/// The stats of the trade site in English and in French.
pub struct TradeStats {
    stats: PerLanguage<Stats>,
}

impl TradeStats {
    /// The stats of the templates of each language.
    #[must_use]
    pub fn new(english: &[StatTemplate], french: &[StatTemplate]) -> Self {
        let english_strings: HashMap<&str, String> = english
            .iter()
            .map(|template| (template.id.as_str(), string(&template.text)))
            .collect();
        Self {
            stats: PerLanguage {
                english: stats(english, &english_strings),
                french: stats(french, &english_strings),
            },
        }
    }

    pub(super) fn of(&self, language: Language) -> &Stats {
        self.stats.of(language)
    }
}

impl fmt::Debug for TradeStats {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TradeStats")
            .field("english", &self.stats.english.len())
            .field("french", &self.stats.french.len())
            .finish()
    }
}

/// The stats of the templates of one language, one per string (without its note) and option.
/// The English template of a stat is the one of its first id in `english`, or else its own
/// string; its value is written as in its template. Linear in the number of templates: the
/// strings and the ids of each stat are told apart by sets, not by searching its lists.
fn stats(templates: &[StatTemplate], english: &HashMap<&str, String>) -> Stats {
    let mut list: Vec<Stat> = Vec::new();
    let mut by_string: HashMap<(String, Option<i32>), usize> = HashMap::new();
    let mut seen_strings: HashSet<(usize, String)> = HashSet::new();
    let mut seen_ids: HashSet<(usize, String)> = HashSet::new();
    for template in templates {
        let Some((group, id, option)) = parse_id(&template.id) else {
            continue;
        };
        let string = string(&template.text);
        let index = *by_string
            .entry((string.clone(), option))
            .or_insert_with(|| {
                let reference = english.get(template.id.as_str()).unwrap_or(&string);
                let index = list.len();
                list.push(Stat {
                    reference: reference.clone(),
                    id: None,
                    better: Better::Neither,
                    matchers: Vec::new(),
                    ids: BTreeMap::new(),
                    option: option.is_some(),
                    inverted: false,
                });
                index
            });
        let Some(stat) = list.get_mut(index) else {
            continue;
        };
        for string in [string, normalize(&template.text)] {
            if seen_strings.insert((index, string.clone())) {
                stat.matchers.push(Matcher {
                    string,
                    value: option.map(f64::from),
                    negate: false,
                });
            }
        }
        // The id holds its group: the same id is the same group.
        if seen_ids.insert((index, id.clone())) {
            stat.ids.entry(group).or_default().push(id);
        }
    }
    Stats::new(list)
}

/// The group, the id and the option of a trade id: `enchant.stat_2954116742|46224` is the
/// option 46224 of `enchant.stat_2954116742`. None for a group without modifier lines, or an
/// option that isn't a number.
fn parse_id(id: &str) -> Option<(TradeGroup, String, Option<i32>)> {
    let (name, _) = id.split_once('.')?;
    let group = TradeGroup::of_line(name)?;
    match id.split_once('|') {
        Some((id, option)) => Some((group, id.to_owned(), Some(option.parse().ok()?))),
        None => Some((group, id.to_owned(), None)),
    }
}

/// A template as a line is looked up: normalized, without the note that ends some of them
/// (`(Local)`, `(Jewel)`, `(Gold Piles)`…), a few words after a space, without number.
fn string(text: &str) -> String {
    let text = text.trim_end();
    let note = text
        .strip_suffix(')')
        .and_then(|rest| rest.rsplit_once(" ("))
        .filter(|(_, note)| !note.contains(|character: char| "#()\n".contains(character)))
        .filter(|(_, note)| !note.contains(|character: char| character.is_ascii_digit()));
    normalize(note.map_or(text, |(before, _)| before))
}

#[cfg(test)]
pub(super) mod fixtures;
#[cfg(test)]
mod tests;
