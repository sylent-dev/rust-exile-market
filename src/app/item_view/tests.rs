use std::time::{Instant, SystemTime};

use super::*;
use crate::filters::Window;
use crate::game_data::UniqueModifiers;
use crate::item::CopiedItem;
use crate::item_history::ItemHistory;
use crate::item_names::fixtures::item_names;
use crate::language::Language;
use crate::market::MarketEvent;
use crate::offers_state::fixtures::{self, SearchedItem, found, item_search};
use crate::price::UniquePrice;
use crate::price::fixtures::price_list;
use crate::settings::PseudoTotals;
use crate::trade::search::{Failure, Outcome, Search};

/// A rare ring with three pseudo totals.
fn breach_ring() -> CopiedItem {
    CopiedItem::from_text(include_str!(
        "../../item/test-items/en-owner-rare-ring-breach.txt"
    ))
    .expect("an item")
}

#[test]
fn a_lit_state_tag_reaches_the_search() {
    use crate::item::ItemState;
    use crate::trade::query::Query;

    let session = Session::new(Some(League::new("Standard")));
    let ring = CopiedItem::from_text(
        "Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring\n--------\n\
         Item Level: 80\n--------\nCorrupted",
    );
    let read = session.read(&ring.expect("an item")).expect("read");
    let item = read.item();
    let corrupted = |filters: &Filters| {
        let trade = session.trade(item);
        let search = trade
            .search(
                search_filters(&trade, &read, filters, FilterSettings::default()),
                Sellers::default(),
            )
            .expect("a search");
        let Query::Items(items) = search.query else {
            panic!("a search of items");
        };
        items.states.corrupted
    };
    let mut filters = Filters::default();

    assert_eq!(corrupted(&filters), None);
    filters.toggle_state(ItemState::Corrupted);
    assert_eq!(corrupted(&filters), Some(true));
}

/// The settings hide the pseudo totals (20b): none is searched, and a total the player changed
/// is kept, to come back as they left it with the group.
#[test]
fn hidden_pseudo_totals_are_not_searched_and_come_back_as_the_player_left_them() {
    let session = Session::new(Some(League::new("Standard")));
    let read = session.read(&breach_ring()).expect("read");
    let trade = session.trade(read.item());
    let totals = |filters: &Filters, pseudo_totals| {
        let settings = FilterSettings {
            pseudo_totals,
            ..FilterSettings::default()
        };
        let stats = item_stats(&trade, &read, settings);
        let (all, search) = every_filter(&stats, read.line_stats(), filters);
        let searched = search
            .stats
            .iter()
            .filter(|stat| stat.ids.iter().any(|id| id.starts_with("pseudo.")))
            .count();
        let totals: Vec<_> = all
            .into_iter()
            .filter(|(key, _)| matches!(key, FilterKey::Pseudo(_)))
            .collect();
        (totals, searched)
    };
    let mut filters = Filters::default();

    let (shown_totals, searched) = totals(&filters, PseudoTotals::Shown);
    assert_eq!((shown_totals.len(), searched), (3, 3));
    assert_eq!(totals(&filters, PseudoTotals::Hidden), (Vec::new(), 0));

    let (key, filter) = shown_totals[0].clone();
    filters.set(
        key,
        Filter {
            checked: false,
            ..filter
        },
    );
    assert_eq!(totals(&filters, PseudoTotals::Hidden), (Vec::new(), 0));
    let (back, searched) = totals(&filters, PseudoTotals::Shown);
    assert!(!back[0].1.checked, "kept as the player left it");
    assert_eq!(searched, 2);
}

/// A new share of the settings (22y) applies at once to the item shown: its filters the player
/// left start again at that share, a filter they changed is kept.
#[test]
fn a_new_share_starts_the_filters_left_again_and_keeps_those_the_player_changed() {
    use crate::settings::FilterStart;

    let session = Session::new(Some(League::new("Standard")));
    let read = session.read(&breach_ring()).expect("read");
    let trade = session.trade(read.item());
    // The minimums of the pseudo totals, the filters starting at `percent`.
    let minimums = |filters: &Filters, percent| -> Vec<String> {
        let settings = FilterSettings {
            start: FilterStart::try_from(percent).expect("a share"),
            ..FilterSettings::default()
        };
        let stats = item_stats(&trade, &read, settings);
        let (all, _) = every_filter(&stats, read.line_stats(), filters);
        all.into_iter()
            .filter(|(key, _)| matches!(key, FilterKey::Pseudo(_)))
            .map(|(_, filter)| filter.minimum)
            .collect()
    };
    let mut filters = Filters::default();

    // The totals of chaos resistance, of mana and of dexterity: 18, 76 and 20.
    assert_eq!(minimums(&filters, 90), ["16", "68", "18"]);
    assert_eq!(minimums(&filters, 100), ["18", "76", "20"]);

    let stats = item_stats(&trade, &read, FilterSettings::default());
    let (all, _) = every_filter(&stats, read.line_stats(), &filters);
    let (key, filter) = all
        .into_iter()
        .find(|(key, _)| matches!(key, FilterKey::Pseudo(_)))
        .expect("a total");
    filters.set(
        key,
        Filter {
            minimum: "10".to_owned(),
            ..filter
        },
    );
    assert_eq!(minimums(&filters, 70), ["10", "53", "14"]);
}

const RATES: Rates = Rates {
    chaos: 70.0,
    divine: 700.0,
};
const WORTH: Worth = Worth {
    rates: RATES,
    currencies: &[],
};

/// Offers for `amounts` Divine Orbs.
fn divines(amounts: &[f64]) -> Vec<crate::trade::offers::ItemOffer> {
    amounts
        .iter()
        .map(|&amount| crate::trade::offers::fixtures::item_offer(amount, "divine"))
        .collect()
}

/// A Lesser Charging Rune at 40,156 ex on `quantity` units exchanged in the hour.
fn charging_rune(quantity: u32) -> crate::price::CurrencyPrice {
    crate::price::CurrencyPrice {
        name: "Lesser Charging Rune".to_owned(),
        exchange_id: "lesser-charging-rune".to_owned(),
        price: crate::price::Price {
            exalted: 40_156.0,
            quantity,
            history: None,
        },
    }
}

/// The owner's amulet of mana quality.
fn amulet() -> Item {
    Item::parse(
        &CopiedItem::from_text(include_str!(
            "../../item/test-items/en-owner-rare-amulet-catalyst.txt"
        ))
        .unwrap(),
    )
    .unwrap()
}

/// A search of items with the filters of `properties`.
fn searched(properties: Vec<crate::trade::query::PropertyFilter>) -> Search {
    use crate::trade::query::{ItemQuery, Query, SearchedBase, Sellers, StatFilter, StateFilters};

    Search {
        language: crate::language::Language::English,
        league: League::new("Standard"),
        query: Query::Items(ItemQuery {
            name: None,
            base: SearchedBase::Type("Gemini Bow".to_owned()),
            properties,
            rarity: None,
            states: StateFilters {
                corrupted: Some(false),
                ..StateFilters::default()
            },
            // A stat compared: without, a rare has no estimate.
            stats: vec![StatFilter {
                ids: vec!["explicit.stat_3917489142".to_owned()],
                minimum: Some(10.0),
                maximum: None,
                rules_out: crate::trade::query::RulesOut::OfTheBase,
            }],
            sellers: Sellers::default(),
            seller_account: None,
        }),
    }
}

/// Offers left to fetch, or none.
fn rest(more: bool) -> crate::trade::search::Rest {
    let left: &[&str] = if more { &["k"] } else { &[] };
    crate::trade::search::Rest::new(crate::language::Language::English, "Q1", left)
}

/// The answer to a search: `offers` of the `total` found, 10 at most; the next search
/// allowed from `now`.
fn answer(
    offers: Vec<crate::trade::offers::ItemOffer>,
    total: u64,
    more: bool,
    now: Instant,
) -> crate::trade::search::Answer {
    use crate::trade::search::{Answer, Outcome};

    Answer {
        outcome: Outcome::Found {
            offers,
            total,
            rest: rest(more),
        },
        next_search: now,
        unread_limits: crate::trade::UnreadLimits::default(),
    }
}

/// The estimate of `item` from its `offers`, as the window reads it.
fn estimate_of(
    offers: &OffersState,
    item: &Item,
    fixed_price: &Result<(FixedPrice, Rates), NoFixedPrice>,
    worth: Option<Worth>,
) -> Option<Estimate> {
    offers_estimate(
        offers,
        item,
        estimate_worth(offers, item, fixed_price, worth),
    )
    .ok()
}

#[test]
fn the_estimate_counts_the_answer_to_the_search_of_an_item_without_a_fixed_price() {
    use crate::trade::search::{Answer, Outcome};

    let amulet = amulet();
    let now = Instant::now();
    let rare = Err(NoFixedPrice::NotFixedName);
    let mut item = SearchedItem::default();
    let _ = item.search(searched(Vec::new()), now);
    // One offer of the first ten was gone since the search.
    item.apply(
        answer(
            divines(&[1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8]),
            30,
            true,
            now,
        ),
        SystemTime::now(),
    );
    let first = estimate_of(&item.offers, &amulet, &rare, Some(WORTH)).unwrap();
    let _ = item.more();
    // Counted, the first of them would lower the estimate to 1.1 div.
    item.apply(
        Answer {
            outcome: Outcome::More {
                offers: divines(&[0.5; 10]),
                rest: rest(true),
            },
            next_search: now,
            unread_limits: crate::trade::UnreadLimits::default(),
        },
        SystemTime::now(),
    );

    assert_eq!(
        estimate_of(&item.offers, &amulet, &rare, Some(WORTH)),
        Some(first)
    );
    assert!((first.exalted - 1.2 * 700.0).abs() < 1e-9);
    assert_eq!(first.total, 30);
    assert_eq!(
        estimate_of(&item.offers, &amulet, &rare, None),
        None,
        "no rates yet"
    );
    assert_eq!(
        estimate_of(
            &item.offers,
            &amulet,
            &Err(NoFixedPrice::NotPriced),
            Some(WORTH)
        ),
        None,
        "a fixed-name item isn't estimated"
    );
    let rune = charging_rune(40);
    assert_eq!(
        estimate_of(
            &item.offers,
            &amulet,
            &Ok((FixedPrice::Currency(&rune), RATES)),
            Some(WORTH)
        ),
        None,
        "nor an item with a fixed price"
    );
    let _ = item.search(searched(Vec::new()), now);
    assert_eq!(
        estimate_of(&item.offers, &amulet, &rare, Some(WORTH)),
        None,
        "while searching"
    );
}

#[test]
fn the_price_of_a_unique_tells_its_suspicious_offers_in_every_priced_currency() {
    use crate::game_data::UniqueModifiers;
    use crate::price::{CurrencyPrice, Price, UniquePrice};

    let price = |exalted| Price {
        exalted,
        quantity: 100,
        history: None,
    };
    let unique = UniquePrice {
        name: "Storm Bite".to_owned(),
        base_type: "Gemini Bow".to_owned(),
        price: price(2000.0),
        modifiers: UniqueModifiers::default(),
    };
    let currencies = [CurrencyPrice {
        name: "Vaal Orb".to_owned(),
        exchange_id: "vaal".to_owned(),
        price: price(10.0),
    }];
    let worth = Worth {
        rates: RATES,
        currencies: &currencies,
    };
    let fixed = Ok((FixedPrice::Unique(FoundUnique::Known(&unique)), RATES));

    let unique_reference = reference(&fixed, Some(worth)).unwrap();

    // 40 Vaal Orbs are 400 ex, under a quarter of 2,000; 60 are 600 ex.
    assert!(unique_reference.suspicious(40.0, "vaal"));
    assert!(!unique_reference.suspicious(60.0, "vaal"));
    assert_eq!(reference(&fixed, None), None, "the prices not known");
    assert_eq!(
        reference(&Err(NoFixedPrice::NotFixedName), Some(worth)),
        None,
        "the estimate tells them"
    );
}

#[test]
fn a_price_of_the_currency_exchange_on_few_units_tells_no_suspicious_offer() {
    use crate::price::MIN_HOURLY_UNITS;

    // On too few units exchanged, its honest offers aren't bait.
    let thin = charging_rune(MIN_HOURLY_UNITS - 1);
    let exchanged = charging_rune(MIN_HOURLY_UNITS);

    assert_eq!(
        reference(&Ok((FixedPrice::Currency(&thin), RATES)), Some(WORTH)),
        None
    );
    let exchanged = reference(&Ok((FixedPrice::Currency(&exchanged), RATES)), Some(WORTH)).unwrap();
    assert!((exchanged.exalted - 40_156.0).abs() < 1e-9);
}

#[test]
fn a_price_of_a_unique_on_few_offers_tells_no_suspicious_offer() {
    use crate::game_data::UniqueModifiers;
    use crate::price::{MIN_OFFERS, Price, UniquePrice};

    // A unique priced 150 ex on few offers, its market fallen since: an offer at 30 ex is
    // honest.
    let coil = |quantity| UniquePrice {
        name: "Ryslatha's Coil".to_owned(),
        base_type: "Wide Belt".to_owned(),
        price: Price {
            exalted: 150.0,
            quantity,
            history: None,
        },
        modifiers: UniqueModifiers::default(),
    };
    let thin = coil(MIN_OFFERS - 1);
    let offered = coil(MIN_OFFERS);

    assert_eq!(
        reference(
            &Ok((FixedPrice::Unique(FoundUnique::Known(&thin)), RATES)),
            Some(WORTH)
        ),
        None
    );
    let offered = reference(
        &Ok((FixedPrice::Unique(FoundUnique::Known(&offered)), RATES)),
        Some(WORTH),
    )
    .unwrap();
    assert!(offered.suspicious(30.0, "exalted"));
}

#[test]
fn a_rare_or_magic_item_searched_without_its_stats_has_no_estimate() {
    use crate::trade::query::Query;

    let amulet = amulet();
    let now = Instant::now();
    let estimated = |copied: &Item, stats: bool| {
        let mut search = searched(Vec::new());
        if let (false, Query::Items(query)) = (stats, &mut search.query) {
            query.stats.clear();
        }
        let mut item = SearchedItem::default();
        let _ = item.search(search, now);
        item.apply(
            answer(divines(&[1.0, 1.1, 1.2]), 3, false, now),
            SystemTime::now(),
        );
        estimate_of(
            &item.offers,
            copied,
            &Err(NoFixedPrice::NotFixedName),
            Some(WORTH),
        )
    };

    // The offers of any item of its base say nothing of its price.
    assert!(estimated(&amulet, true).is_some());
    assert_eq!(estimated(&amulet, false), None);
    let magic = Item::parse(
        &CopiedItem::from_text(include_str!("../../item/test-items/en-magic-mace.txt")).unwrap(),
    )
    .unwrap();
    assert_eq!(estimated(&magic, false), None);
    // A normal item, an exceptional base searched by its sockets or its quality, a skill
    // gem by its level and a waystone by its tier: priced by them, not by modifiers. A
    // magic item is estimated as a rare.
    for text in [
        include_str!("../../item/test-items/en-owner-normal-quarterstaff-exceptional.txt"),
        include_str!("../../item/test-items/en-owner-skill-gem.txt"),
        // A waystone, priced first by its tier, which its base type holds.
        include_str!("../../item/test-items/en-owner-rare-waystone.txt"),
    ] {
        let item = Item::parse(&CopiedItem::from_text(text).unwrap()).unwrap();
        assert!(estimated(&item, false).is_some(), "{:?}", item.rarity());
    }
}

#[test]
fn the_estimate_leaves_out_another_kind_of_quality_only_when_the_quality_is_searched() {
    use crate::filters::Property;
    use crate::item::{Catalyst, QualityKind};
    use crate::trade::offers::OfferQuality;
    use crate::trade::query::PropertyFilter;

    let amulet = amulet();
    // The cheapest offer, of attack quality.
    let mut first_page = divines(&[1.0, 1.1, 1.2]);
    first_page[0].item.quality = Some(OfferQuality {
        value: 40,
        kind: Some(QualityKind {
            catalyst: Some(Catalyst::Attack),
            words: "Attack Modifiers".to_owned(),
        }),
    });
    let quality = PropertyFilter {
        property: Property::Quality,
        minimum: Some(40.0),
        maximum: None,
        rules_out: crate::trade::query::RulesOut::OfTheLeague,
    };

    for (properties, counted) in [(vec![quality], 2), (Vec::new(), 3)] {
        let mut item = SearchedItem::default();
        let now = Instant::now();
        let _ = item.search(searched(properties), now);
        item.apply(answer(first_page.clone(), 3, false, now), SystemTime::now());
        let estimate = estimate_of(
            &item.offers,
            &amulet,
            &Err(NoFixedPrice::NotFixedName),
            Some(WORTH),
        )
        .unwrap();
        assert_eq!(estimate.counted, counted);
    }
}

/// Whether the first search of `item`, with its `fixed` price and its `offers`, is asked for,
/// its search comparing its stats or not (`compares_stats`).
fn asks_first_search<'a>(
    item: &'a Item,
    offers: &OffersState,
    fixed: Result<(FixedPrice<'a>, Rates), NoFixedPrice>,
    compares_stats: bool,
) -> bool {
    let estimate_worth = estimate_worth(offers, item, &fixed, Some(WORTH));
    let price = LivePrice {
        item,
        estimate: offers_estimate(offers, item, estimate_worth),
        fixed,
        estimate_worth,
        shows_no_search: shows_no_search(offers),
    };
    price.asks_first_search(compares_stats)
}

#[test]
fn the_first_search_of_an_item_is_asked_for_only_before_any_search_of_it() {
    use crate::offers_state::fixtures::{after, answer as answered};
    use crate::trade::search::{Failure, Outcome, WaitCause};

    let amulet = amulet();
    let now = Instant::now();
    let asks = |offers: &OffersState, compares_stats| {
        asks_first_search(
            &amulet,
            offers,
            Err(NoFixedPrice::NotFixedName),
            compares_stats,
        )
    };
    // The offers after a search answered by `outcome`.
    let searched_with = |outcome| {
        let mut item = SearchedItem::default();
        let _ = item.search(searched(Vec::new()), now);
        item.apply(answered(outcome, after(now, 0)), SystemTime::now());
        item.offers
    };

    let never_searched = SearchedItem::default();
    assert!(asks(&never_searched.offers, true));
    // Its price block asks for a stat first.
    assert!(!asks(&never_searched.offers, false));
    let mut searching = SearchedItem::default();
    let _ = searching.search(searched(Vec::new()), now);
    assert!(!asks(&searching.offers, true));
    // Searched once: the search block of a failure or of a wait beats no more, nor the refresh
    // block of its offers.
    for outcome in [
        Outcome::Failed(Failure::Unreachable),
        Outcome::Limited {
            cause: WaitCause::Limits,
            until: now,
        },
        Outcome::Found {
            offers: divines(&[1.0]),
            total: 1,
            rest: rest(false),
        },
    ] {
        let offers = searched_with(outcome.clone());
        assert!(!asks(&offers, true), "{outcome:?}");
    }
    // An item that comes back: a search still under way counts, a failed one no more.
    assert!(!asks(&searching.offers.back(), true));
    let failed = searched_with(Outcome::Failed(Failure::Unreachable));
    assert!(asks(&failed.back(), true));
}

#[test]
fn the_first_search_of_an_item_with_a_fixed_name_is_never_asked_for() {
    // A rare whose search compares its stats: only its fixed price can say no.
    let amulet = amulet();
    let rune = charging_rune(40);
    let never_searched = SearchedItem::default();

    // Priced, or its price missing: the price block says why.
    for fixed in [
        Ok((FixedPrice::Currency(&rune), RATES)),
        Err(NoFixedPrice::NotPriced),
    ] {
        assert!(
            !asks_first_search(&amulet, &never_searched.offers, fixed.clone(), true),
            "{fixed:?}"
        );
    }
}

#[test]
fn without_estimate_the_view_says_whether_the_offers_were_searched() {
    use crate::trade::offers::fixtures::item_offer;

    let amulet = amulet();
    let now = Instant::now();
    let rare = Err(NoFixedPrice::NotFixedName);
    let mut item = SearchedItem::default();
    let no_estimate = |offers: &OffersState, worth| {
        offers_estimate(
            offers,
            &amulet,
            estimate_worth(offers, &amulet, &rare, worth),
        )
        .err()
    };

    assert_eq!(
        no_estimate(&item.offers, Some(WORTH)),
        Some(NoEstimate::NotSearched)
    );
    let _ = item.search(searched(Vec::new()), now);
    assert_eq!(
        no_estimate(&item.offers, Some(WORTH)),
        Some(NoEstimate::Searching)
    );
    assert_eq!(
        no_estimate(&item.offers, None),
        Some(NoEstimate::Searching),
        "searching before the prices of the league are known"
    );
    // A Wombgift has no price.
    item.apply(
        answer(vec![item_offer(3.0, "banded-wombgift")], 1, false, now),
        SystemTime::now(),
    );
    assert_eq!(
        no_estimate(&item.offers, Some(WORTH)),
        Some(NoEstimate::UnpricedCurrencies)
    );
    assert_eq!(
        no_estimate(&item.offers, None),
        Some(NoEstimate::NotSearched),
        "the prices of the league not known yet"
    );
}

#[test]
fn an_item_of_the_currency_exchange_has_the_block_of_a_currency_priced_or_not() {
    let parse = |text: &str| {
        Item::parse(&CopiedItem::from_text(text).expect("an item")).expect("a readable item")
    };
    let session = Session::new(None);
    let orb = parse("Item Class: Stackable Currency\nRarity: Currency\nVaal Orb");
    // Gone from the exchange of the trade site, but still on that of the game.
    let gem = parse("Item Class: Support Gems\nRarity: Gem\nGarukhan's Resolve");
    let unique = parse("Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring");
    let rune = charging_rune(40);
    let prices = price_list(&[("lesser-charging-rune", 40.0)]);
    let snapshot = Box::new(CurrencySnapshot::of(&rune, &prices));
    let missing = || PriceToShow::Missing {
        no_price: NoFixedPrice::NotPriced,
        no_estimate: NoEstimate::NotSearched,
    };

    for item in [&orb, &gem] {
        let known = PriceToShow::Priced(ItemPrice::Currency {
            id: "lesser-charging-rune".to_owned(),
            snapshot: snapshot.clone(),
        });
        assert_eq!(
            Priced::of(&session.trade(item), known),
            Priced::Currency {
                id: "lesser-charging-rune".to_owned(),
                price: Ok(snapshot.clone()),
            },
            "{}",
            item.base_type()
        );
    }
    assert_eq!(
        Priced::of(&session.trade(&orb), missing()),
        Priced::Currency {
            id: "vaal".to_owned(),
            price: Err(NoFixedPrice::NotPriced),
        }
    );
    for item in [&gem, &unique] {
        assert_eq!(
            Priced::of(&session.trade(item), missing()),
            Priced::Item(BlockPrice::Missing {
                no_price: NoFixedPrice::NotPriced,
                no_estimate: NoEstimate::NotSearched,
            }),
            "{}",
            item.base_type()
        );
    }
}

/// Why the row of the item copied as `text` has no price, with the prices of `session` and its
/// `offers`.
fn reason<'a>(session: &Session, text: &str, offers: OffersState) -> RowPrice<'a> {
    let mut history = ItemHistory::default();
    let copied = CopiedItem::from_text(text).expect("an item");
    let read = history.show(&copied, SystemTime::now(), session);
    assert_eq!(read, Ok(()));
    let entry = history.shown_in_mut(Window::OverTheGame).expect("read");
    entry.offers = offers;
    let i18n = Translator::new(Language::English);
    match history_row(session, entry, SystemTime::now(), &i18n).price {
        RowPrice::Known(price) => panic!("priced {price:?}"),
        RowPrice::OneOf(count) => RowPrice::OneOf(count),
        RowPrice::NotSearched => RowPrice::NotSearched,
        RowPrice::Searching => RowPrice::Searching,
        RowPrice::NoEstimate => RowPrice::NoEstimate,
        RowPrice::NoPriceYet => RowPrice::NoPriceYet,
    }
}

#[test]
fn an_item_priced_by_its_offers_says_where_its_search_stands() {
    let ring = "Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring\n--------\nItem Level: 80";
    let session = Session::new(Some(League::new("Standard")));
    let now = Instant::now();
    let searched = |outcome: Option<Outcome>| {
        let mut item = SearchedItem::default();
        let _ = item.search(item_search(), now);
        if let Some(outcome) = outcome {
            item.apply(fixtures::answer(outcome, now), SystemTime::now());
        }
        item.offers
    };

    for (offers, expected) in [
        (OffersState::Idle, RowPrice::NotSearched),
        (searched(None), RowPrice::Searching),
        (searched(Some(found(&[], false))), RowPrice::NoEstimate),
        // It gave no answer: the item is still to search.
        (
            searched(Some(Outcome::Failed(Failure::Unreachable))),
            RowPrice::NotSearched,
        ),
    ] {
        assert_eq!(reason(&session, ring, offers), expected);
    }
    // Nothing can be searched before the league is known.
    let no_league = Session::new(None);
    assert_eq!(
        reason(&no_league, ring, OffersState::Idle),
        RowPrice::NoPriceYet
    );
}

#[test]
fn an_item_priced_by_its_name_has_no_price_yet_whatever_its_offers() {
    let session = Session::new(Some(League::new("Standard")));
    for text in [
        "Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring",
        "Item Class: Stackable Currency\nRarity: Currency\nVaal Orb",
    ] {
        assert_eq!(
            reason(&session, text, OffersState::Idle),
            RowPrice::NoPriceYet
        );
    }
}

#[test]
fn an_unidentified_unique_counts_those_it_can_be() {
    let league = League::new("Standard");
    let mut session = Session::new(Some(league.clone()));
    let mut prices = price_list(&[("divine", 400.0)]);
    prices.league = league;
    for name in ["Grand Spectrum", "Prism Guardian"] {
        prices.uniques.push(UniquePrice {
            name: name.to_owned(),
            base_type: "Emerald".to_owned(),
            price: prices.currencies[0].price.clone(),
            modifiers: UniqueModifiers::default(),
        });
    }
    let _ = session.apply_market(MarketEvent::Prices(prices), &[]);
    session.apply_item_names(item_names());
    let jewel = "Item Class: Jewels\nRarity: Unique\nEmerald\n--------\nUnidentified";

    assert_eq!(
        reason(&session, jewel, OffersState::Idle),
        RowPrice::OneOf(2)
    );
}
