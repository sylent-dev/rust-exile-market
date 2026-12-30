//! What the tests of the desk share: the league they show, and prices for an item.

use std::time::SystemTime;

use crate::game_data::UniqueModifiers;
use crate::item::Item;
use crate::league::League;
use crate::price::fixtures::history;
use crate::price::{CurrencyPrice, Price, PriceList, Rates, UniquePrice};

/// The league the desks of the tests show.
pub(super) fn league() -> League {
    League::new("Standard")
}

/// Prices of the league in which `item` has a fixed price whatever it is: as a unique, and as
/// an item of the currency exchange, `quantity` units of it exchanged in the hour.
pub(super) fn prices_of(item: &Item, quantity: u32) -> PriceList {
    let price = Price {
        exalted: 1234.5,
        quantity,
        history: history(&[Some(1200.0), None, Some(0.001), Some(98_765.4)]),
    };
    PriceList {
        league: league(),
        updated: SystemTime::now(),
        rates: Rates {
            chaos: 70.0,
            divine: 700.0,
        },
        uniques: vec![UniquePrice {
            name: item.name().unwrap_or_default().to_owned(),
            base_type: item.base_type().to_owned(),
            price: price.clone(),
            modifiers: UniqueModifiers::default(),
        }],
        currencies: vec![CurrencyPrice {
            name: item.base_type().to_owned(),
            exchange_id: "divine".to_owned(),
            price,
        }],
    }
}
