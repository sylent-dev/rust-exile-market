//! What the tests share of the prices: a history from its prices alone.

use super::{DayPrice, History};
use crate::dates::Day;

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
