//! The price of an item at one time, as its block shows it. It holds all it needs of the prices
//! it was read from, so that the item history keeps it once they change.

use serde::{Deserialize, Serialize};

use super::currency_snapshot::CurrencySnapshot;
use super::estimate::Estimate;
use super::{Rates, Trend, UniquePrice, is_price, is_thinly_offered};

/// The price of an item at one time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ItemPrice {
    /// An item of the currency exchange, by its id there. Its snapshot is boxed: far larger than
    /// the other prices.
    Currency {
        id: String,
        snapshot: Box<CurrencySnapshot>,
    },
    Unique(UniqueSnapshot),
    /// Another item, from its similar offers.
    Estimated(Estimate),
}

impl ItemPrice {
    /// It comes from the offers of a search of the item, with its filters, and is as old as it.
    #[must_use]
    pub fn comes_from_offers(&self) -> bool {
        match self {
            Self::Estimated(_) => true,
            Self::Currency { .. } | Self::Unique(_) => false,
        }
    }

    /// Its rates and its amounts are prices ([`super::is_price`]): one read from a file may have
    /// been changed by hand or damaged.
    #[must_use]
    pub fn is_sound(&self) -> bool {
        let (rates, amounts) = match self {
            Self::Currency { snapshot, .. } => (snapshot.rates(), snapshot.amounts()),
            Self::Unique(unique) => (unique.rates, vec![unique.exalted]),
            Self::Estimated(estimate) => (
                estimate.rates,
                vec![
                    estimate.exalted,
                    estimate.cheapest,
                    estimate.dearest,
                    estimate.page_median,
                ],
            ),
        };
        rates.are_sound() && amounts.into_iter().all(is_price)
    }
}

/// The price of a unique at one time.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UniqueSnapshot {
    pub exalted: f64,
    /// The offers behind the price; 0 when the price database doesn't give it.
    pub offers: u32,
    /// Its change over the last 7 days; none without a day before.
    pub trend: Option<Trend>,
    /// The rates of the prices it was read from.
    pub rates: Rates,
}

impl UniqueSnapshot {
    /// The price of `unique`, one of the prices with these `rates`.
    #[must_use]
    pub fn of(unique: &UniquePrice, rates: Rates) -> Self {
        Self {
            exalted: unique.price.exalted,
            offers: unique.price.quantity,
            trend: unique.price.trend(),
            rates,
        }
    }

    /// Its price stands on too few offers to be sure of it.
    #[must_use]
    pub fn is_thin(&self) -> bool {
        is_thinly_offered(self.offers)
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::price_list_with_days;
    use super::*;
    use crate::item::Catalyst;

    const RATES: Rates = Rates {
        chaos: 20.0,
        divine: 400.0,
    };

    #[test]
    fn a_price_written_comes_back_whole() {
        let prices = price_list_with_days(&[("vaal", 8.0, &[Some(8.5), None, Some(4.0)])]);
        let currency = ItemPrice::Currency {
            id: "vaal".to_owned(),
            snapshot: Box::new(CurrencySnapshot::of(&prices.currencies[0], &prices)),
        };
        let unique = ItemPrice::Unique(UniqueSnapshot {
            exalted: 12.5,
            offers: 40,
            trend: Some(Trend {
                change: -0.25,
                days: 7,
            }),
            rates: RATES,
        });
        let estimate = ItemPrice::Estimated(Estimate {
            exalted: 30.0,
            counted: 5,
            cheapest: 20.0,
            dearest: 45.5,
            total: 120,
            rates: RATES,
            page_median: 60.0,
            searched_catalyst: Some(Catalyst::Mana),
        });

        for price in [currency, unique, estimate] {
            let json = serde_json::to_string(&price).expect("a price written");
            let read: ItemPrice = serde_json::from_str(&json).expect("a price read");
            assert_eq!(read, price);
        }
    }
}
