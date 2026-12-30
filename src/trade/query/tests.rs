use super::*;
use crate::price::Orb;

#[test]
fn a_category_is_searched_among_the_type_filters() {
    let query = ItemQuery {
        name: None,
        base: SearchedBase::Category("weapon.bow"),
        rarity: Some(RarityFilter::NotUnique),
        states: StateFilters::default(),
        properties: Vec::new(),
        stats: Vec::new(),
        sellers: Sellers::default(),
        seller_account: None,
    };

    assert_eq!(
        query.to_json(),
        json!({
            "query": {
                "status": { "option": "available" },
                "filters": { "type_filters": { "filters": {
                    "category": { "option": "weapon.bow" },
                    "rarity": { "option": "nonunique" },
                } } },
            },
            "sort": { "price": "asc" }
        })
    );
}

#[test]
fn a_search_writes_only_its_filters() {
    let query = ItemQuery {
        name: None,
        base: SearchedBase::Type("Ruby Ring".to_owned()),
        rarity: None,
        states: StateFilters::default(),
        properties: Vec::new(),
        stats: Vec::new(),
        sellers: Sellers::default(),
        seller_account: None,
    };

    assert_eq!(
        query.to_json(),
        json!({
            "query": { "status": { "option": "available" }, "type": "Ruby Ring" },
            "sort": { "price": "asc" }
        })
    );
}

#[test]
fn the_corrupted_sanctified_and_mirrored_states_share_the_misc_filters() {
    let query = ItemQuery {
        name: None,
        base: SearchedBase::Type("Ruby Ring".to_owned()),
        rarity: Some(RarityFilter::NotUnique),
        states: StateFilters {
            corrupted: Some(false),
            sanctified: Some(false),
            mirrored: Some(false),
            ..StateFilters::default()
        },
        properties: Vec::new(),
        stats: Vec::new(),
        sellers: Sellers::default(),
        seller_account: None,
    };

    assert_eq!(
        query.to_json(),
        json!({
            "query": {
                "status": { "option": "available" },
                "type": "Ruby Ring",
                "filters": {
                    "type_filters": { "filters": { "rarity": { "option": "nonunique" } } },
                    "misc_filters": { "filters": {
                        "corrupted": { "option": "false" },
                        "sanctified": { "option": "false" },
                        "mirrored": { "option": "false" }
                    } }
                }
            },
            "sort": { "price": "asc" }
        })
    );
}

#[test]
fn the_twice_corrupted_and_fractured_states_have_their_own_ids() {
    let query = ItemQuery {
        name: None,
        base: SearchedBase::Type("Ruby Ring".to_owned()),
        rarity: None,
        states: StateFilters {
            twice_corrupted: Some(true),
            fractured: Some(true),
            ..StateFilters::default()
        },
        properties: Vec::new(),
        stats: Vec::new(),
        sellers: Sellers::default(),
        seller_account: None,
    };

    assert_eq!(
        query.to_json()["query"]["filters"]["misc_filters"],
        json!({ "filters": {
            "twice_corrupted": { "option": "true" },
            "fractured_item": { "option": "true" }
        } })
    );
}

#[test]
fn the_stats_and_the_corrupted_state_are_filters() {
    let query = ItemQuery {
        name: Some("Andvarius".to_owned()),
        base: SearchedBase::Type("Gold Ring".to_owned()),
        rarity: Some(RarityFilter::Unique),
        states: StateFilters {
            corrupted: Some(false),
            ..StateFilters::default()
        },
        properties: Vec::new(),
        stats: vec![
            StatFilter {
                ids: vec!["explicit.stat_3917489142".to_owned()],
                minimum: Some(55.0),
                maximum: None,
                rules_out: RulesOut::OfTheBase,
            },
            StatFilter {
                ids: vec!["explicit.stat_3261801346".to_owned()],
                minimum: None,
                maximum: None,
                rules_out: RulesOut::OfTheBase,
            },
        ],
        sellers: Sellers::default(),
        seller_account: None,
    };

    assert_eq!(
        query.to_json(),
        json!({
            "query": {
                "status": { "option": "available" },
                "name": "Andvarius",
                "type": "Gold Ring",
                "stats": [{ "type": "and", "filters": [
                    { "id": "explicit.stat_3917489142", "value": { "min": 55.0 } },
                    { "id": "explicit.stat_3261801346" }
                ] }],
                "filters": {
                    "type_filters": { "filters": { "rarity": { "option": "unique" } } },
                    "misc_filters": { "filters": { "corrupted": { "option": "false" } } }
                }
            },
            "sort": { "price": "asc" }
        })
    );
}

#[test]
fn a_local_and_a_global_stat_are_searched_in_a_count_group() {
    let query = ItemQuery {
        name: Some("Bloodthirst".to_owned()),
        base: SearchedBase::Type("Gold Ring".to_owned()),
        rarity: None,
        states: StateFilters::default(),
        properties: Vec::new(),
        stats: vec![
            StatFilter {
                ids: vec![
                    "explicit.stat_691932474".to_owned(),
                    "explicit.stat_803737631".to_owned(),
                ],
                minimum: Some(150.0),
                maximum: Some(200.0),
                rules_out: RulesOut::OfTheBase,
            },
            StatFilter {
                ids: vec!["explicit.stat_2250533757".to_owned()],
                minimum: None,
                maximum: Some(-15.0),
                rules_out: RulesOut::OfTheBase,
            },
        ],
        sellers: Sellers::default(),
        seller_account: None,
    };

    assert_eq!(
        query.to_json()["query"]["stats"],
        json!([
            { "type": "and", "filters": [
                { "id": "explicit.stat_2250533757", "value": { "max": -15.0 } }
            ] },
            { "type": "count", "value": { "min": 1 }, "filters": [
                { "id": "explicit.stat_691932474", "value": { "min": 150.0, "max": 200.0 } },
                { "id": "explicit.stat_803737631", "value": { "min": 150.0, "max": 200.0 } }
            ] }
        ])
    );
}

#[test]
fn a_count_group_without_limits_searches_its_ids_alone() {
    let query = ItemQuery {
        name: None,
        base: SearchedBase::Type("Gold Ring".to_owned()),
        rarity: None,
        states: StateFilters::default(),
        properties: Vec::new(),
        stats: vec![StatFilter {
            ids: vec![
                "explicit.stat_691932474".to_owned(),
                "explicit.stat_803737631".to_owned(),
            ],
            minimum: None,
            maximum: None,
            rules_out: RulesOut::OfTheBase,
        }],
        sellers: Sellers::default(),
        seller_account: None,
    };

    assert_eq!(
        query.to_json()["query"]["stats"],
        json!([{ "type": "count", "value": { "min": 1 }, "filters": [
            { "id": "explicit.stat_691932474" },
            { "id": "explicit.stat_803737631" }
        ] }])
    );
}

#[test]
fn a_limit_that_isnt_finite_isnt_sent() {
    let written = |minimum, maximum| {
        StatFilter {
            ids: Vec::new(),
            minimum: Some(minimum),
            maximum: Some(maximum),
            rules_out: RulesOut::OfTheBase,
        }
        .to_json("explicit.stat_3299347043")
    };

    assert_eq!(
        written(f64::NEG_INFINITY, 16.0),
        json!({ "id": "explicit.stat_3299347043", "value": { "max": 16.0 } })
    );
    assert_eq!(
        written(14.0, f64::INFINITY),
        json!({ "id": "explicit.stat_3299347043", "value": { "min": 14.0 } })
    );
    assert_eq!(
        written(f64::NAN, f64::NAN),
        json!({ "id": "explicit.stat_3299347043" })
    );
}

#[test]
fn the_properties_are_filters_and_the_base_type_may_be_left_out() {
    let query = ItemQuery {
        name: None,
        base: SearchedBase::Any,
        rarity: Some(RarityFilter::NotUnique),
        states: StateFilters {
            corrupted: Some(false),
            ..StateFilters::default()
        },
        properties: vec![
            PropertyFilter {
                property: Property::ItemLevel,
                minimum: Some(81.0),
                maximum: None,
                rules_out: RulesOut::OfTheLeague,
            },
            PropertyFilter {
                property: Property::Sockets,
                minimum: Some(3.0),
                maximum: None,
                rules_out: RulesOut::OfTheLeague,
            },
            PropertyFilter {
                property: Property::Quality,
                minimum: Some(24.0),
                maximum: None,
                rules_out: RulesOut::OfTheLeague,
            },
            PropertyFilter {
                property: Property::RequiredLevel,
                minimum: None,
                maximum: Some(40.0),
                rules_out: RulesOut::OfTheLeague,
            },
            PropertyFilter {
                property: Property::PhysicalDps,
                minimum: Some(220.0),
                maximum: Some(300.0),
                rules_out: RulesOut::OfTheBase,
            },
            PropertyFilter {
                property: Property::ElementalDps,
                minimum: None,
                maximum: None,
                rules_out: RulesOut::OfTheBase,
            },
        ],
        stats: Vec::new(),
        sellers: Sellers::default(),
        seller_account: None,
    };

    assert_eq!(
        query.to_json(),
        json!({
            "query": {
                "status": { "option": "available" },
                "filters": {
                    "type_filters": { "filters": {
                        "rarity": { "option": "nonunique" },
                        "ilvl": { "min": 81.0 },
                        "quality": { "min": 24.0 }
                    } },
                    "equipment_filters": { "filters": {
                        "rune_sockets": { "min": 3.0 },
                        "pdps": { "min": 220.0, "max": 300.0 }
                    } },
                    "req_filters": { "filters": { "lvl": { "max": 40.0 } } },
                    "misc_filters": { "filters": { "corrupted": { "option": "false" } } }
                }
            },
            "sort": { "price": "asc" }
        })
    );
}

#[test]
fn the_properties_of_a_waystone_are_searched_among_the_endgame_filters() {
    let waystone = |property, minimum| PropertyFilter {
        property: Property::Waystone(property),
        minimum: Some(minimum),
        maximum: None,
        rules_out: RulesOut::OfTheBase,
    };
    let query = ItemQuery {
        name: None,
        base: SearchedBase::Type("Waystone (Tier 12)".to_owned()),
        rarity: Some(RarityFilter::NotUnique),
        states: StateFilters::default(),
        properties: vec![
            waystone(WaystoneProperty::Revives, 3.0),
            waystone(WaystoneProperty::ItemRarity, 9.0),
            waystone(WaystoneProperty::PackSize, 8.0),
            waystone(WaystoneProperty::MonsterRarity, 22.0),
            waystone(WaystoneProperty::MonsterEffectiveness, 11.0),
            waystone(WaystoneProperty::DropChance, 45.0),
        ],
        stats: Vec::new(),
        sellers: Sellers::default(),
        seller_account: None,
    };

    // The ids of `/data/filters` on 2026-10-31.
    assert_eq!(
        query.to_json()["query"]["filters"]["map_filters"],
        json!({ "filters": {
            "map_revives": { "min": 3.0 },
            "map_iir": { "min": 9.0 },
            "map_packsize": { "min": 8.0 },
            "map_rare_monsters": { "min": 22.0 },
            "map_magic_monsters": { "min": 11.0 },
            "map_bonus": { "min": 45.0 }
        } })
    );
}

#[test]
fn the_defences_are_searched_among_the_equipment_filters() {
    let defence = |defence, minimum| PropertyFilter {
        property: Property::Defence(defence),
        minimum: Some(minimum),
        maximum: None,
        rules_out: RulesOut::OfTheLeague,
    };
    let query = ItemQuery {
        name: None,
        base: SearchedBase::Type("Divine Crown".to_owned()),
        rarity: Some(RarityFilter::Rare),
        states: StateFilters::default(),
        properties: vec![
            defence(Defence::Armour, 359.0),
            defence(Defence::Evasion, 108.0),
            defence(Defence::EnergyShield, 99.0),
            defence(Defence::Block, 22.0),
            defence(Defence::RunicWard, 59.0),
        ],
        stats: Vec::new(),
        sellers: Sellers::default(),
        seller_account: None,
    };

    // The ids of `/data/filters` on 2026-12-21.
    assert_eq!(
        query.to_json()["query"]["filters"]["equipment_filters"],
        json!({ "filters": {
            "ar": { "min": 359.0 },
            "ev": { "min": 108.0 },
            "es": { "min": 99.0 },
            "block": { "min": 22.0 },
            "ward": { "min": 59.0 }
        } })
    );
}

#[test]
fn the_level_and_the_sockets_of_a_gem_share_the_misc_filters_with_its_states() {
    let filter = |property, minimum| PropertyFilter {
        property,
        minimum: Some(minimum),
        maximum: None,
        rules_out: RulesOut::OfTheBase,
    };
    let query = ItemQuery {
        name: None,
        base: SearchedBase::Type("Comet".to_owned()),
        rarity: Some(RarityFilter::NotUnique),
        states: StateFilters {
            corrupted: Some(false),
            ..StateFilters::default()
        },
        properties: vec![
            filter(Property::GemLevel, 15.0),
            filter(Property::Quality, 16.0),
            filter(Property::GemSockets, 3.0),
        ],
        stats: Vec::new(),
        sellers: Sellers::default(),
        seller_account: None,
    };

    // The ids of `/data/filters` on 2026-11-01.
    let filters = &query.to_json()["query"]["filters"];
    assert_eq!(
        filters["misc_filters"],
        json!({ "filters": {
            "gem_level": { "min": 15.0 },
            "gem_sockets": { "min": 3.0 },
            "corrupted": { "option": "false" }
        } })
    );
    assert_eq!(
        filters["type_filters"],
        json!({ "filters": {
            "rarity": { "option": "nonunique" },
            "quality": { "min": 16.0 }
        } })
    );
}

/// The query answered with 267 gems on 2026-12-30, but for its status, `available`.
#[test]
fn a_currency_is_searched_among_the_items_in_one_orb_from_its_floor() {
    let query = |floor| {
        Query::Currency(CurrencyQuery {
            name: "Uncut Spirit Gem (Level 19)".to_owned(),
            floor,
        })
    };
    let floor = OffersFloor {
        orb: Orb::Chaos,
        amount: 1.2,
    };

    assert_eq!(
        query(Some(floor)).to_json(),
        json!({
            "query": {
                "status": { "option": "online" },
                "type": "Uncut Spirit Gem (Level 19)",
                "filters": { "trade_filters": { "filters": {
                    "price": { "option": "chaos", "min": 1.2 }
                } } }
            },
            "sort": { "price": "asc" }
        })
    );
    assert_eq!(
        query(None).to_json(),
        json!({
            "query": {
                "status": { "option": "online" },
                "type": "Uncut Spirit Gem (Level 19)"
            },
            "sort": { "price": "asc" }
        })
    );
    assert_eq!(query(None).sellers(), Sellers::InPerson);
}

#[test]
fn the_exchange_is_searched_the_cheapest_first() {
    assert_eq!(
        exchange_search("divine"),
        json!({
            "query": {
                "status": { "option": "online" },
                "have": ["exalted"],
                "want": ["divine"]
            },
            "sort": { "have": "asc" },
            "engine": "new"
        })
    );
    assert_eq!(exchange("exalted")["have"], json!(["divine"]));
}

#[test]
fn a_search_compares_the_item_by_a_filter_that_rules_out_items_of_its_base() {
    use RulesOut::{Nothing, OfTheBase, OfTheLeague};

    let property = |rules_out, minimum| PropertyFilter {
        property: Property::PhysicalDps,
        minimum,
        maximum: None,
        rules_out,
    };
    let stat = |rules_out| StatFilter {
        ids: vec!["explicit.stat_3917489142".to_owned()],
        minimum: None,
        maximum: None,
        rules_out,
    };
    let filters = |properties, stats| SearchFilters {
        any_base: false,
        searches_rarity: false,
        states: Vec::new(),
        properties,
        stats,
    };
    let league = || property(OfTheLeague, Some(80.0));

    // Nothing, or filters that rule out items of the league only: any items of the base.
    assert!(!filters(Vec::new(), Vec::new()).compares_stats());
    let base = filters(vec![league()], vec![stat(OfTheLeague), stat(Nothing)]);
    assert!(!base.compares_stats());
    // A property without limit isn't sent.
    assert!(!filters(vec![property(OfTheBase, None)], Vec::new()).compares_stats());
    assert!(filters(vec![property(OfTheBase, Some(80.0))], Vec::new()).compares_stats());
    assert!(filters(Vec::new(), vec![stat(Nothing), stat(OfTheBase)]).compares_stats());

    // Narrowed: anything but the count of the unrevealed modifiers.
    assert!(!filters(Vec::new(), vec![stat(Nothing)]).narrows());
    assert!(filters(Vec::new(), vec![stat(OfTheLeague)]).narrows());
    assert!(filters(vec![league()], Vec::new()).narrows());

    // The query sent says the same; a search of the currency exchange compares nothing.
    let query = |stats| {
        Query::Items(ItemQuery {
            name: None,
            base: SearchedBase::Type("Ruby".to_owned()),
            rarity: None,
            states: StateFilters::default(),
            properties: Vec::new(),
            stats,
            sellers: Sellers::default(),
            seller_account: None,
        })
    };
    assert!(!query(vec![stat(OfTheLeague)]).compares_stats());
    assert!(query(vec![stat(OfTheBase)]).compares_stats());
    assert!(!Query::Exchange("divine".to_owned()).compares_stats());
}

/// The ids of the trade site measured on 2026-11-28 (`docs/trade-site-usage.md`).
#[test]
fn each_choice_of_the_sellers_asks_the_trade_site_for_its_status() {
    let status = |sellers| {
        let query = ItemQuery {
            name: None,
            base: SearchedBase::Type("Ruby Ring".to_owned()),
            rarity: None,
            states: StateFilters::default(),
            properties: Vec::new(),
            stats: Vec::new(),
            sellers,
            seller_account: None,
        };
        query.to_json()["query"]["status"].clone()
    };

    assert_eq!(
        Sellers::ALL.map(status),
        [
            json!({ "option": "available" }),
            json!({ "option": "securable" }),
            json!({ "option": "online" }),
        ]
    );
}

/// The filter of the trade site that narrows a search to one seller, measured on 2026-11-28
/// (`docs/trade-site-usage.md`).
#[test]
fn a_seller_is_searched_by_the_account_of_the_trade_filters() {
    let query = ItemQuery {
        name: Some("Headhunter".to_owned()),
        base: SearchedBase::Type("Heavy Belt".to_owned()),
        rarity: None,
        states: StateFilters::default(),
        properties: Vec::new(),
        stats: Vec::new(),
        sellers: Sellers::InstantBuyout,
        seller_account: Some("LuciferMS#6395".to_owned()),
    };

    assert_eq!(
        query.to_json()["query"]["filters"],
        json!({ "trade_filters": { "filters": { "account": { "input": "LuciferMS#6395" } } } })
    );
}

#[test]
fn only_the_sellers_in_person_are_all_online() {
    assert_eq!(Sellers::ALL.map(Sellers::are_online), [false, false, true]);
}

#[test]
fn the_currency_exchange_is_searched_among_the_sellers_in_person() {
    assert_eq!(
        Query::Exchange("divine".to_owned()).sellers(),
        Sellers::InPerson
    );
    assert_eq!(exchange("divine")["status"], json!({ "option": "online" }));
}
