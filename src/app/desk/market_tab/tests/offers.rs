//! The offers of the currencies of the market: their search, and the answers that reach them.

use std::time::Instant;

use super::*;
use crate::app::desk::fixtures::found_at;
use crate::item::CopiedItem;
use crate::offers_state::fixtures::answer;
use crate::trade::offers::fixtures::every_currency_offer;
use crate::trade::query::Query;
use crate::trade::search::{Failure, Order, Outcome, Rest, SearchEvent};

/// The middle of the search block, at the right end of the title row of the offers.
const SEARCH_BLOCK: f32 = 396.0;

impl Tab {
    /// Clicks the search block of the currency unfolded; what it asks of the application.
    fn search_offers(&mut self, desk: &mut Desk) -> Option<DeskRequest> {
        let row = self.place(desk, "OFFERS");
        self.request = None;
        self.click_at(desk, pos2(SEARCH_BLOCK, FIELD + row));
        self.request.take()
    }
}

/// The trade site answers `outcome`, the next search allowed at once.
fn site_answers(desk: &mut Desk, outcome: Outcome) {
    let answered = SearchEvent::Answered(answer(outcome, Instant::now()));
    desk.apply_search_event(answered, SystemTime::now());
}

/// The trade site answers `outcome`, and lets the next search leave in ten seconds.
fn site_answers_and_waits(desk: &mut Desk, outcome: Outcome) {
    let next_search = Instant::now() + Duration::from_secs(10);
    let answered = SearchEvent::Answered(answer(outcome, next_search));
    desk.apply_search_event(answered, SystemTime::now());
}

/// Offers of a currency, more of them left to fetch.
fn offers_found() -> Outcome {
    Outcome::Found {
        offers: every_currency_offer(),
        total: 1234,
        rest: Rest::new(Language::English, "Q1", &["k"]),
    }
}

/// The offers of the currency `id`.
fn offers<'a>(desk: &'a Desk, id: &str) -> &'a OffersState {
    let currency = exchange_currencies::currency(id).expect("a currency");
    desk.market_tab.offers.of(currency)
}

#[test]
fn a_click_searches_the_offers_of_the_open_currency_as_when_it_is_copied() {
    let copied = "Item Class: Stackable Currency\nRarity: Currency\nDivine Orb";
    let mut other = player();
    other.copies(&CopiedItem::from_text(copied).unwrap(), SystemTime::now());
    let search = other.clicked_search().expect("a search");
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(1500.0);
    let _ = tab.click(desk, "Divine Orb");
    assert_eq!(tab.request, None);

    assert_eq!(
        tab.search_offers(desk),
        Some(DeskRequest::Search(Order::Search(search)))
    );
    assert!(matches!(offers(desk, "divine"), OffersState::Searching(_)));

    // They come under its days, over the next currency, and the chevron asks for the next ones.
    site_answers(desk, offers_found());
    let texts = tab.texts(desk);
    let at = |text: &str| texts.iter().position(|other| other == text);
    assert!(at("EXCHANGED") < at("PER UNIT") && at("PER UNIT") < at("Chaos Orb"));
    let under_the_offers = tab.place(desk, "Exalted Orb") - 1.5 * MARKET_ROW_HEIGHT;
    let chevron = under_the_offers - MARKET_ROW_HEIGHT - list::GAP;
    tab.click_at(desk, pos2(200.0, FIELD + chevron));
    let rest = Rest::new(Language::English, "Q1", &["k"]);
    assert_eq!(tab.request, Some(DeskRequest::Search(Order::More(rest))));
}

/// Nor to an item copied, the same currency even.
#[test]
fn an_answer_reaches_the_currency_that_asked_even_left_since() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(900.0);
    let _ = tab.click(desk, "Divine Orb");
    let _ = tab.search_offers(desk);

    let _ = tab.click(desk, "Chaos Orb");
    let copied = "Item Class: Stackable Currency\nRarity: Currency\nDivine Orb";
    player.copies(&CopiedItem::from_text(copied).unwrap(), SystemTime::now());
    let desk = &mut player.desk;
    // One answer is awaited at a time.
    assert_eq!(tab.search_offers(desk), None);
    site_answers(desk, found_at(&[2.0]));

    assert!(matches!(offers(desk, "divine"), OffersState::Found(_)));
    assert_eq!(offers(desk, "chaos"), &OffersState::Idle);
    assert_eq!(player.offers(), &OffersState::Idle);

    // The other way: the answer to the item copied isn't for the currency of the market.
    let order = player.click(Instant::now());
    assert!(order.is_some());
    let before = offers(&player.desk, "divine").clone();
    site_answers(&mut player.desk, found_at(&[3.0, 4.0]));
    assert!(matches!(player.offers(), OffersState::Found(_)));
    assert_eq!(offers(&player.desk, "divine"), &before);
}

#[test]
fn the_offers_of_a_currency_are_kept_until_another_league() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(900.0);
    let _ = tab.click(desk, "Divine Orb");
    let _ = tab.search_offers(desk);
    site_answers(desk, found_at(&[2.0]));
    let found = offers(desk, "divine").clone();

    // Folded, then found by the search.
    let _ = tab.click(desk, "Divine Orb");
    tab.type_text(desk, "divine");
    let _ = tab.click(desk, "Divine Orb");
    assert_eq!(offers(desk, "divine"), &found);
    assert!(tab.texts(desk).contains(&"PRICE".to_owned()));

    // An answer awaited then belongs to nobody any more.
    let _ = tab.search_offers(desk);
    assert!(desk.gate.is_busy());
    desk.choose_league(crate::league::League::new("Hardcore"));
    assert_eq!(offers(desk, "divine"), &OffersState::Idle);
    site_answers(desk, found_at(&[2.0]));
    assert_eq!(offers(desk, "divine"), &OffersState::Idle);
    assert!(!desk.gate.is_busy());
}

/// As an item that comes back: the failure is of the moment it was told.
#[test]
fn a_search_that_failed_is_forgotten_once_its_currency_is_unfolded_again() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(900.0);
    let _ = tab.click(desk, "Divine Orb");
    let _ = tab.search_offers(desk);
    site_answers(desk, Outcome::Failed(Failure::Unreadable));
    let failed = "The answer of the trade site can't be read.".to_owned();
    assert!(tab.texts(desk).contains(&failed));

    let _ = tab.click(desk, "Divine Orb");
    let _ = tab.click(desk, "Divine Orb");
    assert!(!tab.texts(desk).contains(&failed));

    // The thread of the searches gone, the one that awaited its answer is told.
    let _ = tab.search_offers(desk);
    desk.search_thread_lost(SystemTime::now());
    assert_eq!(
        offers(desk, "divine"),
        &OffersState::Failed(Failure::Unreachable)
    );
}

/// The list ends sooner once the offers are folded.
#[test]
fn the_row_clicked_over_long_offers_stays_under_the_pointer_at_the_end_of_the_list() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(400.0);
    tab.type_text(desk, "omen");
    tab.scroll(desk, 50_000.0);
    let end = names(tab.texts(desk));
    let [.., over, last] = end.as_slice() else {
        panic!("two Omens: {end:?}");
    };
    let _ = tab.click(desk, last);
    tab.scroll(desk, 200.0);
    let _ = tab.search_offers(desk);
    site_answers(desk, found_at(&[1.0; 10]));
    // At the top of the list, the offers filling the rest of it.
    let over_the_top = tab.place(desk, over) - MARKET_ROW_HEIGHT;
    tab.scroll(desk, over_the_top);

    let clicked = tab.click(desk, over);

    assert_eq!(open_name(desk), Some(over.as_str()));
    // A place past the end of the list would hold for one frame.
    for _ in 0..2 {
        assert_close(tab.place(desk, over), clicked);
    }
}

/// The message of a failure goes with its currency folded, never the wait of the trade site.
#[test]
fn a_wait_of_the_trade_site_holds_whatever_is_folded_or_unfolded() {
    for outcome in [found_at(&[2.0]), Outcome::Failed(Failure::Refused)] {
        let mut player = player();
        let desk = &mut player.desk;
        let mut tab = Tab::new(900.0);
        let _ = tab.click(desk, "Divine Orb");
        assert!(tab.search_offers(desk).is_some());
        site_answers_and_waits(desk, outcome);

        assert_eq!(tab.search_offers(desk), None);
        let _ = tab.click(desk, "Divine Orb");
        let _ = tab.click(desk, "Divine Orb");
        assert_eq!(tab.search_offers(desk), None, "unfolded again");
        let _ = tab.click(desk, "Chaos Orb");
        assert_eq!(tab.search_offers(desk), None, "another currency");
    }
}

#[test]
fn a_currency_that_cant_be_searched_has_no_block_of_offers() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(900.0);

    let _ = tab.click(desk, "Exalted Orb");

    let texts = tab.texts(desk);
    assert!(texts.contains(&"EXCHANGED".to_owned()));
    assert!(!texts.contains(&"OFFERS".to_owned()));
}

/// Copied, it is searched as the gem it is; here from half its price, as the others.
#[test]
fn a_lineage_gem_is_searched_as_the_other_currencies() {
    let gem = exchange_currencies::all()
        .find(|currency| currency.category == Some(Category::LineageGems))
        .expect("a lineage gem");
    let mut player = Player::new();
    give(&mut player, &[(&gem.id, 800.0), ("divine", 400.0)]);
    let desk = &mut player.desk;
    let mut tab = Tab::new(900.0);
    let name = gem.name(Language::English);
    tab.type_text(desk, name);
    let _ = tab.click(desk, name);

    let Some(DeskRequest::Search(Order::Search(search))) = tab.search_offers(desk) else {
        panic!("a search of {name}");
    };
    let Query::Currency(query) = search.query else {
        panic!("a currency: {search:?}");
    };
    assert_eq!(query.name, name);
    assert_eq!(query.floor.expect("from half its price").amount, 1.0);
}

/// Without an item copied, whose language they would have.
#[test]
fn the_currencies_of_the_offers_are_named_in_the_language_of_the_interface() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(900.0);
    tab.i18n = Translator::new(Language::French);
    let _ = tab.click(desk, "Orbe du chaos");
    let row = tab.place(desk, "OFFRES");
    tab.click_at(desk, pos2(SEARCH_BLOCK, FIELD + row));

    site_answers(desk, found_at(&[2.0]));

    // On the row of the currency, then on that of the offer.
    let names = tab.texts(desk);
    assert_eq!(names.iter().filter(|text| *text == "Orbe divin").count(), 2);
}
