use super::*;
use crate::language::Language;

#[test]
fn only_a_seller_in_person_online_or_away_can_be_whispered() {
    let sales = [
        Sale::InPerson(SellerStatus::Online),
        Sale::InPerson(SellerStatus::Away),
        Sale::InPerson(SellerStatus::Offline),
        Sale::InstantBuyout { gold: 15136.0 },
    ];

    let can_whisper = sales.map(Sale::can_whisper);

    assert_eq!(can_whisper, [true, true, false, false]);
}

#[test]
fn every_maximum_quality_of_an_offer_adds_up() {
    // A Breach Ring with the Essence of the Breach: 20 % and both modifiers.
    let fetch: ApiFetch = serde_json::from_str(
        r#"{"result": [{"id": "r1", "listing": {"account": {}}, "item": {
            "typeLine": "Breach Ring", "rarity": "Rare",
            "properties": [{"name": "Quality (Attack Modifiers)", "values": [["+60%", 1]], "type": 6}],
            "implicitMods": [{"description": "+20% to Maximum [Quality]", "hash": "stat.implicit.stat_2039822488"}],
            "explicitMods": [
                {"description": "+20% to Maximum [Quality]", "hash": "stat.explicit.stat_2039822488"},
                {"description": "+12.5% to Maximum [Quality]", "hash": "stat.explicit.stat_2039822488"},
                {"description": "+5% to [Quality] of all Skills", "hash": "stat.explicit.stat_3655769732"}
            ]
        }}]}"#,
    )
    .expect("read");

    let offers = fetch.offers(Language::English);

    assert_eq!(offers[0].item.max_catalyst_quality(), 60, "not a decimal");
}
