//! The answer of `/exchange`: the offers of the currency exchange, and their whispers.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::de::{self, Deserializer};
use serde_json::Value;

use super::dates::parse_time;
use super::fetch::ApiAccount;
use super::markup::chat_line;
use super::{ExchangeOffer, Price};
use crate::http;

/// The answer of `/exchange`.
#[derive(Debug, Deserialize)]
pub struct ApiExchange {
    #[serde(deserialize_with = "listings")]
    result: BTreeMap<String, ApiExchangeListed>,
    /// Only shown: the offers are worth having without it.
    #[serde(default)]
    pub total: Option<u64>,
}

/// The listings of `/exchange` by id; an empty list without offers. A listing the application
/// can't read is left out ([`http::read_each_keyed`]).
fn listings<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, ApiExchangeListed>, D::Error> {
    let listings = match Value::deserialize(deserializer)? {
        Value::Array(listings) if listings.is_empty() => return Ok(BTreeMap::new()),
        listings => BTreeMap::<String, Value>::deserialize(listings).map_err(de::Error::custom)?,
    };
    let listings = http::read_each_keyed(listings.into_iter().collect());
    Ok(listings.map_err(de::Error::custom)?.into_iter().collect())
}

/// A listing of `/exchange`.
#[derive(Debug, Deserialize)]
struct ApiExchangeListed {
    listing: ApiExchangeListing,
}

/// A listing of the exchange: when, by whom, its offers, and the sentence of their whispers.
#[derive(Debug, Deserialize)]
struct ApiExchangeListing {
    indexed: Option<String>,
    account: ApiAccount,
    #[serde(deserialize_with = "http::each")]
    offers: Vec<ApiExchangeOffer>,
    /// `@seller Hi, I'd like to buy your {0} for my {1} in League`.
    #[serde(default)]
    whisper: String,
}

/// One offer of a listing of the exchange: what the buyer pays, `exchange`, for what they
/// get, `item`.
#[derive(Debug, Deserialize)]
struct ApiExchangeOffer {
    exchange: ApiExchangeSide,
    item: ApiExchangeSide,
}

/// One side of an offer of the exchange: an amount of a currency, by its id on the trade site.
#[derive(Debug, Deserialize)]
struct ApiExchangeSide {
    currency: String,
    amount: f64,
    /// How many of the currency the seller has, on the side of the item.
    stock: Option<u64>,
    /// `{0} Divine Orb`.
    #[serde(default)]
    whisper: String,
}

impl ApiExchange {
    /// The offers, the cheapest first as the trade site sorts them; a listing can hold
    /// several.
    pub fn offers(self) -> Vec<ExchangeOffer> {
        let mut offers: Vec<ExchangeOffer> = self
            .result
            .into_values()
            .flat_map(|listed| {
                let listing = listed.listing;
                let seller = listing.account.status();
                let listed = listing.indexed.as_deref().and_then(parse_time);
                let whisper = listing.whisper;
                listing.offers.into_iter().map(move |offer| ExchangeOffer {
                    seller,
                    listed,
                    whisper: exchange_whisper(&whisper, &offer),
                    stock: offer.item.stock.unwrap_or(0),
                    pay: offer.exchange.price(),
                    get: offer.item.price(),
                })
            })
            .filter(|offer| offer.get.amount > 0.0)
            .collect();
        // The listings come by id: sorted again, the cheapest first.
        offers.sort_by(|first, second| first.unit_price().total_cmp(&second.unit_price()));
        offers
    }
}

impl ApiExchangeSide {
    /// Its amount of its currency, as the application shows a price.
    fn price(&self) -> Price {
        Price {
            amount: self.amount,
            currency: self.currency.clone(),
        }
    }
}

/// The whisper of an offer of the exchange, from the sentence of its listing and the texts of
/// its two sides; none when one of the three is missing, rather than half a sentence.
fn exchange_whisper(listing: &str, offer: &ApiExchangeOffer) -> String {
    if [listing, &offer.item.whisper, &offer.exchange.whisper]
        .iter()
        .any(|text| text.is_empty())
    {
        return String::new();
    }
    let whisper = listing
        .replacen("{0}", &side_text(&offer.item), 1)
        .replacen("{1}", &side_text(&offer.exchange), 1);
    chat_line(&whisper)
}

/// `1 Divine Orb`, from `{0} Divine Orb`.
fn side_text(side: &ApiExchangeSide) -> String {
    side.whisper
        .replacen("{0}", &crate::format::number(side.amount), 1)
}

#[cfg(test)]
pub(super) mod tests;
