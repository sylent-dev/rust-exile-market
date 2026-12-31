//! The order of the rows of the market: that of the prices it was made from, kept while they
//! refresh, so that no row moves under a click.

use crate::exchange_currencies::{Category, ExchangeCurrency};
use crate::league::League;
use crate::price::PriceList;
use crate::price::currency_list::{ListedCurrency, listed};

/// The currencies of the league shown, in the order of their rows.
#[derive(Debug, Default)]
pub(super) struct MarketRows {
    currencies: Vec<ListedCurrency>,
    /// The league whose prices gave the order; none before the first ones, and when the order is to
    /// be made again.
    league: Option<League>,
}

impl MarketRows {
    /// Makes the order from `prices`, complete, unless it has one from earlier prices of their
    /// league. Whether it made it.
    pub(super) fn follow(&mut self, prices: &PriceList) -> bool {
        if self.league.as_ref() == Some(&prices.league) {
            return false;
        }
        self.currencies = listed(prices);
        self.league = Some(prices.league.clone());
        true
    }

    /// Lets the order be made again from the prices of now: a category opens, or another text is
    /// searched.
    pub(super) fn renew(&mut self) {
        self.league = None;
    }

    /// The currencies of `category`, in the order of their rows.
    pub(super) fn of(&self, category: Category) -> Vec<&'static ExchangeCurrency> {
        self.currencies
            .iter()
            .filter(|listed| listed.category == category)
            .map(|listed| listed.currency)
            .collect()
    }

    /// Every currency, in the order of their rows.
    pub(super) fn all(&self) -> &[ListedCurrency] {
        &self.currencies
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
        rows.follow(&prices("Standard", BEFORE));
        assert_eq!(first(&rows), BEFORE);

        let refreshed = prices("Standard", AFTER);
        rows.follow(&refreshed);
        assert_eq!(first(&rows), BEFORE);

        rows.renew();
        rows.follow(&refreshed);
        assert_eq!(first(&rows), AFTER);
    }

    #[test]
    fn another_league_has_its_own_order() {
        let mut rows = MarketRows::default();
        rows.follow(&prices("Standard", BEFORE));

        rows.follow(&prices("Hardcore", AFTER));
        assert_eq!(first(&rows), AFTER);
        rows.follow(&prices("Standard", BEFORE));
        assert_eq!(first(&rows), BEFORE);
    }
}
