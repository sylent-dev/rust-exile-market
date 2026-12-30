use std::time::{Instant, SystemTime};

use super::*;
use crate::filters::{Filter, FilterKey, Half, Property};
use crate::language::Language;
use crate::offers_state::ItemOffers;
use crate::offers_state::fixtures::{after, answer, currency_search, item_search};
use crate::search_gate::SearchGate;
use crate::trade::search::{Failure, Order, Outcome, Rest, Search};

fn ring(name: &str) -> CopiedItem {
    CopiedItem::from_text(&format!(
        "Item Class: Rings\nRarity: Rare\n{name}\nRuby Ring"
    ))
    .expect("an item")
}

/// An item the parser can't read.
fn unreadable() -> CopiedItem {
    CopiedItem::from_text("Item Class: Rings\nWoe Loop").expect("an item")
}

fn filter(checked: bool, minimum: &str) -> Filter {
    Filter {
        checked,
        minimum: minimum.to_owned(),
        maximum: String::new(),
        bounds: None,
    }
}

/// The item level searched: its minimum, or `None` when the player didn't set it.
fn item_level(filters: &Filters) -> Option<String> {
    let unset = || filter(false, "unset");
    let level = filters.get(FilterKey::Property(Property::ItemLevel), unset);
    (level.minimum != "unset").then_some(level.minimum)
}

fn set_item_level(filters: &mut Filters, minimum: &str) {
    filters.set(
        FilterKey::Property(Property::ItemLevel),
        filter(true, minimum),
    );
}

/// How many offers were found, when some are shown.
fn total(offers: &OffersState) -> Option<u64> {
    match offers {
        OffersState::Found(items) => Some(items.total),
        _ => None,
    }
}

/// The offers of a search, `total` of them found, none shown.
fn found(total: u64) -> Outcome {
    Outcome::Found {
        offers: Vec::new(),
        total,
        rest: Rest::new(Language::English, "Q1", &[]),
    }
}

/// The items copied, and the gate of their searches.
#[derive(Default)]
struct Player {
    history: ItemHistory,
    gate: SearchGate,
}

impl Player {
    fn copy(&mut self, item: &CopiedItem) {
        let session = Session::new(None);
        let read = self.history.show(item, SystemTime::now(), &session);
        assert_eq!(read, Ok(()));
    }

    /// Copies an item that can't be read.
    fn copy_unreadable(&mut self) {
        let session = Session::new(None);
        let read = self
            .history
            .show(&unreadable(), SystemTime::now(), &session);
        assert_eq!(read, Err(ParseError::MissingRarity));
    }

    /// The names of the items kept, the last one copied first.
    fn names(&mut self) -> Vec<String> {
        let items = self.history.items_mut();
        items.map(|item| item.item().title().to_owned()).collect()
    }

    /// The item shown.
    fn shown(&mut self) -> &mut HistoryItem {
        self.history
            .shown_in_mut(Window::OverTheGame)
            .expect("an item copied")
    }

    /// Asks `search` at `now` for the item shown.
    fn search(&mut self, search: Search, now: Instant) {
        let shown = self
            .history
            .shown_in_mut(Window::OverTheGame)
            .expect("an item copied");
        let order = self.gate.search(&mut shown.offers, search, now);
        assert!(order.is_some(), "allowed");
    }

    /// Asks the next offers of the item shown.
    fn more(&mut self) -> Option<Order> {
        let shown = self.history.shown_in_mut(Window::OverTheGame)?;
        self.gate.more(&mut shown.offers)
    }

    /// The answer of the last order comes at `now`.
    fn answered(&mut self, outcome: Outcome, now: Instant) {
        let offers = self.history.offers_mut();
        self.gate
            .apply(answer(outcome, after(now, 0)), SystemTime::now(), offers);
    }

    /// The item shown is searched, `total` offers found.
    fn searched(&mut self, total: u64, now: Instant) {
        self.search(currency_search(), now);
        self.answered(found(total), now);
    }
}

#[test]
fn an_item_copied_again_after_another_comes_back_as_the_player_left_it() {
    let now = Instant::now();
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    set_item_level(&mut player.shown().filters, "80");
    player.searched(3, now);

    player.copy(&ring("Doom Loop"));
    assert_eq!(item_level(&player.shown().filters), None, "its own filters");
    assert_eq!(player.shown().offers, OffersState::Idle, "no offers yet");
    set_item_level(&mut player.shown().filters, "75");

    player.copy(&ring("Woe Loop"));
    assert_eq!(item_level(&player.shown().filters).as_deref(), Some("80"));
    assert_eq!(total(&player.shown().offers), Some(3));
    assert_eq!(
        player
            .history
            .shown_in(Window::OverTheGame)
            .map(HistoryItem::copied),
        Some(&ring("Woe Loop"))
    );

    player.copy(&ring("Doom Loop"));
    assert_eq!(item_level(&player.shown().filters).as_deref(), Some("75"));
}

#[test]
fn the_item_shown_copied_again_keeps_its_filters_and_offers() {
    let now = Instant::now();
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    set_item_level(&mut player.shown().filters, "80");
    player.searched(3, now);

    player.copy(&ring("Woe Loop"));

    assert_eq!(item_level(&player.shown().filters).as_deref(), Some("80"));
    assert_eq!(total(&player.shown().offers), Some(3));
}

#[test]
fn the_last_fifty_items_copied_are_remembered() {
    let mut player = Player::default();
    // One item more, the first one the oldest.
    for index in 0..=REMEMBERED {
        player.copy(&ring(&format!("Ring {index}")));
        set_item_level(&mut player.shown().filters, &index.to_string());
    }

    // The oldest item remembered, then the one copied before it.
    player.copy(&ring("Ring 1"));
    assert_eq!(item_level(&player.shown().filters).as_deref(), Some("1"));
    player.copy(&ring("Ring 0"));
    assert_eq!(item_level(&player.shown().filters), None, "forgotten");
}

#[test]
fn an_item_that_cant_be_read_is_told_until_the_next_copy_and_never_kept() {
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    player.copy(&ring("Doom Loop"));
    set_item_level(&mut player.shown().filters, "80");

    player.copy_unreadable();
    player.copy_unreadable();
    assert_eq!(player.history.unreadable(), Some(&unreadable()));
    assert!(
        player.history.shown_in(Window::OverTheGame).is_none(),
        "no other item in its place"
    );
    assert_eq!(player.names(), ["Doom Loop", "Woe Loop"]);

    player.copy(&ring("Doom Loop"));
    assert_eq!(player.history.unreadable(), None);
    assert_eq!(item_level(&player.shown().filters).as_deref(), Some("80"));
    assert_eq!(player.names(), ["Doom Loop", "Woe Loop"]);
}

#[test]
fn an_item_copied_again_goes_back_to_the_first_place() {
    let mut player = Player::default();
    for index in 0..REMEMBERED {
        player.copy(&ring(&format!("Ring {index}")));
        set_item_level(&mut player.shown().filters, &index.to_string());
    }

    // The oldest copied again, then one more item: the next oldest is forgotten.
    player.copy(&ring("Ring 0"));
    player.copy(&ring(&format!("Ring {REMEMBERED}")));

    player.copy(&ring("Ring 0"));
    assert_eq!(item_level(&player.shown().filters).as_deref(), Some("0"));
    player.copy(&ring("Ring 1"));
    assert_eq!(item_level(&player.shown().filters), None, "forgotten");
}

/// Types `minimum` in the field of the item level of the item shown, from 1 to 100, in the main
/// window.
fn type_item_level(player: &mut Player, minimum: &str) {
    let key = FilterKey::Property(Property::ItemLevel);
    player.shown().filters.set(
        key,
        Filter {
            bounds: Some(crate::item::Range {
                min: 1.0,
                max: 100.0,
            }),
            ..filter(true, minimum)
        },
    );
    player
        .shown()
        .filters
        .edit(Window::Main, key, Half::Minimum);
}

#[test]
fn a_number_being_typed_is_settled_when_the_item_is_left() {
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    type_item_level(&mut player, "120");

    player.copy(&ring("Doom Loop"));
    player.copy(&ring("Woe Loop"));

    assert_eq!(item_level(&player.shown().filters).as_deref(), Some("100"));
}

/// The names of the items kept and the one open in the main window.
fn open_among(player: &mut Player) -> (Vec<String>, Option<String>) {
    let open = player.history.shown_in(Window::Main);
    let open = open.map(|item| item.item().title().to_owned());
    (player.names(), open)
}

#[test]
fn an_older_item_opened_keeps_its_place_until_a_copy() {
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    player.copy(&ring("Doom Loop"));
    let names = || vec!["Doom Loop".to_owned(), "Woe Loop".to_owned()];
    let open = |name: &str| (names(), Some(name.to_owned()));
    assert_eq!(open_among(&mut player), open("Doom Loop"));

    player.history.toggle(1);
    assert_eq!(open_among(&mut player), open("Woe Loop"));
    assert_eq!(player.shown().item().title(), "Doom Loop", "over the game");
    player.history.toggle(1);
    assert_eq!(open_among(&mut player), (names(), None));

    // The last one, copied again while another one is open.
    player.history.toggle(1);
    player.copy(&ring("Doom Loop"));
    assert_eq!(open_among(&mut player), open("Doom Loop"));

    player.copy_unreadable();
    assert_eq!(open_among(&mut player), (names(), None));
    player.history.toggle(1);
    assert_eq!(
        open_among(&mut player),
        open("Woe Loop"),
        "under the message"
    );
}

#[test]
fn a_number_being_typed_is_settled_when_another_item_is_opened() {
    let mut player = Player::default();
    player.copy(&ring("Doom Loop"));
    player.copy(&ring("Woe Loop"));
    type_item_level(&mut player, "120");

    player.history.toggle(1);

    assert_eq!(item_level(&player.shown().filters).as_deref(), Some("100"));
}

#[test]
fn a_failed_search_is_as_never_asked_once_its_item_is_opened_again() {
    let now = Instant::now();
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    player.search(currency_search(), now);
    player.answered(Outcome::Failed(Failure::Unreachable), now);

    player.history.toggle(0);
    player.history.toggle(0);

    assert_eq!(player.shown().offers, OffersState::Idle);
}

#[test]
fn a_list_of_offers_that_comes_back_loads_the_rest_of_its_own_search() {
    let now = Instant::now();
    let mut player = Player::default();
    let left = |search_id, offers: &[&str]| Rest::new(Language::English, search_id, offers);
    let outcome = |total, rest| Outcome::Found {
        offers: Vec::new(),
        total,
        rest,
    };
    player.copy(&ring("Woe Loop"));
    player.search(item_search(), now);
    player.answered(outcome(11, left("Q1", &["k"])), now);
    player.copy(&ring("Doom Loop"));
    player.search(item_search(), now);
    player.answered(outcome(12, left("Q2", &["x"])), now);

    player.copy(&ring("Woe Loop"));

    assert_eq!(total(&player.shown().offers), Some(11));
    assert_eq!(player.more(), Some(Order::More(left("Q1", &["k"]))));
    // Left before they came, its next offers still come to it.
    player.copy(&ring("Doom Loop"));
    let more = Outcome::More {
        offers: Vec::new(),
        rest: left("Q1", &[]),
    };
    player.answered(more, now);
    player.copy(&ring("Woe Loop"));
    assert!(matches!(
        &player.shown().offers,
        OffersState::Found(ItemOffers { total: 11, rest, .. }) if rest.is_empty()
    ));
}

#[test]
fn a_search_left_before_its_answer_comes_back_with_its_offers() {
    let now = Instant::now();
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    player.search(currency_search(), now);

    player.copy(&ring("Doom Loop"));
    player.answered(found(3), now);
    assert_eq!(player.shown().offers, OffersState::Idle, "not its answer");
    player.copy(&ring("Woe Loop"));

    assert_eq!(total(&player.shown().offers), Some(3));
}

#[test]
fn a_search_left_before_it_failed_comes_back_as_never_asked() {
    let now = Instant::now();
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    player.search(currency_search(), now);

    player.copy(&ring("Doom Loop"));
    player.answered(Outcome::Failed(Failure::Unreachable), now);
    player.copy(&ring("Woe Loop"));

    assert_eq!(player.shown().offers, OffersState::Idle);
}

/// They come back as if they had stayed: an answer awaited comes to its item meanwhile, and a number
/// being typed is settled.
#[test]
fn the_items_cleared_come_back_with_what_came_since() {
    let now = Instant::now();
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    player.search(currency_search(), now);
    player.copy(&ring("Doom Loop"));
    type_item_level(&mut player, "120");

    player.history.clear();
    assert_eq!(
        (player.history.len(), player.history.cleared()),
        (0, Some(2))
    );
    for window in [Window::Main, Window::OverTheGame] {
        assert!(player.history.shown_in(window).is_none());
    }
    player.answered(found(3), now);
    player.history.undo_clear();

    assert_eq!((player.history.len(), player.history.cleared()), (2, None));
    assert_eq!(item_level(&player.shown().filters).as_deref(), Some("100"));
    let left = player.history.item_at(1).expect("the first ring");
    assert_eq!(total(&left.offers), Some(3));
}

#[test]
fn the_next_copy_forgets_the_items_cleared() {
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    set_item_level(&mut player.shown().filters, "80");
    player.copy(&ring("Doom Loop"));

    player.history.clear();
    player.copy(&ring("Woe Loop"));
    player.history.undo_clear();

    assert_eq!(player.names(), ["Woe Loop"]);
    assert_eq!(item_level(&player.shown().filters), None);
}

/// A copy that can't be read isn't kept: it doesn't take the place of the items cleared.
#[test]
fn a_copy_that_cant_be_read_leaves_the_items_cleared_to_undo() {
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    player.copy(&ring("Doom Loop"));

    player.history.clear();
    player.copy_unreadable();
    assert_eq!(player.history.cleared(), Some(2));
    assert!(player.history.unreadable().is_some());
    assert_eq!(player.history.len(), 0, "still cleared");

    // Under its message, folded, as after any copy that can't be read.
    player.history.undo_clear();
    let names = vec!["Doom Loop".to_owned(), "Woe Loop".to_owned()];
    assert_eq!(open_among(&mut player), (names, None));
    assert!(player.history.unreadable().is_some());

    player.history.clear();
    player.copy_unreadable();
    player.copy(&ring("Woe Loop"));
    assert_eq!(player.names(), ["Woe Loop"]);
    assert_eq!(player.history.cleared(), None, "forgotten for good");
}

/// The items cleared follow the league shown too, so that an Undo never brings back the offers of
/// another one.
#[test]
fn another_league_reaches_the_items_cleared() {
    let now = Instant::now();
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    player.search(currency_search(), now);
    player.answered(found(3), now);

    player.history.clear();
    player.history.change_league();
    player.history.undo_clear();

    assert_eq!(player.shown().offers, OffersState::Idle);
}

/// Before any item read, there is nothing to undo.
#[test]
fn the_message_of_a_copy_that_cant_be_read_goes_with_the_items_cleared() {
    let mut player = Player::default();
    player.copy(&ring("Woe Loop"));
    player.copy_unreadable();

    player.history.clear();
    assert_eq!(player.history.last_copy(), None);
    player.history.undo_clear();

    assert_eq!(open_among(&mut player), (vec!["Woe Loop".to_owned()], None));
    assert_eq!(player.history.unreadable(), None);
}
