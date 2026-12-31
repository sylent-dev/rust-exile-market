//! The price of a currency at one time, as its block tells it: in the orb one unit reads best in,
//! with the days before it and the units exchanged. It holds all it needs of the prices it was
//! read from, so that it stays true once they change.

use serde::{Deserialize, Serialize};

use super::in_orbs::{UnitPrice, Units};
use super::{CurrencyPrice, History, Orb, PriceList, Rates, Trend, WEEK_DAYS, is_thinly_exchanged};
use crate::dates::Day;

/// The days of the week looked at before the one under way.
pub const PAST_DAYS: usize = WEEK_DAYS as usize - 1;

/// The price of a currency on a day before the one under way.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PastDay {
    pub day: Day,
    /// The price of one unit, in the orb of the snapshot.
    pub orbs: f64,
    /// The units exchanged that day; 0 when the price database doesn't give it.
    pub units: u64,
}

/// The price of a currency at one time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurrencySnapshot {
    /// One unit of the currency.
    one: Units,
    /// The orb the price of one unit reads best in, which its days are in too.
    orb: Orb,
    rates: Rates,
    trend: Option<Trend>,
    /// The units exchanged in the last hour.
    hourly_units: u32,
    /// The day of the price.
    today: Day,
    /// The days before it, the oldest first; none for a day without a price known in the orb.
    past_days: [Option<PastDay>; PAST_DAYS],
}

impl CurrencySnapshot {
    /// The price of `currency`, one of `prices`.
    #[must_use]
    pub fn of(currency: &CurrencyPrice, prices: &PriceList) -> Self {
        let price = &currency.price;
        let one = Units {
            each: price.exalted,
            count: 1,
            own: Orb::of(&currency.exchange_id),
        };
        let orb = one.best_orb(prices.rates);
        let history = price.history.as_ref();
        let today = history.map_or_else(|| Day::of(prices.updated), History::today);
        let days = prices.days_in(price, orb);
        let mut past_days = [None; PAST_DAYS];
        for (place, days_ago) in past_days.iter_mut().rev().zip(1..) {
            let known = days.iter().find(|(other, _)| *other == days_ago);
            *place = known.map(|&(_, orbs)| PastDay {
                day: today.before(days_ago),
                orbs,
                units: history.map_or(0, |history| history.units(days_ago)),
            });
        }
        Self {
            one,
            orb,
            rates: prices.rates,
            trend: prices.trend_in(price, orb),
            hourly_units: price.quantity,
            today,
            past_days,
        }
    }

    /// The prices it holds: that of one unit, in Exalted Orbs, and those of its days.
    pub(super) fn amounts(&self) -> Vec<f64> {
        let days = self.past_days.iter().flatten().map(|day| day.orbs);
        std::iter::once(self.one.each).chain(days).collect()
    }

    /// The orb its price and its days are in.
    #[must_use]
    pub fn orb(&self) -> Orb {
        self.orb
    }

    /// The rates of the prices it was read from.
    #[must_use]
    pub fn rates(&self) -> Rates {
        self.rates
    }

    /// The price of one unit.
    #[must_use]
    pub fn unit_price(&self) -> UnitPrice {
        UnitPrice::of(self.one.each, self.orb, self.rates)
    }

    /// The price of one unit in its orb, never turned around: that of the bar of its day.
    #[must_use]
    pub fn orbs(&self) -> f64 {
        self.one.amount_in(self.orb, self.rates)
    }

    /// `count` units of the currency.
    #[must_use]
    pub fn units(&self, count: u32) -> Units {
        Units { count, ..self.one }
    }

    /// The change of its price in its orb over the last 7 days; none without a day before.
    #[must_use]
    pub fn trend(&self) -> Option<Trend> {
        self.trend
    }

    /// The units exchanged in the last hour.
    #[must_use]
    pub fn hourly_units(&self) -> u32 {
        self.hourly_units
    }

    /// Its price stands on too few units exchanged to be sure of it.
    #[must_use]
    pub fn is_thin(&self) -> bool {
        is_thinly_exchanged(self.hourly_units)
    }

    /// The day of its price.
    #[must_use]
    pub fn today(&self) -> Day {
        self.today
    }

    /// The days before it, the oldest first; none for a day without a price known in its orb.
    #[must_use]
    pub fn past_days(&self) -> &[Option<PastDay>; PAST_DAYS] {
        &self.past_days
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::super::fixtures::{price_list, price_list_with_days};
    use super::*;

    /// The snapshot of the first of `currencies` ([`price_list_with_days`]).
    fn snapshot(currencies: &[(&str, f64, &[Option<f64>])]) -> CurrencySnapshot {
        let prices = price_list_with_days(currencies);
        CurrencySnapshot::of(&prices.currencies[0], &prices)
    }

    /// The day `date` of December 2026.
    fn december(date: u32) -> Day {
        Day::parse(&format!("2026-12-{date:02}")).expect("a day")
    }

    /// A past day: 2026-12-`date`, its price and its units.
    fn past(date: u32, orbs: f64, units: u64) -> PastDay {
        PastDay {
            day: december(date),
            orbs,
            units,
        }
    }

    #[test]
    fn the_days_go_from_the_oldest_to_yesterday_and_keep_the_place_of_a_day_without_price() {
        // Ten days known, today first; the average of today so far isn't the price.
        let days = [9.9, 7.0, 6.0, 0.0, 4.0, 3.0, 2.0, 1.0, 1.0, 1.0]
            .map(|price| (price > 0.0).then_some(price));
        let snapshot = snapshot(&[("vaal", 8.0, &days)]);

        assert_eq!(snapshot.orb(), Orb::Exalted);
        assert!((snapshot.orbs() - 8.0).abs() < f64::EPSILON);
        assert_eq!(snapshot.today(), december(28));
        assert_eq!(
            snapshot.past_days(),
            &[
                Some(past(22, 2.0, 16)),
                Some(past(23, 3.0, 15)),
                Some(past(24, 4.0, 14)),
                None,
                Some(past(26, 6.0, 12)),
                Some(past(27, 7.0, 11)),
            ]
        );
        // From the 2 of the oldest day shown to 8.
        let trend = snapshot.trend().expect("a day before today");
        assert!((trend.change - 3.0).abs() < 1e-9, "{trend:?}");
    }

    #[test]
    fn the_days_are_in_the_orb_of_the_price_and_empty_where_that_orb_isnt_known() {
        let snapshot = snapshot(&[
            (
                "mirror",
                4000.0,
                &[Some(4000.0), Some(4000.0), Some(4000.0)],
            ),
            ("divine", 400.0, &[Some(400.0), None, Some(500.0)]),
        ]);

        assert_eq!(snapshot.orb(), Orb::Divine);
        assert_eq!(snapshot.unit_price(), UnitPrice::Orbs(10.0));
        assert_eq!(
            snapshot.past_days(),
            &[None, None, None, None, Some(past(26, 8.0, 12)), None]
        );
    }

    #[test]
    fn without_any_day_known_the_price_has_the_day_of_the_prices_and_no_change() {
        let mut prices = price_list(&[("vaal", 8.0)]);
        prices.updated += Duration::from_hours(25);
        let snapshot = CurrencySnapshot::of(&prices.currencies[0], &prices);

        assert_eq!(Some(snapshot.today()), Day::parse("1970-01-02"));
        assert_eq!(snapshot.past_days(), &[None; PAST_DAYS]);
        assert_eq!(snapshot.trend(), None);
    }

    #[test]
    fn a_price_on_fewer_than_ten_units_in_the_hour_is_thin() {
        let is_thin = |quantity| {
            let mut prices = price_list(&[("vaal", 8.0)]);
            prices.currencies[0].price.quantity = quantity;
            CurrencySnapshot::of(&prices.currencies[0], &prices).is_thin()
        };

        assert!(is_thin(0));
        assert!(is_thin(9));
        assert!(!is_thin(10));
    }
}
