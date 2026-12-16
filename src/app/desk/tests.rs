use std::time::Duration;

use super::fixtures::{league, prices_of};
use super::*;
use crate::filters::{Filter, FilterKey, StatKey};
use crate::item::Item;
use crate::language::Language;
use crate::league::League;
use crate::offers_state::OffersState;
use crate::offers_state::fixtures::answer;
use crate::settings::{PseudoTotals, SettingChange};
use crate::trade::search::{Failure, NextSearch, Outcome, Rest, Search};

#[test]
fn copied_again_holds_only_for_the_item_shown_copied_by_the_hotkey() {
    let ring = CopiedItem::from_text("Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring")
        .expect("an item");
    let amulet = CopiedItem::from_text("Item Class: Amulets\nRarity: Rare\nDoom Idol\nGold Amulet")
        .expect("an item");

    let hotkey = Some(Instant::now());

    assert!(copied_again(hotkey, Some(&ring), &ring));
    assert!(!copied_again(hotkey, Some(&ring), &amulet));
    assert!(!copied_again(hotkey, None, &ring));
    // Copied with Ctrl+C after another text: read again.
    assert!(!copied_again(None, Some(&ring), &ring));
}

#[test]
fn an_item_that_comes_back_forgets_its_stat_filters_only_when_its_lines_moved() {
    // The hybrid of a magic mace joined by the names arrived since it was left.
    assert!(lines_moved(Some(&[1, 1, 1]), Some(&[2, 1])));
    assert!(!lines_moved(Some(&[2, 1]), Some(&[2, 1])));
    // An item not remembered, or the item shown copied again.
    assert!(!lines_moved(None, Some(&[2, 1])));
}

#[test]
fn the_status_bar_tells_a_long_wait_rather_than_the_age_of_the_last_search() {
    use crate::trade::query::Query;
    use crate::trade::search::{Answer, NextSearch, Outcome};

    let now = Instant::now();
    let clock = SystemTime::UNIX_EPOCH + Duration::from_secs(600);
    let mut desk = Desk::new(None);
    assert_eq!(
        desk.trade_status(SearchKind::Items, now, clock),
        TradeStatus::Idle
    );
    let search = Search {
        language: crate::language::Language::English,
        league: League::new("Standard"),
        query: Query::Exchange("divine".to_owned()),
    };
    let _ = desk.search.offers.search(search, now);
    let answer = |seconds| Answer {
        outcome: Outcome::Exchange {
            offers: Vec::new(),
            total: 0,
        },
        next_search: NextSearch {
            items: now + Duration::from_secs(seconds),
            exchange: now + Duration::from_secs(10),
        },
        unread_limits: crate::trade::UnreadLimits::default(),
    };
    desk.apply_answer(
        answer(240),
        SystemTime::UNIX_EPOCH + Duration::from_secs(480),
    );

    assert_eq!(
        desk.trade_status(SearchKind::Items, now, clock),
        TradeStatus::Waiting(Duration::from_secs(240))
    );
    assert_eq!(
        desk.trade_status(SearchKind::Exchange, now, clock),
        TradeStatus::Searched(Duration::from_secs(120)),
        "the usual 10 s aren't told"
    );
}

/// A rare ring named `name`, with one modifier.
fn rare_ring(name: &str) -> CopiedItem {
    CopiedItem::from_text(&format!(
        "Item Class: Rings\nRarity: Rare\n{name}\nRuby Ring\n--------\nItem Level: 80\n\
         --------\n+30 to maximum Life"
    ))
    .expect("an item")
}

/// A filter of a minimum, `checked` or not.
fn filter(checked: bool, minimum: &str) -> Filter {
    Filter {
        checked,
        minimum: minimum.to_owned(),
        maximum: String::new(),
        bounds: None,
    }
}

#[test]
fn an_item_copied_again_after_another_comes_back_with_its_filters() {
    let first = rare_ring("Woe Loop");
    let second = rare_ring("Doom Band");
    let life = FilterKey::Stat(StatKey {
        modifier: 0,
        line: 0,
    });
    let by_default = || filter(false, "");
    // Copied with Ctrl+C, then with the hotkey, which keeps only the item shown as it is.
    for hotkey in [None, Some(Instant::now())] {
        let copied = |item: &CopiedItem| ClipboardEvent::Copied {
            item: item.clone(),
            hotkey,
        };
        let mut desk = Desk::new(Some(League::new("Standard")));

        desk.show_copied(copied(&first), Instant::now());
        assert!(
            desk.session
                .item()
                .is_some_and(|shown| shown.parsed().is_ok())
        );
        desk.search.filters.set(life, filter(true, "25"));
        desk.show_copied(copied(&second), Instant::now());
        let on_second = desk.search.filters.get(life, by_default);
        let _ = desk.take_scroll_to_top();
        desk.show_copied(copied(&first), Instant::now());

        assert_eq!(on_second, by_default(), "{hotkey:?}");
        assert_eq!(
            desk.search.filters.get(life, by_default),
            filter(true, "25"),
            "{hotkey:?}"
        );
        assert_eq!(desk.copied(), Some(&first));
        assert!(
            desk.take_scroll_to_top(),
            "{hotkey:?}: back to its name and its price"
        );
    }
}

#[test]
fn the_item_shown_copied_again_by_the_hotkey_stays_as_it_is() {
    let ring = rare_ring("Woe Loop");
    let life = FilterKey::Stat(StatKey {
        modifier: 0,
        line: 0,
    });
    let mut desk = Desk::new(Some(League::new("Standard")));
    desk.show_copied(
        ClipboardEvent::Copied {
            item: ring.clone(),
            hotkey: None,
        },
        Instant::now(),
    );
    desk.search.filters.set(life, filter(true, "25"));
    let _ = desk.take_scroll_to_top();

    let again = Instant::now() + Duration::from_secs(5);
    desk.show_copied(
        ClipboardEvent::Copied {
            item: ring,
            hotkey: Some(again),
        },
        again,
    );

    assert_eq!(
        desk.search.filters.get(life, || filter(false, "")),
        filter(true, "25")
    );
    assert!(!desk.take_scroll_to_top(), "it stays where the player is");
    assert_eq!(desk.copied_at, again, "the search block beats again");
}

/// A desk showing Standard, and the price-check hotkey copying items into it with the
/// `settings`.
struct Hotkey {
    desk: Desk,
    settings: Settings,
}

impl Hotkey {
    fn new() -> Self {
        Self {
            desk: Desk::new(Some(league())),
            settings: Settings::default(),
        }
    }

    /// The order sent by itself when the hotkey copies `item` at `at`.
    fn press(&mut self, item: &CopiedItem, at: Instant) -> Option<Order> {
        let copied = ClipboardEvent::Copied {
            item: item.clone(),
            hotkey: Some(at),
        };
        self.desk.apply_clipboard_event(copied, at, &self.settings)
    }

    /// The order sent by itself when `item` is copied with Ctrl+C at `at`.
    fn ctrl_c(&mut self, item: &CopiedItem, at: Instant) -> Option<Order> {
        let copied = ClipboardEvent::Copied {
            item: item.clone(),
            hotkey: None,
        };
        self.desk.apply_clipboard_event(copied, at, &self.settings)
    }

    /// The search a click on the search block of the item shown would send.
    fn clicked_search(&self) -> Option<Search> {
        self.desk
            .shown_search(self.settings.filter_settings(), self.settings.sellers())
    }

    /// The trade site answers the order awaited with `outcome`, the next search allowed at
    /// `next`.
    fn answer(&mut self, outcome: Outcome, next: Instant) {
        let next_search = NextSearch {
            items: next,
            exchange: next,
        };
        self.desk
            .apply_answer(answer(outcome, next_search), SystemTime::now());
    }

    fn offers(&self) -> &OffersState {
        self.desk.search.offers.state()
    }
}

/// The answer to a search of items that found nothing.
fn no_offers() -> Outcome {
    Outcome::Items {
        offers: Vec::new(),
        total: 0,
        rest: Rest::new(Language::English, "Q1", &[]),
    }
}

#[test]
fn the_hotkey_starts_the_first_search_of_an_item_to_estimate() {
    let now = Instant::now();
    let mut hotkey = Hotkey::new();

    let order = hotkey.press(&rare_ring("Woe Loop"), now);

    // The search a click would send, with the filters as they start.
    let clicked = hotkey.clicked_search().expect("an item to search");
    assert!(clicked.query.compares_stats(), "not its base alone");
    assert_eq!(order, Some(Order::Search(clicked)));
    assert_eq!(hotkey.offers(), &OffersState::Searching);
}

#[test]
fn a_copy_with_ctrl_c_never_searches_by_itself() {
    let now = Instant::now();
    let mut hotkey = Hotkey::new();
    let ring = rare_ring("Woe Loop");

    assert_eq!(hotkey.ctrl_c(&ring, now), None);

    assert_eq!(hotkey.offers(), &OffersState::Idle);
    // The same item, by the hotkey.
    assert!(hotkey.press(&ring, now).is_some());
}

#[test]
fn the_hotkey_searches_nothing_while_its_setting_is_off() {
    let now = Instant::now();
    let mut hotkey = Hotkey::new();
    let ring = rare_ring("Woe Loop");
    hotkey.settings.apply(SettingChange::HotkeySearches(false));

    assert_eq!(hotkey.press(&ring, now), None);

    assert_eq!(hotkey.offers(), &OffersState::Idle);
    // Checked again, it applies to the next copy.
    hotkey.settings.apply(SettingChange::HotkeySearches(true));
    assert!(hotkey.press(&ring, now).is_some());
}

#[test]
fn before_the_league_is_known_the_hotkey_searches_nothing() {
    let mut hotkey = Hotkey::new();
    hotkey.desk = Desk::new(None);

    assert_eq!(hotkey.press(&rare_ring("Woe Loop"), Instant::now()), None);
    assert_eq!(hotkey.offers(), &OffersState::Idle);
}

#[test]
fn a_wait_holds_the_search_of_the_hotkey_back_until_the_next_press() {
    let now = Instant::now();
    let after = |seconds| now + Duration::from_secs(seconds);
    let mut hotkey = Hotkey::new();
    let second = rare_ring("Doom Band");
    assert!(hotkey.press(&rare_ring("Woe Loop"), now).is_some());
    // The 10 seconds after a search.
    hotkey.answer(no_offers(), after(10));

    // Copied within the wait: as after a click, the countdown in the block.
    assert_eq!(hotkey.press(&second, after(2)), None);
    assert_eq!(hotkey.offers(), &OffersState::Idle);
    assert_eq!(hotkey.press(&second, after(9)), None);
    // Its block white again, the item copied again is searched.
    let order = hotkey.press(&second, after(10));
    assert_eq!(order, hotkey.clicked_search().map(Order::Search));
    assert_eq!(hotkey.offers(), &OffersState::Searching);
}

#[test]
fn an_answer_awaited_holds_the_search_of_the_hotkey_back() {
    let now = Instant::now();
    let mut hotkey = Hotkey::new();
    assert!(hotkey.press(&rare_ring("Woe Loop"), now).is_some());

    assert_eq!(hotkey.press(&rare_ring("Doom Band"), now), None);

    assert_eq!(hotkey.offers(), &OffersState::Idle);
    // The answer of the item left starts nothing for the item shown.
    hotkey.answer(no_offers(), now);
    assert_eq!(hotkey.offers(), &OffersState::Idle);
}

#[test]
fn an_item_remembered_with_its_offers_shows_them_and_isnt_searched_again() {
    let now = Instant::now();
    let mut hotkey = Hotkey::new();
    let (first, second) = (rare_ring("Woe Loop"), rare_ring("Doom Band"));
    assert!(hotkey.press(&first, now).is_some());
    hotkey.answer(no_offers(), now);
    // No wait left: the next item is searched too.
    assert!(hotkey.press(&second, now).is_some());
    hotkey.answer(no_offers(), now);

    assert_eq!(hotkey.press(&first, now), None);

    assert!(
        matches!(hotkey.offers(), OffersState::Items(_)),
        "{:?}",
        hotkey.offers()
    );
}

#[test]
fn after_a_failure_the_hotkey_leaves_the_search_to_a_click() {
    let now = Instant::now();
    let mut hotkey = Hotkey::new();
    let ring = rare_ring("Woe Loop");
    assert!(hotkey.press(&ring, now).is_some());
    let failed = Outcome::Failed(Failure::Unreachable);
    hotkey.answer(failed, now);

    // The item shown, copied again: its search block no longer beats.
    assert_eq!(hotkey.press(&ring, now), None);

    assert_eq!(hotkey.offers(), &OffersState::Failed(Failure::Unreachable));
    assert!(hotkey.clicked_search().is_some());
}

#[test]
fn an_item_none_of_whose_filters_compares_it_isnt_searched_by_the_hotkey() {
    let mut hotkey = Hotkey::new();
    // Without its total of life, a rare ring of life alone has only its base checked.
    hotkey
        .settings
        .apply(SettingChange::PseudoTotals(PseudoTotals::Hidden));

    assert_eq!(hotkey.press(&rare_ring("Woe Loop"), Instant::now()), None);

    assert_eq!(hotkey.offers(), &OffersState::Idle);
    // A click still searches its base.
    let clicked = hotkey.clicked_search().expect("an item to search");
    assert!(!clicked.query.compares_stats());
}

#[test]
fn an_item_with_a_fixed_name_is_never_searched_by_the_hotkey() {
    let now = Instant::now();
    for text in [
        include_str!("../../item/test-items/en-plain-currency-large-stack.txt"),
        include_str!("../../item/test-items/en-plain-unique-jewel.txt"),
    ] {
        let copied = CopiedItem::from_text(text).expect("an item");
        let item = Item::parse(&copied).expect("an item the parser reads");
        let mut hotkey = Hotkey::new();

        // Before the prices of the league, then with its price.
        assert_eq!(hotkey.press(&copied, now), None, "{text}");
        let prices = MarketEvent::Prices(prices_of(&item, 500));
        let _ = hotkey.desk.apply_market(prices, &[]);
        assert_eq!(hotkey.press(&copied, now), None, "{text}");

        assert_eq!(hotkey.offers(), &OffersState::Idle, "{text}");
        assert!(hotkey.clicked_search().is_some(), "{text}: on a click");
    }
}
