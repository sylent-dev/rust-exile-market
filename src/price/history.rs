//! The daily prices of an item, as the price database cuts the days: those of UTC, the last
//! one under way, so that it is never compared as it is with a whole day.

use serde::{Deserialize, Serialize};

use crate::dates::Day;

/// The price of an item on one day.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DayPrice {
    /// The average price of the day, in Exalted Orbs.
    pub exalted: f64,
    /// The units of a currency exchanged that day (423 million Chaos Orbs on 2026-12-27), or
    /// the offers of a unique; 0 when the price database doesn't give it.
    pub quantity: u64,
}

/// The prices of the last days, one of them at least.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct History {
    /// The day under way when the prices were read.
    today: Day,
    /// The price of each day, today first; `None` for a day without price.
    days: Vec<Option<DayPrice>>,
}

impl History {
    /// The history of `days`, each with its date, the most recent first, `None` for a day
    /// without price, which keeps its place; none without any price.
    #[must_use]
    pub fn new(days: Vec<Option<(Day, DayPrice)>>) -> Option<Self> {
        let (days_ago, day) = days
            .iter()
            .zip(0..)
            .find_map(|(day, days_ago)| day.map(|(day, _)| (days_ago, day)))?;
        Some(Self {
            today: day.after(days_ago),
            days: days
                .into_iter()
                .map(|day| day.map(|(_, price)| price))
                .collect(),
        })
    }

    /// The prices known, the most recent first, each with how many days ago it was.
    pub fn prices(&self) -> impl Iterator<Item = (u32, DayPrice)> {
        self.days
            .iter()
            .zip(0..)
            .filter_map(|(day, days_ago)| day.map(|price| (days_ago, price)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The price of `exalted` on the day written `date`.
    fn on(date: &str, exalted: f64) -> (Day, DayPrice) {
        let price = DayPrice {
            exalted,
            quantity: 5,
        };
        (Day::parse(date).expect("a day"), price)
    }

    #[test]
    fn a_day_without_price_keeps_its_place() {
        let history = History::new(vec![
            None,
            Some(on("2026-12-31", 3.0)),
            None,
            Some(on("2026-12-29", 1.0)),
        ])
        .expect("a history");

        assert_eq!(Some(history.today), Day::parse("2027-01-01"));
        let prices: Vec<(u32, f64)> = history
            .prices()
            .map(|(days_ago, price)| (days_ago, price.exalted))
            .collect();
        assert_eq!(prices, [(1, 3.0), (3, 1.0)]);
    }

    #[test]
    fn without_any_price_there_is_no_history() {
        assert_eq!(History::new(vec![None, None]), None);
        assert_eq!(History::new(Vec::new()), None);
    }
}
