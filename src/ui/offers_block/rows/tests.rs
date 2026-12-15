use egui::Pos2;

use super::*;
use crate::price::Rates;
use crate::price::estimate::Worth;
use crate::trade::offers::SellerStatus;
use crate::trade::offers::fixtures::{exchange_offer, item_offer};

const RATES: Rates = Rates {
    chaos: 75.0,
    divine: 750.0,
};
const WORTH: Worth = Worth {
    rates: RATES,
    currencies: &[],
};
/// 12.4 Divine Orbs.
const REFERENCE: Reference = Reference {
    exalted: 9300.0,
    worth: WORTH,
};

/// The rows of an item that shows neither the levels nor the rarities of its offers.
const NO_FACTS: OfferFacts = OfferFacts {
    compared_level: None,
    has_rarity_bars: false,
};

/// The rows of an item of the `compared_level`, without the rarities of its offers.
fn of_level(compared_level: Option<u32>) -> OfferFacts {
    OfferFacts {
        compared_level,
        ..NO_FACTS
    }
}

/// How the offers count with the `reference` and the `searched_catalyst`, for an item with a
/// fixed price.
fn counting(reference: Option<Reference>, searched_catalyst: Option<Catalyst>) -> Counting {
    Counting {
        reference,
        estimate_worth: None,
        searched_catalyst,
    }
}

#[test]
fn an_offer_under_a_quarter_of_the_market_price_is_suspicious() {
    let offers = [
        item_offer(6.0, "exalted"),
        item_offer(1.0, "chaos"),
        item_offer(3.0, "divine"),
        ItemOffer {
            sale: Sale::InPerson(SellerStatus::Away),
            ..item_offer(3.2, "divine")
        },
    ];
    let now = SystemTime::UNIX_EPOCH + Duration::from_hours(2);

    let rows = item_rows(&offers, counting(Some(REFERENCE), None), NO_FACTS, now);

    let suspicious: Vec<bool> = rows.iter().map(|row| row.is_suspicious).collect();
    assert_eq!(suspicious, [true, true, true, false]);
    assert_eq!(
        rows[3],
        Row {
            price: Some(RowPrice {
                amount: "3.2".to_owned(),
                currency: exchange_currencies::shown("divine"),
            }),
            is_suspicious: false,
            not_counted: None,
            middle: None,
            sale: Sale::InPerson(SellerStatus::Away),
            listed: Some(Duration::from_hours(2)),
            rarity: None,
        }
    );
    assert!(
        item_rows(&offers, counting(None, None), NO_FACTS, now)
            .iter()
            .all(|row| !row.is_suspicious),
        "without a market price, nothing tells"
    );
}

#[test]
fn an_offer_of_another_kind_of_quality_is_marked_while_the_quality_is_searched() {
    use crate::item::QualityKind;
    use crate::trade::offers::OfferQuality;

    let of_kind = |amount, catalyst| {
        let mut offer = item_offer(amount, "divine");
        offer.item.quality = Some(OfferQuality {
            value: 40,
            kind: Some(QualityKind {
                catalyst: Some(catalyst),
                words: String::new(),
            }),
        });
        offer
    };
    // An attack amulet far below the market of the mana amulets: another market, not
    // bait.
    let offers = [
        of_kind(1.0, Catalyst::Attack),
        of_kind(12.0, Catalyst::Mana),
    ];
    let now = SystemTime::UNIX_EPOCH;

    let searched = item_rows(
        &offers,
        counting(Some(REFERENCE), Some(Catalyst::Mana)),
        NO_FACTS,
        now,
    );
    let unsearched = item_rows(&offers, counting(Some(REFERENCE), None), NO_FACTS, now);

    assert_eq!(
        searched[0].not_counted,
        Some(NotCounted::OtherQuality(Catalyst::Attack))
    );
    assert!(!searched[0].is_suspicious);
    assert_eq!(searched[1].not_counted, None);
    assert_eq!(unsearched[0].not_counted, None, "every offer counts");
    assert!(unsearched[0].is_suspicious);
}

#[test]
fn another_currency_has_its_icon_and_its_name_and_isnt_suspicious_without_price() {
    let rows = item_rows(
        &[item_offer(1.0, "annul")],
        counting(Some(REFERENCE), None),
        NO_FACTS,
        SystemTime::UNIX_EPOCH,
    );

    let price = rows[0].price.as_ref().unwrap();
    assert_eq!(
        price.currency.map(|currency| currency.id.as_str()),
        Some("annul")
    );
    assert_eq!(price.label(Language::English), "1 Orb of Annulment");
    assert_eq!(price.label(Language::French), "1 Orbe d'annulation");
    assert!(!rows[0].is_suspicious);
}

#[test]
fn an_offer_in_a_currency_of_the_price_database_may_be_suspicious() {
    // 12.4 div of reference: 10 Orbs of Annulment at 150 ex are 1,500 ex, under a quarter.
    let currencies = [crate::price::CurrencyPrice {
        name: "Orb of Annulment".to_owned(),
        exchange_id: "annul".to_owned(),
        price: crate::price::Price {
            exalted: 150.0,
            quantity: 100,
            history: Vec::new(),
        },
    }];
    let reference = Reference {
        exalted: 9300.0,
        worth: Worth {
            rates: RATES,
            currencies: &currencies,
        },
    };
    let offers = [item_offer(10.0, "annul"), item_offer(60.0, "annul")];

    let rows = item_rows(
        &offers,
        counting(Some(reference), None),
        NO_FACTS,
        SystemTime::UNIX_EPOCH,
    );

    let suspicious: Vec<bool> = rows.iter().map(|row| row.is_suspicious).collect();
    assert_eq!(suspicious, [true, false]);
}

#[test]
fn every_currency_is_named_the_three_orbs_too() {
    let price = row_price(12.4, "divine");

    assert_eq!(price.label(Language::English), "12.4 Divine Orb");
    assert_eq!(price.label(Language::French), "12.4 Orbe divin");
}

#[test]
fn each_column_has_its_title() {
    let i18n = Translator::new(Language::English);
    let row = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 20.0));
    for column_set in [
        ColumnSet::Exchange,
        ColumnSet::Items,
        ColumnSet::ItemsWithLevels,
    ] {
        // The first title is on the left, each other one over a right edge.
        assert_eq!(
            column_titles(&i18n, column_set).len(),
            ColumnEdges::of(row, column_set).right_edges().len() + 1,
            "{column_set:?}"
        );
    }
}

#[test]
fn a_currency_the_application_doesnt_know_has_no_icon_nor_name() {
    let price = row_price(4.0, "not-a-currency");

    assert_eq!(price.currency, None);
    assert_eq!(price.label(Language::English), "4");
}

#[test]
fn an_offer_of_the_exchange_shows_the_price_of_one_item_and_its_stock() {
    let offer = ExchangeOffer {
        pay: Price {
            amount: 350.0,
            currency: "exalted".to_owned(),
        },
        get: Price {
            amount: 2.0,
            currency: "annul".to_owned(),
        },
        stock: 40,
        ..exchange_offer()
    };
    let reference = Reference {
        exalted: 182.0,
        worth: WORTH,
    };

    let rows = exchange_rows(&[offer], Some(reference), SystemTime::UNIX_EPOCH);

    assert_eq!(
        rows,
        [Row {
            price: Some(RowPrice {
                amount: "175".to_owned(),
                currency: exchange_currencies::shown("exalted"),
            }),
            is_suspicious: false,
            not_counted: None,
            middle: Some(Middle::Stock(40)),
            sale: Sale::InPerson(SellerStatus::Online),
            listed: None,
            rarity: None,
        }]
    );
}

#[test]
fn an_offer_in_a_currency_the_estimate_doesnt_count_is_marked_for_an_item_priced_by_its_offers() {
    // A Lesser Charging Rune priced on one trade, a Wombgift without price, and an Orb of
    // Annulment priced on enough trades.
    let currencies = [
        crate::price::CurrencyPrice {
            name: "Lesser Charging Rune".to_owned(),
            exchange_id: "lesser-charging-rune".to_owned(),
            price: crate::price::Price {
                exalted: 40_156.0,
                quantity: 1,
                history: Vec::new(),
            },
        },
        crate::price::CurrencyPrice {
            name: "Orb of Annulment".to_owned(),
            exchange_id: "annul".to_owned(),
            price: crate::price::Price {
                exalted: 150.0,
                quantity: 100,
                history: Vec::new(),
            },
        },
    ];
    let worth = Worth {
        rates: RATES,
        currencies: &currencies,
    };
    let offers = [
        item_offer(2.0, "divine"),
        item_offer(1.0, "lesser-charging-rune"),
        item_offer(3.0, "banded-wombgift"),
        item_offer(10.0, "annul"),
    ];
    let marks = |estimate_worth| {
        let counting = Counting {
            reference: None,
            estimate_worth,
            searched_catalyst: None,
        };
        item_rows(&offers, counting, NO_FACTS, SystemTime::UNIX_EPOCH)
            .into_iter()
            .map(|row| row.not_counted)
            .collect::<Vec<_>>()
    };

    assert_eq!(
        marks(Some(worth)),
        [
            None,
            Some(NotCounted::UnpricedCurrency),
            Some(NotCounted::UnpricedCurrency),
            None
        ]
    );
    assert_eq!(
        marks(None),
        [None; 4],
        "a unique has no estimate to count them in"
    );
}

#[test]
fn another_kind_of_quality_comes_before_a_currency_not_counted() {
    use crate::item::QualityKind;
    use crate::trade::offers::OfferQuality;

    let mut offer = item_offer(3.0, "banded-wombgift");
    offer.item.quality = Some(OfferQuality {
        value: 40,
        kind: Some(QualityKind {
            catalyst: Some(Catalyst::Attack),
            words: String::new(),
        }),
    });
    let counting = Counting {
        reference: None,
        estimate_worth: Some(WORTH),
        searched_catalyst: Some(Catalyst::Mana),
    };

    let rows = item_rows(&[offer], counting, NO_FACTS, SystemTime::UNIX_EPOCH);

    assert_eq!(
        rows[0].not_counted,
        Some(NotCounted::OtherQuality(Catalyst::Attack))
    );
}

#[test]
fn each_row_tells_how_its_offer_is_bought() {
    let offers = [
        ItemOffer {
            sale: Sale::InstantBuyout { gold: 15136.0 },
            ..item_offer(2.0, "divine")
        },
        ItemOffer {
            sale: Sale::InPerson(SellerStatus::Away),
            ..item_offer(3.0, "divine")
        },
    ];
    let exchange = ExchangeOffer {
        seller: SellerStatus::Away,
        ..exchange_offer()
    };

    let sales = |rows: Vec<Row>| rows.iter().map(|row| row.sale).collect::<Vec<_>>();

    assert_eq!(
        sales(item_rows(
            &offers,
            counting(None, None),
            NO_FACTS,
            SystemTime::UNIX_EPOCH
        )),
        [
            Sale::InstantBuyout { gold: 15136.0 },
            Sale::InPerson(SellerStatus::Away)
        ]
    );
    assert_eq!(
        sales(exchange_rows(&[exchange], None, SystemTime::UNIX_EPOCH)),
        [Sale::InPerson(SellerStatus::Away)]
    );
}

#[test]
fn the_name_of_the_bolt_shows_on_the_side_the_tooltip_of_the_item_leaves_free() {
    let bolt = Rect::from_center_size(Pos2::new(100.0, 50.0), Vec2::splat(size::BOLT));
    let on_bolt = Some(bolt.center());
    let beside = Some(Pos2::new(100.0 + size::BOLT, 50.0));

    let aligns = [
        bolt_name_align(bolt, on_bolt, true),
        bolt_name_align(bolt, on_bolt, false),
        bolt_name_align(bolt, beside, true),
        bolt_name_align(bolt, None, true),
    ];

    assert_eq!(
        aligns,
        [
            Some(RectAlign::BOTTOM_START),
            Some(RectAlign::TOP_START),
            None,
            None
        ]
    );
}

#[test]
fn a_screen_reader_tells_an_offer_of_instant_buyout() {
    let offers = [
        ItemOffer {
            sale: Sale::InstantBuyout { gold: 15136.0 },
            ..item_offer(2.0, "divine")
        },
        item_offer(3.0, "divine"),
    ];
    let i18n = Translator::new(Language::English);

    let labels: Vec<String> = item_rows(
        &offers,
        counting(None, None),
        NO_FACTS,
        SystemTime::UNIX_EPOCH,
    )
    .iter()
    .map(|row| row.label(Language::English, &i18n))
    .collect();

    assert_eq!(labels, ["2 Divine Orb, Instant buyout", "3 Divine Orb"]);
}

/// The copied item of the file `name` of `test-items/`.
fn copied(name: &str) -> Item {
    use crate::item::{CopiedItem, test_items};

    let copied = CopiedItem::from_text(test_items::text(name)).expect("an item copied");
    Item::parse(&copied).expect("an item read")
}

#[test]
fn only_a_normal_magic_or_rare_item_compares_the_levels_of_its_offers() {
    let levels = [
        "en-rare-bow-fractured.txt",
        "en-normal-helmet.txt",
        "en-magic-mace.txt",
        "en-plain-magic-jewel-unidentified.txt",
        "en-owner-magic-tablet.txt",
        "en-unique-focus.txt",
        "en-owner-rare-waystone.txt",
        "en-owner-skill-gem.txt",
        "en-currency-uncut-gem.txt",
    ]
    .map(|name| compared_level(&copied(name)));

    assert_eq!(
        levels,
        [
            Some(81),
            Some(81),
            Some(32),
            Some(75),
            Some(77),
            None,
            None,
            None,
            None
        ]
    );
}

/// An offer of 1 Divine Orb whose item is of `level`.
fn offer_of_level(level: Option<u32>) -> ItemOffer {
    let mut offer = item_offer(1.0, "divine");
    offer.item.item_level = level;
    offer
}

#[test]
fn each_offer_shows_the_level_of_its_item_faint_below_the_copied_one() {
    let offers = [Some(82), Some(81), Some(74), None].map(offer_of_level);
    let middles = |compared_level| {
        item_rows(
            &offers,
            counting(None, None),
            of_level(compared_level),
            SystemTime::UNIX_EPOCH,
        )
        .iter()
        .map(|row| row.middle)
        .collect::<Vec<_>>()
    };

    assert_eq!(
        middles(Some(81)),
        [
            Some(Middle::ItemLevel {
                level: 82,
                is_below: false
            }),
            Some(Middle::ItemLevel {
                level: 81,
                is_below: false
            }),
            Some(Middle::ItemLevel {
                level: 74,
                is_below: true
            }),
            None,
        ]
    );
    assert_eq!(middles(None), [None; 4], "a unique shows no level");
    assert_eq!(
        Middle::ItemLevel {
            level: 74,
            is_below: true
        }
        .text_and_tint(),
        ("74".to_owned(), color::FAINT)
    );
    assert_eq!(
        Middle::ItemLevel {
            level: 81,
            is_below: false
        }
        .text_and_tint(),
        ("81".to_owned(), color::TEXT)
    );
}

#[test]
fn a_screen_reader_reads_the_level_of_the_item_after_the_price() {
    let offers = [
        ItemOffer {
            sale: Sale::InstantBuyout { gold: 15136.0 },
            ..offer_of_level(Some(82))
        },
        offer_of_level(None),
        ItemOffer {
            price: None,
            ..offer_of_level(Some(80))
        },
    ];
    let label = |language| {
        let i18n = Translator::new(language);
        item_rows(
            &offers,
            counting(None, None),
            of_level(Some(81)),
            SystemTime::UNIX_EPOCH,
        )
        .iter()
        .map(|row| row.label(language, &i18n))
        .collect::<Vec<_>>()
    };

    assert_eq!(
        label(Language::English),
        [
            "1 Divine Orb, ilvl 82, Instant buyout",
            "1 Divine Orb",
            "ilvl 80"
        ]
    );
    assert_eq!(
        label(Language::French),
        [
            "1 Orbe divin, niv.\u{a0}82, Achat immédiat",
            "1 Orbe divin",
            "niv.\u{a0}80"
        ]
    );
}

#[test]
fn only_the_offers_of_a_normal_magic_or_rare_item_show_their_rarity() {
    let bars = [
        "en-rare-bow-fractured.txt",
        "en-normal-helmet.txt",
        "en-magic-mace.txt",
        "en-plain-magic-jewel-unidentified.txt",
        "en-owner-magic-tablet.txt",
        "en-owner-rare-waystone.txt",
        "en-unique-focus.txt",
        "en-owner-skill-gem.txt",
        "en-currency-uncut-gem.txt",
    ]
    .map(|name| OfferFacts::of(&copied(name)).has_rarity_bars);

    assert_eq!(
        bars,
        [true, true, true, true, true, true, false, false, false]
    );
}

/// An offer of 1 Divine Orb whose item is of `rarity`, of level 82.
fn offer_of_rarity(rarity: Option<Rarity>) -> ItemOffer {
    let mut offer = offer_of_level(Some(82));
    offer.item.rarity = rarity;
    offer
}

#[test]
fn each_row_tells_the_rarity_of_its_item_also_when_its_price_is_faint() {
    let offers = [
        Some(Rarity::Normal),
        Some(Rarity::Magic),
        Some(Rarity::Rare),
        None,
    ]
    .map(offer_of_rarity);
    // Far below the reference: every price faint.
    let rows = |has_rarity_bars| {
        let facts = OfferFacts {
            has_rarity_bars,
            ..NO_FACTS
        };
        item_rows(
            &offers,
            counting(Some(REFERENCE), None),
            facts,
            SystemTime::UNIX_EPOCH,
        )
    };

    let with_bars = rows(true);
    assert!(with_bars.iter().all(Row::is_faint));
    assert_eq!(
        with_bars.iter().map(|row| row.rarity).collect::<Vec<_>>(),
        [
            Some(Rarity::Normal),
            Some(Rarity::Magic),
            Some(Rarity::Rare),
            None
        ]
    );
    assert!(rows(false).iter().all(|row| row.rarity.is_none()));
}

#[test]
fn a_screen_reader_reads_the_rarity_of_the_item_after_the_price() {
    let offers = [Some(Rarity::Rare), Some(Rarity::Magic), None].map(offer_of_rarity);
    let facts = OfferFacts {
        compared_level: Some(81),
        has_rarity_bars: true,
    };
    let label = |language| {
        let i18n = Translator::new(language);
        item_rows(&offers, counting(None, None), facts, SystemTime::UNIX_EPOCH)
            .iter()
            .map(|row| row.label(language, &i18n))
            .collect::<Vec<_>>()
    };

    assert_eq!(
        label(Language::English),
        [
            "1 Divine Orb, rare, ilvl 82",
            "1 Divine Orb, magic, ilvl 82",
            "1 Divine Orb, ilvl 82"
        ]
    );
    assert_eq!(
        label(Language::French),
        [
            "1 Orbe divin, rare, niv.\u{a0}82",
            "1 Orbe divin, magique, niv.\u{a0}82",
            "1 Orbe divin, niv.\u{a0}82"
        ]
    );
}
