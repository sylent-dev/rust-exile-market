use super::*;
use crate::trade::offers::SellerStatus;

/// `/exchange` on 2026-10-26, shortened, with a second listing.
pub const EXCHANGE: &str = r#"{"id": "H4sI", "complexity": null, "total": 2, "result": {
    "e3ab": {"id": "e3ab", "item": null, "listing": {
        "indexed": "2026-10-23T05:30:09+00:00",
        "account": {"name": "Bruce", "online": {"league": "Forbidden Rites", "status": "afk"}},
        "offers": [{
            "exchange": {"currency": "exalted", "amount": 600, "whisper": "{0} Exalted Orb"},
            "item": {"currency": "divine", "amount": 1, "stock": 10, "id": "e3ab", "whisper": "{0} Divine Orb"}
        }],
        "whisper": "@Neyge Hi, I'd like to buy your {0} for my {1} in Forbidden Rites"
    }},
    "0a1b": {"id": "0a1b", "item": null, "listing": {
        "indexed": "2026-10-24T05:30:09+00:00",
        "account": {"name": "Other", "online": null},
        "offers": [{
            "exchange": {"currency": "exalted", "amount": 1250, "whisper": "{0} Exalted Orb"},
            "item": {"currency": "divine", "amount": 2, "stock": 4, "id": "0a1b", "whisper": "{0} Divine Orb"}
        }],
        "whisper": "@Other Hi, I'd like to buy your {0} for my {1} in Forbidden Rites"
    }}
}}"#;

#[test]
fn the_offers_of_the_exchange_are_read_the_cheapest_first() {
    let exchange: ApiExchange = serde_json::from_str(EXCHANGE).expect("read");

    let offers = exchange.offers();

    assert_eq!(offers.len(), 2);
    // 625 exalted for one divine, listed first by its id, comes second.
    assert!((offers[0].unit_price() - 600.0).abs() < f64::EPSILON);
    assert_eq!(offers[0].stock, 10);
    assert_eq!(offers[0].seller, SellerStatus::Away);
    assert_eq!(
        offers[0].whisper,
        "@Neyge Hi, I'd like to buy your 1 Divine Orb for my 600 Exalted Orb in Forbidden Rites"
    );
    assert!((offers[1].unit_price() - 625.0).abs() < f64::EPSILON);
    assert_eq!(offers[1].seller, SellerStatus::Offline);
}

#[test]
fn an_exchange_without_offers_is_an_empty_list() {
    let exchange: ApiExchange =
        serde_json::from_str(r#"{"id": "H4sI", "complexity": null, "result": [], "total": 0}"#)
            .expect("read");

    assert_eq!(exchange.offers(), Vec::new());
}

#[test]
fn a_listing_of_the_exchange_that_cant_be_read_is_left_out() {
    // The first listing loses its account.
    let answer = EXCHANGE.replacen(
        r#""account": {"name": "Bruce""#,
        r#""seller": {"name": "Bruce""#,
        1,
    );
    let exchange: ApiExchange = serde_json::from_str(&answer).expect("read");

    let offers = exchange.offers();

    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].seller, SellerStatus::Offline);
}

#[test]
fn an_exchange_none_of_whose_listings_can_be_read_is_an_error() {
    let answer = EXCHANGE.replace(r#""account":"#, r#""seller":"#);

    assert!(serde_json::from_str::<ApiExchange>(&answer).is_err());
}

#[test]
fn an_exchange_without_its_total_is_read() {
    let answer = EXCHANGE.replacen(r#""total": 2, "#, "", 1);
    let exchange: ApiExchange = serde_json::from_str(&answer).expect("read");

    assert_eq!(exchange.total, None);
    assert_eq!(exchange.offers().len(), 2);
}

#[test]
fn a_whisper_of_the_exchange_is_empty_when_a_side_has_no_text() {
    // The first listing, the cheapest, loses the text of the Exalted Orbs it asks, then of the
    // Divine Orbs it sells.
    for side in [
        r#", "whisper": "{0} Exalted Orb""#,
        r#", "whisper": "{0} Divine Orb""#,
    ] {
        let answer = EXCHANGE.replacen(side, "", 1);
        let exchange: ApiExchange = serde_json::from_str(&answer).expect("read");

        let whispers: Vec<String> = exchange
            .offers()
            .into_iter()
            .map(|offer| offer.whisper)
            .collect();
        assert_eq!(
            whispers,
            [
                "", // no half sentence
                "@Other Hi, I'd like to buy your 2 Divine Orb for my 1250 Exalted Orb in Forbidden Rites",
            ],
            "{side}"
        );
    }
}

/// The security audit of 2026-11-29: the player pastes the whisper into the chat of the game,
/// where a line break could end the message and start another.
#[test]
fn a_whisper_of_the_exchange_is_read_on_one_line_without_control_characters() {
    let exchange = EXCHANGE
        .replace("{0} Divine Orb", r"{0} Divine\nOrb")
        .replace("for my {1} in Forbidden Rites", r"for my {1}\n/exit");
    let exchange: ApiExchange = serde_json::from_str(&exchange).expect("read");

    let whispers: Vec<String> = exchange
        .offers()
        .into_iter()
        .map(|offer| offer.whisper)
        .collect();
    assert_eq!(
        whispers,
        [
            "@Neyge Hi, I'd like to buy your 1 Divine Orb for my 600 Exalted Orb /exit",
            "@Other Hi, I'd like to buy your 2 Divine Orb for my 1250 Exalted Orb /exit",
        ]
    );
}
