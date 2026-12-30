//! The order of the rows of the market: that of the prices it was made from, kept while they
//! refresh, so that no row moves under a click.

use crate::exchange_currencies::{Category, ExchangeCurrency};
use crate::league::League;
use crate::price::PriceList;
use crate::price::currency_list::listed;

/// The currencies of the league shown, in the order of their rows.
#[derive(Debug, Default)]
pub(super) struct MarketRows {
    currencies: Vec<(Category, &'static ExchangeCurrency)>,
    /// None before the first prices, and when the order is to be made again.
    made_from: Option<MadeFrom>,
}

/// The prices an order was made from: complete, those of one league are all the same to it.
#[derive(Debug, PartialEq)]
struct MadeFrom {
    league: League,
    /// The share downloaded, from 0 to 1, of prices still partial.
    downloading: Option<f32>,
}

impl MarketRows {
    /// Makes the order of the prices `known` of the league shown, with the share downloaded of
    /// partial ones, unless it has one from complete prices of this league. Without prices, no
    /// row.
    pub(super) fn follow(&mut self, known: Option<(&PriceList, Option<f32>)>) {
        let made_from = known.map(|(prices, downloading)| MadeFrom {
            league: prices.league.clone(),
            downloading,
        });
        if made_from.is_some() && self.made_from == made_from {
            return;
        }
        let currencies = known.map(|(prices, _)| listed(prices)).unwrap_or_default();
        self.currencies = currencies
            .into_iter()
            .map(|listed| (listed.category, listed.currency))
            .collect();
        self.made_from = made_from;
    }

    /// Lets the order be made again from the prices of now: a category opens.
    pub(super) fn renew(&mut self) {
        self.made_from = None;
    }

    /// The currencies of `category`, in the order of their rows.
    pub(super) fn of(&self, category: Category) -> Vec<&'static ExchangeCurrency> {
        self.currencies
            .iter()
            .filter(|(other, _)| *other == category)
            .map(|&(_, currency)| currency)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::price::fixtures::price_list;

    /// The prices of `league`, the currencies `ids` from the most exchanged.
    fn prices(league: &str, ids: [&str; 3]) -> PriceList {
        let [first, second, third] = ids;
        let mut prices = price_list(&[(first, 300.0), (second, 200.0), (third, 100.0)]);
        prices.league = League::new(league);
        prices
    }

    /// The first three rows of Currency.
    fn first(rows: &MarketRows) -> Vec<&str> {
        let currencies = rows.of(Category::Currency);
        let ids = currencies.iter().map(|currency| currency.id.as_str());
        ids.take(3).collect()
    }

    const BEFORE: [&str; 3] = ["divine", "vaal", "chaos"];
    const AFTER: [&str; 3] = ["chaos", "divine", "vaal"];

    #[test]
    fn the_rows_keep_their_place_when_the_prices_refresh_until_a_category_opens() {
        let mut rows = MarketRows::default();
        rows.follow(Some((&prices("Standard", BEFORE), None)));
        assert_eq!(first(&rows), BEFORE);

        let refreshed = prices("Standard", AFTER);
        rows.follow(Some((&refreshed, None)));
        assert_eq!(first(&rows), BEFORE);

        rows.renew();
        rows.follow(Some((&refreshed, None)));
        assert_eq!(first(&rows), AFTER);
    }

    #[test]
    fn another_league_has_its_own_order() {
        let mut rows = MarketRows::default();
        rows.follow(Some((&prices("Standard", BEFORE), None)));

        // Its prices aren't known yet.
        rows.follow(None);
        assert_eq!(first(&rows), [""; 0]);
        rows.follow(Some((&prices("Hardcore", AFTER), None)));
        assert_eq!(first(&rows), AFTER);
        // Back to a league whose prices are still there.
        rows.follow(Some((&prices("Standard", BEFORE), None)));
        assert_eq!(first(&rows), BEFORE);
    }

    #[test]
    fn the_order_follows_the_first_prices_until_they_are_complete() {
        let mut rows = MarketRows::default();
        rows.follow(Some((&prices("Standard", BEFORE), Some(0.3))));
        assert_eq!(first(&rows), BEFORE);

        rows.follow(Some((&prices("Standard", AFTER), Some(0.6))));
        assert_eq!(first(&rows), AFTER);
        rows.follow(Some((&prices("Standard", BEFORE), None)));
        assert_eq!(first(&rows), BEFORE);
    }
}
