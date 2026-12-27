//! The texts of the prices: the state of the price database and its download, the price of an item
//! and what it stands on.

use fluent_bundle::{FluentArgs, FluentValue};

use super::ids::{
    DOWNLOAD_QUOTE_COUNT, DOWNLOAD_QUOTES, DOWNLOAD_TITLE, ESTIMATE_NOTE, ESTIMATE_NOTE_RANGE,
    EstimateNote, LOW_RELIABILITY_OFFERS, LOW_RELIABILITY_SIMILAR, LOW_RELIABILITY_TRADES, MEDIAN,
    MEDIAN_CHEAPEST, NO_PRICE_FOUND, OFFERS, ORB_RATE_FOR_DIVINE, ORB_RATE_IN_EXALTED,
    PRICES_DOWNLOADING, PRICES_UNREACHABLE, PRICES_UNREADABLE, QUALITY_OF_KIND, SIMILAR, STACK_OF,
    STATUS_PRICES, STATUS_PRICES_OFFLINE, STATUS_PRICES_UNREADABLE, TREND_FALL, TREND_RISE,
    TREND_STABLE, UNIT_PRICE,
};
use super::{CutSentence, Message, Translator, catalyst_id};
use crate::item::Catalyst;
use crate::market::Failure;
use crate::price::Direction;

/// The range of the offers counted in an estimate, written in one currency: from `cheapest` to
/// `dearest` `currency`, "2 to 3 div".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenRange {
    pub cheapest: String,
    pub dearest: String,
    /// The abbreviation of the currency, the same in every language: `div`, `ex`.
    pub currency: &'static str,
}

impl Translator {
    /// The state of the prices in the status bar, with their age (`12m ago`).
    #[must_use]
    pub fn status_prices(&self, age: &str) -> String {
        self.format_with(STATUS_PRICES, "age", age)
    }

    /// The state of the prices in the status bar, with their age, while the price database
    /// can't be read for `failure`.
    #[must_use]
    pub fn status_prices_failed(&self, failure: Failure, age: &str) -> String {
        let id = match failure {
            Failure::Unreachable => STATUS_PRICES_OFFLINE,
            Failure::Unreadable => STATUS_PRICES_UNREADABLE,
        };
        self.format_with(id, "age", age)
    }

    /// The warning of a price database that can't be read for `failure`, with the age of the
    /// prices.
    #[must_use]
    pub fn prices_failed(&self, failure: Failure, age: &str) -> String {
        let id = match failure {
            Failure::Unreachable => PRICES_UNREACHABLE,
            Failure::Unreadable => PRICES_UNREADABLE,
        };
        self.format_with(id, "age", age)
    }

    /// The warning of a price database that can't be read for `failure`, while no price is
    /// known.
    #[must_use]
    pub fn prices_unavailable(&self, failure: Failure) -> String {
        self.text(match failure {
            Failure::Unreachable => Message::PricesUnavailable,
            Failure::Unreadable => Message::PricesUnreadableRetrying,
        })
    }

    /// The title of the download of the prices, around the name of the league.
    #[must_use]
    pub fn download_title(&self) -> CutSentence {
        self.around(DOWNLOAD_TITLE, "league", FluentArgs::new())
    }

    /// The sentence `index` under the bar of the download of the prices, taken modulo their
    /// number.
    #[must_use]
    pub fn download_quote(&self, index: usize) -> String {
        // The modulo keeps the index in the array.
        self.format(DOWNLOAD_QUOTES[index % DOWNLOAD_QUOTE_COUNT], None)
    }

    /// The price block while the prices of `league` are downloading.
    #[must_use]
    pub fn prices_downloading(&self, league: &str) -> String {
        self.format_with(PRICES_DOWNLOADING, "league", league)
    }

    /// The price block of a fixed-name item missing from the prices of `league`.
    #[must_use]
    pub fn no_price_found(&self, league: &str) -> String {
        self.format_with(NO_PRICE_FOUND, "league", league)
    }

    /// The number of offers behind the price of a unique: "23 offers".
    #[must_use]
    pub fn offers(&self, count: u32) -> String {
        self.format_with(OFFERS, "count", count)
    }

    /// The size of a copied stack, on the right of the price title: "Stack of 7".
    #[must_use]
    pub fn stack_of(&self, size: u32) -> String {
        self.format_with(STACK_OF, "size", size)
    }

    /// The unit price of a stack, from its amounts in the three currencies joined by the
    /// caller.
    #[must_use]
    pub fn unit_price(&self, prices: &str) -> String {
        self.format_with(UNIT_PRICE, "prices", prices)
    }

    /// What one Divine or Chaos Orb is worth in Exalted Orbs, under its name in its tooltip:
    /// "1 = 712 Exalted Orbs"; `amount` as the price block writes it, its plural chosen by the
    /// number written.
    #[must_use]
    pub fn orb_rate_in_exalted(&self, amount: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("amount", amount);
        args.set("count", FluentValue::try_number(amount));
        self.format(ORB_RATE_IN_EXALTED, Some(&args))
    }

    /// How many Exalted Orbs make a Divine Orb, under the name of the Exalted Orb in its
    /// tooltip: "712 = 1 Divine Orb".
    #[must_use]
    pub fn orb_rate_for_divine(&self, amount: &str) -> String {
        self.format_with(ORB_RATE_FOR_DIVINE, "amount", amount)
    }

    /// The trend of a price: its change in percent, rounded, over `days` days.
    #[must_use]
    pub fn trend(&self, direction: Direction, percent: u32, days: u32) -> String {
        let id = match direction {
            Direction::Rise => TREND_RISE,
            Direction::Fall => TREND_FALL,
            Direction::Stable => TREND_STABLE,
        };
        let mut args = FluentArgs::new();
        args.set("percent", percent);
        args.set("days", days);
        self.format(id, Some(&args))
    }

    /// The line of low reliability of the price of a unique on few offers, `count` of them.
    #[must_use]
    pub fn low_reliability_offers(&self, count: u32) -> String {
        self.format_with(LOW_RELIABILITY_OFFERS, "count", count)
    }

    /// The line of low reliability of an item of the currency exchange priced on few trades,
    /// `count` of them.
    #[must_use]
    pub fn low_reliability_trades(&self, count: u32) -> String {
        self.format_with(LOW_RELIABILITY_TRADES, "count", count)
    }

    /// The similar offers found, on the right of the title of an estimated price: "18 similar".
    #[must_use]
    pub fn similar(&self, total: u64) -> String {
        self.format_with(SIMILAR, "count", total)
    }

    /// The line of low reliability of an estimate from few offers, the `counted` ones.
    #[must_use]
    pub fn low_reliability_similar(&self, counted: usize) -> String {
        self.format_with(LOW_RELIABILITY_SIMILAR, "count", counted)
    }

    /// How an estimate from all the `counted` offers is made, of the kind of the quality of a
    /// catalyst searched, with the `range` of the offers: "Median of the 3 similar offers of mana
    /// quality, 40 to 300 ex."
    #[must_use]
    pub fn estimate_median(
        &self,
        counted: usize,
        searched_catalyst: Option<Catalyst>,
        range: Option<&WrittenRange>,
    ) -> String {
        let note = self.format_estimate(MEDIAN, counted, searched_catalyst);
        self.estimate_note(note, range)
    }

    /// How an estimate from the `counted` cheapest offers is made, of the kind of the quality
    /// of a catalyst searched, with the `range` of the offers.
    #[must_use]
    pub fn estimate_median_cheapest(
        &self,
        counted: usize,
        searched_catalyst: Option<Catalyst>,
        range: Option<&WrittenRange>,
    ) -> String {
        let note = self.format_estimate(MEDIAN_CHEAPEST, counted, searched_catalyst);
        self.estimate_note(note, range)
    }

    /// The note of an estimate, with the kind of the quality searched when there is one.
    fn format_estimate(
        &self,
        note: EstimateNote,
        counted: usize,
        searched_catalyst: Option<Catalyst>,
    ) -> String {
        let Some(catalyst) = searched_catalyst else {
            return self.format_with(note.plain, "count", counted);
        };
        let mut args = FluentArgs::new();
        args.set("count", counted);
        args.set(
            "quality",
            self.format_with(QUALITY_OF_KIND, "kind", catalyst_id(catalyst)),
        );
        self.format(note.of_kind, Some(&args))
    }

    /// The `note` of an estimate as a sentence, with the `range` of its offers when given.
    fn estimate_note(&self, note: String, range: Option<&WrittenRange>) -> String {
        let mut args = FluentArgs::new();
        args.set("note", note);
        let Some(range) = range else {
            return self.format(ESTIMATE_NOTE, Some(&args));
        };
        args.set("cheapest", range.cheapest.as_str());
        args.set("dearest", range.dearest.as_str());
        args.set("currency", range.currency);
        self.format(ESTIMATE_NOTE_RANGE, Some(&args))
    }
}

#[cfg(test)]
mod tests;
