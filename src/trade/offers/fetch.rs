//! The answers of `/search` and of `/fetch`: the ids of the offers found, then the listed
//! items, with what can't be read of them, to log.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde::de::{self, Deserializer};
use serde_json::Value;

use super::item_properties::{self, ApiProperty, UnreadProperty};
use super::markup::{chat_line, plain_text, with_grammar_resolved};
use super::{ItemOffer, ModifierKind, OfferItem, OfferModifier, Price, Sale, SellerStatus};
use crate::dates::parse_time;
use crate::exchange_currencies;
use crate::http;
use crate::item::{Rarity, without_tier};
use crate::language::Language;
use crate::logging;

/// The answer of `/search`.
#[derive(Debug, Deserialize)]
pub struct ApiSearch {
    pub id: String,
    /// The ids of the offers, the cheapest first.
    pub result: Vec<String>,
    /// Only shown: the offers are worth having without it.
    #[serde(default)]
    total: Option<u64>,
}

impl ApiSearch {
    /// The offers found; without the count of the trade site, at least those it gave, so
    /// that an estimate never stands next to "0 similar".
    pub fn total(&self) -> u64 {
        self.total.unwrap_or(self.result.len() as u64)
    }
}

/// The answer of `/fetch`.
#[derive(Debug, Deserialize)]
pub struct ApiFetch {
    #[serde(deserialize_with = "listed")]
    result: Vec<ApiListed>,
}

/// The offers of `/fetch`: `null` for an offer gone since the search, left out first, so that
/// it doesn't count as an offer read; then an offer the application can't read is left out
/// ([`http::read_each`]).
fn listed<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<ApiListed>, D::Error> {
    let mut offers = Vec::<Value>::deserialize(deserializer)?;
    offers.retain(|offer| !offer.is_null());
    http::read_each(offers).map_err(de::Error::custom)
}

/// An offer of `/fetch`: its id, how it is listed, and its item.
#[derive(Debug, Deserialize)]
struct ApiListed {
    id: String,
    listing: ApiListing,
    item: ApiItem,
}

/// How an item is listed: when, at what price, by whom, and the whisper to buy it.
#[derive(Debug, Deserialize)]
struct ApiListing {
    indexed: Option<String>,
    price: Option<ApiPrice>,
    /// The gold the buyer pays, given for an offer of instant buyout only (measured on
    /// 2026-11-28, `docs/trade-site-usage.md`).
    fee: Option<f64>,
    account: ApiAccount,
    #[serde(default)]
    whisper: String,
}

/// The price asked for an item: an amount of a currency, by its id on the trade site.
#[derive(Debug, Deserialize)]
struct ApiPrice {
    amount: f64,
    currency: String,
}

/// The account of a seller.
#[derive(Debug, Deserialize)]
struct ApiAccount {
    name: Option<String>,
    online: Option<ApiOnline>,
}

/// Where a seller is online, with its status, `afk` when away; `null` or `false` when offline
/// (answers of 2026-10-26 and of 2026-12-30). `true` was never seen.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum ApiOnline {
    Somewhere { status: Option<String> },
    Told(bool),
}

/// A listed item, as `/fetch` gives it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiItem {
    #[serde(default)]
    name: String,
    #[serde(default)]
    type_line: String,
    base_type: Option<String>,
    ilvl: Option<u32>,
    stack_size: Option<u32>,
    #[serde(default)]
    corrupted: bool,
    /// `[Quality]`, `Quality (Attack Modifiers)`…, each with its values, `[["+20%", 1]]`.
    #[serde(default)]
    properties: Vec<ApiProperty>,
    /// `Level`, `[Intelligence|Int]`…, each with its value, `[["90", 0]]`.
    #[serde(default)]
    requirements: Vec<ApiProperty>,
    /// The sockets of a gem for its support gems, `["W", "W"]`; none for another item.
    gem_sockets: Option<Vec<de::IgnoredAny>>,
    /// `Unique`, `Rare`…
    rarity: Option<String>,
    /// 0 normal, 1 magic, 2 rare, 3 unique, as in the API of Path of Exile 1.
    frame_type: Option<u32>,
    #[serde(default)]
    enchant_mods: Vec<ApiModifier>,
    #[serde(default)]
    rune_mods: Vec<ApiModifier>,
    #[serde(default)]
    implicit_mods: Vec<ApiModifier>,
    #[serde(default)]
    explicit_mods: Vec<ApiModifier>,
    /// Explicit modifiers too, listed apart in the API of Path of Exile 1: on 2026-10-26, the
    /// fractured items of Path of Exile 2 had their fractured lines in `explicitMods` only.
    #[serde(default)]
    fractured_mods: Vec<ApiModifier>,
    #[serde(default)]
    desecrated_mods: Vec<ApiModifier>,
}

/// A modifier as `/fetch` gives it: with its stat on 2026-10-26, a plain text in the API of
/// Path of Exile 1.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum ApiModifier {
    Detailed {
        description: String,
        hash: Option<String>,
    },
    Text(String),
}

impl ApiFetch {
    /// The answer cut to its first `count` offers: the list of the offers draws a row for each
    /// one kept, at each frame, and the size of an answer is bounded in bytes only.
    #[must_use]
    pub fn at_most(mut self, count: usize) -> Self {
        self.result.truncate(count);
        self
    }

    /// The offers, in the order of the ids asked, from the trade site of `language`; an offer
    /// gone since the search is left out, and so is an offer priced in a currency whose
    /// offers aren't shown, the waystones or one the application doesn't know.
    pub fn offers(self, language: Language) -> Vec<ItemOffer> {
        let (offers, unreadable): (Vec<ItemOffer>, Vec<Unreadable>) = self
            .result
            .into_iter()
            .map(|listed| listed.offer(language))
            .unzip();
        for warning in warnings(&unreadable) {
            log::warn!("{warning}");
        }
        let (offers, left_out): (Vec<ItemOffer>, Vec<ItemOffer>) =
            offers.into_iter().partition(|offer| {
                offer
                    .price
                    .as_ref()
                    .is_none_or(|price| exchange_currencies::currency(&price.currency).is_some())
            });
        // A currency the application doesn't know was added to the trade site since the icons
        // were taken: `tools/exchange-icons` takes them again.
        let unknown_currencies: BTreeSet<&str> = left_out
            .iter()
            .filter_map(|offer| offer.price.as_ref())
            .map(|price| price.currency.as_str())
            .filter(|id| !exchange_currencies::known(id))
            .collect();
        for id in unknown_currencies {
            log::warn!(
                "Trade site: offers left out, priced in an unknown currency, {}",
                logging::plain(id)
            );
        }
        let unknown: BTreeSet<&str> = offers
            .iter()
            .filter_map(|offer| offer.item.quality.as_ref()?.kind.as_ref())
            .filter(|kind| kind.catalyst.is_none())
            .map(|kind| kind.words.as_str())
            .collect();
        for words in unknown {
            log::warn!(
                "Trade site: an unknown kind of quality, {}",
                logging::plain(words)
            );
        }
        offers
    }
}

/// What can't be read of an offer, to log: a name or a value the application doesn't know,
/// maybe changed by a patch.
#[derive(Debug, Default, PartialEq)]
struct Unreadable {
    /// The line of its quality.
    quality: Option<String>,
    /// The properties of an offer of waystone that can't be read. Every property of a
    /// waystone listed by the trade site is one of the six the application reads, or the level
    /// of its monsters, left out: one it doesn't read was renamed, or its value changed form.
    waystone_properties: Vec<UnreadProperty>,
}

/// The warnings of what can't be read of the offers of a page, each once: a name the
/// application doesn't know once, whatever its values.
fn warnings(unreadable: &[Unreadable]) -> Vec<String> {
    let qualities: BTreeSet<&String> = unreadable
        .iter()
        .filter_map(|lines| lines.quality.as_ref())
        .collect();
    let properties: BTreeSet<&UnreadProperty> = unreadable
        .iter()
        .flat_map(|lines| &lines.waystone_properties)
        .collect();
    qualities
        .into_iter()
        .map(|line| format!("Trade site: a quality that can't be read, {line}"))
        .chain(properties.into_iter().map(|property| match property {
            UnreadProperty::Name(name) => {
                format!("Trade site: an unknown property of a waystone, {name}")
            }
            UnreadProperty::Value(line) => {
                format!("Trade site: a property of a waystone that can't be read, {line}")
            }
        }))
        .collect()
}

impl ApiListed {
    /// The offer, and its lines that can't be read.
    fn offer(self, language: Language) -> (ItemOffer, Unreadable) {
        let item = self.item;
        let (quality, unreadable_quality) = item_properties::quality(&item.properties, language);
        let base_type = plain_text(item.base_type.as_deref().unwrap_or(&item.type_line));
        // A waystone, whose base type holds its tier.
        let (waystone_properties, unreadable_waystone) =
            if without_tier(language, &base_type).is_some() {
                item_properties::waystone_properties(&item.properties, language)
            } else {
                (Vec::new(), Vec::new())
            };
        let sale = self.listing.sale();
        let offer = ItemOffer {
            id: self.id,
            price: self.listing.price.map(|price| Price {
                amount: price.amount,
                currency: price.currency,
            }),
            sale,
            seller_account: self.listing.account.name.filter(|name| !name.is_empty()),
            listed: self.listing.indexed.as_deref().and_then(parse_time),
            whisper: chat_line(&with_grammar_resolved(&self.listing.whisper)),
            item: OfferItem {
                rarity: rarity(item.rarity.as_deref(), item.frame_type),
                name: Some(plain_text(&item.name)).filter(|name| !name.is_empty()),
                base_type,
                item_level: item.ilvl.filter(|&level| level > 0),
                stack_size: item.stack_size,
                corrupted: item.corrupted,
                quality,
                gem_level: item.properties.iter().find_map(ApiProperty::gem_level),
                gem_sockets: item
                    .gem_sockets
                    .as_ref()
                    .and_then(|sockets| u32::try_from(sockets.len()).ok()),
                requirements: item_properties::requirements(&item.requirements),
                waystone_properties,
                waystone_unread: !unreadable_waystone.is_empty(),
                modifiers: item.modifiers(),
            },
        };
        let unreadable = Unreadable {
            quality: unreadable_quality,
            waystone_properties: unreadable_waystone,
        };
        (offer, unreadable)
    }
}

/// The rarity of a listed item, from its name, or else from its frame.
fn rarity(name: Option<&str>, frame_type: Option<u32>) -> Option<Rarity> {
    match (name, frame_type) {
        (Some("Normal"), _) | (None, Some(0)) => Some(Rarity::Normal),
        (Some("Magic"), _) | (None, Some(1)) => Some(Rarity::Magic),
        (Some("Rare"), _) | (None, Some(2)) => Some(Rarity::Rare),
        (Some("Unique"), _) | (None, Some(3)) => Some(Rarity::Unique),
        _ => None,
    }
}

impl ApiItem {
    /// Its modifiers, by kind: the fractured and the desecrated lines among the explicit ones.
    fn modifiers(&self) -> Vec<OfferModifier> {
        [
            (ModifierKind::Enchant, &self.enchant_mods),
            (ModifierKind::Rune, &self.rune_mods),
            (ModifierKind::Implicit, &self.implicit_mods),
            (ModifierKind::Explicit, &self.fractured_mods),
            (ModifierKind::Explicit, &self.explicit_mods),
            (ModifierKind::Explicit, &self.desecrated_mods),
        ]
        .into_iter()
        .flat_map(|(kind, modifiers)| {
            modifiers
                .iter()
                .map(move |modifier| modifier.offer_modifier(kind))
        })
        .collect()
    }
}

impl ApiModifier {
    /// The line of an offer, of the kind `kind`, without the markup of the trade site.
    fn offer_modifier(&self, kind: ModifierKind) -> OfferModifier {
        let (text, stat) = match self {
            Self::Detailed { description, hash } => (description, hash.as_deref()),
            Self::Text(text) => (text, None),
        };
        OfferModifier {
            kind,
            text: plain_text(text),
            // `stat.explicit.stat_3917489142`, as the queries write it.
            stat: stat.map(|hash| hash.strip_prefix("stat.").unwrap_or(hash).to_owned()),
        }
    }
}

impl ApiListing {
    /// An offer of instant buyout by its gold fee, its seller at `null` whether online or not;
    /// otherwise one in person.
    fn sale(&self) -> Sale {
        match self.fee {
            Some(gold) => Sale::InstantBuyout { gold },
            None => Sale::InPerson(self.account.status()),
        }
    }
}

impl ApiAccount {
    /// The status of the seller: offline without `online` or with `false`, away when its status
    /// is `afk`, online otherwise.
    fn status(&self) -> SellerStatus {
        match &self.online {
            None | Some(ApiOnline::Told(false)) => SellerStatus::Offline,
            Some(ApiOnline::Somewhere { status }) if status.as_deref() == Some("afk") => {
                SellerStatus::Away
            }
            Some(ApiOnline::Somewhere { .. } | ApiOnline::Told(true)) => SellerStatus::Online,
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
