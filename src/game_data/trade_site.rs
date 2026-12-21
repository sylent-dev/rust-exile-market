//! The stats of the trade site (`/api/trade2/data/stats`), the second lookup of a line: a line
//! the stats of Exiled Exchange 2 don't know yet (a modifier added by a patch of the game)
//! finds its trade id by its template on the trade site of its language.
//!
//! A template writes one side of its stat only (`#% reduced Charm Charges used`, without the
//! `increased` one), and some end with a note the copied text never writes (`# to Accuracy
//! Rating (Local)`). A template is looked up without its note, and with it in case a line
//! writes it; the stats of the same template are one stat with all their ids, like a local and
//! a global stat in Exiled Exchange 2.
//!
//! Its ids are kept too ([`ListedIds`]): a stat of the game data is searched only by an id the
//! trade site lists, which refuses a search that sends another one.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;

use super::stats::{Better, Matcher, Stat, Stats, TradeGroup, normalize};
use crate::item_names::StatTemplate;
use crate::language::{Language, PerLanguage};

/// The stats of the trade site in English and in French.
pub struct TradeStats {
    stats: PerLanguage<ListedStats>,
}

/// The stats the trade site lists in one language.
pub(super) struct ListedStats {
    /// Found by the strings of their templates.
    pub stats: Stats,
    /// Their ids, which tell whether the trade site lists the id of a stat of the game data.
    pub ids: ListedIds,
}

/// The ids of the modifier lines the trade site lists in one language. A search that sends
/// another one is refused whole, and counted by the limits (`400`, `Unknown stat provided:
/// explicit.stat_3563080185`, measured on 2026-12-14: `docs/game-data.md`, Checks on the copied
/// items): the id of a stat of game data older than the game, renumbered or taken out since.
#[derive(PartialEq)]
pub(super) struct ListedIds(HashSet<String>);

impl ListedIds {
    /// The ids of `templates`, as a stat writes its own. An option stat writes its id without
    /// the option, which its line tells (`enchant.stat_2954116742`, for the template
    /// `enchant.stat_2954116742|57190`); a stat of one option writes it in its id
    /// (`explicit.stat_3418580811|24`, the tribute of a timeless jewel in the game data). So
    /// each id is kept without its option, and the id of the template of an option whole too,
    /// whatever its option is: an option the stats can't read (not a number) still lists its
    /// id.
    fn of(templates: &[StatTemplate]) -> Self {
        let mut ids = HashSet::new();
        for template in templates {
            let id = template.id.as_str();
            if line_group(id).is_none() {
                continue;
            }
            if let Some((without_option, _)) = id.split_once('|') {
                ids.insert(without_option.to_owned());
            }
            ids.insert(id.to_owned());
        }
        Self(ids)
    }

    /// Whether the trade site lists `id`, written as a stat writes it.
    pub fn holds(&self, id: &str) -> bool {
        self.0.contains(id)
    }
}

impl fmt::Debug for ListedIds {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ListedIds({})", self.0.len())
    }
}

impl TradeStats {
    /// The stats of the templates of each language.
    #[must_use]
    pub fn new(english: &[StatTemplate], french: &[StatTemplate]) -> Self {
        let english_strings: HashMap<&str, String> = english
            .iter()
            .map(|template| (template.id.as_str(), string(&template.text)))
            .collect();
        let listed = |templates| ListedStats {
            stats: stats(templates, &english_strings),
            ids: ListedIds::of(templates),
        };
        Self {
            stats: PerLanguage {
                english: listed(english),
                french: listed(french),
            },
        }
    }

    /// The stats of the trade site in `language`.
    pub(super) fn of(&self, language: Language) -> &ListedStats {
        self.stats.of(language)
    }
}

impl fmt::Debug for TradeStats {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TradeStats")
            .field("english", &self.stats.english.stats.len())
            .field("french", &self.stats.french.stats.len())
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
                    merged_game_ids: Vec::new(),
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
    let group = line_group(id)?;
    match id.split_once('|') {
        Some((id, option)) => Some((group, id.to_owned(), Some(option.parse().ok()?))),
        None => Some((group, id.to_owned(), None)),
    }
}

/// The group of the modifier lines the trade id `id` is of, told by its prefix
/// (`rune.stat_1992191903`); none for another group.
fn line_group(id: &str) -> Option<TradeGroup> {
    let (name, _) = id.split_once('.')?;
    TradeGroup::of_line(name)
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
mod game_tests;
#[cfg(test)]
mod tests;
