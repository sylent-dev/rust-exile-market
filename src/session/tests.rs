//! The session, event by event: an item read, the leagues and their bubble, the prices downloaded
//! or cached, the lines read again once the stats and the names of the trade site arrive (with the
//! tiers of an item copied from the in-game trade), and the offers.

use super::*;
use crate::item::{Affix, CopiedItem, ModifierKind, ParseError};
use crate::item_names::fixtures::item_names;
use crate::language::Language;
use crate::league::LeagueMode;
use crate::price::fixtures::price_list;
use crate::price::offers_floor::OffersFloor;
use crate::price::{Orb, Rates};
use crate::trade::query::{CurrencyQuery, Query, SearchFilters, SearchKind, Sellers};

fn leagues(ids: &[&str]) -> MarketEvent {
    MarketEvent::Leagues(Leagues::new(ids.iter().map(|&id| League::new(id))))
}

const RING: &str = "Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring";

fn session() -> Session {
    Session::new(Some(League::new("Forbidden Rites")))
}

/// The item copied as `text`, read by `session`.
fn read(session: &Session, text: &str) -> ReadItem {
    session.read(&CopiedItem::from_text(text).expect("an item"))
}

/// The item of `read`, which can be read.
fn parsed(read: &ReadItem) -> &Item {
    read.parsed().expect("an item the parser reads")
}

/// The number of lines of each modifier of `read`.
fn shape(read: &ReadItem) -> Vec<usize> {
    let modifiers = parsed(read).modifiers().iter();
    modifiers.map(|modifier| modifier.lines.len()).collect()
}

#[test]
fn keeps_an_item_that_can_t_be_read_with_its_error() {
    let item = read(&session(), "Item Class: Rings\nWoe Loop");

    assert_eq!(item.parsed().err(), Some(ParseError::MissingRarity));
}

#[test]
fn reads_an_item_copied_from_the_in_game_trade() {
    let item = read(
        &session(),
        include_str!("../item/test-items/en-owner-trade-rare-bow-mirrored.txt"),
    );

    assert_eq!(parsed(&item).base_type(), "Warmonger Bow");
    assert_eq!(
        parsed(&item).modifiers().len(),
        9,
        "3 runes and 7 explicit lines, the split 258% read with the accuracy of its hybrid"
    );
}

#[test]
fn the_clipboard_is_readable_until_its_watcher_tells_otherwise() {
    let mut session = session();
    assert!(session.is_clipboard_readable());

    session.set_clipboard_readable(false);
    assert!(!session.is_clipboard_readable());

    session.set_clipboard_readable(true);
    assert!(session.is_clipboard_readable());
}

#[test]
fn the_first_session_shows_the_league_by_default_and_keeps_it() {
    let mut session = Session::new(None);
    assert_eq!(session.league(), None);

    let change = session.apply_market(leagues(&["Forbidden Rites", "Runes of Aldur"]), &[]);

    let league = League::new("Forbidden Rites");
    assert_eq!(session.league(), Some(&league));
    assert_eq!(change, Some(LeagueChange::Shown(league)));
}

#[test]
fn a_league_that_lasts_changes_nothing() {
    let mut session = session();

    assert_eq!(
        session.apply_market(leagues(&["Forbidden Rites"]), &[]),
        None
    );
    assert_eq!(session.new_league(), None);
}

#[test]
fn an_ended_league_moves_to_standard_and_offers_the_new_one() {
    let mut session = Session::new(Some(League::new("HC Dawn of the Hunt")));

    let change = session.apply_market(leagues(&["Forbidden Rites", "HC Forbidden Rites"]), &[]);

    let hardcore = League::permanent(LeagueMode::Hardcore);
    assert_eq!(change, Some(LeagueChange::Shown(hardcore.clone())));
    assert_eq!(session.league(), Some(&hardcore));
    assert_eq!(
        session.new_league(),
        Some(&League::new("HC Forbidden Rites"))
    );
}

#[test]
fn a_closed_bubble_doesnt_come_back() {
    let mut session = Session::new(Some(League::permanent(LeagueMode::Softcore)));
    session.apply_market(leagues(&["Forbidden Rites"]), &[]);

    assert_eq!(
        session.close_new_league(),
        Some(League::new("Forbidden Rites"))
    );
    session.apply_market(
        leagues(&["Forbidden Rites"]),
        &[League::new("Forbidden Rites")],
    );

    assert_eq!(session.new_league(), None);
}

#[test]
fn choosing_a_league_closes_the_bubble() {
    let mut session = Session::new(Some(League::permanent(LeagueMode::Softcore)));
    session.apply_market(leagues(&["Forbidden Rites"]), &[]);

    session.choose_league(League::new("Forbidden Rites"));

    assert_eq!(session.new_league(), None);
    assert_eq!(session.league(), Some(&League::new("Forbidden Rites")));
}

fn prices(league: &str, updated: SystemTime) -> PriceList {
    PriceList {
        league: League::new(league),
        updated,
        rates: Rates {
            chaos: 75.0,
            divine: 750.0,
        },
        uniques: Vec::new(),
        currencies: Vec::new(),
    }
}

/// A time of 2026-10-25.
fn now() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_793_000_000)
}

fn ago(minutes: u64) -> SystemTime {
    now() - Duration::from_mins(minutes)
}

#[test]
fn the_prices_are_downloading_until_they_arrive() {
    let mut session = session();
    assert_eq!(
        session.prices_state(now()),
        PricesState::Downloading { progress: 0.0 }
    );

    session.apply_market(
        MarketEvent::Failed(
            Source::Prices(League::new("Forbidden Rites")),
            Failure::Unreachable,
        ),
        &[],
    );
    assert_eq!(
        session.prices_state(now()),
        PricesState::Unavailable(Failure::Unreachable)
    );

    session.apply_market(MarketEvent::Prices(prices("Forbidden Rites", ago(2))), &[]);
    assert_eq!(
        session.prices_state(now()),
        PricesState::Known {
            age: Duration::from_mins(2),
            failure: None
        }
    );
}

#[test]
fn cached_prices_are_offline_while_the_database_cant_be_reached() {
    let mut session = session();

    session.apply_market(
        MarketEvent::Failed(Source::Leagues, Failure::Unreachable),
        &[],
    );
    session.apply_market(
        MarketEvent::CachedPrices(prices("Forbidden Rites", ago(180))),
        &[],
    );

    assert_eq!(
        session.prices_state(now()),
        PricesState::Known {
            age: Duration::from_hours(3),
            failure: Some(Failure::Unreachable)
        }
    );
}

#[test]
fn the_prices_of_another_league_are_not_shown() {
    let mut session = session();
    session.apply_market(MarketEvent::Prices(prices("Forbidden Rites", now())), &[]);

    session.choose_league(League::new("HC Forbidden Rites"));
    assert!(session.league_prices().is_none());
    // Downloaded before the player left that league.
    session.apply_market(MarketEvent::Prices(prices("Forbidden Rites", now())), &[]);
    assert!(session.league_prices().is_none());

    session.choose_league(League::new("Forbidden Rites"));
    assert!(session.league_prices().is_some());
}

#[test]
fn partial_prices_are_shown_while_downloading() {
    let mut session = session();

    session.apply_market(
        MarketEvent::PartialPrices {
            prices: prices("Forbidden Rites", now()),
            progress: 0.25,
        },
        &[],
    );

    assert!(session.league_prices().is_some());
    assert_eq!(
        session.prices_state(now()),
        PricesState::Downloading { progress: 0.25 }
    );
}

#[test]
fn prices_that_cant_be_read_are_told_apart_from_prices_that_cant_be_reached() {
    let mut session = session();
    let unreadable = || {
        MarketEvent::Failed(
            Source::Prices(League::new("Forbidden Rites")),
            Failure::Unreadable,
        )
    };

    session.apply_market(unreadable(), &[]);
    assert_eq!(
        session.prices_state(now()),
        PricesState::Unavailable(Failure::Unreadable)
    );

    session.apply_market(
        MarketEvent::CachedPrices(prices("Forbidden Rites", ago(180))),
        &[],
    );
    session.apply_market(unreadable(), &[]);
    assert_eq!(
        session.prices_state(now()),
        PricesState::Known {
            age: Duration::from_mins(180),
            failure: Some(Failure::Unreadable)
        }
    );
}

#[test]
fn the_last_failure_received_tells_why_the_prices_are_old() {
    let unreadable_prices = || {
        MarketEvent::Failed(
            Source::Prices(League::new("Forbidden Rites")),
            Failure::Unreadable,
        )
    };
    let unreachable_leagues = || MarketEvent::Failed(Source::Leagues, Failure::Unreachable);
    let failure = |events: [MarketEvent; 2]| {
        let mut session = session();
        session.apply_market(MarketEvent::Prices(prices("Forbidden Rites", now())), &[]);
        for event in events {
            session.apply_market(event, &[]);
        }
        match session.prices_state(now()) {
            PricesState::Known { failure, .. } => failure,
            state => panic!("known prices: {state:?}"),
        }
    };

    // The price database changed, then the network of the player went down.
    assert_eq!(
        failure([unreadable_prices(), unreachable_leagues()]),
        Some(Failure::Unreachable)
    );
    assert_eq!(
        failure([unreachable_leagues(), unreadable_prices()]),
        Some(Failure::Unreadable)
    );
}

#[test]
fn the_leagues_read_again_dont_hide_a_failing_download() {
    let mut session = session();
    session.apply_market(MarketEvent::Prices(prices("Forbidden Rites", now())), &[]);

    session.apply_market(
        MarketEvent::Failed(
            Source::Prices(League::new("Forbidden Rites")),
            Failure::Unreachable,
        ),
        &[],
    );
    session.apply_market(leagues(&["Forbidden Rites"]), &[]);

    assert!(matches!(
        session.prices_state(now()),
        PricesState::Known {
            failure: Some(Failure::Unreachable),
            ..
        }
    ));
}

#[test]
fn a_failed_download_of_the_previous_league_says_nothing_of_the_new_one() {
    let mut session = session();

    session.choose_league(League::new("HC Forbidden Rites"));
    // Sent before the thread saw the new league.
    session.apply_market(
        MarketEvent::Failed(
            Source::Prices(League::new("Forbidden Rites")),
            Failure::Unreachable,
        ),
        &[],
    );

    assert_eq!(
        session.prices_state(now()),
        PricesState::Downloading { progress: 0.0 }
    );
}

#[test]
fn a_failed_download_of_an_ended_league_says_nothing_of_standard() {
    let mut session = Session::new(Some(League::new("Dawn of the Hunt")));
    session.apply_market(leagues(&["Forbidden Rites"]), &[]);

    session.apply_market(
        MarketEvent::Failed(
            Source::Prices(League::new("Dawn of the Hunt")),
            Failure::Unreachable,
        ),
        &[],
    );

    assert_eq!(
        session.prices_state(now()),
        PricesState::Downloading { progress: 0.0 }
    );
}

#[test]
fn an_unreachable_database_changes_nothing() {
    let mut session = session();

    assert_eq!(
        session.apply_market(
            MarketEvent::Failed(
                Source::Prices(League::new("Forbidden Rites")),
                Failure::Unreachable
            ),
            &[]
        ),
        None
    );
    assert_eq!(session.leagues(), None);
}

#[test]
fn the_lines_of_an_item_are_read_again_with_the_stats_of_the_trade_site() {
    use crate::filters::StatKey;
    use crate::item_names::{ItemNames, Names, StatTemplate};
    use crate::trade::stat_filters::LineStat;

    let mut session = session();
    // A modifier of a patch Exiled Exchange 2 doesn't know yet, copied before the names
    // of the trade site arrive.
    let mut item = read(
        &session,
        "Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring\n--------\n\
         Item Level: 80\n--------\n{ Unique Modifier }\n20% reduced Damage per Patch",
    );
    let line = StatKey {
        modifier: 0,
        line: 0,
    };
    let stat = |item: &ReadItem| item.line_stats().get(line).cloned();
    assert_eq!(stat(&item), Some(LineStat::Unsearchable));

    let names = |stats| Names {
        exchange: std::collections::HashMap::new(),
        base_types: Vec::new(),
        stats,
    };
    let template = StatTemplate {
        id: "explicit.stat_1000000001".to_owned(),
        text: "#% reduced Damage per Patch".to_owned(),
    };
    session.apply_item_names(ItemNames::new(
        SystemTime::UNIX_EPOCH,
        names(vec![template]),
        names(Vec::new()),
        Vec::new(),
    ));
    let reshaped = session.read_again(&mut item);
    assert!(!reshaped, "a unique: its lines stay as they were");

    assert!(
        matches!(stat(&item), Some(LineStat::Searched(_))),
        "{:?}",
        stat(&item)
    );
}

#[test]
fn the_base_type_among_the_filters_of_a_magic_item_comes_with_the_names() {
    const MACE: &str = include_str!("../item/test-items/en-magic-mace.txt");
    let mut session = session();
    let base_type = |session: &Session, item: &ReadItem| {
        let trade = session.trade(parsed(item));
        trade.filtered_base_type().map(str::to_owned)
    };
    let mut mace = read(&session, MACE);

    assert_eq!(base_type(&session, &mace), None, "the names aren't known");
    session.apply_item_names(item_names());
    assert!(!session.read_again(&mut mace));
    assert_eq!(base_type(&session, &mace).as_deref(), Some("Temple Maul"));
    let ring = read(&session, RING);
    assert_eq!(base_type(&session, &ring).as_deref(), Some("Ruby Ring"));
    // A unique is searched by its name, without a filter of its base type.
    let unique = read(
        &session,
        "Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring",
    );
    assert_eq!(base_type(&session, &unique), None);
}

#[test]
fn a_magic_item_gets_the_rolls_of_every_tier_once_the_names_tell_its_base() {
    const MACE: &str = include_str!("../item/test-items/en-magic-mace.txt");
    let mut session = session();
    // The line of its strength suffix: its added lightning damage was copied before a
    // patch changed its ranges, and no tier rolls them any more.
    let strength = |item: &ReadItem| {
        let key = crate::filters::StatKey {
            modifier: 1,
            line: 0,
        };
        item.tiers().get(key).cloned()
    };

    let mut mace = read(&session, MACE);
    assert_eq!(strength(&mace), None, "the names aren't known yet");
    session.apply_item_names(item_names());
    assert!(!session.read_again(&mut mace));
    assert!(strength(&mace).is_some_and(|rolls| rolls.tiers.is_some()));
    // Copied once the names are known: at once.
    let mace = read(&session, MACE);
    assert!(strength(&mace).is_some_and(|rolls| rolls.tiers.is_some()));
}

#[test]
fn an_item_copied_from_the_in_game_trade_gets_the_tiers_found_from_its_values() {
    const TIARA: &str = include_str!("../item/test-items/en-owner-trade-rare-helmet-fractured.txt");
    use Affix::{Prefix, Suffix};
    let tiara = read(&session(), TIARA);

    let explicit: Vec<(usize, Option<Affix>, Option<u32>)> = parsed(&tiara)
        .modifiers()
        .iter()
        .filter_map(|modifier| match modifier.kind {
            ModifierKind::Explicit(affix) => Some((modifier.lines.len(), affix, modifier.tier)),
            _ => None,
        })
        .collect();
    assert_eq!(
        explicit,
        [
            // The fractured hybrid of `41% increased Energy Shield` and `+34 to maximum
            // Mana`, its lines joined.
            (2, Some(Prefix), Some(1)),
            (1, Some(Prefix), Some(1)),
            (1, Some(Suffix), Some(1)),
            (1, Some(Suffix), Some(1)),
            (1, Some(Suffix), Some(2)),
            (1, Some(Prefix), Some(1)),
        ]
    );
    let key = crate::filters::StatKey {
        modifier: 5,
        line: 1,
    };
    assert!(
        tiara.tiers().get(key).is_some(),
        "the rolls over every tier of its second line, after the enchantment and the runes"
    );
}

#[test]
fn an_item_copied_from_the_in_game_trade_is_read_again_from_its_copy() {
    const TIARA: &str = include_str!("../item/test-items/en-owner-trade-rare-helmet-fractured.txt");
    let mut session = session();
    let mut tiara = read(&session, TIARA);
    let modifiers = parsed(&tiara).modifiers().to_vec();

    // Read again from the copy as the parser read it, not from its tiers found: the same.
    for _ in 0..2 {
        session.apply_item_names(item_names());
        assert!(!session.read_again(&mut tiara));
    }

    assert_eq!(modifiers.len(), 11);
    assert_eq!(parsed(&tiara).modifiers(), modifiers);
}

/// The prices of Forbidden Rites with Soul Tether and the modifiers poe2scout writes for it.
fn soul_tether_prices() -> PriceList {
    use crate::game_data::UniqueModifiers;
    use crate::price::{Price, UniquePrice};

    let written = |modifiers: &[&str]| -> Vec<String> {
        modifiers
            .iter()
            .map(|&modifier| modifier.to_owned())
            .collect()
    };
    PriceList {
        uniques: vec![UniquePrice {
            name: "Soul Tether".to_owned(),
            base_type: "Long Belt".to_owned(),
            price: Price {
                exalted: 1.0,
                quantity: 3981,
                history: None,
            },
            modifiers: UniqueModifiers {
                implicit: written(&["(15-20)% increased Charm Effect Duration"]),
                explicit: written(&["+(40-60) to maximum Energy Shield"]),
            },
        }],
        ..prices("Forbidden Rites", now())
    }
}

/// The range of the first value of the line of `item` that starts with `start`.
fn range(item: &ReadItem, start: &str) -> Option<(f64, f64)> {
    let line = parsed(item)
        .modifiers()
        .iter()
        .flat_map(|modifier| &modifier.lines)
        .find(|line| line.text.starts_with(start))?;
    let range = line.rolls.first()?.range?;
    Some((range.min, range.max))
}

#[test]
fn a_unique_copied_from_the_in_game_trade_gets_its_rolls_once_its_prices_arrive() {
    let mut session = session();
    let mut belt = read(
        &session,
        include_str!("../item/test-items/en-owner-trade-unique-belt-mutated.txt"),
    );
    assert_eq!(range(&belt, "+51 to maximum Energy Shield"), None);

    session.apply_market(
        MarketEvent::PartialPrices {
            prices: soul_tether_prices(),
            progress: 0.25,
        },
        &[],
    );
    assert!(
        !session.read_again(&mut belt),
        "its modifiers keep their shape"
    );

    assert_eq!(
        range(&belt, "+51 to maximum Energy Shield"),
        Some((40.0, 60.0))
    );
    assert_eq!(
        range(&belt, "16% increased Charm Effect Duration"),
        Some((15.0, 20.0))
    );
}

/// The prices of a league left stay known, to show again if the player comes back to it, but
/// an item copied in another league doesn't read its ranges in them.
#[test]
fn a_unique_copied_in_another_league_doesnt_read_the_prices_of_the_league_left() {
    let belt = include_str!("../item/test-items/en-owner-trade-unique-belt-mutated.txt");
    let mut session = session();
    session.apply_market(MarketEvent::Prices(soul_tether_prices()), &[]);

    session.choose_league(League::new("HC Forbidden Rites"));
    let copied = read(&session, belt);
    assert_eq!(range(&copied, "+51 to maximum Energy Shield"), None);

    session.choose_league(League::new("Forbidden Rites"));
    let copied = read(&session, belt);
    assert_eq!(
        range(&copied, "+51 to maximum Energy Shield"),
        Some((40.0, 60.0)),
        "its league again"
    );
}

#[test]
fn a_french_unique_copied_from_the_in_game_trade_gets_its_rolls_once_the_names_arrive() {
    use crate::item_names::{ItemNames, Names, UniqueName, UniqueNames};

    let mut session = session();
    session.apply_market(MarketEvent::Prices(soul_tether_prices()), &[]);
    let mut belt = read(
        &session,
        include_str!("../item/test-items/fr-trade-unique-belt-mutated.txt"),
    );
    // Its English name isn't known yet.
    assert_eq!(range(&belt, "+40 de Bouclier"), None);

    let names = || Names {
        exchange: std::collections::HashMap::new(),
        base_types: Vec::new(),
        stats: Vec::new(),
    };
    let unique = |name: &str, base_type: &str| UniqueName {
        name: name.to_owned(),
        base_type: base_type.to_owned(),
    };
    session.apply_item_names(ItemNames::new(
        SystemTime::UNIX_EPOCH,
        names(),
        names(),
        vec![UniqueNames {
            english: unique("Soul Tether", "Long Belt"),
            french: unique("Lanière animique", "Ceinture longue"),
        }],
    ));

    assert!(
        !session.read_again(&mut belt),
        "its modifiers keep their shape"
    );
    assert_eq!(range(&belt, "+40 de Bouclier"), Some((40.0, 60.0)));
    assert_eq!(range(&belt, "+20 d'Intelligence"), None);
}

#[test]
fn a_magic_hybrid_joined_once_the_names_arrive_reshapes_the_modifiers() {
    const MACE: &str = "Item Class: Two Hand Maces\nRarity: Magic\n\
        Crackling Temple Maul of the Brute\n--------\nItem Level: 32\n--------\n\
        30% increased Physical Damage\n+60 to Accuracy Rating\n+8 to Strength";
    let mut session = session();
    let mut mace = read(&session, MACE);
    assert_eq!(shape(&mace), [1, 1, 1], "its base isn't known yet");

    // The filters the player changed on its lines no longer fall on the same lines.
    session.apply_item_names(item_names());
    assert!(session.read_again(&mut mace));

    assert_eq!(shape(&mace), [2, 1]);
    let hybrid = &parsed(&mace).modifiers()[0];
    assert_eq!(hybrid.kind, ModifierKind::Explicit(Some(Affix::Prefix)));
    assert_eq!(hybrid.tier, Some(6));

    // Names that don't know its base: read again from its copy, its lines apart again.
    let unknown = || crate::item_names::Names {
        exchange: std::collections::HashMap::new(),
        base_types: Vec::new(),
        stats: Vec::new(),
    };
    session.apply_item_names(ItemNames::new(
        SystemTime::UNIX_EPOCH,
        unknown(),
        unknown(),
        Vec::new(),
    ));
    assert!(session.read_again(&mut mace));
    assert_eq!(shape(&mace), [1, 1, 1]);
}

#[test]
fn a_magic_item_copied_from_the_in_game_trade_gets_its_tiers_once_the_names_tell_its_base() {
    const MACE: &str = "Item Class: Two Hand Maces\nRarity: Magic\n\
        Crackling Temple Maul of the Brute\n--------\nItem Level: 32\n--------\n\
        Adds 1 to 50 Lightning Damage\n+8 to Strength";
    let mut session = session();
    let strength = |item: &ReadItem| {
        let modifier = &parsed(item).modifiers()[1];
        (modifier.kind, modifier.tier.is_some())
    };

    let mut mace = read(&session, MACE);
    assert_eq!(
        strength(&mace),
        (ModifierKind::Explicit(None), false),
        "the names aren't known yet"
    );
    session.apply_item_names(item_names());
    assert!(!session.read_again(&mut mace));
    assert_eq!(
        strength(&mace),
        (ModifierKind::Explicit(Some(Affix::Suffix)), true)
    );
    // Its added lightning damage was copied before a patch changed its ranges: no tier.
    let damage = parsed(&mace).modifiers()[0].kind;
    assert_eq!(damage, ModifierKind::Explicit(None));
}

/// The trade site asks for an account on its currency exchange, and a currency is bought at once at
/// that of the game: no link.
#[test]
fn a_currency_copied_in_french_is_searched_among_the_items_by_its_english_name() {
    let mut session = session();
    session.apply_item_names(item_names());
    let mut league = prices("Forbidden Rites", now());
    league.currencies = price_list(&[("transmute", 40.0)]).currencies;
    session.apply_market(MarketEvent::Prices(league), &[]);
    let stack = read(
        &session,
        include_str!("../item/test-items/fr-currency-stack.txt"),
    );
    let trade = session.trade(parsed(&stack));

    let search = trade
        .search(SearchFilters::default(), Sellers::InstantBuyout)
        .expect("a search");

    assert_eq!(search.language, Language::English);
    assert_eq!(search.league, League::new("Forbidden Rites"));
    assert_eq!(
        search.query,
        Query::Currency(CurrencyQuery {
            name: "Orb of Transmutation".to_owned(),
            // Half its price, 40 Exalted Orbs, less than a Chaos Orb of 75.
            floor: Some(OffersFloor {
                orb: Orb::Exalted,
                amount: 20.0,
            }),
        })
    );
    assert_eq!(trade.search_kind(), Some(SearchKind::Currency));
    assert_eq!(trade.exchange_id(), Some("transmute"));
    assert!(!trade.is_tradable());
    assert_eq!(
        trade.url(SearchFilters::default(), Sellers::default()),
        None
    );
}

#[test]
fn the_exalted_orb_has_no_search() {
    let mut session = session();
    let mut league = prices("Forbidden Rites", now());
    league.currencies = price_list(&[("exalted", 1.0)]).currencies;
    league.currencies[0].name = "Exalted Orb".to_owned();
    session.apply_market(MarketEvent::Prices(league), &[]);
    let orb = read(
        &session,
        "Item Class: Stackable Currency\nRarity: Currency\nExalted Orb",
    );
    let trade = session.trade(parsed(&orb));

    assert_eq!(
        trade.search(SearchFilters::default(), Sellers::default()),
        None
    );
    assert_eq!(trade.search_kind(), None);
    assert_eq!(trade.exchange_id(), Some("exalted"));
    assert!(!trade.must_identify());
}

/// The first launch, in French: the Exalted Orb is known before the names of the trade site.
#[test]
fn the_exalted_orb_copied_in_french_has_no_search_before_the_names() {
    let mut session = session();
    session.apply_market(MarketEvent::Prices(prices("Forbidden Rites", now())), &[]);
    let orb = read(
        &session,
        "Classe d'objet: Objets monétaires empilables\nRareté: Objet monétaire\nOrbe exalté",
    );

    let trade = session.trade(parsed(&orb));
    assert_eq!(trade.search_kind(), None);
    assert_eq!(trade.exchange_id(), Some("exalted"));
}

/// Before its price is known, the cheapest offers would be bait.
#[test]
fn a_currency_is_searched_once_its_price_is_known_or_the_prices_have_none() {
    let league = |currencies: &[(&str, f64)]| PriceList {
        currencies: price_list(currencies).currencies,
        ..prices("Forbidden Rites", now())
    };
    let partial = |currencies: &[(&str, f64)]| MarketEvent::PartialPrices {
        prices: league(currencies),
        progress: 0.5,
    };
    let mut session = session();
    let orb = read(
        &session,
        "Item Class: Stackable Currency\nRarity: Currency\nDivine Orb",
    );
    // Whether it is searched, and then whether from a floor.
    let searched = |session: &Session| {
        let trade = session.trade(parsed(&orb));
        let search = trade.search(SearchFilters::default(), Sellers::default());
        assert_eq!(
            trade.search_kind(),
            search.as_ref().map(|search| search.query.kind())
        );
        search.map(|search| match search.query {
            Query::Currency(query) => query.floor.is_some(),
            query @ Query::Items(_) => panic!("a search of a currency: {query:?}"),
        })
    };

    assert_eq!(searched(&session), None, "no price yet");
    session.apply_market(partial(&[("chaos", 75.0)]), &[]);
    assert_eq!(searched(&session), None, "its price isn't downloaded yet");
    session.apply_market(partial(&[("chaos", 75.0), ("divine", 750.0)]), &[]);
    assert_eq!(searched(&session), Some(true));
    session.apply_market(MarketEvent::Prices(league(&[("chaos", 75.0)])), &[]);
    assert_eq!(searched(&session), Some(false), "the prices have none");
}

#[test]
fn the_offers_are_searched_in_the_league_shown_once_the_item_is_identified() {
    const UNIQUE: &str = "Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring";
    const UNIDENTIFIED: &str =
        "Item Class: Rings\nRarity: Unique\nGold Ring\n--------\nUnidentified";
    let unknown_league = Session::new(None);
    let unique = read(&unknown_league, UNIQUE);
    let trade = unknown_league.trade(parsed(&unique));
    assert_eq!(
        trade.search(SearchFilters::default(), Sellers::default()),
        None,
        "the league isn't known yet"
    );
    assert_eq!(trade.search_kind(), None);
    assert!(!trade.is_tradable());
    assert_eq!(
        trade.url(SearchFilters::default(), Sellers::default()),
        None
    );

    let session = session();
    let unique = read(&session, UNIQUE);
    let trade = session.trade(parsed(&unique));
    let search = trade
        .search(SearchFilters::default(), Sellers::default())
        .expect("a search");
    assert_eq!(search.league, League::new("Forbidden Rites"));
    assert_eq!(search.language, Language::English);
    assert_eq!(search.query.sellers(), Sellers::default());
    let in_person = trade.search(SearchFilters::default(), Sellers::InPerson);
    assert_eq!(
        in_person.map(|search| search.query.sellers()),
        Some(Sellers::InPerson)
    );
    assert!(!trade.must_identify());
    assert_eq!(trade.search_kind(), Some(SearchKind::Items));
    assert!(trade.is_tradable());

    let unidentified = read(&session, UNIDENTIFIED);
    let trade = session.trade(parsed(&unidentified));
    assert_eq!(
        trade.search(SearchFilters::default(), Sellers::default()),
        None
    );
    assert!(trade.must_identify());
    assert_eq!(trade.search_kind(), None);
    // Its link searches its base type.
    assert!(trade.is_tradable());
    assert!(
        trade
            .url(SearchFilters::default(), Sellers::default())
            .is_some()
    );
}
