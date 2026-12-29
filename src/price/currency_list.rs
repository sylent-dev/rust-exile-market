//! The currencies of a league, as the Market tab lists them: those with a price, and those the
//! trade site still lists without one.

use std::collections::HashMap;

use super::{CurrencyPrice, PriceList};
use crate::exchange_currencies::{self, Category, ExchangeCurrency};

/// A currency of a league.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ListedCurrency<'a> {
    pub currency: &'static ExchangeCurrency,
    pub category: Category,
    /// None when nobody exchanged it lately.
    pub price: Option<&'a CurrencyPrice>,
}

impl ListedCurrency<'_> {
    /// The worth of its units exchanged in the last hour, in Exalted Orbs, at its usual price: at
    /// that of the hour, a Lesser Essence of Battle read once at 25,686 ex for 2 came second of
    /// the Essences on ten units (2026-12-29).
    fn exchanged_worth(&self) -> f64 {
        self.price.map_or(0.0, |CurrencyPrice { price, .. }| {
            f64::from(price.quantity) * price.usual_exalted()
        })
    }
}

/// The currencies of the league of `prices`, from the most exchanged. An item gone from the trade site is listed
/// with a price alone: without any, the game most likely no longer has it (72 on 2026-12-29, 63 of
/// them the runes named "Legacy of…"). But a lineage gem always is: the trade site lists none of
/// them, those the game has included. A currency priced but not embedded yet is left out,
/// as its offers are, until `tools/exchange-icons` runs again.
#[must_use]
pub fn listed(prices: &PriceList) -> Vec<ListedCurrency<'_>> {
    let prices: HashMap<&str, &CurrencyPrice> = prices
        .currencies
        .iter()
        .map(|price| (price.exchange_id.as_str(), price))
        .collect();
    let mut currencies: Vec<ListedCurrency<'_>> = exchange_currencies::all()
        .filter_map(|currency| {
            let listed = ListedCurrency {
                currency,
                category: currency.category?,
                price: prices.get(currency.id.as_str()).copied(),
            };
            let is_in_game = !currency.is_gone || listed.category == Category::LineageGems;
            (listed.price.is_some() || is_in_game).then_some(listed)
        })
        .collect();
    currencies.sort_by(|one, other| other.exchanged_worth().total_cmp(&one.exchanged_worth()));
    currencies
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::price::fixtures::{history, price_list};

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
        ]);
        let units_and_days = [
            (10, vec![Some(6356.4), Some(1.5), Some(1.0)]),
            (20_000, vec![Some(28.0)]),
            (1, vec![Some(200_000.0)]),
            (5000, vec![Some(423.0)]),
        ];
        for (currency, (units, days)) in prices.currencies.iter_mut().zip(units_and_days) {
            currency.price.quantity = units;
            currency.price.history = history(&days);
        }

        let listed = listed(&prices);

        let first: Vec<&str> = listed
            .iter()
            .take(4)
            .map(|listed| listed.currency.id.as_str())
            .collect();
        assert_eq!(
            first,
            ["divine", "chaos", "mirror", "lesser-essence-of-battle"]
        );
        // Then those without a price.
        assert!(listed[4..].iter().all(|listed| listed.price.is_none()));
    }
}
