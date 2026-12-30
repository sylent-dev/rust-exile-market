//! The price of an item at one time, as its block shows it. It holds all it needs of the prices
//! it was read from, so that the item history keeps it once they change.

use super::currency_snapshot::CurrencySnapshot;
use super::estimate::Estimate;
use super::{Rates, Trend, UniquePrice, is_thinly_offered};

/// The price of an item at one time.
#[derive(Debug, Clone, PartialEq)]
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

/// The price of a unique at one time.
#[derive(Debug, Clone, Copy, PartialEq)]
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
