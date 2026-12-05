//! The offers of the trade site, as the application shows them: the listed items of a search,
//! and the offers of the currency exchange, read from its answers ([`fetch`], [`exchange`]).

use std::time::SystemTime;

use crate::item::{
    Catalyst, QualityKind, Rarity, Requirements, USUAL_QUALITY, WaystoneValue, whole_percent,
};

mod dates;
mod exchange;
mod fetch;
mod item_properties;
mod markup;

pub(super) use exchange::ApiExchange;
pub(super) use fetch::{ApiFetch, ApiSearch};

/// The stat of `+#% to Maximum Quality` (the Essence of the Breach, the implicit of a Breach
/// Ring), whatever its kind (`explicit.`, `implicit.`…).
const MAXIMUM_QUALITY_STAT: &str = "stat_2039822488";

/// The status of a seller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SellerStatus {
    Online,
    Away,
    Offline,
}

/// How an offer of items is bought.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sale {
    /// At once on the trade site, from a Merchant's Tab, even while its seller is offline: it
    /// has no seller status. The buyer pays `gold` besides the price (its `fee`).
    InstantBuyout { gold: f64 },
    /// From its seller, by a whisper in the game.
    InPerson(SellerStatus),
}

impl Sale {
    /// Whether a whisper reaches someone who can answer it: a seller in person, online or
    /// away. An offer of instant buyout is bought on the trade site, signed in, which the
    /// application never is.
    #[must_use]
    pub fn can_whisper(self) -> bool {
        match self {
            Sale::InPerson(SellerStatus::Online | SellerStatus::Away) => true,
            Sale::InPerson(SellerStatus::Offline) | Sale::InstantBuyout { .. } => false,
        }
    }
}

/// A price asked, e.g. 3 `divine`.
#[derive(Debug, Clone, PartialEq)]
pub struct Price {
    pub amount: f64,
    /// The id of the currency on the trade site (`exalted`, `divine`, `chaos`…).
    pub currency: String,
}

/// A listed item.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemOffer {
    pub id: String,
    /// `None` for an item listed without a price.
    pub price: Option<Price>,
    pub sale: Sale,
    /// The account of the seller (`account.name`), whose offers alone Check on trade of the
    /// tooltip searches; none when the trade site doesn't give it.
    pub seller_account: Option<String>,
    pub listed: Option<SystemTime>,
    /// The message to paste in the game chat, in the language of the trade site searched.
    pub whisper: String,
    pub item: OfferItem,
}

/// What the tooltip of an offer shows of its item.
#[derive(Debug, Clone, PartialEq)]
pub struct OfferItem {
    /// Normal, magic, rare or unique; `None` when the trade site doesn't say.
    pub rarity: Option<Rarity>,
    pub name: Option<String>,
    pub base_type: String,
    /// None for an item without item level: the trade site gives a gem 0.
    pub item_level: Option<u32>,
    pub corrupted: bool,
    pub quality: Option<OfferQuality>,
    /// The level of a skill gem; none for another item.
    pub gem_level: Option<u32>,
    /// The sockets of a skill gem, for its support gems; none for another item.
    pub gem_sockets: Option<u32>,
    /// The level and the attributes the item requires.
    pub requirements: Requirements,
    /// The properties of a waystone, in the order of the trade site; none for another item.
    pub waystone_properties: Vec<WaystoneValue>,
    /// Whether a property of the waystone couldn't be read: a property it seems to lack may be
    /// that one, under another name.
    pub waystone_unread: bool,
    pub modifiers: Vec<OfferModifier>,
}

/// The quality of a listed item.
#[derive(Debug, Clone, PartialEq)]
pub struct OfferQuality {
    pub value: u32,
    /// The kind of the quality of a catalyst, as the trade site writes it (`Quality (Attack
    /// Modifiers)`); none for the quality of the base.
    pub kind: Option<QualityKind>,
}

impl ItemOffer {
    /// The kind of the quality of a catalyst of the item, when it is another kind than
    /// `searched_catalyst`, the kind searched, if one is: its filter searches any kind. A kind
    /// the application doesn't know can't be told apart.
    #[must_use]
    pub fn other_quality(&self, searched_catalyst: Option<Catalyst>) -> Option<Catalyst> {
        let searched = searched_catalyst?;
        self.item
            .quality
            .as_ref()
            .and_then(|quality| quality.kind.as_ref()?.catalyst)
            .filter(|&kind| kind != searched)
    }

    /// Whether the item has the quality of a catalyst of another kind than
    /// `searched_catalyst`, the kind searched, if one is.
    #[must_use]
    pub fn has_other_quality(&self, searched_catalyst: Option<Catalyst>) -> bool {
        self.other_quality(searched_catalyst).is_some()
    }
}

impl OfferItem {
    /// The highest quality of a catalyst on the item: 20 %, more with its modifiers `+#% to
    /// Maximum Quality`. A quality left beyond it when such a modifier was removed stays (seen
    /// on the trade site on 2026-10-31: amulets of 50 % without it).
    #[must_use]
    pub fn max_catalyst_quality(&self) -> u32 {
        self.modifiers
            .iter()
            .filter(|modifier| {
                modifier
                    .stat
                    .as_deref()
                    .is_some_and(|stat| stat.rsplit('.').next() == Some(MAXIMUM_QUALITY_STAT))
            })
            // `+20% to Maximum Quality`, `+20% à la Qualité maximale`.
            .filter_map(|modifier| whole_percent(modifier.text.split_whitespace().next()?))
            .fold(USUAL_QUALITY, u32::saturating_add)
    }
}

/// A modifier line of an offer, without the markup of the trade site.
#[derive(Debug, Clone, PartialEq)]
pub struct OfferModifier {
    pub kind: ModifierKind,
    pub text: String,
    /// The stat id, e.g. `explicit.stat_3917489142`.
    pub stat: Option<String>,
}

/// The kind of a modifier line of an offer, as the tooltip of the game sorts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifierKind {
    Enchant,
    Rune,
    Implicit,
    Explicit,
}

/// An offer of the currency exchange: `get` for `pay`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExchangeOffer {
    pub seller: SellerStatus,
    pub listed: Option<SystemTime>,
    pub pay: Price,
    pub get: Price,
    /// How many of the item the seller has.
    pub stock: u64,
    pub whisper: String,
}

impl ExchangeOffer {
    /// The price of one item, in the currency paid.
    #[must_use]
    pub fn unit_price(&self) -> f64 {
        self.pay.amount / self.get.amount
    }
}

#[cfg(test)]
pub mod fixtures;
#[cfg(test)]
mod tests;
