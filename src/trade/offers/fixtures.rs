//! The offers the tests build, plain, which a test changes with the syntax of a struct update: an
//! offer of an item with its price (`ItemOffer { sale, ..item_offer(1.0, "divine") }`), its item
//! (`OfferItem { gem_level, ..offer_item("Comet") }`, since a struct update reaches the first level
//! only); and every offer read from the answers of the tests of `/fetch`, for the tests that draw
//! offers. The answers stay beside the tests that read them: `fetch::tests` is `pub(super)` so that
//! this file reads them.

use std::time::SystemTime;

use super::fetch::tests::answers_of_1_0::{
    GEMS_OF_STRENGTH, RUNES_AND_ENCHANTMENTS, WAYSTONES_OF_1_0,
};
use super::fetch::tests::{
    CURRENCIES, FETCH, FRENCH_QUALITY, GEMS_AND_ARMOURS, QUALITIES, WAYSTONES,
};
use super::{ApiFetch, ItemOffer, OfferItem, Price, Sale, SellerStatus};
use crate::item::Requirements;
use crate::language::Language;

/// An offer of a plain Gold Ring for `amount` of the currency `currency`, by a seller online,
/// listed at the start of the Unix time.
pub fn item_offer(amount: f64, currency: &str) -> ItemOffer {
    ItemOffer {
        id: "a".to_owned(),
        price: Some(Price {
            amount,
            currency: currency.to_owned(),
        }),
        sale: Sale::InPerson(SellerStatus::Online),
        seller_account: None,
        listed: Some(SystemTime::UNIX_EPOCH),
        whisper: String::new(),
        item: offer_item("Gold Ring"),
    }
}

/// An item of `base_type` without rarity, name, item level, quality, requirement, property nor
/// modifier, and not corrupted.
pub fn offer_item(base_type: &str) -> OfferItem {
    OfferItem {
        rarity: None,
        name: None,
        base_type: base_type.to_owned(),
        item_level: None,
        stack_size: None,
        corrupted: false,
        quality: None,
        gem_level: None,
        gem_sockets: None,
        requirements: Requirements::default(),
        waystone_properties: Vec::new(),
        waystone_unread: false,
        modifiers: Vec::new(),
    }
}

/// The offers of items of every answer of the tests of `/fetch`, as read on the trade site of
/// `language`: rings, qualities, waystones, gems and armours, those of Path of Exile 2 1.0 with
/// their runes and enchantments among them, for the tests that draw offers.
pub fn every_item_offer(language: Language) -> Vec<ItemOffer> {
    [
        FETCH,
        QUALITIES,
        FRENCH_QUALITY,
        WAYSTONES,
        GEMS_AND_ARMOURS,
        RUNES_AND_ENCHANTMENTS,
        GEMS_OF_STRENGTH,
        WAYSTONES_OF_1_0,
    ]
    .into_iter()
    .flat_map(|answer| {
        serde_json::from_str::<ApiFetch>(answer)
            .expect("read")
            .offers(language)
    })
    .collect()
}

/// The offers of currencies of the answer of the tests of `/fetch`, with stacks and without.
pub fn every_currency_offer() -> Vec<ItemOffer> {
    serde_json::from_str::<ApiFetch>(CURRENCIES)
        .expect("read")
        .offers(Language::English)
}
