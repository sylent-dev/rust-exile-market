//! The least price the offers of a currency are searched from: under it, they are most often
//! bait (`docs/trade-site-usage.md`).

use super::in_orbs::Units;
use super::{CurrencyPrice, Orb, PriceList};

/// The part of its price under which an offer of a currency isn't searched: on 2026-12-30, the
/// five cheapest offers of an uncut gem asked 7 to 42 % of its price, those of the Divine Orb 46
/// to 87 %.
const LEAST_PART: f64 = 0.5;

/// The least price searched, in the orb the offers are paid in, to three digits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OffersFloor {
    pub orb: Orb,
    pub amount: f64,
}

/// The floor of the offers of one unit of `currency`, whose price is among `prices`: half the
/// lower of its price and its usual one, in the orb that one reads best in. Half a price
/// too high for an hour would hide the honest offers: 29 to 61 of 630 currencies stood at twice
/// their usual price or more on 2026-12-30. Half a price too low only lets cheaper offers through
/// (`docs/trade-site-usage.md`).
#[must_use]
pub fn offers_floor(prices: &PriceList, currency: &CurrencyPrice) -> OffersFloor {
    let own = Orb::of(&currency.exchange_id);
    let best_orb = |each| {
        let unit = Units {
            each,
            count: 1,
            own,
        };
        unit.best_orb(prices.rates)
    };
    let now = currency.price.exalted;
    // In an orb, not in Exalted Orbs, of which a Chaos Orb is worth more each day.
    let orb = best_orb(now);
    let lowest = prices
        .usual_in(&currency.price, orb)
        .map_or(now, |usual| now.min(usual * prices.rates.exalted_per(orb)));
    let orb = best_orb(lowest);
    OffersFloor {
        orb,
        amount: to_three_digits(LEAST_PART * prices.rates.amount_in(orb, lowest)),
    }
}

/// `amount` to three digits, however small, the closest number a query writes as such: 6.88 for
/// 6.881118881118881.
fn to_three_digits(amount: f64) -> f64 {
    format!("{amount:.2e}").parse().unwrap_or(amount)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::price::fixtures::{history, price_list};

    /// The floor of a currency worth `exalted` now and `days` before, the days of 2026-12-28
    /// first; a Chaos Orb is worth 20 Exalted Orbs now and `chaos_days` before, a Divine Orb 400.
    fn floor(exalted: f64, days: &[Option<f64>], chaos_days: &[Option<f64>]) -> (Orb, f64) {
        let mut prices = price_list(&[("gem", exalted), ("chaos", 20.0)]);
        prices.currencies[0].price.history = history(days);
        prices.currencies[1].price.history = history(chaos_days);
        let OffersFloor { orb, amount } = offers_floor(&prices, &prices.currencies[0]);
        (orb, amount)
    }

    #[test]
    fn the_offers_are_searched_from_half_the_price_in_the_orb_it_reads_best_in() {
        for (exalted, expected) in [
            (1200.0, (Orb::Divine, 1.5)),
            (48.0, (Orb::Chaos, 1.2)),
            (10.0, (Orb::Exalted, 5.0)),
            (0.5, (Orb::Exalted, 0.25)),
        ] {
            assert_eq!(floor(exalted, &[], &[]), expected, "{exalted}");
        }
    }

    /// The Divine Orb of 2026-12-30 was searched from 6.881118881118881 Chaos Orbs.
    #[test]
    fn the_floor_has_three_digits_at_most() {
        for (exalted, amount) in [(137.62, 3.44), (0.00254, 0.00127), (399.9, 10.0)] {
            assert_eq!(floor(exalted, &[], &[]).1, amount, "{exalted}");
        }
    }

    #[test]
    fn an_orb_is_searched_in_another_one() {
        let prices = price_list(&[("divine", 400.0), ("chaos", 20.0)]);
        let floors = [0, 1].map(|index| offers_floor(&prices, &prices.currencies[index]));

        assert_eq!(
            floors.map(|floor| (floor.orb, floor.amount)),
            [(Orb::Chaos, 10.0), (Orb::Exalted, 10.0)]
        );
    }

    /// The Lesser Essence of Battle of 2026-12-30: 283 Exalted Orbs for an hour, 1.7 usually.
    #[test]
    fn a_price_wrong_for_an_hour_doesnt_hide_the_offers_at_the_usual_one() {
        let days = [Some(283.0), Some(1.8), Some(1.7), Some(1.6), Some(1.7)];
        let (orb, amount) = floor(283.0, &days, &[Some(20.0); 5]);

        assert_eq!(orb, Orb::Exalted);
        assert!((amount - 0.85).abs() < 1e-9, "{amount}");
    }

    /// The Chaos Orb went from 12 to 28 Exalted Orbs in a week: a currency that kept its Chaos
    /// Orbs keeps its floor.
    #[test]
    fn the_usual_price_is_that_in_the_orb_searched() {
        let days = [Some(48.0), Some(36.0), Some(24.0)];
        let chaos_days = [Some(20.0), Some(15.0), Some(10.0)];
        assert_eq!(floor(48.0, &days, &chaos_days), (Orb::Chaos, 1.2));
    }

    #[test]
    fn a_price_that_fell_lowers_the_floor() {
        let days = [Some(10.0), Some(18.0), Some(18.0)];
        assert_eq!(floor(10.0, &days, &[]), (Orb::Exalted, 5.0));
    }
}
