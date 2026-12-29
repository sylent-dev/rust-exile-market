//! The search of the Market tab: the currencies a typed text finds, by their name or by that of
//! their category, whatever the accents, the case and the punctuation.

use super::currency_list::{ListedCurrency, NamedCategory};
use crate::exchange_currencies::{Category, ExchangeCurrency};
use crate::language::{Language, PerLanguage};
use crate::plain_text::comparable;

/// The currencies a text finds, in the order of the rows.
#[derive(Debug, PartialEq)]
pub struct Found<'a> {
    /// Those found by their name, the best place first.
    pub by_name: Vec<ListedCurrency<'a>>,
    /// The others of each category found by its name; no category without any.
    pub by_category: Vec<(Category, Vec<ListedCurrency<'a>>)>,
}

/// Where a text is found in the names of a currency, the best place first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    /// At the start of its name in the language of the player.
    NameStart,
    /// At the start of another word of that name.
    WordStart,
    /// Inside a word of that name, or anywhere in its name in another language.
    Elsewhere,
}

/// A text typed in the search, as it is compared with the names ([`comparable`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchedText(String);

impl SearchedText {
    /// The text `typed`; none without a letter nor a digit.
    #[must_use]
    pub fn new(typed: &str) -> Option<Self> {
        let text = comparable(typed);
        (!text.is_empty()).then_some(Self(text))
    }

    /// What the text finds among `currencies` and `categories`, both in the order of the Market
    /// tab, which is kept within a place, for a player who reads `language`. Each call reads
    /// every name: to call when the text or the prices change, not at every frame.
    #[must_use]
    pub fn find<'a>(
        &self,
        currencies: &[ListedCurrency<'a>],
        categories: &[NamedCategory],
        language: Language,
    ) -> Found<'a> {
        let mut by_name = Vec::new();
        let mut others = Vec::new();
        for &listed in currencies {
            match self.place(listed.currency, language) {
                Some(place) => by_name.push((place, listed)),
                None => others.push(listed),
            }
        }
        by_name.sort_by_key(|(place, _)| *place);
        let by_category = categories
            .iter()
            .filter(|named| self.starts_a_word_of(&named.names))
            .map(|named| {
                let category = named.category;
                let rest = others.iter().filter(|listed| listed.category == category);
                (category, rest.copied().collect::<Vec<_>>())
            })
            .filter(|(_, rest)| !rest.is_empty())
            .collect();
        Found {
            by_name: by_name.into_iter().map(|(_, listed)| listed).collect(),
            by_category,
        }
    }

    /// Whether a word of the name of a category starts with the text, in any language: inside a
    /// word, two letters would bring whole categories.
    fn starts_a_word_of(&self, names: &PerLanguage<String>) -> bool {
        Language::ALL.into_iter().any(|language| {
            matches!(
                self.place_in(names.of(language)),
                Some(Place::NameStart | Place::WordStart)
            )
        })
    }

    /// Where the names of `currency` hold the text, for a player who reads `language`.
    fn place(&self, currency: &ExchangeCurrency, language: Language) -> Option<Place> {
        self.place_in(currency.name(language)).or_else(|| {
            Language::ALL
                .into_iter()
                .filter(|other| *other != language)
                .any(|other| self.place_in(currency.name(other)).is_some())
                .then_some(Place::Elsewhere)
        })
    }

    /// Where `name` holds the text.
    fn place_in(&self, name: &str) -> Option<Place> {
        let name = comparable(name);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exchange_currencies;
    use crate::price::fixtures::translated_categories;

    /// The currencies `ids`, without a price, in this order.
    fn listed(ids: &[&str]) -> Vec<ListedCurrency<'static>> {
        ids.iter()
            .map(|id| {
                let currency = exchange_currencies::shown(id).expect("a currency");
                ListedCurrency {
                    currency,
                    category: currency.category.expect("a category"),
                    price: None,
                }
            })
            .collect()
    }

    /// What `typed` finds among `ids`: the ids found by their name, then by their category.
    fn found(
        typed: &str,
        ids: &[&str],
        language: Language,
    ) -> (Vec<&'static str>, Vec<(Category, Vec<&'static str>)>) {
        let found = SearchedText::new(typed).expect("a text").find(
            &listed(ids),
            &translated_categories(language),
            language,
        );
        let ids = |rows: Vec<ListedCurrency<'static>>| {
            rows.iter().map(|row| row.currency.id.as_str()).collect()
        };
        let by_category = found.by_category.into_iter();
        (
            ids(found.by_name),
            by_category
                .map(|(category, rest)| (category, ids(rest)))
                .collect(),
        )
    }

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

    /// An apostrophe of a French name separates two words, unlike the others: it is typed.
    #[test]
    fn every_name_is_found_typed_without_its_punctuation() {
        let spaced = |name: &str, kept: &[char]| {
            name.replace(
                |letter: char| !letter.is_alphanumeric() && !kept.contains(&letter),
                " ",
            )
        };
        for currency in exchange_currencies::all() {
            let english = currency.name(Language::English);
            let typed = spaced(&english.replace(['\'', '’'], ""), &[]);
            assert_eq!(place_in(&typed, english), Some(Place::NameStart), "{typed}");
            let french = currency.name(Language::French);
            let typed = spaced(french, &['\'', '’']);
            assert_eq!(place_in(&typed, french), Some(Place::NameStart), "{typed}");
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
    fn the_names_are_found_by_place_then_in_the_order_of_the_list() {
        let ids = [
            // "Orb of Transmutation", inside a word.
            "transmute",
            "omen-of-dextral-annulment",
            "annul",
            "divine",
            "ancient-rib",
        ];

        assert_eq!(
            found("an", &ids, Language::English),
            (
                vec![
                    "ancient-rib",
                    "omen-of-dextral-annulment",
                    "annul",
                    "transmute"
                ],
                Vec::new()
            )
        );
    }

    #[test]
    fn the_places_are_those_of_the_language_of_the_player() {
        let ids = ["divine", "annul"];

        // "Orb of Annulment" alone starts with it in English, both "Orbe" in French.
        assert_eq!(found("orb", &ids, Language::English).0, ["annul", "divine"]);
        assert_eq!(found("orb", &ids, Language::French).0, ["divine", "annul"]);
    }

    #[test]
    fn the_categories_found_keep_the_order_of_the_tab() {
        assert_eq!(
            found("c", &["mark-of-silas", "divine"], Language::English),
            (
                Vec::new(),
                vec![
                    (Category::Currency, vec!["divine"]),
                    (Category::Conquerors, vec!["mark-of-silas"]),
                ]
            )
        );
    }

    #[test]
    fn a_category_gives_the_rest_of_its_currencies_after_the_names() {
        let ids = [
            "omen-of-whittling",
            "ritualistic-reliquary-key",
            "divine",
            "omen-of-light",
            "an-audience-with-the-king",
        ];
        let ritual = vec!["omen-of-whittling", "an-audience-with-the-king"];

        assert_eq!(
            found("ritu", &ids, Language::English),
            (
                vec!["ritualistic-reliquary-key"],
                vec![(Category::Ritual, ritual.clone())]
            )
        );
        // In the other language too, by a word of the name, never inside one.
        assert_eq!(
            found("rituel", &ids, Language::English).1,
            [(Category::Ritual, ritual)]
        );
        assert_eq!(found("itual", &ids, Language::English).1, []);
    }

    #[test]
    fn a_currency_found_by_its_name_isnt_repeated_under_its_category() {
        let ids = [
            "soul-core-of-jiquani",
            "uncut-skill-gem-1",
            "diallas-desire",
        ];

        assert_eq!(
            found("gem", &ids, Language::English),
            (
                vec!["uncut-skill-gem-1"],
                vec![(Category::LineageGems, vec!["diallas-desire"])]
            )
        );
        // A category whose currencies are all found by their name isn't listed.
        assert_eq!(
            found("soul core", &ids, Language::English),
            (vec!["soul-core-of-jiquani"], Vec::new())
        );
    }

    #[test]
    fn a_blank_text_searches_nothing() {
        assert_eq!(SearchedText::new(""), None);
        assert_eq!(SearchedText::new("  "), None);
        assert_eq!(SearchedText::new(" (' "), None);
    }
}
