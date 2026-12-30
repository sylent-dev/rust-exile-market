//! What the tests share of the prices: a history from its prices alone, the prices of a few
//! currencies, and the categories as the interface names them.

use std::time::SystemTime;

use super::currency_list::{NamedCategory, named_categories};
use super::{CurrencyPrice, DayPrice, History, Price, PriceList, Rates};
use crate::dates::Day;
use crate::i18n::Translator;
use crate::language::{Language, PerLanguage};
use crate::league::League;

/// The prices of `currencies`, each by its id with its price in Exalted Orbs, on 10 units.
pub fn price_list(currencies: &[(&str, f64)]) -> PriceList {
    PriceList {
        league: League::new("Standard"),
        updated: SystemTime::UNIX_EPOCH,
        rates: Rates {
            chaos: 20.0,
            divine: 400.0,
        },
        uniques: Vec::new(),
        currencies: currencies
            .iter()
            .map(|&(id, exalted)| CurrencyPrice {
                name: id.to_owned(),
                exchange_id: id.to_owned(),
                price: Price {
                    exalted,
                    quantity: 10,
                    history: None,
                },
            })
            .collect(),
    }
}

/// The prices of `currencies`, each by its id with its price in Exalted Orbs and those of its days
/// ([`history`]).
pub fn price_list_with_days(currencies: &[(&str, f64, &[Option<f64>])]) -> PriceList {
    let ids: Vec<(&str, f64)> = currencies
        .iter()
        .map(|&(id, exalted, _)| (id, exalted))
        .collect();
    let mut prices = price_list(&ids);
    for (currency, (_, _, days)) in prices.currencies.iter_mut().zip(currencies) {
        currency.price.history = history(days);
    }
    prices
}

/// The categories in the order of a player who reads `language`.
pub fn translated_categories(language: Language) -> Vec<NamedCategory> {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);
    named_categories(language, |category| PerLanguage {
        english: english.category(category),
        french: french.category(category),
    })
}

/// The history of `prices` in Exalted Orbs, that of 2026-12-28 first, on 10 units; 11 the day
/// before, 12 the one before it, and so on, so that no day passes for another.
pub fn history(prices: &[Option<f64>]) -> Option<History> {
    let days = prices
        .iter()
        .zip(0..)
        .map(|(price, days_ago): (_, u32)| {
            let date = format!("2026-12-{:02}", 28 - days_ago);
            price.map(|exalted| {
                let price = DayPrice {
                    exalted,
                    quantity: 10 + u64::from(days_ago),
                };
                (Day::parse(&date).expect("a day"), price)
            })
        })
        .collect();
    History::new(days)
}
