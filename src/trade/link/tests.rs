//! The target and the query of a search, and its link on the trade site of the language of
//! the item: a unique by its name, an item of the currency exchange by its id, the other items
//! by their base type or their category, with their filters.

use super::*;
use crate::filters::Property;
use crate::item::CopiedItem;
use crate::item_names::fixtures::item_names;
use crate::offers_state::fixtures::currency_search;
use crate::price::{CurrencyPrice, Price, Rates};
use crate::trade::query::{PropertyFilter, RulesOut, SearchedBase, Sellers, StatFilter};
use serde_json::Value;

fn parse(text: &str) -> Item {
    Item::parse(&CopiedItem::from_text(text).expect("an item")).expect("read")
}

/// What the search of `item` looks for among the items.
fn item_target<'a>(item: &'a Item, names: Option<&'a ItemNames>) -> ItemTarget<'a> {
    match target(item, names, None) {
        Some(TradeTarget::Items(target)) => target,
        target => panic!("an item searched among the items: {target:?}"),
    }
}

/// The query of a link, decoded.
fn query(url: &str) -> Value {
    let (_, encoded) = url.split_once("?q=").expect("a query");
    let mut bytes = Vec::new();
    let mut rest = encoded.as_bytes();
    while let [first, tail @ ..] = rest {
        if let (b'%', [high, low, tail @ ..]) = (first, tail) {
            let hex = std::str::from_utf8(&[*high, *low]).unwrap().to_owned();
            bytes.push(u8::from_str_radix(&hex, 16).unwrap());
            rest = tail;
        } else {
            bytes.push(*first);
            rest = tail;
        }
    }
    serde_json::from_slice(&bytes).expect("JSON")
}

#[test]
fn a_unique_is_searched_by_its_name_and_base_type_on_the_site_of_its_language() {
    let crossbow = parse(include_str!("../../item/test-items/fr-unique-crossbow.txt"));
    let searched = super::query(
        &crossbow,
        &item_target(&crossbow, None),
        SearchFilters::default(),
        Sellers::default(),
    );

    let url = url(
        crossbow.language(),
        &League::new("HC Forbidden Rites"),
        &Query::Items(searched),
    );

    assert!(
        url.starts_with("https://fr.pathofexile.com/trade2/search/poe2/HC%20Forbidden%20Rites?q=")
    );
    assert_eq!(
        query(&url),
        json!({
            "query": {
                "status": { "option": "available" },
                "name": "Murmure des brumes",
                "type": "Arbalète de fortune",
                "filters": {
                    "misc_filters": { "filters": { "corrupted": { "option": "false" } } }
                }
            },
            "sort": { "price": "asc" }
        })
    );
}

#[test]
fn an_item_of_the_currency_exchange_opens_its_exchange_page() {
    let names = item_names();
    let stack = parse(include_str!("../../item/test-items/fr-currency-stack.txt"));
    let target = target(&stack, Some(&names), None).expect("a target");

    assert_eq!(target, TradeTarget::Exchange { id: "transmute" });
    let url = exchange_url(Language::French, &League::new("Standard"), "transmute");
    assert!(url.starts_with("https://fr.pathofexile.com/trade2/exchange/poe2/Standard?q="));
    assert_eq!(
        query(&url),
        json!({
            "exchange": {
                "status": { "option": "online" },
                "have": ["exalted"],
                "want": ["transmute"]
            }
        })
    );
}

#[test]
fn an_uncut_gem_is_an_item_of_the_exchange_and_a_skill_gem_is_searched_by_its_name() {
    let names = item_names();
    for (text, id) in [
        (
            include_str!("../../item/test-items/en-owner-currency-uncut-gem.txt"),
            "uncut-skill-gem-2",
        ),
        (
            include_str!("../../item/test-items/fr-currency-uncut-gem.txt"),
            "uncut-skill-gem-4",
        ),
    ] {
        assert_eq!(
            target(&parse(text), Some(&names), None),
            Some(TradeTarget::Exchange { id }),
            "{text}"
        );
    }
    for (text, base_type) in [
        (
            include_str!("../../item/test-items/en-owner-skill-gem.txt"),
            "Flame Wall",
        ),
        (
            include_str!("../../item/test-items/fr-skill-gem.txt"),
            "Mur de flammes",
        ),
    ] {
        assert_eq!(
            target(&parse(text), Some(&names), None),
            Some(TradeTarget::Items(ItemTarget::Base { base_type })),
            "{text}"
        );
    }
}

#[test]
fn the_other_items_are_searched_by_their_base_type() {
    let names = item_names();
    let mace = parse(include_str!("../../item/test-items/en-magic-mace.txt"));
    let rare = parse("Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring");
    let unidentified = parse("Item Class: Jewels\nRarity: Unique\nEmerald\n--------\nUnidentified");

    assert_eq!(
        target(&mace, Some(&names), None),
        Some(TradeTarget::Items(ItemTarget::Base {
            base_type: "Temple Maul"
        }))
    );
    assert_eq!(target(&mace, None, None), None, "its base type is unknown");
    assert_eq!(
        target(&rare, None, None),
        Some(TradeTarget::Items(ItemTarget::Base {
            base_type: "Ruby Ring"
        }))
    );
    assert_eq!(
        target(&unidentified, None, None),
        Some(TradeTarget::Items(ItemTarget::UnidentifiedUnique {
            base_type: "Emerald"
        }))
    );
    let url = url(
        Language::English,
        &League::new("Standard"),
        &Query::Items(
            ItemTarget::Base {
                base_type: "Ruby Ring",
            }
            .query(Sellers::default()),
        ),
    );
    assert_eq!(
        query(&url)["query"]["filters"]["type_filters"]["filters"]["rarity"]["option"],
        "nonunique"
    );
}

/// The prices of a league where the item of the currency exchange named `name` alone has one.
fn prices_of(name: &str, exchange_id: &str) -> PriceList {
    PriceList {
        league: League::new("Standard"),
        updated: std::time::SystemTime::UNIX_EPOCH,
        rates: Rates {
            chaos: 75.0,
            divine: 750.0,
        },
        uniques: Vec::new(),
        currencies: vec![CurrencyPrice {
            name: name.to_owned(),
            exchange_id: exchange_id.to_owned(),
            price: Price {
                exalted: 1.0,
                quantity: 1000,
                history: None,
            },
        }],
    }
}

/// Added by a patch: the application has no name of its own for it yet.
#[test]
fn a_new_english_item_of_the_exchange_is_found_in_the_prices_without_the_names() {
    let prices = prices_of("New Orb", "new-orb");
    let orb = parse("Item Class: Stackable Currency\nRarity: Currency\nNew Orb");

    assert_eq!(
        target(&orb, None, Some(&prices)),
        Some(TradeTarget::Exchange { id: "new-orb" })
    );
    // Before its price is downloaded, nothing tells it from an item missing from the exchange.
    assert_eq!(
        target(&orb, None, None),
        Some(TradeTarget::Items(ItemTarget::Base {
            base_type: "New Orb"
        }))
    );
}

#[test]
fn the_exalted_orb_is_paid_in_divine_orbs_on_its_exchange_page() {
    let url = exchange_url(Language::English, &League::new("Standard"), "exalted");
    assert_eq!(query(&url)["exchange"]["have"], json!(["divine"]));
}

/// At the first launch, before the names of the trade site are downloaded: those embedded with
/// the icons tell the items of the exchange, but for a lineage gem, which left it, even priced.
#[test]
fn an_item_of_the_exchange_is_known_before_the_names_and_the_prices() {
    let french = parse(include_str!("../../item/test-items/fr-currency-stack.txt"));
    let english = parse("Item Class: Stackable Currency\nRarity: Currency\nOrb of Transmutation");
    let gem = parse("Classe d'objet: Gemmes de soutien\nRareté: Gemme\nDétermination de Garukhan");

    for stack in [french, english] {
        assert_eq!(
            target(&stack, None, None),
            Some(TradeTarget::Exchange { id: "transmute" })
        );
    }
    assert_eq!(
        target(&gem, None, None),
        Some(TradeTarget::Items(ItemTarget::Base {
            base_type: "Détermination de Garukhan"
        }))
    );
    let prices = prices_of("Garukhan's Resolve", "garukhans-resolve");
    let gem = parse("Item Class: Support Gems\nRarity: Gem\nGarukhan's Resolve");
    assert_eq!(
        target(&gem, None, Some(&prices)),
        Some(TradeTarget::Items(ItemTarget::Base {
            base_type: "Garukhan's Resolve"
        }))
    );
}

/// The exchange of the trade site lists no lineage gem since Path of Exile 2 1.0, while the price
/// database still prices them.
#[test]
fn an_english_item_the_names_dont_list_on_the_exchange_is_searched_by_its_base_type() {
    let names = item_names();
    let prices = prices_of("Garukhan's Resolve", "garukhans-resolve");
    let gem = parse("Item Class: Support Gems\nRarity: Gem\nGarukhan's Resolve");

    assert_eq!(
        target(&gem, Some(&names), Some(&prices)),
        Some(TradeTarget::Items(ItemTarget::Base {
            base_type: "Garukhan's Resolve"
        }))
    );
}

/// The states searched for the ring of `rarity` written with `states`, the player having
/// lit the state tags `lit`.
fn searched_states(rarity: &str, states: &str, lit: &[ItemState]) -> StateFilters {
    let names = item_names();
    let ring = parse(&format!(
        "Item Class: Rings\nRarity: {rarity}\nWoe Loop\nRuby Ring\n--------\n{states}"
    ));
    let target = item_target(&ring, Some(&names));
    let filters = SearchFilters {
        states: lit.to_vec(),
        ..SearchFilters::default()
    };
    let items = super::query(&ring, &target, filters, Sellers::default());
    items.states
}

#[test]
fn a_corrupted_item_is_compared_with_offers_corrupted_or_not_until_its_tag_is_lit() {
    let corrupted = StateFilters {
        corrupted: Some(true),
        ..StateFilters::default()
    };
    let twice_corrupted = StateFilters {
        twice_corrupted: Some(true),
        ..StateFilters::default()
    };
    for (rarity, state, tag, lit) in [
        ("Rare", "Corrupted", ItemState::Corrupted, corrupted),
        ("Unique", "Corrupted", ItemState::Corrupted, corrupted),
        (
            "Rare",
            "Twice Corrupted",
            ItemState::TwiceCorrupted,
            twice_corrupted,
        ),
    ] {
        assert_eq!(
            searched_states(rarity, state, &[]),
            StateFilters::default(),
            "{rarity} {state}"
        );
        assert_eq!(
            searched_states(rarity, state, &[tag]),
            lit,
            "{rarity} {state}"
        );
    }
}

#[test]
fn two_lit_state_tags_search_the_offers_of_both_states() {
    assert_eq!(
        searched_states(
            "Rare",
            "Corrupted\n--------\nFractured Item",
            &[ItemState::Corrupted, ItemState::Fractured]
        ),
        StateFilters {
            corrupted: Some(true),
            fractured: Some(true),
            ..StateFilters::default()
        }
    );
}

#[test]
fn a_lit_state_tag_searches_the_offers_of_that_state_only() {
    let lit = |states: &str, tag| searched_states("Rare", states, &[tag]);

    assert_eq!(
        lit("Sanctified", ItemState::Sanctified),
        StateFilters {
            corrupted: Some(false),
            sanctified: Some(true),
            ..StateFilters::default()
        }
    );
    assert_eq!(
        lit("Mirrored", ItemState::Mirrored),
        StateFilters {
            corrupted: Some(false),
            mirrored: Some(true),
            ..StateFilters::default()
        }
    );
    // A fractured item can still be crafted.
    assert_eq!(
        lit("Fractured Item", ItemState::Fractured),
        StateFilters {
            corrupted: Some(false),
            twice_corrupted: None,
            sanctified: Some(false),
            fractured: Some(true),
            mirrored: Some(false),
        }
    );
    assert_eq!(
        searched_states("Rare", "Fractured Item", &[]).fractured,
        None,
        "fractured or not"
    );
    // A tag the item doesn't have is never searched.
    assert_eq!(
        lit("Item Level: 1", ItemState::Corrupted).corrupted,
        Some(false)
    );
}

#[test]
fn a_clean_item_is_compared_with_offers_neither_sanctified_nor_mirrored() {
    // The states searched: corrupted, sanctified, mirrored.
    let names = item_names();
    let states = |text: &str| {
        let item = parse(text);
        let target = item_target(&item, Some(&names));
        let states =
            super::query(&item, &target, SearchFilters::default(), Sellers::default()).states;
        (states.corrupted, states.sanctified, states.mirrored)
    };
    let ring = |rarity: &str, state: &str| {
        states(&format!(
            "Item Class: Rings\nRarity: {rarity}\nWoe Loop\nRuby Ring\n--------\n{state}"
        ))
    };

    let clean = [
        states("Item Class: Rings\nRarity: Normal\nRuby Ring\n--------\nItem Level: 1"),
        states(include_str!("../../item/test-items/en-magic-mace.txt")),
        ring("Rare", "Item Level: 1"),
    ];
    for states in clean {
        assert_eq!(states, (Some(false), Some(false), Some(false)));
    }
    // An item that can't be crafted any more is searched among the offers sanctified,
    // mirrored or not.
    assert_eq!(ring("Rare", "Corrupted"), (None, None, None));
    assert_eq!(ring("Rare", "Sanctified"), (Some(false), None, None));
    assert_eq!(ring("Rare", "Mirrored"), (Some(false), None, None));
    // A unique is searched by its name.
    assert_eq!(
        states("Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring"),
        (Some(false), None, None)
    );
}

#[test]
fn a_unique_is_searched_with_its_stats_and_the_other_items_with_all_their_filters() {
    let stats = vec![StatFilter {
        ids: vec!["explicit.stat_3299347043".to_owned()],
        minimum: Some(45.0),
        maximum: None,
        rules_out: RulesOut::OfTheBase,
    }];
    let properties = vec![PropertyFilter {
        property: Property::ItemLevel,
        minimum: Some(81.0),
        maximum: None,
        rules_out: RulesOut::OfTheLeague,
    }];
    let filters = |any_base| SearchFilters {
        any_base,
        searches_rarity: false,
        properties: properties.clone(),
        stats: stats.clone(),
        states: Vec::new(),
    };
    let searched = |item: &Item, any_base| {
        let target = item_target(item, None);
        super::query(item, &target, filters(any_base), Sellers::default())
    };

    let unique = parse("Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring");
    let searched_unique = searched(&unique, true);
    assert_eq!(searched_unique.stats, stats);
    // A unique is searched by its name and base type, without the filters of the others.
    assert_eq!(
        searched_unique.base,
        SearchedBase::Type("Gold Ring".to_owned())
    );
    assert_eq!(searched_unique.properties, Vec::new());
    let rare = parse("Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring");
    let searched_rare = searched(&rare, false);
    assert_eq!(searched_rare.stats, stats);
    assert_eq!(searched_rare.properties, properties);
    assert_eq!(
        searched_rare.base,
        SearchedBase::Type("Ruby Ring".to_owned())
    );
    // The base type unchecked: a ring among all the rings.
    assert_eq!(
        searched(&rare, true).base,
        SearchedBase::Category("accessory.ring")
    );
}

/// The base `item` is searched with, its base type unchecked when `any_base`, with the filter
/// of the item level at the minimum `item_level`, which narrows the search when set.
fn queried_base(item: &Item, any_base: bool, item_level: Option<f64>) -> SearchedBase {
    let target = item_target(item, None);
    let filters = SearchFilters {
        any_base,
        searches_rarity: false,
        properties: vec![PropertyFilter {
            property: Property::ItemLevel,
            minimum: item_level,
            maximum: None,
            rules_out: RulesOut::OfTheLeague,
        }],
        stats: Vec::new(),
        states: Vec::new(),
    };
    super::query(item, &target, filters, Sellers::default()).base
}

#[test]
fn the_base_type_unchecked_searches_its_category() {
    let rare = parse("Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring");
    assert_eq!(
        queried_base(&rare, false, Some(81.0)),
        SearchedBase::Type("Ruby Ring".to_owned())
    );
    // A ring among all the rings, also when nothing else narrows the search.
    for item_level in [None, Some(81.0)] {
        assert_eq!(
            queried_base(&rare, true, item_level),
            SearchedBase::Category("accessory.ring")
        );
    }
    // In French, and a flask by its kind: the trade site tells the life flasks from the
    // mana flasks.
    let french = parse(include_str!(
        "../../item/test-items/fr-rare-body-armour.txt"
    ));
    assert_eq!(
        queried_base(&french, true, None),
        SearchedBase::Category("armour.chest")
    );
    let flask = parse("Item Class: Mana Flasks\nRarity: Normal\nUltimate Mana Flask");
    assert_eq!(
        queried_base(&flask, true, None),
        SearchedBase::Category("flask.mana")
    );
}

#[test]
fn a_magic_item_is_searched_by_the_category_of_the_base_its_name_holds() {
    let names = item_names();
    let mace = parse(include_str!("../../item/test-items/en-magic-mace.txt"));
    let target = item_target(&mace, Some(&names));
    let filters = SearchFilters {
        any_base: true,
        ..SearchFilters::default()
    };

    let items = super::query(&mace, &target, filters, Sellers::default());
    assert_eq!(items.base, SearchedBase::Category("weapon.twomace"));
}

#[test]
fn a_waystone_is_searched_by_its_tier_only_when_it_can_be_read() {
    // A tier the game data doesn't know: among any base, its tier narrowing the waystones;
    // by its base type when nothing narrows the search.
    let unknown = parse("Item Class: Waystones\nRarity: Rare\nGrim Path\nWaystone (Tier 17)");
    assert_eq!(queried_base(&unknown, false, Some(81.0)), SearchedBase::Any);
    assert_eq!(
        queried_base(&unknown, false, None),
        SearchedBase::Type("Waystone (Tier 17)".to_owned())
    );
    // A base without tier: by its base type, never among every tier.
    let tierless = parse("Item Class: Waystones\nRarity: Rare\nGrim Path\nStrange Waystone");
    assert_eq!(
        queried_base(&tierless, false, Some(81.0)),
        SearchedBase::Type("Strange Waystone".to_owned())
    );
    assert_eq!(searched_tier(&tierless, "Strange Waystone"), None);
}

#[test]
fn a_base_the_game_data_doesnt_know_is_searched_when_nothing_else_narrows_the_search() {
    let rare = parse("Item Class: Rings\nRarity: Rare\nWoe Loop\nMystery Ring");

    assert_eq!(
        queried_base(&rare, true, None),
        SearchedBase::Type("Mystery Ring".to_owned())
    );
    assert_eq!(queried_base(&rare, true, Some(81.0)), SearchedBase::Any);

    // A checked stat narrows it, an implicit too; the count of the unrevealed modifiers,
    // which any item may have, doesn't.
    let target = item_target(&rare, None);
    let base_with = |rules_out| {
        let filters = SearchFilters {
            any_base: true,
            stats: vec![StatFilter {
                ids: vec!["implicit.stat_681332047".to_owned()],
                minimum: Some(10.0),
                maximum: None,
                rules_out,
            }],
            ..SearchFilters::default()
        };
        super::query(&rare, &target, filters, Sellers::default()).base
    };
    assert_eq!(base_with(RulesOut::OfTheLeague), SearchedBase::Any);
    assert_eq!(
        base_with(RulesOut::Nothing),
        SearchedBase::Type("Mystery Ring".to_owned())
    );
}

/// The option of the filter `rarity` of the search of `item` with `filters`; `Null` when the
/// query has none.
fn searched_rarity(item: &Item, filters: SearchFilters) -> Value {
    let names = item_names();
    let target = item_target(item, Some(&names));
    let query = super::query(item, &target, filters, Sellers::default()).to_json();
    query["query"]["filters"]["type_filters"]["filters"]["rarity"]["option"].clone()
}

/// The filter of the rarity checked, nothing else.
fn rarity_checked() -> SearchFilters {
    SearchFilters {
        searches_rarity: true,
        ..SearchFilters::default()
    }
}

#[test]
fn a_normal_magic_or_rare_item_is_searched_among_its_rarity_while_its_filter_is_checked() {
    for (text, rarity) in [
        (
            include_str!("../../item/test-items/en-normal-helmet.txt"),
            "normal",
        ),
        (
            include_str!("../../item/test-items/en-magic-mace.txt"),
            "magic",
        ),
        (
            include_str!("../../item/test-items/en-owner-rare-jewel-time-lost.txt"),
            "rare",
        ),
        (
            include_str!("../../item/test-items/en-owner-rare-waystone.txt"),
            "rare",
        ),
    ] {
        let item = parse(text);
        assert_eq!(
            searched_rarity(&item, rarity_checked()),
            json!(rarity),
            "{text}"
        );
        // Its base type unchecked too: the rarity of the item among its category.
        let any_base = SearchFilters {
            any_base: true,
            ..rarity_checked()
        };
        assert_eq!(searched_rarity(&item, any_base), json!(rarity), "{text}");
        // Unchecked: any rarity that isn't unique.
        assert_eq!(
            searched_rarity(&item, SearchFilters::default()),
            json!("nonunique"),
            "{text}"
        );
    }
}

#[test]
fn a_gem_and_a_unique_are_searched_as_before_whatever_the_filter_of_the_rarity() {
    for (text, rarity) in [
        (
            include_str!("../../item/test-items/en-owner-skill-gem.txt"),
            json!("nonunique"),
        ),
        (
            "Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring",
            Value::Null,
        ),
        (
            "Item Class: Jewels\nRarity: Unique\nEmerald\n--------\nUnidentified",
            json!("unique"),
        ),
    ] {
        let item = parse(text);
        for filters in [SearchFilters::default(), rarity_checked()] {
            assert_eq!(searched_rarity(&item, filters), rarity, "{text}");
        }
    }
}

#[test]
fn the_rarity_alone_doesnt_narrow_the_search_of_a_base_the_game_data_doesnt_know() {
    let rare = parse("Item Class: Rings\nRarity: Rare\nWoe Loop\nMystery Ring");
    let target = item_target(&rare, None);
    let filters = SearchFilters {
        any_base: true,
        ..rarity_checked()
    };

    let items = super::query(&rare, &target, filters, Sellers::default());

    // Never every rare item of the league: by its base type, among the rares.
    assert_eq!(items.base, SearchedBase::Type("Mystery Ring".to_owned()));
    assert_eq!(items.rarity, Some(RarityFilter::Rare));
}

#[test]
fn a_skill_gem_is_searched_as_an_item_even_if_its_name_were_on_the_exchange() {
    // Its level, quality and sockets make its price, which the exchange doesn't tell apart.
    let names = |name: &str| crate::item_names::Names {
        exchange: [(name.to_owned(), "flame-wall".to_owned())].into(),
        base_types: Vec::new(),
        stats: Vec::new(),
    };
    let names = ItemNames::new(
        std::time::SystemTime::UNIX_EPOCH,
        names("Flame Wall"),
        names("Mur de flammes"),
        Vec::new(),
    );
    for (text, base_type) in [
        (
            include_str!("../../item/test-items/en-owner-skill-gem.txt"),
            "Flame Wall",
        ),
        (
            include_str!("../../item/test-items/fr-skill-gem.txt"),
            "Mur de flammes",
        ),
    ] {
        assert_eq!(
            target(&parse(text), Some(&names), None),
            Some(TradeTarget::Items(ItemTarget::Base { base_type })),
            "{text}"
        );
    }
}

#[test]
fn the_link_of_an_item_asks_for_the_sellers_of_the_setting() {
    let ring =
        parse("Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring\n--------\nItem Level: 80");
    let target = item_target(&ring, None);
    let status = |sellers| {
        let searched = super::query(&ring, &target, SearchFilters::default(), sellers);
        let league = League::new("Standard");
        let link = url(ring.language(), &league, &Query::Items(searched));
        query(&link)["query"]["status"]["option"].clone()
    };

    assert_eq!(
        Sellers::ALL.map(status),
        ["available", "securable", "online"]
    );
}

/// Check on trade of the tooltip of an offer: the search of the item, its filters and its
/// sellers kept, narrowed to the seller of the offer when the trade site gave it.
#[test]
fn the_link_of_an_offer_is_the_search_of_its_item_narrowed_to_its_seller() {
    let ring =
        parse("Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring\n--------\nItem Level: 80");
    let target = item_target(&ring, None);
    let search = Search {
        language: ring.language(),
        league: League::new("Standard"),
        query: Query::Items(super::query(
            &ring,
            &target,
            SearchFilters::default(),
            Sellers::InstantBuyout,
        )),
    };
    let searched = query(&url(search.language, &search.league, &search.query));

    let offer_query = |account| query(&offer_url(&search, account).expect("a link"));
    let link = offer_query(Some("Wôdinaz#6604"));
    let unknown = offer_query(None);

    let mut expected = searched.clone();
    expected["query"]["filters"]["trade_filters"]["filters"]["account"] =
        serde_json::json!({ "input": "Wôdinaz#6604" });
    assert_eq!(link, expected);
    assert_eq!(link["query"]["status"]["option"], "securable");
    assert_eq!(unknown, searched);
}

#[test]
fn an_offer_of_a_currency_has_no_link() {
    assert_eq!(offer_url(&currency_search(), Some("Wôdinaz#6604")), None);
}
