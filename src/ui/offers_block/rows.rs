//! The rows of the list of the offers: what each one says of its offer, its price, its stock or
//! the level and the rarity of its item, and its listing time; drawn by `list`.

use std::time::{Duration, SystemTime};

use egui::Color32;

use crate::exchange_currencies::{self, ExchangeCurrency};
use crate::format;
use crate::i18n::{Message, NumberTag, Translator};
use crate::item::{Catalyst, Item, Rarity};
use crate::language::Language;
use crate::price::Orb;
use crate::price::estimate::{OfferWorth, Reference, Worth};
use crate::trade::offers::{ExchangeOffer, ItemOffer, Price, Sale};
use crate::trade::query::RarityFilter;
use crate::ui::theme::color;

/// The price of a row, in its currency.
#[derive(Debug, Clone, PartialEq)]
pub struct RowPrice {
    pub amount: String,
    /// Its currency, drawn by its icon, its name after it in a row; `None` for a currency
    /// whose offers aren't shown (a waystone, or one the application doesn't know): the
    /// offers of items in it are left out, those of the currency exchange are paid in
    /// Exalted or Divine Orbs.
    pub currency: Option<&'static ExchangeCurrency>,
}

impl RowPrice {
    /// The amount and the name of its currency in `language`, as a screen reader reads the
    /// row: `1 Vaal Orb`.
    pub fn label(&self, language: Language) -> String {
        match self.currency {
            Some(currency) => format!("{} {}", self.amount, currency.name(language)),
            None => self.amount.clone(),
        }
    }
}

/// A row of the list.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Row {
    /// `None` for an item listed without a price.
    pub(super) price: Option<RowPrice>,
    /// Far below the reference price: usually bait or a mistake.
    pub(super) is_suspicious: bool,
    /// Why the estimate doesn't count the offer, if it doesn't.
    pub(super) not_counted: Option<NotCounted>,
    /// What it shows between its price and its listing time, in the column of the list that
    /// has one.
    pub(super) middle: Option<Middle>,
    /// Told by the dot of its seller, or by a bolt for an offer of instant buyout.
    pub(super) sale: Sale,
    pub(super) listed: Option<Duration>,
    /// The rarity of its item, told by a bar on its left edge; none for an offer of an item
    /// whose offers are all of one kind ([`OfferFacts::has_rarity_bars`]), or whose rarity the
    /// trade site doesn't tell.
    pub(super) rarity: Option<Rarity>,
}

/// What a row shows between its price and its listing time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Middle {
    /// The stock of an offer of the currency exchange.
    Stock(u64),
    /// The level of the item of an offer, faint when it is below the level of the copied item:
    /// less comparable, and often why it is cheaper.
    ItemLevel { level: u32, is_below: bool },
}

impl Middle {
    /// Its text, and its color.
    pub(super) fn text_and_tint(self) -> (String, Color32) {
        match self {
            Self::Stock(stock) => (stock.to_string(), color::TEXT),
            Self::ItemLevel { level, is_below } => {
                let tint = if is_below { color::FAINT } else { color::TEXT };
                (level.to_string(), tint)
            }
        }
    }
}

impl Row {
    /// Whether its price is drawn faint: a suspicious offer, or one the estimate doesn't count.
    pub(super) fn is_faint(&self) -> bool {
        self.is_suspicious || self.not_counted.is_some()
    }

    /// What a screen reader says of the row: its price, the rarity and the level of its item,
    /// then the name of the bolt of an offer of instant buyout, which only shows.
    pub(super) fn label(&self, language: Language, i18n: &Translator) -> String {
        let price = self.price.as_ref().map(|price| price.label(language));
        let rarity = self.rarity.map(|rarity| i18n.rarity(rarity).to_lowercase());
        let level = match self.middle {
            Some(Middle::ItemLevel { level, .. }) => Some(i18n.tag(NumberTag::ItemLevel, level)),
            Some(Middle::Stock(_)) | None => None,
        };
        let sale = match self.sale {
            Sale::InstantBuyout { .. } => Some(i18n.text(Message::InstantBuyout)),
            Sale::InPerson(_) => None,
        };
        let parts: Vec<String> = price
            .into_iter()
            .chain(rarity)
            .chain(level)
            .chain(sale)
            .collect();
        parts.join(", ")
    }
}

/// Why the estimate doesn't count an offer, written after the name of its currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NotCounted {
    /// The kind of the quality of a catalyst of the offer, when it isn't the kind searched.
    OtherQuality(Catalyst),
    /// Its currency has no price, or one on too few trades.
    UnpricedCurrency,
}

/// How the offers of a search of items count.
#[derive(Debug, Clone, Copy)]
pub(super) struct Counting<'a> {
    /// The price that tells the suspicious offers.
    pub reference: Option<Reference<'a>>,
    /// What the currencies are worth to the estimate, for an item priced by its offers.
    pub estimate_worth: Option<Worth<'a>>,
    /// The kind of the quality of a catalyst searched.
    pub searched_catalyst: Option<Catalyst>,
}

/// `amount` of the currency `id`, as a row writes it: the other currencies than the three
/// of the prices with the decimals of the Divine Orbs.
fn row_price(amount: f64, id: &str) -> RowPrice {
    RowPrice {
        amount: format::amount(amount, Orb::of(id).unwrap_or(Orb::Divine)),
        currency: exchange_currencies::shown(id),
    }
}

/// The price of an offer of items, as its row and its tooltip write it.
pub fn offer_price(price: &Price) -> RowPrice {
    row_price(price.amount, &price.currency)
}

/// Whether one item for `amount` of the currency `id` is far below `reference`.
fn is_suspicious(amount: f64, id: &str, reference: Option<Reference>) -> bool {
    reference.is_some_and(|reference| reference.suspicious(amount, id))
}

/// How long ago an offer was `listed`, at `now`; zero when it was listed after `now`, the
/// clocks disagreeing.
fn listed_since(listed: Option<SystemTime>, now: SystemTime) -> Option<Duration> {
    listed.map(|listed| now.duration_since(listed).unwrap_or_default())
}

impl Counting<'_> {
    /// Why the estimate doesn't count `offer`, as its row marks it: as the estimate counts it
    /// ([`OfferWorth::of`]) for an item priced by its offers; otherwise, another kind of
    /// quality only.
    fn not_counted(self, offer: &ItemOffer) -> Option<NotCounted> {
        let Some(worth) = self.estimate_worth else {
            return offer
                .other_quality(self.searched_catalyst)
                .map(NotCounted::OtherQuality);
        };
        match OfferWorth::of(offer, worth, self.searched_catalyst) {
            OfferWorth::OtherQuality(kind) => Some(NotCounted::OtherQuality(kind)),
            OfferWorth::UnpricedCurrency => Some(NotCounted::UnpricedCurrency),
            OfferWorth::Exalted(_) | OfferWorth::Unpriced => None,
        }
    }
}

/// What the rows of the offers of a copied item show of their items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct OfferFacts {
    /// The level of the copied item ([`compared_level`]), with which each row shows the level
    /// of its item.
    pub compared_level: Option<u32>,
    /// Each row shows the rarity of its item by a bar, whether the filter of the rarity is
    /// checked or not: the offers of a normal, magic or rare item, a jewel and a waystone too,
    /// which are of three rarities once that filter is unchecked ([`RarityFilter::of`]); not
    /// those of a unique or of a gem, all of one kind.
    pub has_rarity_bars: bool,
}

impl OfferFacts {
    /// What the rows of the offers of the copied `item` show.
    pub(super) fn of(item: &Item) -> Self {
        Self {
            compared_level: compared_level(item),
            has_rarity_bars: RarityFilter::of(item.rarity()).is_some(),
        }
    }
}

/// The level of a copied `item` whose offers show the levels of their items, which are compared
/// with it: a normal, magic or rare item, a jewel too, whose level tells what a craft can still
/// give. A unique, whose modifiers don't depend on its level, a waystone, told by its tier, and a
/// gem, by its own level, show none.
fn compared_level(item: &Item) -> Option<u32> {
    match item.rarity() {
        Rarity::Normal | Rarity::Magic | Rarity::Rare => {
            item.item_level().filter(|_| !item.is_waystone())
        }
        Rarity::Unique | Rarity::Currency | Rarity::Gem => None,
    }
}

/// The rows of the offers of a search of items, at `now`, as they count: an offer the
/// estimate doesn't count is marked, and never suspicious, its market or its currency not the
/// item's. Each row shows what the copied item asks of its item (`facts`): its level, its
/// rarity.
pub(super) fn item_rows(
    offers: &[ItemOffer],
    counting: Counting,
    facts: OfferFacts,
    now: SystemTime,
) -> Vec<Row> {
    offers
        .iter()
        .map(|offer| {
            let not_counted = counting.not_counted(offer);
            let middle = facts.compared_level.and_then(|compared| {
                let level = offer.item.item_level?;
                Some(Middle::ItemLevel {
                    level,
                    is_below: level < compared,
                })
            });
            Row {
                price: offer.price.as_ref().map(offer_price),
                is_suspicious: not_counted.is_none()
                    && offer
                        .price
                        .as_ref()
                        .is_some_and(|Price { amount, currency }| {
                            is_suspicious(*amount, currency, counting.reference)
                        }),
                not_counted,
                middle,
                sale: offer.sale,
                listed: listed_since(offer.listed, now),
                rarity: offer.item.rarity.filter(|_| facts.has_rarity_bars),
            }
        })
        .collect()
}

/// The rows of the offers of the currency exchange, at `now`: the price of one item.
pub(super) fn exchange_rows(
    offers: &[ExchangeOffer],
    reference: Option<Reference>,
    now: SystemTime,
) -> Vec<Row> {
    offers
        .iter()
        .map(|offer| {
            let unit = offer.unit_price();
            Row {
                price: Some(row_price(unit, &offer.pay.currency)),
                is_suspicious: is_suspicious(unit, &offer.pay.currency, reference),
                not_counted: None,
                middle: Some(Middle::Stock(offer.stock)),
                sale: Sale::InPerson(offer.seller),
                listed: listed_since(offer.listed, now),
                rarity: None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
