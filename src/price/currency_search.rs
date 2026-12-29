//! The search of the Market tab: where a typed text is found in the names of a currency,
//! whatever their accents and their case.

use crate::exchange_currencies::ExchangeCurrency;
use crate::language::Language;

/// Where a text is found in the names of a currency, the best place first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// At the start of its name in the language of the player.
    NameStart,
    /// At the start of another word of that name.
    WordStart,
    /// Inside a word of that name, or anywhere in its name in another language.
    Elsewhere,
}

/// A text typed in the search, as it is compared with the names ([`plain`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchedText(String);

impl SearchedText {
    /// The text `typed` without the spaces around it; none when nothing is left.
    #[must_use]
    pub fn new(typed: &str) -> Option<Self> {
        let text = plain(typed.trim());
        (!text.is_empty()).then_some(Self(text))
    }

    /// Where the names of `currency` hold the text, for a player who reads `language`.
    #[must_use]
    pub fn place(&self, currency: &ExchangeCurrency, language: Language) -> Option<Place> {
        self.place_in(currency.name(language)).or_else(|| {
            Language::ALL
                .into_iter()
                .any(|other| self.place_in(currency.name(other)).is_some())
                .then_some(Place::Elsewhere)
        })
    }

    /// Where `name` holds the text.
    fn place_in(&self, name: &str) -> Option<Place> {
        let name = plain(name);
        let text = self.0.as_str();
        if name.starts_with(text) {
            Some(Place::NameStart)
        } else if word_starts(&name).any(|start| name[start..].starts_with(text)) {
            Some(Place::WordStart)
        } else {
            name.contains(text).then_some(Place::Elsewhere)
        }
    }
}

/// Where the words of `name` start: "Orbe d'augmentation" has three.
fn word_starts(name: &str) -> impl Iterator<Item = usize> {
    name.char_indices()
        .map(|(start, _)| start)
        .filter(|&start| {
            name[start..].starts_with(char::is_alphanumeric)
                && !name[..start].ends_with(char::is_alphanumeric)
        })
}

/// `text` in lower case, its letters without their accents and its apostrophes straight: a
/// player types "ame" for "âme", and "coeur" for "Cœur".
fn plain(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    for letter in text.chars().flat_map(char::to_lowercase) {
        match letter {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => plain.push('a'),
            'ç' => plain.push('c'),
            'è' | 'é' | 'ê' | 'ë' => plain.push('e'),
            'ì' | 'í' | 'î' | 'ï' => plain.push('i'),
            'ñ' => plain.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => plain.push('o'),
            'ù' | 'ú' | 'û' | 'ü' => plain.push('u'),
            'ý' | 'ÿ' => plain.push('y'),
            'æ' => plain.push_str("ae"),
            'œ' => plain.push_str("oe"),
            '’' => plain.push('\''),
            // An accent apart from its letter, as macOS writes some texts.
            '\u{300}'..='\u{36f}' => {}
            _ => plain.push(letter),
        }
    }
    plain
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exchange_currencies;

    fn place_in(typed: &str, name: &str) -> Option<Place> {
        SearchedText::new(typed).expect("a text").place_in(name)
    }

    #[test]
    fn a_name_is_found_whatever_the_accents_and_the_case() {
        for (typed, name) in [
            ("eclat", "Éclat de transmutation"),
            ("ÉCLAT", "Éclat de transmutation"),
            // The accent apart from its letter.
            ("e\u{301}clat", "Éclat de transmutation"),
            ("medaille d'arjun", "Médaille d’Arjun"),
            ("médaille d’arjun", "Médaille d’Arjun"),
            (" legacy of mjolner ", "Legacy of Mjölner"),
        ] {
            assert_eq!(place_in(typed, name), Some(Place::NameStart), "{typed:?}");
        }
        for typed in ["coeur", "cœur"] {
            assert_eq!(
                place_in(typed, "Rune de Sauvegarde du Cœur"),
                Some(Place::WordStart),
                "{typed:?}"
            );
        }
    }

    #[test]
    fn a_text_is_placed_at_the_start_of_the_name_then_of_a_word_then_elsewhere() {
        for (typed, name, place) in [
            ("orb", "Orb of Annulment", Some(Place::NameStart)),
            ("orb of ann", "Orb of Annulment", Some(Place::NameStart)),
            ("ann", "Orb of Annulment", Some(Place::WordStart)),
            ("of ann", "Orb of Annulment", Some(Place::WordStart)),
            ("aug", "Orbe d'augmentation", Some(Place::WordStart)),
            (
                "veste",
                "Héritage de « Veste de ronces »",
                Some(Place::WordStart),
            ),
            ("ment", "Orb of Annulment", Some(Place::Elsewhere)),
            // Inside a word first, then at the start of another one.
            ("al", "Vaal Alloy", Some(Place::WordStart)),
            ("divine", "Orb of Annulment", None),
        ] {
            assert_eq!(place_in(typed, name), place, "{typed:?} in {name:?}");
        }
    }

    #[test]
    fn a_name_in_another_language_is_found_after_those_of_the_player() {
        let annulment = exchange_currencies::shown("annul").expect("the Orb of Annulment");
        let place = |typed, language| {
            SearchedText::new(typed)
                .expect("a text")
                .place(annulment, language)
        };

        assert_eq!(annulment.name(Language::French), "Orbe d'annulation");
        assert_eq!(place("orb of", Language::English), Some(Place::NameStart));
        assert_eq!(place("orb of", Language::French), Some(Place::Elsewhere));
        assert_eq!(place("annula", Language::French), Some(Place::WordStart));
        assert_eq!(place("annula", Language::English), Some(Place::Elsewhere));
        assert_eq!(place("divine", Language::English), None);
    }

    #[test]
    fn a_blank_text_searches_nothing() {
        assert_eq!(SearchedText::new(""), None);
        assert_eq!(SearchedText::new("  "), None);
    }

    /// A letter of a new item that [`plain`] doesn't know would hide it from a player who types
    /// it without its accent.
    #[test]
    fn every_letter_of_the_names_can_be_typed_without_an_accent() {
        for currency in exchange_currencies::all() {
            for language in Language::ALL {
                let name = plain(currency.name(language));
                assert!(
                    name.chars()
                        .all(|letter| !letter.is_alphabetic() || letter.is_ascii()),
                    "{name:?}"
                );
            }
        }
    }
}
