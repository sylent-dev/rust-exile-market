//! The prices of the fixed-name items of a league, from the price database: the uniques and
//! the items of the currency exchange, in Exalted Orbs, with the rates of the Chaos and Divine
//! Orbs to show them in the three currencies; and the modifiers of each unique with their
//! ranges, the rolls of a unique copied without them. The price of a copied item is found
//! among them ([`fixed`]), or estimated from its offers on the trade site ([`estimate`]).

#[cfg_attr(not(test), expect(dead_code, reason = "the Market tab, step 26d"))]
pub mod currency_list;
#[cfg_attr(not(test), expect(dead_code, reason = "the Market tab, step 26d"))]
pub mod currency_search;
pub mod currency_snapshot;
pub mod estimate;
pub mod fixed;
mod history;
pub mod in_orbs;
pub mod item_price;
pub mod offers_floor;

use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use crate::game_data::UniqueModifiers;
use crate::league::League;
pub use history::{DayPrice, History};

/// The orbs the prices show in: the Divine, Chaos and Exalted Orbs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orb {
    Divine,
    Chaos,
    Exalted,
}

impl Orb {
    /// The orbs, from the most worth.
    pub const ALL: [Self; 3] = [Self::Divine, Self::Chaos, Self::Exalted];

    /// The orb whose id on the trade site is `id`; `None` for another currency.
    #[must_use]
    pub fn of(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|orb| orb.id() == id)
    }

    /// Its id on the trade site, e.g. `divine`.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Divine => "divine",
            Self::Chaos => "chaos",
            Self::Exalted => "exalted",
        }
    }
}

/// `amount` can be a price or a rate: a finite number above 0, the prices being divided by one
/// another.
#[must_use]
pub fn is_price(amount: f64) -> bool {
    amount.is_finite() && amount > 0.0
}

/// How many Exalted Orbs a Chaos Orb and a Divine Orb are worth.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rates {
    pub chaos: f64,
    pub divine: f64,
}

impl Rates {
    /// How many Exalted Orbs one `orb` is worth.
    #[must_use]
    pub fn exalted_per(self, orb: Orb) -> f64 {
        match orb {
            Orb::Divine => self.divine,
            Orb::Chaos => self.chaos,
            Orb::Exalted => 1.0,
        }
    }

    /// How many `orb` make `exalted` Exalted Orbs.
    #[must_use]
    pub fn amount_in(self, orb: Orb, exalted: f64) -> f64 {
        exalted / self.exalted_per(orb)
    }
}

/// The price of an item, in Exalted Orbs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Price {
    pub exalted: f64,
    /// What stands behind the price: the number of offers of a unique; for an item of the
    /// currency exchange, the units exchanged in the last hour. 0 when the price database
    /// doesn't give it.
    pub quantity: u32,
    /// The daily prices of the last days; none when the price database gives none.
    pub history: Option<History>,
}

/// How a price changed lately.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trend {
    /// The change, e.g. `0.04` for +4 %.
    pub change: f64,
    /// The days it covers, today included.
    pub days: u32,
}

/// Where a price goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Rise,
    Fall,
    /// Under 1 % of change.
    Stable,
}

/// The days of the history looked at, today included.
const WEEK_DAYS: u32 = 7;

impl Trend {
    /// The change to the price `now` from the oldest of the last 7 of its `days`, the most recent
    /// first, each with how many days ago it was; none without a day before today.
    fn since_the_oldest(days: impl IntoIterator<Item = (u32, f64)>, now: f64) -> Option<Self> {
        let (days_ago, oldest) = days
            .into_iter()
            // The price itself is today's.
            .filter(|(days_ago, _)| (1..WEEK_DAYS).contains(days_ago))
            .last()?;
        Some(Self {
            change: now / oldest - 1.0,
            days: days_ago + 1,
        })
    }

    /// Where the price goes: stable under 1 % of change.
    #[must_use]
    pub fn direction(self) -> Direction {
        match self.change {
            change if change.abs() < 0.01 => Direction::Stable,
            change if change > 0.0 => Direction::Rise,
            _ => Direction::Fall,
        }
    }
}

impl Price {
    /// The change in Exalted Orbs over the last 7 days ([`Trend::since_the_oldest`]).
    #[must_use]
    pub fn trend(&self) -> Option<Trend> {
        Trend::since_the_oldest(self.days(), self.exalted)
    }

    /// The daily prices known in Exalted Orbs, the most recent first, each with how many days ago
    /// it was.
    fn days(&self) -> impl Iterator<Item = (u32, f64)> {
        self.history
            .iter()
            .flat_map(History::prices)
            .map(|(days_ago, price)| (days_ago, price.exalted))
    }

    /// Its usual price in Exalted Orbs, which one wrong price doesn't move: the median of the
    /// last 7 days, or the price itself when none is known.
    #[must_use]
    pub fn usual_exalted(&self) -> f64 {
        self.history
            .as_ref()
            .and_then(|history| history.median(WEEK_DAYS))
            .unwrap_or(self.exalted)
    }
}

/// A unique item, known by its name and its base type: an unidentified unique shows only its
/// base type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniquePrice {
    pub name: String,
    pub base_type: String,
    pub price: Price,
    /// Its modifiers with their ranges, in English: the rolls of a unique copied without them,
    /// from the in-game trade.
    pub modifiers: UniqueModifiers,
}

/// The offers behind the price of a unique, under which its price is uncertain, told so to the
/// player, and not trusted to compare an offer with: a price on a few offers may be stale, and
/// an honest offer under a quarter of it would read as bait.
pub const MIN_OFFERS: u32 = 5;

/// A price on `offers` stands on fewer than [`MIN_OFFERS`]: uncertain, and told so to the player.
fn is_thinly_offered(offers: u32) -> bool {
    offers < MIN_OFFERS
}

impl UniquePrice {
    /// Its price in Exalted Orbs, when it stands on [`MIN_OFFERS`] at least.
    #[must_use]
    pub fn trusted_exalted(&self) -> Option<f64> {
        (!is_thinly_offered(self.price.quantity)).then_some(self.price.exalted)
    }
}

/// An item of the currency exchange: currency, fragments, essences, runes…
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurrencyPrice {
    pub name: String,
    /// Its id on the currency exchange of the trade site, e.g. `divine`.
    pub exchange_id: String,
    pub price: Price,
}

/// The units exchanged in the last hour under which the price of an item of the currency exchange
/// is too thin to compare an offer with: 118 of the 638 items priced by poe2scout stand on one
/// (league Forbidden Rites, 2026-11-01), some of them at an absurd price (a Transmutation Shard at
/// 11 ex, a Lesser Charging Rune at 40,156 ex).
pub const MIN_HOURLY_UNITS: u32 = 10;

/// A price on `hourly_units` exchanged in the last hour stands on fewer than
/// [`MIN_HOURLY_UNITS`]: uncertain, and told so to the player.
fn is_thinly_exchanged(hourly_units: u32) -> bool {
    hourly_units < MIN_HOURLY_UNITS
}

impl CurrencyPrice {
    /// Its price in Exalted Orbs, when it stands on [`MIN_HOURLY_UNITS`] at least.
    #[must_use]
    pub fn trusted_exalted(&self) -> Option<f64> {
        (!is_thinly_exchanged(self.price.quantity)).then_some(self.price.exalted)
    }
}

/// The prices of a league, as the price database gave them at one time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PriceList {
    pub league: League,
    pub updated: SystemTime,
    pub rates: Rates,
    pub uniques: Vec<UniquePrice>,
    pub currencies: Vec<CurrencyPrice>,
}

/// The item of the currency exchange among `currencies` whose id is `exchange_id`.
#[must_use]
pub fn currency<'a>(
    currencies: &'a [CurrencyPrice],
    exchange_id: &str,
) -> Option<&'a CurrencyPrice> {
    currencies
        .iter()
        .find(|currency| currency.exchange_id == exchange_id)
}

impl PriceList {
    /// Its rates, its prices and those of their days are prices ([`is_price`]).
    #[must_use]
    pub fn is_sound(&self) -> bool {
        let uniques = self.uniques.iter().map(|unique| &unique.price);
        let currencies = self.currencies.iter().map(|currency| &currency.price);
        let is_sound = |price: &Price| {
            let mut days = price.history.iter().flat_map(History::prices);
            is_price(price.exalted) && days.all(|(_, day)| is_price(day.exalted))
        };
        is_price(self.rates.chaos)
            && is_price(self.rates.divine)
            && uniques.chain(currencies).all(is_sound)
    }

    /// How long ago the price database gave them; none for prices dated in the future, e.g.
    /// after the clock of the system went back.
    #[must_use]
    pub fn age(&self, now: SystemTime) -> Duration {
        now.duration_since(self.updated).unwrap_or_default()
    }

    /// The change of `price` in `orb` over the last 7 days ([`Trend::since_the_oldest`]): a Chaos
    /// Orb went from 12 to 28 Exalted Orbs in a week (2026-12-29), so that a price that kept its
    /// Chaos Orbs doubled in Exalted Orbs.
    #[must_use]
    pub fn trend_in(&self, price: &Price, orb: Orb) -> Option<Trend> {
        let now = self.rates.amount_in(orb, price.exalted);
        Trend::since_the_oldest(self.days_in(price, orb), now)
    }

    /// The daily prices known of `price` in `orb`, the most recent first, each with how many days
    /// ago it was: none on a day where that of the orb isn't known.
    #[must_use]
    pub fn days_in(&self, price: &Price, orb: Orb) -> Vec<(u32, f64)> {
        if orb == Orb::Exalted {
            return price.days().collect();
        }
        let orb = self
            .currency(orb.id())
            .and_then(|orb| orb.price.history.as_ref());
        match (&price.history, orb) {
            (Some(history), Some(orb)) => history.in_orb(orb).collect(),
            _ => Vec::new(),
        }
    }

    /// The usual price of `price` in `orb`, which one wrong price doesn't move: the median of the
    /// last 7 days in that orb; none without a day where both are known.
    #[must_use]
    pub fn usual_in(&self, price: &Price, orb: Orb) -> Option<f64> {
        history::median(self.days_in(price, orb), WEEK_DAYS)
    }

    /// The number of priced items, for the log.
    #[must_use]
    pub fn item_count(&self) -> usize {
        self.uniques.len() + self.currencies.len()
    }

    /// The item of the currency exchange named `name` in English.
    #[must_use]
    pub fn currency_named(&self, name: &str) -> Option<&CurrencyPrice> {
        self.currencies
            .iter()
            .find(|currency| currency.name == name)
    }

    /// The item of the currency exchange whose id is `exchange_id`.
    #[must_use]
    pub fn currency(&self, exchange_id: &str) -> Option<&CurrencyPrice> {
        currency(&self.currencies, exchange_id)
    }

    /// The unique named `name` in English: the price database has one per name.
    #[must_use]
    pub fn unique(&self, name: &str) -> Option<&UniquePrice> {
        self.uniques.iter().find(|unique| unique.name == name)
    }
}

#[cfg(test)]
pub mod fixtures;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_orb_is_read_back_from_its_id_on_the_trade_site() {
        for orb in Orb::ALL {
            assert_eq!(Orb::of(orb.id()), Some(orb));
        }
        assert_eq!(Orb::of("mirror"), None);
    }

    #[test]
    fn an_orb_is_worth_its_rate_in_exalted_orbs() {
        let rates = Rates {
            chaos: 70.0,
            divine: 700.0,
        };

        assert_eq!(
            Orb::ALL.map(|orb| rates.exalted_per(orb)),
            [700.0, 70.0, 1.0]
        );
    }

    fn price(exalted: f64, history: &[Option<f64>]) -> Price {
        Price {
            exalted,
            quantity: 10,
            history: fixtures::history(history),
        }
    }

    #[test]
    fn the_trend_compares_with_the_oldest_known_price() {
        let week = price(
            104.0,
            &[
                Some(103.0),
                Some(101.0),
                None,
                Some(99.0),
                None,
                None,
                Some(100.0),
            ],
        );
        let recent = price(
            90.0,
            &[Some(91.0), Some(95.0), Some(100.0), None, None, None, None],
        );

        let trend = week.trend().expect("a trend");
        assert!((trend.change - 0.04).abs() < 1e-9);
        assert_eq!(trend.days, 7);
        let trend = recent.trend().expect("a trend");
        assert!((trend.change + 0.1).abs() < 1e-9);
        assert_eq!(trend.days, 3);
    }

    #[test]
    fn without_a_past_price_there_is_no_trend() {
        assert_eq!(price(10.0, &[Some(10.0), None]).trend(), None);
        assert_eq!(price(10.0, &[]).trend(), None);
        // Yesterday alone: a currency not exchanged yet today, its price that of its last exchange.
        let yesterday = price(10.0, &[None, Some(8.0)]).trend();
        assert_eq!(yesterday.map(|trend| trend.days), Some(2));
    }

    /// The prices of a league where a Divine Orb is worth 400 Exalted Orbs, and was worth
    /// `divine_days`, that of 2026-12-28 first.
    fn league(divine_days: &[Option<f64>]) -> PriceList {
        let mut prices = fixtures::price_list(&[("divine", 400.0)]);
        prices.currencies[0].price.history = fixtures::history(divine_days);
        prices
    }

    #[test]
    fn a_change_in_an_orb_leaves_out_that_of_the_orb() {
        let prices = league(&[Some(390.0), Some(300.0), Some(200.0)]);
        // Twice as many Exalted Orbs as two days before, as the Divine Orb.
        let kept = price(800.0, &[Some(780.0), Some(620.0), Some(400.0)]);

        let trend = |orb| prices.trend_in(&kept, orb).expect("a trend");

        assert!(trend(Orb::Divine).change.abs() < 1e-9);
        assert_eq!(trend(Orb::Divine).days, 3);
        assert_eq!(Some(trend(Orb::Exalted)), kept.trend());
        assert!((trend(Orb::Exalted).change - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_change_in_an_orb_starts_at_the_oldest_day_both_prices_are_known() {
        let rise = price(800.0, &[Some(780.0), Some(400.0), Some(100.0)]);
        // The Divine Orb has no price two days before: the day after is the oldest.
        let trend = league(&[Some(390.0), Some(400.0), None])
            .trend_in(&rise, Orb::Divine)
            .expect("a trend");

        assert!((trend.change - 1.0).abs() < 1e-9);
        assert_eq!(trend.days, 2);
        assert_eq!(league(&[Some(390.0)]).trend_in(&rise, Orb::Divine), None);
        assert_eq!(league(&[]).trend_in(&rise, Orb::Divine), None);
        // The league gives no price of the Chaos Orb.
        assert_eq!(league(&[]).trend_in(&rise, Orb::Chaos), None);
    }

    /// The history of the orb was read before midnight, that of the currency after it.
    #[test]
    fn a_change_in_an_orb_compares_the_prices_of_the_same_day() {
        let on = |date: &str, exalted| {
            let day = crate::dates::Day::parse(date).expect("a day");
            Some((
                day,
                DayPrice {
                    exalted,
                    quantity: 10,
                },
            ))
        };
        let mut prices = league(&[]);
        prices.currencies[0].price.history =
            History::new(vec![on("2026-12-28", 300.0), on("2026-12-27", 200.0)]);
        let mut rise = price(800.0, &[]);
        rise.history = History::new(vec![
            on("2026-12-29", 800.0),
            on("2026-12-28", 600.0),
            on("2026-12-27", 200.0),
        ]);

        assert_eq!(
            prices.days_in(&rise, Orb::Divine),
            [(1, 2.0), (2, 1.0)],
            "none today, not known for the orb"
        );
        // From 1 Divine Orb to 2.
        let trend = prices.trend_in(&rise, Orb::Divine).expect("a trend");
        assert!((trend.change - 1.0).abs() < 1e-9);
        assert_eq!(trend.days, 3);
    }

    #[test]
    fn under_one_percent_the_price_is_stable() {
        let direction = |change| Trend { change, days: 7 }.direction();

        assert_eq!(direction(0.009), Direction::Stable);
        assert_eq!(direction(-0.009), Direction::Stable);
        assert_eq!(direction(0.01), Direction::Rise);
        assert_eq!(direction(-0.2), Direction::Fall);
    }

    #[test]
    fn the_trend_looks_at_seven_days_only() {
        let days = |oldest_days_ago: usize| {
            let mut history = vec![None; 9];
            history[oldest_days_ago] = Some(50.0);
            history[3] = Some(100.0);
            price(110.0, &history).trend().expect("a trend").days
        };

        assert_eq!([days(8), days(7), days(6)], [4, 4, 7]);
    }

    #[test]
    fn the_usual_price_is_the_median_of_the_last_seven_days() {
        // Lesser Essence of Battle on 2026-12-29, read at 25,686 ex that evening, with an
        // eighth day added.
        let essence = price(
            25_686.0,
            &[
                Some(6356.4),
                Some(1.5),
                Some(1.0),
                Some(1.6),
                Some(2.7),
                Some(1.7),
                Some(27.5),
                Some(0.1),
            ],
        );

        assert_eq!(essence.usual_exalted().to_string(), "1.7");
        assert_eq!(price(12.0, &[]).usual_exalted().to_string(), "12");
    }

    #[test]
    fn a_price_on_fewer_than_ten_units_in_the_hour_isnt_trusted() {
        let currency = |quantity| CurrencyPrice {
            name: "Lesser Charging Rune".to_owned(),
            exchange_id: "lesser-charging-rune".to_owned(),
            price: Price {
                quantity,
                ..price(40_156.0, &[])
            },
        };

        for quantity in [0, 1, 9] {
            assert_eq!(currency(quantity).trusted_exalted(), None, "{quantity}");
        }
        assert_eq!(currency(10).trusted_exalted(), Some(40_156.0));
    }
}
