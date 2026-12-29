//! The currencies of a league, as the Market tab lists them: those with a price, and those the
//! trade site still lists without one; and their categories, in the order of the tab.

use std::cmp::Ordering;
use std::collections::HashMap;

use super::{CurrencyPrice, PriceList};
use crate::exchange_currencies::{self, Category, ExchangeCurrency};
use crate::language::{Language, PerLanguage};
use crate::plain_text::comparable;

/// A currency of a league.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ListedCurrency<'a> {
    pub currency: &'static ExchangeCurrency,
    pub category: Category,
    /// None when nobody exchanged it lately.
    pub price: Option<&'a CurrencyPrice>,
}

impl ListedCurrency<'_> {
    /// The worth of its units exchanged in the last hour, in Exalted Orbs, at its usual price;
    /// none without a price. At the price of the hour, a Lesser Essence of Battle, worth about 2
    /// and read once at 25,686, came second of the Essences on ten units (2026-12-29).
    fn exchanged_worth(&self) -> Option<f64> {
        self.price
            .map(|CurrencyPrice { price, .. }| f64::from(price.quantity) * price.usual_exalted())
    }
}

/// The order from the most worth, those without a worth last.
fn from_the_most_worth(one: Option<f64>, other: Option<f64>) -> Ordering {
    match (one, other) {
        (Some(one), Some(other)) => other.total_cmp(&one),
        (one, other) => other.is_some().cmp(&one.is_some()),
    }
}

/// A category with its name in each language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedCategory {
    pub category: Category,
    pub names: PerLanguage<String>,
}

/// The categories, each with the names `names` gives, in the order of the Market tab: Currency,
/// the most looked at, then the others from A to Z in `language`, that of the player.
pub fn named_categories(
    language: Language,
    names: impl Fn(Category) -> PerLanguage<String>,
) -> Vec<NamedCategory> {
    let mut categories = Category::ALL.map(|category| NamedCategory {
        category,
        names: names(category),
    });
    categories.sort_by_cached_key(|named| {
        let is_after_currency = named.category != Category::Currency;
        (is_after_currency, comparable(named.names.of(language)))
    });
    categories.into()
}

/// The currencies of the league of `prices`, from the most exchanged, then those without a price.
/// An item gone from the trade site is listed with a price alone: without any, the game most
/// likely no longer has it (72 on 2026-12-29, 63 of them the runes named "Legacy of…"). But a
/// lineage gem always is: the trade site lists none of them, those the game has included. A
/// currency priced but not embedded yet is left out, as its offers are, until
/// `tools/exchange-icons` runs again. Each call sorts them all: to call when the prices change,
/// not at every frame.
#[must_use]
pub fn listed(prices: &PriceList) -> Vec<ListedCurrency<'_>> {
    let prices: HashMap<&str, &CurrencyPrice> = prices
        .currencies
        .iter()
        .map(|price| (price.exchange_id.as_str(), price))
        .collect();
    let mut currencies: Vec<(Option<f64>, ListedCurrency<'_>)> = exchange_currencies::all()
        .filter_map(|currency| {
            let listed = ListedCurrency {
                currency,
                category: currency.category?,
                price: prices.get(currency.id.as_str()).copied(),
            };
            let is_in_game = !currency.is_gone || listed.category == Category::LineageGems;
            (listed.price.is_some() || is_in_game).then(|| (listed.exchanged_worth(), listed))
        })
        .collect();
    currencies.sort_by(|(one, _), (other, _)| from_the_most_worth(*one, *other));
    currencies.into_iter().map(|(_, listed)| listed).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::price::fixtures::{history, price_list, translated_categories};

    #[test]
    fn the_categories_go_from_a_to_z_in_the_language_of_the_player_after_currency() {
        let order = |language| {
            translated_categories(language)
                .into_iter()
                .map(|named| named.names.of(language).clone())
                .collect::<Vec<String>>()
        };

        assert_eq!(
            order(Language::English),
            [
                "Currency",
                "Abyss",
                "Atziri's Temple",
                "Breach",
                "Conquerors",
                "Delirium",
                "Essences",
                "Expedition",
                "Fragments",
                "Idols",
                "Lineage Gems",
                "Ritual",
                "Runes",
                "Soul Cores",
                "Uncut Gems",
            ]
        );
        assert_eq!(
            order(Language::French),
            [
                "Monnaie",
                "Abysse",
                "Brèche",
                "Conquérants",
                "Délire",
                "Essences",
                "Expédition",
                "Fragments",
                "Gemmes brutes",
                "Gemmes de lignée",
                "Idoles",
                "Noyaux d'âme",
                "Rituel",
                "Runes",
                "Temple d'Atziri",
            ]
        );
    }

    #[test]
    fn an_accent_doesnt_move_a_category() {
        let categories = named_categories(Language::French, |category| {
            let name = match category {
                Category::Abyss => "Éclats",
                Category::Breach => "Zone",
                _ => "Autre",
            };
            PerLanguage {
                english: String::new(),
                french: name.to_owned(),
            }
        });

        let last: Vec<Category> = categories.iter().map(|named| named.category).collect();
        assert_eq!(last[13..], [Category::Abyss, Category::Breach]);
    }

    #[test]
    fn a_currency_is_listed_with_a_price_or_while_the_trade_site_lists_it() {
        let prices = price_list(&[
            ("divine", 400.0),
            // Gone from the trade site, still exchanged in the game.
            ("diallas-desire", 57_788.0),
            // A waystone isn't exchanged; a currency of tomorrow isn't embedded.
            ("waystone-15", 1.0),
            ("orb-of-tomorrow", 1.0),
        ]);

        let listed = listed(&prices);

        let price_of = |id: &str| {
            listed
                .iter()
                .find(|listed| listed.currency.id == id)
                .map(|listed| {
                    (
                        listed.category,
                        listed.price.map(|price| price.price.exalted),
                    )
                })
        };
        assert_eq!(price_of("divine"), Some((Category::Currency, Some(400.0))));
        assert_eq!(
            price_of("diallas-desire"),
            Some((Category::LineageGems, Some(57_788.0)))
        );
        // Listed by the trade site, not exchanged lately.
        assert_eq!(price_of("chaos"), Some((Category::Currency, None)));
        // Of the lineage gems, none of which the trade site lists.
        assert_eq!(
            price_of("tuls-stillness"),
            Some((Category::LineageGems, None))
        );
        // Gone, without a price.
        assert_eq!(price_of("legacy-of-mjölner"), None);
        assert_eq!(price_of("waystone-15"), None);
        assert_eq!(price_of("orb-of-tomorrow"), None);
    }

    /// The worth at the price of the hour, the units alone and the usual price alone each give
    /// another order.
    #[test]
    fn the_currencies_come_from_the_most_exchanged_at_their_usual_price() {
        let mut prices = price_list(&[
            ("lesser-essence-of-battle", 25_686.0),
            ("chaos", 28.0),
            ("mirror", 200_000.0),
            ("divine", 423.0),
            ("vaal", 2.0),
        ]);
        let units_and_days = [
            (10, vec![Some(6356.4), Some(1.5), Some(1.0)]),
            (20_000, vec![Some(28.0)]),
            (1, vec![Some(200_000.0)]),
            (5000, vec![Some(423.0)]),
            // Priced, but not exchanged in the last hour.
            (0, vec![Some(2.0)]),
        ];
        for (currency, (units, days)) in prices.currencies.iter_mut().zip(units_and_days) {
            currency.price.quantity = units;
            currency.price.history = history(&days);
        }

        let listed = listed(&prices);

        let first: Vec<&str> = listed
            .iter()
            .take(5)
            .map(|listed| listed.currency.id.as_str())
            .collect();
        assert_eq!(
            first,
            [
                "divine",
                "chaos",
                "mirror",
                "lesser-essence-of-battle",
                "vaal"
            ]
        );
        // Then those without a price.
        assert!(listed[5..].iter().all(|listed| listed.price.is_none()));
    }
}
