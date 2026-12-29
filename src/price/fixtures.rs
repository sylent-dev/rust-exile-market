//! What the tests share of the prices: a history from its prices alone, and the prices of a few
//! currencies.

use std::time::SystemTime;

use super::{CurrencyPrice, DayPrice, History, Price, PriceList, Rates};
use crate::dates::Day;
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

/// The history of `prices` in Exalted Orbs, that of 2026-12-28 first, on 10 units a day.
pub fn history(prices: &[Option<f64>]) -> Option<History> {
    let days = prices
        .iter()
        .zip(0..)
        .map(|(price, days_ago): (_, u32)| {
            let date = format!("2026-12-{:02}", 28 - days_ago);
            price.map(|exalted| {
                let price = DayPrice {
                    exalted,
                    quantity: 10,
                };
                (Day::parse(&date).expect("a day"), price)
            })
        })
        .collect();
    History::new(days)
}
