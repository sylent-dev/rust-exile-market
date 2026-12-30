//! The items of the currency exchange of the trade site, the currencies an offer may be
//! priced in: their icon, their names in English and French and their category in the game,
//! embedded from `assets/exchange/` (taken by `tools/exchange-icons`, see `docs/images.md`), so
//! that they show without a download.

mod category;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::language::{Language, PerLanguage};
pub use category::Category;
use category::Group;

include!(concat!(env!("OUT_DIR"), "/exchange_icons.rs"));

/// The names and groups of the icons, one item per line.
const INDEX: &str = include_str!("../assets/exchange/currencies.ndjson");

/// An item of the currency exchange.
#[derive(Debug, PartialEq, Eq)]
pub struct ExchangeCurrency {
    /// Its id on the trade site, e.g. `vaal`.
    pub id: String,
    /// Its category in the currency exchange of the game; none for a waystone alone.
    pub category: Option<Category>,
    /// The trade site no longer lists it: the game may still have it, or not.
    pub is_gone: bool,
    names: PerLanguage<String>,
    /// Its icon, a PNG.
    pub icon: &'static [u8],
}

impl ExchangeCurrency {
    /// Its name in `language`, e.g. `Vaal Orb`, `Orbe vaal`.
    #[must_use]
    pub fn name(&self, language: Language) -> &str {
        self.names.of(language)
    }
}

/// A line of `currencies.ndjson`.
#[derive(Deserialize)]
struct Entry {
    id: String,
    group: Group,
    english: String,
    french: String,
    #[serde(default, rename = "gone")]
    is_gone: bool,
}

static CURRENCIES: LazyLock<BTreeMap<String, ExchangeCurrency>> = LazyLock::new(|| read(INDEX));

/// The items of `index` that have an icon, by id.
fn read(index: &str) -> BTreeMap<String, ExchangeCurrency> {
    index
        .lines()
        .filter_map(|line| {
            let entry: Entry =
                serde_json::from_str(line).expect("assets/exchange/currencies.ndjson is valid");
            let icon = icon(&entry.id)?;
            Some((
                entry.id.clone(),
                ExchangeCurrency {
                    category: Category::of(&entry.id, entry.group, &entry.english),
                    id: entry.id,
                    is_gone: entry.is_gone,
                    names: PerLanguage {
                        english: entry.english,
                        french: entry.french,
                    },
                    icon,
                },
            ))
        })
        .collect()
}

/// The icon of the item `id`.
fn icon(id: &str) -> Option<&'static [u8]> {
    ICONS
        .binary_search_by(|(other, _)| (*other).cmp(id))
        .ok()
        .map(|index| ICONS[index].1)
}

/// The item named `name` in `language`.
#[must_use]
pub fn named(language: Language, name: &str) -> Option<&'static ExchangeCurrency> {
    CURRENCIES
        .values()
        .find(|currency| currency.name(language) == name)
}

/// Whether the application knows the item `id`, a waystone among them.
#[must_use]
pub fn known(id: &str) -> bool {
    CURRENCIES.contains_key(id)
}

/// The items the application knows, by id, the waystones among them.
#[cfg_attr(not(test), expect(dead_code, reason = "the Market tab, step 26d"))]
pub fn all() -> impl Iterator<Item = &'static ExchangeCurrency> {
    CURRENCIES.values()
}

/// The currency `id`, of a price or searched: one the application knows, never a waystone, which
/// isn't stackable: a price in waystones pollutes the market (owner's choice on 2026-11-01, see
/// specifications, Offers block).
#[must_use]
pub fn currency(id: &str) -> Option<&'static ExchangeCurrency> {
    CURRENCIES
        .get(id)
        .filter(|currency| currency.category.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_item_of_the_index_has_its_icon_and_every_icon_its_item() {
        assert_eq!(INDEX.lines().count(), ICONS.len());
        assert_eq!(CURRENCIES.len(), ICONS.len());
        assert!(ICONS.windows(2).all(|pair| pair[0].0 < pair[1].0));
        for (_, icon) in ICONS {
            assert!(icon.starts_with(b"\x89PNG"));
        }
    }

    #[test]
    fn the_orbs_of_the_prices_are_known_with_their_names() {
        for (id, english, french) in [
            ("exalted", "Exalted Orb", "Orbe exalté"),
            ("divine", "Divine Orb", "Orbe divin"),
            ("chaos", "Chaos Orb", "Orbe du chaos"),
            ("vaal", "Vaal Orb", "Orbe vaal"),
        ] {
            let currency = currency(id).unwrap();
            assert_eq!(currency.name(Language::English), english);
            assert_eq!(currency.name(Language::French), french);
        }
    }

    #[test]
    fn an_id_with_an_accent_finds_its_icon() {
        // Written by build.rs from the name of its file, the path most likely to break.
        let currency = currency("legacy-of-mjölner").unwrap();
        assert!(currency.icon.starts_with(b"\x89PNG"));
        assert_eq!(currency.name(Language::English), "Legacy of Mjölner");
    }

    #[test]
    fn the_names_have_no_space_around_them() {
        for currency in CURRENCIES.values() {
            for language in Language::ALL {
                let name = currency.name(language);
                assert!(!name.is_empty() && name.trim() == name, "{name:?}");
            }
        }
    }

    /// An item is found by its name ([`named`]).
    #[test]
    fn no_two_items_have_the_same_name() {
        for language in Language::ALL {
            let names: BTreeSet<&str> = all().map(|currency| currency.name(language)).collect();
            assert_eq!(names.len(), CURRENCIES.len(), "{language:?}");
        }
    }

    #[test]
    fn a_waystone_or_an_unknown_item_isnt_a_currency() {
        assert!(known("waystone-12"));
        assert!(!known("not-a-currency"));
        assert_eq!(currency("waystone-12"), None);
        assert_eq!(currency("not-a-currency"), None);
    }

    /// Recorded on 2026-12-29, the items gone from the trade site among them: a run of the tool
    /// that moves these numbers brings items whose category is to check on the page `moved` names.
    #[test]
    fn each_category_holds_its_items() {
        let recorded = [
            (Some(Category::Currency), 38),
            (Some(Category::Abyss), 25),
            (Some(Category::AtzirisTemple), 19),
            (Some(Category::Breach), 34),
            (Some(Category::Conquerors), 22),
            (Some(Category::Delirium), 30),
            (Some(Category::Essences), 84),
            (Some(Category::Expedition), 60),
            (Some(Category::Fragments), 28),
            (Some(Category::Idols), 36),
            (Some(Category::LineageGems), 76),
            (Some(Category::Ritual), 35),
            (Some(Category::Runes), 213),
            (Some(Category::SoulCores), 47),
            (Some(Category::UncutGems), 42),
            // The waystones.
            (None, 16),
        ];

        let counted = recorded.map(|(category, _)| {
            (
                category,
                all().filter(|item| item.category == category).count(),
            )
        });

        assert_eq!(counted, recorded);
        let categories: Vec<Category> = recorded.iter().filter_map(|(it, _)| *it).collect();
        assert_eq!(categories, Category::ALL);
        assert_eq!(
            counted.iter().map(|(_, count)| count).sum::<usize>(),
            all().count()
        );
    }

    /// An id the trade site no longer has, or whose group is right by now, would stay in the list
    /// unseen.
    #[test]
    fn each_item_the_game_puts_elsewhere_than_the_trade_site_is_in_the_index() {
        let entries = INDEX
            .lines()
            .map(|line| serde_json::from_str::<Entry>(line).expect("a line of the index"));
        let moved: Vec<Entry> = entries
            .filter(|entry| category::moved(&entry.id).is_some())
            .collect();

        assert_eq!(moved.len(), 27);
        for entry in moved {
            let by_group = Category::of_group(entry.group, &entry.english);
            assert_ne!(category::moved(&entry.id), by_group, "{}", entry.id);
        }
    }

    #[test]
    fn a_category_is_that_of_the_game_not_the_group_of_the_trade_site() {
        for (id, category) in [
            ("divine", Category::Currency),
            // Of the group Ritual.
            ("omen-of-whittling", Category::Ritual),
            ("omen-of-light", Category::Abyss),
            ("primate-idol", Category::Idols),
            // Of the group Vaal.
            ("soul-core-of-jiquani", Category::SoulCores),
            ("architects-orb", Category::AtzirisTemple),
            // Of the group Verisium.
            ("runic-alloy", Category::Expedition),
        ] {
            assert_eq!(
                currency(id).expect("an item").category,
                Some(category),
                "{id}"
            );
        }
    }

    #[test]
    fn an_item_gone_from_the_trade_site_is_known_as_such() {
        let is_gone = |id| currency(id).expect("an item").is_gone;

        assert_eq!(
            [is_gone("diallas-desire"), is_gone("divine")],
            [true, false]
        );
    }

    #[test]
    fn an_item_of_the_index_without_icon_is_unknown() {
        let index = concat!(
            r#"{"id":"vaal","group":"Currency","english":"Vaal Orb","french":"Orbe vaal"}"#,
            "\n",
            r#"{"id":"new-orb","group":"Currency","english":"New Orb","french":"Nouvel orbe"}"#,
        );
        let currencies = read(index);
        assert!(currencies.contains_key("vaal"));
        assert!(!currencies.contains_key("new-orb"));
    }
}
