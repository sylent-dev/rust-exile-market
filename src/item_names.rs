//! The names of the items in each language of the game client, from the trade site: the
//! items of the currency exchange by their id, the base types of the equipment, and the
//! uniques side by side in English and French; and the templates of its stats.
//!
//! The price database only knows the English names: these names find the price of an item
//! copied in French. The templates find the trade id of a modifier line the data of the game
//! don't know yet, and tell the ids the trade site lists, by which alone a line is searched
//! ([`crate::game_data::TradeStats`]).

use std::collections::HashMap;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use crate::language::{Language, PerLanguage};
use crate::words;

/// The names of one language.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Names {
    /// The id of each item of the currency exchange on the trade site, by its name, e.g.
    /// "Orbe divin" → `divine`; the ids are the same in every language.
    pub exchange: HashMap<String, String>,
    /// The base types of the equipment, to find in the name of a magic item.
    pub base_types: Vec<String>,
    /// The templates of the stats of the modifier lines on the trade site.
    pub stats: Vec<StatTemplate>,
}

/// The template of a stat on the trade site, e.g. `explicit.stat_3299347043`, `# to maximum
/// Life`; the id of a stat with an option ends with it, e.g. `enchant.stat_2954116742|46224`,
/// `Allocates Arcane Alchemy`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatTemplate {
    pub id: String,
    pub text: String,
}

/// A unique item: its name and its base type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UniqueName {
    pub name: String,
    pub base_type: String,
}

/// A unique item in English and in French.
pub type UniqueNames = PerLanguage<UniqueName>;

/// The number of names of each kind, for the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NameCounts {
    /// The items of the currency exchange, in English.
    pub exchange: usize,
    /// The base types of the equipment, in English.
    pub base_types: usize,
    /// The uniques in both languages.
    pub uniques: usize,
    /// The templates of the stats, in English.
    pub stats: usize,
}

/// The names of the items, as the trade site gave them at one time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemNames {
    pub updated: SystemTime,
    /// Flattened, so that the cache keeps the shape of its version.
    #[serde(flatten)]
    names: PerLanguage<Names>,
    uniques: Vec<UniqueNames>,
}

impl ItemNames {
    /// The names given by the trade site at `updated`.
    #[must_use]
    pub fn new(
        updated: SystemTime,
        english: Names,
        french: Names,
        uniques: Vec<UniqueNames>,
    ) -> Self {
        Self {
            updated,
            names: PerLanguage { english, french },
            uniques,
        }
    }

    /// How long ago the trade site gave them; none for names dated in the future.
    #[must_use]
    pub fn age(&self, now: SystemTime) -> Duration {
        now.duration_since(self.updated).unwrap_or_default()
    }

    /// The number of names of each kind, for the log.
    #[must_use]
    pub fn counts(&self) -> NameCounts {
        NameCounts {
            exchange: self.names.english.exchange.len(),
            base_types: self.names.english.base_types.len(),
            uniques: self.uniques.len(),
            stats: self.names.english.stats.len(),
        }
    }

    /// The templates of the stats of the trade site in `language`.
    #[cfg(test)]
    #[must_use]
    pub fn stat_templates(&self, language: Language) -> &[StatTemplate] {
        &self.names.of(language).stats
    }

    /// Takes the templates of the stats out of the names, in English and in French: once
    /// indexed ([`crate::game_data::TradeStats`]), they would be kept twice.
    pub fn take_stat_templates(&mut self) -> PerLanguage<Vec<StatTemplate>> {
        PerLanguage {
            english: std::mem::take(&mut self.names.english.stats),
            french: std::mem::take(&mut self.names.french.stats),
        }
    }

    /// The id on the currency exchange of the item named `name` in `language`.
    #[must_use]
    pub fn exchange_id(&self, language: Language, name: &str) -> Option<&str> {
        self.names
            .of(language)
            .exchange
            .get(name)
            .map(String::as_str)
    }

    /// The English name of the unique named `name` in `language`.
    #[must_use]
    pub fn english_unique(&self, language: Language, name: &str) -> Option<&str> {
        self.uniques
            .iter()
            .find(|unique| unique.of(language).name == name)
            .map(|unique| unique.english.name.as_str())
    }

    /// The uniques whose base type is `base_type` in `language`, each name once: a unique
    /// can have a base in two versions (e.g. runemastered).
    #[must_use]
    pub fn uniques_of_base(&self, language: Language, base_type: &str) -> Vec<&UniqueNames> {
        let mut uniques: Vec<&UniqueNames> = Vec::new();
        for unique in &self.uniques {
            let seen = uniques
                .iter()
                .any(|other| other.english.name == unique.english.name);
            if unique.of(language).base_type == base_type && !seen {
                uniques.push(unique);
            }
        }
        uniques
    }

    /// The base type of the magic item named `name` in `language`: the longest base type
    /// its name holds as whole words, e.g. "Temple Maul" in "Crackling Temple Maul of the
    /// Brute".
    #[must_use]
    pub fn magic_base_type(&self, language: Language, name: &str) -> Option<&str> {
        self.names
            .of(language)
            .base_types
            .iter()
            .filter(|base_type| holds_words(name, base_type))
            .max_by_key(|base_type| base_type.len())
            .map(String::as_str)
    }
}

/// `text` holds `words` between spaces or at its ends, not inside a longer word.
fn holds_words(text: &str, words: &str) -> bool {
    !words.is_empty() && words::holds_whole(text, words, |character| character == ' ')
}

#[cfg(test)]
pub mod fixtures;
#[cfg(test)]
mod tests;
