//! The daily prices of an item, as the price database cuts the days: those of UTC, the last
//! one under way, so that it is never compared as it is with a whole day.

use serde::{Deserialize, Serialize};

use crate::dates::Day;

/// The price of an item on one day.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DayPrice {
    /// The average price of the day, in Exalted Orbs, above 0.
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
    /// without price, which keeps its place; none without any price. A price whose date
    /// contradicts its place is left out.
    #[must_use]
    pub fn new(days: Vec<Option<(Day, DayPrice)>>) -> Option<Self> {
        let (days_ago, day) = days
            .iter()
            .zip(0..)
            .find_map(|(day, days_ago)| day.map(|(day, _)| (days_ago, day)))?;
        let today = day.after(days_ago);
        let days = days
            .into_iter()
            .zip(0..)
            .map(|(day, days_ago)| {
                let (day, price) = day?;
                (day.after(days_ago) == today).then_some(price)
            })
            .collect();
        Some(Self { today, days })
    }

    /// The day under way when the prices were read.
    #[must_use]
    pub fn today(&self) -> Day {
        self.today
    }

    /// The units exchanged on the day `days_ago`; 0 when the price database doesn't give it.
    #[must_use]
    pub fn units(&self, days_ago: u32) -> u64 {
        self.prices()
            .find(|(other, _)| *other == days_ago)
            .map_or(0, |(_, day)| day.quantity)
    }

    /// The prices known, the most recent first, each with how many days ago it was.
    pub fn prices(&self) -> impl Iterator<Item = (u32, DayPrice)> {
        self.days
            .iter()
            .zip(0..)
            .filter_map(|(day, days_ago)| day.map(|price| (days_ago, price)))
    }

    /// The price on the day that was `days_ago` in `other`: a refresh over midnight reads some
    /// histories before the new day and the others after it.
    fn on_the_day_of(&self, other: &Self, days_ago: u32) -> Option<DayPrice> {
        self.prices()
            .find(|(own_days_ago, _)| {
                self.today.after(days_ago) == other.today.after(*own_days_ago)
            })
            .map(|(_, price)| price)
    }

    /// The prices known in the orb whose history is `orb`, the most recent first, each with how
    /// many days ago it was: none on a day where that of the orb isn't known.
    pub fn in_orb(&self, orb: &Self) -> impl Iterator<Item = (u32, f64)> {
        self.prices().filter_map(|(days_ago, price)| {
            let orb = orb.on_the_day_of(self, days_ago)?;
            Some((days_ago, price.exalted / orb.exalted))
        })
    }

    /// The median price of the last `days` days, today included, in Exalted Orbs ([`median`]).
    pub fn median(&self, days: u32) -> Option<f64> {
        median(
            self.prices()
                .map(|(days_ago, price)| (days_ago, price.exalted)),
            days,
        )
    }
}

/// The median of the daily `prices` of the last `days` days, today included, each with how many
/// days ago it was; none without a price among them. Of two in the middle, the lower one: a wrong
/// price is most often too high. Of the 4,410 daily prices poe2scout gave for the currencies of
/// Conquerors of Wraeclast on 2026-12-29, 29 were five times the median of their week or more, 13
/// a fifth or less.
pub fn median(prices: impl IntoIterator<Item = (u32, f64)>, days: u32) -> Option<f64> {
    let mut prices: Vec<f64> = prices
        .into_iter()
        .filter(|(days_ago, _)| *days_ago < days)
        .map(|(_, price)| price)
        .collect();
    prices.sort_by(f64::total_cmp);
    let middle = prices.len().checked_sub(1)? / 2;
    prices.get(middle).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::price::fixtures::history;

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

    /// Rather an empty day than a price under a wrong date.
    #[test]
    fn a_price_whose_date_contradicts_its_place_is_left_out() {
        let history = History::new(vec![
            Some(on("2026-12-31", 3.0)),
            // December 30 is missing, without a `None` in its place.
            Some(on("2026-12-29", 1.0)),
            Some(on("2026-12-29", 2.0)),
        ])
        .expect("a history");

        let prices: Vec<(u32, f64)> = history
            .prices()
            .map(|(days_ago, price)| (days_ago, price.exalted))
            .collect();
        assert_eq!(prices, [(0, 3.0), (2, 2.0)]);
    }

    #[test]
    fn the_same_day_is_found_in_a_history_read_before_midnight() {
        let before = History::new(vec![
            Some(on("2026-12-28", 3.0)),
            Some(on("2026-12-27", 2.0)),
        ])
        .expect("a history");
        let after = History::new(vec![
            Some(on("2026-12-29", 30.0)),
            Some(on("2026-12-28", 20.0)),
            Some(on("2026-12-27", 10.0)),
        ])
        .expect("a history");
        let exalted = |history: &History, other, days_ago| {
            history
                .on_the_day_of(other, days_ago)
                .map(|price| price.exalted)
        };

        assert_eq!(exalted(&before, &after, 1), Some(3.0));
        assert_eq!(exalted(&after, &before, 1), Some(10.0));
        assert_eq!(exalted(&before, &after, 0), None);
    }

    #[test]
    fn of_two_prices_in_the_middle_the_median_is_the_lower_one() {
        let median =
            |prices: &[Option<f64>], days| history(prices).expect("a history").median(days);

        assert_eq!(median(&[Some(9.0), Some(3.0), Some(5.0)], 7), Some(5.0));
        assert_eq!(
            median(&[Some(900.0), None, Some(3.0), Some(5.0), Some(4.0)], 7),
            Some(4.0)
        );
        assert_eq!(median(&[Some(900.0), Some(3.0)], 7), Some(3.0));
        // The only price is older than the days asked.
        assert_eq!(median(&[None, None, Some(3.0)], 2), None);
    }

    #[test]
    fn without_any_price_there_is_no_history() {
        assert_eq!(History::new(vec![None, None]), None);
        assert_eq!(History::new(Vec::new()), None);
    }
}
