//! The search of the offers of an item of the currency exchange: listed among the items, since
//! the trade site asks for an account on its currency exchange (`docs/trade-site-usage.md`).

use super::query::{CurrencyQuery, Query};
use super::search::Search;
use crate::exchange_currencies;
use crate::language::Language;
use crate::league::League;
use crate::price::offers_floor::offers_floor;
use crate::price::{Orb, PriceList};

/// The search in `league` of the offers of the item of the currency exchange `id`, from its
/// floor among the `prices` of the league, or at any price without one there; none when it
/// can't be searched ([`searched_name`]).
#[must_use]
pub fn search(league: &League, id: &str, prices: Option<&PriceList>) -> Option<Search> {
    let name = searched_name(id, prices)?.to_owned();
    let floor = prices.and_then(|prices| Some(offers_floor(prices, prices.currency(id)?)));
    Some(Search {
        language: Language::English,
        league: league.clone(),
        query: Query::Currency(CurrencyQuery { name, floor }),
    })
}

/// The name the item of the currency exchange `id` is searched by, on the English trade site
/// whatever the language of the player: its list of items holds the English name of every
/// currency priced on 2026-12-30, and lacks the French name of 14 of them. That of the price
/// database for an item added since the icons were taken. None for the Exalted Orb, which isn't
/// offered near its price, a small part of a Divine Orb, nor for an item without a name.
#[must_use]
pub fn searched_name<'a>(id: &str, prices: Option<&'a PriceList>) -> Option<&'a str> {
    if Orb::of(id) == Some(Orb::Exalted) {
        return None;
    }
    exchange_currencies::shown(id)
        .map(|currency| currency.name(Language::English))
        .or_else(|| Some(prices?.currency(id)?.name.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::price::fixtures::price_list;
    use crate::price::offers_floor::OffersFloor;

    /// The name searched and the floor of the currency `id` in Standard among `prices`.
    fn query(id: &str, prices: Option<&PriceList>) -> Option<CurrencyQuery> {
        let search = search(&League::new("Standard"), id, prices)?;
        assert_eq!(search.language, Language::English);
        assert_eq!(search.league, League::new("Standard"));
        match search.query {
            Query::Currency(query) => Some(query),
            query @ Query::Items(_) => panic!("a search of a currency: {query:?}"),
        }
    }

    #[test]
    fn a_currency_is_searched_by_its_english_name_from_its_floor() {
        let prices = price_list(&[("uncut-spirit-gem-19", 48.0)]);
        assert_eq!(
            query("uncut-spirit-gem-19", Some(&prices)),
            Some(CurrencyQuery {
                name: "Uncut Spirit Gem (Level 19)".to_owned(),
                floor: Some(OffersFloor {
                    orb: Orb::Chaos,
                    amount: 1.2
                }),
            })
        );
    }

    #[test]
    fn a_currency_without_a_price_is_searched_at_any_price() {
        let any_price = Some(CurrencyQuery {
            name: "Divine Orb".to_owned(),
            floor: None,
        });
        assert_eq!(query("divine", Some(&price_list(&[]))), any_price);
        assert_eq!(query("divine", None), any_price);
    }

    #[test]
    fn the_exalted_orb_isnt_searched() {
        let prices = price_list(&[("exalted", 1.0)]);
        assert_eq!(query("exalted", Some(&prices)), None);
        assert_eq!(query("exalted", None), None);
    }

    /// The price database wrote one name otherwise on 2026-12-30: Rune of Acrobatics.
    #[test]
    fn the_name_of_the_trade_site_comes_before_that_of_the_price_database() {
        let id = exchange_currencies::id_named(Language::English, "Rune of Liberation")
            .expect("a rune of the exchange");
        let mut prices = price_list(&[(id, 10.0), ("new-orb", 10.0)]);
        prices.currencies[0].name = "Rune of Acrobatics".to_owned();
        prices.currencies[1].name = "New Orb".to_owned();

        assert_eq!(searched_name(id, Some(&prices)), Some("Rune of Liberation"));
        // Added by a patch: the application has no name of its own yet.
        assert_eq!(searched_name("new-orb", Some(&prices)), Some("New Orb"));
        assert_eq!(searched_name("new-orb", None), None);
    }
}
