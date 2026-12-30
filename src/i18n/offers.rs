//! The texts of the offers of the trade site: the state of its searches, their waits, what to do
//! after one that failed, and what is written of an offer.

use std::ops::Range;
use std::time::Duration;

use fluent_bundle::FluentArgs;

use super::ids::{
    GOLD_FEE, OFFER_QUALITY_KIND, OFFERS_COUNT, OFFERS_COUNT_ONLINE, OFFERS_FORBIDDEN,
    OFFERS_FORGOTTEN, OFFERS_LIMIT, OFFERS_NEXT_SEARCH_TOOLTIP, OFFERS_REFUSED_HINT, OFFERS_REPORT,
    OFFERS_REPORT_HINT, OFFERS_REPORT_START, OFFERS_SEARCHED, OFFERS_UNREADABLE_HINT, STATUS_TRADE,
    STATUS_TRADE_WAIT,
};
use super::{Message, Translator, catalyst_id};
use crate::item::Catalyst;
use crate::trade::query::Sellers;

/// A sentence with a link in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linked {
    pub text: String,
    /// The bytes of the words of the link in `text`; empty when it has none.
    pub link: Range<usize>,
}

impl Linked {
    /// The sentence `text`, without a link.
    #[must_use]
    pub fn without_link(text: String) -> Self {
        Self { text, link: 0..0 }
    }
}

impl Translator {
    /// The state of the trade site in the status bar: the age of its last search.
    #[must_use]
    pub fn status_trade(&self, age: &str) -> String {
        self.format_with(STATUS_TRADE, "age", age)
    }

    /// The state of the trade site in the status bar during a long wait before the next
    /// search, written by [`Self::wait`].
    #[must_use]
    pub fn status_trade_wait(&self, wait: Duration) -> String {
        self.format_with(STATUS_TRADE_WAIT, "wait", self.wait(wait))
    }

    /// The age of the offers, under their title: "searched 2m ago".
    #[must_use]
    pub fn offers_searched(&self, age: &str) -> String {
        self.format_with(OFFERS_SEARCHED, "age", age)
    }

    /// The age of a search whose offers aren't kept with its estimate: "Searched 1d ago. Search
    /// again to see its offers."
    #[must_use]
    pub fn offers_forgotten(&self, age: &str) -> String {
        self.format_with(OFFERS_FORGOTTEN, "age", age)
    }

    /// The offers shown, of those found among `sellers`: "10 of 3797", or "10 of 13 online"
    /// when the sellers are all online.
    #[must_use]
    pub fn offers_count(&self, shown: u64, total: u64, sellers: Sellers) -> String {
        let mut args = FluentArgs::new();
        args.set("shown", shown);
        args.set("total", total);
        let id = if sellers.are_online() {
            OFFERS_COUNT_ONLINE
        } else {
            OFFERS_COUNT
        };
        self.format(id, Some(&args))
    }

    /// That a search among `sellers` with filters found no offer: "online" when the sellers are
    /// all online.
    #[must_use]
    pub fn offers_none(&self, sellers: Sellers) -> String {
        self.text(if sellers.are_online() {
            Message::OffersNoneOnline
        } else {
            Message::OffersNone
        })
    }

    /// The same for an item without filters.
    #[must_use]
    pub fn offers_none_of_item(&self, sellers: Sellers) -> String {
        self.text(if sellers.are_online() {
            Message::OffersNoneOfItemOnline
        } else {
            Message::OffersNoneOfItem
        })
    }

    /// The tooltip of the countdown before the next search.
    #[must_use]
    pub fn offers_next_search_tooltip(&self, wait: Duration) -> String {
        self.format_with(OFFERS_NEXT_SEARCH_TOOLTIP, "wait", self.wait(wait))
    }

    /// The line under the title of the offers during a long wait.
    #[must_use]
    pub fn offers_limit(&self, wait: Duration) -> String {
        self.format_with(OFFERS_LIMIT, "wait", self.wait(wait))
    }

    /// The line under the title during the wait of a refusal of the trade site that names no
    /// limit (HTTP 403), `wait` left.
    #[must_use]
    pub fn offers_forbidden(&self, wait: Duration) -> String {
        self.format_with(OFFERS_FORBIDDEN, "wait", self.wait(wait))
    }

    /// What to do after a refusal of the trade site that names no limit, or that of a search
    /// without filters, its words that open the bug report told.
    #[must_use]
    pub fn offers_report_hint(&self) -> Linked {
        self.linked(OFFERS_REPORT_HINT, OFFERS_REPORT)
    }

    /// What to do after a search with filters the trade site turned down, its words that open the bug
    /// report told.
    #[must_use]
    pub fn offers_refused_hint(&self) -> Linked {
        self.linked(OFFERS_REFUSED_HINT, OFFERS_REPORT)
    }

    /// What to do after an answer of the trade site that can't be read, its words that open
    /// the bug report told.
    #[must_use]
    pub fn offers_unreadable_hint(&self) -> Linked {
        self.linked(OFFERS_UNREADABLE_HINT, OFFERS_REPORT_START)
    }

    /// The message `id`, its argument `report` the message `link`, and where that one is in it.
    fn linked(&self, id: &str, link: &str) -> Linked {
        let words = self.format(link, None);
        let sentence = self.around(id, "report", FluentArgs::new());
        let start = sentence.before.len();
        Linked {
            text: sentence.whole(&words),
            link: start..start + words.len(),
        }
    }

    /// The kind of the quality of an offer, after its price in the list: "Attack quality".
    #[must_use]
    pub fn offer_quality_kind(&self, catalyst: Catalyst) -> String {
        self.format_with(OFFER_QUALITY_KIND, "kind", catalyst_id(catalyst))
    }

    /// The gold the buyer of an offer of instant buyout pays besides its price, under "Instant
    /// buyout" in the tooltip of the offer: "15.1K gold"; `amount` as the amounts are written.
    #[must_use]
    pub fn gold_fee(&self, amount: &str) -> String {
        self.format_with(GOLD_FEE, "amount", amount)
    }
}

#[cfg(test)]
mod tests;
