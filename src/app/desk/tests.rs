use std::time::Duration;

use egui::accesskit::Role;
use egui::vec2;

use super::fixtures::{
    DrawnWindow, Player, andvarius, copied, drawn_texts, found_at, league, market_of, no_offers,
    prices_of, rare_ring, vaal_orb,
};
use super::*;
use crate::filters::{Filter, FilterKey, Filters, StatKey};
use crate::i18n::Message;
use crate::item::Item;
use crate::item_names::fixtures::item_names;
use crate::language::Language;
use crate::league::League;
use crate::offers_state::OffersState;
use crate::offers_state::fixtures::{answer, currency_search};
use crate::price::item_price::ItemPrice;
use crate::settings::{CheckedTiers, FilterSettings, FilterStart, PseudoTotals, SettingChange};
use crate::trade::query::{Query, Sellers};
use crate::trade::search::{Failure, Outcome, Rest, WaitCause};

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
fn the_status_bar_tells_a_long_wait_rather_than_the_age_of_the_last_search() {
    let now = Instant::now();
    let clock = SystemTime::UNIX_EPOCH + Duration::from_secs(600);
    let mut desk = Desk::new(None);
    desk.take_in(copied(&rare_ring("Woe Loop")), now, SystemTime::now());
    let mut searched = |seconds, at| {
        let _ = desk.search(Window::OverTheGame, currency_search(), now);
        let outcome = Outcome::Found {
            offers: Vec::new(),
            total: 0,
            rest: Rest::new(Language::English, "Q1", &[]),
        };
        desk.apply_search_event(
            SearchEvent::Answered(answer(outcome, now + Duration::from_secs(seconds))),
            SystemTime::UNIX_EPOCH + Duration::from_secs(at),
        );
        desk.trade_status(now, clock)
    };

    assert_eq!(
        searched(10, 480),
        TradeStatus::Searched(Duration::from_secs(120)),
        "the usual 10 s aren't told"
    );
    assert_eq!(
        searched(240, 480),
        TradeStatus::Waiting(Duration::from_secs(240))
    );
    assert_eq!(Desk::new(None).trade_status(now, clock), TradeStatus::Idle);
}

/// The filters of the item `desk` shows.
fn filters(desk: &mut Desk) -> &mut Filters {
    &mut desk
        .history
        .shown_in_mut(Window::OverTheGame)
        .expect("an item copied")
        .filters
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

        desk.take_in(copied(&first), Instant::now(), SystemTime::now());
        assert!(desk.reported_item().is_some());
        filters(&mut desk).set(life, filter(true, "25"));
        desk.take_in(copied(&second), Instant::now(), SystemTime::now());
        let on_second = filters(&mut desk).get(life, by_default);
        let _ = desk.take_scroll_to_top();
        desk.take_in(copied(&first), Instant::now(), SystemTime::now());

        assert_eq!(on_second, by_default(), "{hotkey:?}");
        assert_eq!(
            filters(&mut desk).get(life, by_default),
            filter(true, "25"),
            "{hotkey:?}"
        );
        assert_eq!(desk.reported_copy(), Some(&first));
        assert!(
            desk.take_scroll_to_top(),
            "{hotkey:?}: back to its name and its price"
        );
    }
}

/// Its message takes the place of the item copied before it, whose blocks come back with the next
/// copy; the bug report joins its text.
#[test]
fn an_item_that_cant_be_read_has_its_message_and_starts_no_search() {
    let broken = CopiedItem::from_text("Item Class: Rings\nWoe Loop").expect("an item");
    let now = Instant::now();
    let mut player = Player::new();
    let _ = player.ctrl_c(&rare_ring("Doom Band"), now);

    assert_eq!(player.press(&broken, now), None);

    assert_eq!(player.desk.reported_copy(), Some(&broken));
    assert!(player.desk.reported_item().is_none());
    assert!(player.clicked_search().is_none());
    assert_eq!(
        drawn_texts(&mut player.desk, Window::OverTheGame),
        [
            "This item couldn't be read.",
            "Copy it again, or copy another item."
        ]
    );
    // Copied again by the hotkey, it stays as it is, as any item.
    let _ = player.desk.take_scroll_to_top();
    let _ = player.press(&broken, now);
    assert!(!player.desk.take_scroll_to_top());

    let _ = player.ctrl_c(&rare_ring("Doom Band"), now);
    let texts = drawn_texts(&mut player.desk, Window::OverTheGame);
    assert!(texts.contains(&"Doom Band".to_owned()), "{texts:?}");
}

#[test]
fn the_item_shown_copied_again_by_the_hotkey_stays_as_it_is() {
    let ring = rare_ring("Woe Loop");
    let life = FilterKey::Stat(StatKey {
        modifier: 0,
        line: 0,
    });
    let mut desk = Desk::new(Some(League::new("Standard")));
    desk.take_in(copied(&ring), Instant::now(), SystemTime::now());
    filters(&mut desk).set(life, filter(true, "25"));
    let _ = desk.take_scroll_to_top();

    let again = Instant::now() + Duration::from_secs(5);
    desk.take_in(
        ClipboardEvent::Copied {
            item: ring,
            hotkey: Some(again),
        },
        again,
        SystemTime::now(),
    );

    assert_eq!(
        filters(&mut desk).get(life, || filter(false, "")),
        filter(true, "25")
    );
    assert!(!desk.take_scroll_to_top(), "it stays where the player is");
    assert_eq!(desk.copied_at, again, "the search block beats again");
}

#[test]
fn the_hotkey_starts_the_first_search_of_an_item_to_estimate() {
    let now = Instant::now();
    let mut player = Player::new();

    let order = player.press(&rare_ring("Woe Loop"), now);

    // The search a click would send, with the filters as they start.
    let clicked = player.clicked_search().expect("an item to search");
    assert!(clicked.query.compares_stats(), "not its base alone");
    assert_eq!(order, Some(Order::Search(clicked)));
    assert!(matches!(player.offers(), OffersState::Searching(_)));
}

#[test]
fn a_copy_with_ctrl_c_never_searches_by_itself() {
    let now = Instant::now();
    let mut player = Player::new();
    let ring = rare_ring("Woe Loop");

    assert_eq!(player.ctrl_c(&ring, now), None);

    assert_eq!(player.offers(), &OffersState::Idle);
    // The same item, by the player.
    assert!(player.press(&ring, now).is_some());
}

#[test]
fn the_hotkey_searches_nothing_while_its_setting_is_off() {
    let now = Instant::now();
    let mut player = Player::new();
    let ring = rare_ring("Woe Loop");
    player.settings.apply(SettingChange::HotkeySearches(false));

    assert_eq!(player.press(&ring, now), None);

    assert_eq!(player.offers(), &OffersState::Idle);
    // Checked again, it applies to the next copy.
    player.settings.apply(SettingChange::HotkeySearches(true));
    assert!(player.press(&ring, now).is_some());
}

#[test]
fn before_the_league_is_known_the_hotkey_searches_nothing() {
    let mut player = Player::new();
    player.desk = Desk::new(None);

    assert_eq!(player.press(&rare_ring("Woe Loop"), Instant::now()), None);
    assert_eq!(player.offers(), &OffersState::Idle);
}

#[test]
fn a_wait_holds_the_search_of_the_hotkey_back_until_the_next_press() {
    let now = Instant::now();
    let after = |seconds| now + Duration::from_secs(seconds);
    let mut player = Player::new();
    let second = rare_ring("Doom Band");
    assert!(player.press(&rare_ring("Woe Loop"), now).is_some());
    // The 10 seconds after a search.
    player.site_answers(no_offers(), after(10));

    // Copied within the wait: as after a click, the countdown in the block.
    assert_eq!(player.press(&second, after(2)), None);
    assert_eq!(player.offers(), &OffersState::Idle);
    assert_eq!(player.press(&second, after(9)), None);
    // Its block white again, the item copied again is searched.
    let order = player.press(&second, after(10));
    assert_eq!(order, player.clicked_search().map(Order::Search));
    assert!(matches!(player.offers(), OffersState::Searching(_)));
}

/// The mock-up section "The wait at the launch (22ag)": a limit of the trade site, 4m left.
#[test]
fn a_limit_kept_from_the_last_launch_holds_the_hotkey_back_until_its_end() {
    let now = Instant::now();
    let four_minutes = Duration::from_mins(4);
    let mut player = Player::launched_during_limit(now + four_minutes);
    let ring = rare_ring("Woe Loop");

    // The first item copied: the countdown in its block, without a click to learn the wait.
    assert_eq!(player.press(&ring, now), None);
    assert_eq!(player.offers(), &OffersState::Idle);
    assert_eq!(player.click(now), None);
    let status = |player: &Player| {
        let clock = SystemTime::now();
        player.desk.trade_status(now, clock)
    };
    assert_eq!(status(&player), TradeStatus::Waiting(four_minutes));

    // The limit over, the hotkey searches as after any wait.
    let order = player.press(&ring, now + four_minutes);
    assert_eq!(order, player.clicked_search().map(Order::Search));
}

/// The mock-up section "The wait at the launch (22ag)": a refusal, 28m left.
#[test]
fn a_refusal_kept_from_the_last_launch_leaves_every_search_to_a_click() {
    let now = Instant::now();
    let later = now + Duration::from_mins(28);
    let mut player = Player::launched_during_refusal(later);
    let ring = rare_ring("Woe Loop");

    assert_eq!(player.press(&ring, now), None);
    assert_eq!(player.click(now), None, "its wait holds a click back too");
    // Its wait over: the hotkey still searches nothing by itself.
    assert_eq!(player.press(&ring, later), None);
    assert_eq!(player.offers(), &OffersState::Idle);

    // A click searches, and the trade site answers: the hotkey searches again.
    assert!(player.click(later).is_some());
    player.site_answers(no_offers(), later);
    assert!(player.press(&rare_ring("Doom Band"), later).is_some());
}

#[test]
fn an_answer_awaited_holds_the_search_of_the_hotkey_back() {
    let now = Instant::now();
    let mut player = Player::new();
    assert!(player.press(&rare_ring("Woe Loop"), now).is_some());

    assert_eq!(player.press(&rare_ring("Doom Band"), now), None);

    assert_eq!(player.offers(), &OffersState::Idle);
    // The answer goes to the item left, and starts nothing for the item shown.
    player.site_answers(no_offers(), now);
    assert_eq!(player.offers(), &OffersState::Idle);
    assert_eq!(player.press(&rare_ring("Woe Loop"), now), None);
    assert!(matches!(player.offers(), OffersState::Found(_)));
}

#[test]
fn an_item_remembered_with_its_offers_shows_them_and_isnt_searched_again() {
    let now = Instant::now();
    let mut player = Player::new();
    let (first, second) = (rare_ring("Woe Loop"), rare_ring("Doom Band"));
    assert!(player.press(&first, now).is_some());
    player.site_answers(no_offers(), now);
    // No wait left: the next item is searched too.
    assert!(player.press(&second, now).is_some());
    player.site_answers(no_offers(), now);

    assert_eq!(player.press(&first, now), None);

    assert!(
        matches!(player.offers(), OffersState::Found(_)),
        "{:?}",
        player.offers()
    );
}

#[test]
fn after_a_failure_the_hotkey_leaves_the_search_to_a_click() {
    let now = Instant::now();
    let mut player = Player::new();
    let ring = rare_ring("Woe Loop");
    assert!(player.press(&ring, now).is_some());
    let failed = Outcome::Failed(Failure::Unreachable);
    player.site_answers(failed, now);

    // The item shown, copied again: its search block no longer beats.
    assert_eq!(player.press(&ring, now), None);

    assert_eq!(player.offers(), &OffersState::Failed(Failure::Unreachable));
    assert!(player.clicked_search().is_some());
}

#[test]
fn an_item_none_of_whose_filters_compares_it_isnt_searched_by_the_hotkey() {
    let mut player = Player::new();
    // Without its total of life, a rare ring of life alone has only its base checked.
    player
        .settings
        .apply(SettingChange::PseudoTotals(PseudoTotals::Hidden));

    assert_eq!(player.press(&rare_ring("Woe Loop"), Instant::now()), None);

    assert_eq!(player.offers(), &OffersState::Idle);
    // A click still searches its base.
    let clicked = player.clicked_search().expect("an item to search");
    assert!(!clicked.query.compares_stats());
}

#[test]
fn the_hotkey_searches_a_rare_that_only_a_line_of_a_tier_checked_compares() {
    let now = Instant::now();
    // A ring of mana regeneration alone, a tier 1: no total adds it up.
    let ring = CopiedItem::from_text(
        "Item Class: Rings\nRarity: Rare\nStorm Spiral\nSapphire Ring\n--------\n\
         Item Level: 77\n--------\n\
         { Suffix Modifier \"of Nirvana\" (Tier: 1) }\n\
         67(60-69)% increased Mana Regeneration Rate",
    )
    .expect("an item");
    // While the setting checks no tier, its price block asks for a stat.
    let mut player = Player::new();
    assert_eq!(player.press(&ring, now), None);

    let mut player = Player::new();
    player
        .settings
        .apply(SettingChange::CheckedTiers(CheckedTiers::Tier1));
    let order = player.press(&ring, now);

    // The search a click would send, with its line of tier 1.
    let clicked = player.clicked_search().expect("an item to search");
    assert!(clicked.query.compares_stats(), "not its base alone");
    assert_eq!(order, Some(Order::Search(clicked)));
    assert!(matches!(player.offers(), OffersState::Searching(_)));
}

#[test]
fn the_hotkey_reads_the_filters_as_the_player_left_them() {
    use crate::trade::pseudo::Pseudo;

    let now = Instant::now();
    let ring = rare_ring("Woe Loop");
    // Shown by Ctrl+C first, which searches nothing, for the player to change a filter.
    let player_shown_the_ring = |settings: &[SettingChange]| {
        let mut player = Player::new();
        for &change in settings {
            player.settings.apply(change);
        }
        assert_eq!(player.ctrl_c(&ring, now), None);
        player
    };

    // Its total of life unchecked, nothing compares the ring: a search of its base alone
    // wouldn't estimate it.
    let mut player = player_shown_the_ring(&[]);
    let total_of_life = FilterKey::Pseudo(Pseudo::Life);
    filters(&mut player.desk).set(total_of_life, filter(false, "30"));
    assert_eq!(player.press(&ring, now), None);
    assert_eq!(player.offers(), &OffersState::Idle);
    let clicked = player.clicked_search().expect("an item to search");
    assert!(!clicked.query.compares_stats());
    // Without its total of life, its line of life checked: it compares the ring.
    let mut player = player_shown_the_ring(&[SettingChange::PseudoTotals(PseudoTotals::Hidden)]);
    let life = FilterKey::Stat(StatKey {
        modifier: 0,
        line: 0,
    });
    filters(&mut player.desk).set(life, filter(true, "25"));
    let order = player.press(&ring, now);
    let clicked = player.clicked_search().expect("an item to search");
    assert!(
        clicked.query.compares_stats(),
        "its line of life compares it"
    );
    assert_eq!(order, Some(Order::Search(clicked)));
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
        let mut player = Player::new();

        // Before the prices of the league, then with its price.
        assert_eq!(player.press(&copied, now), None, "{text}");
        let prices = MarketEvent::Prices(prices_of(&item, 500));
        let _ = player.desk.apply_market(prices, &[]);
        assert_eq!(player.press(&copied, now), None, "{text}");

        assert_eq!(player.offers(), &OffersState::Idle, "{text}");
        assert!(player.clicked_search().is_some(), "{text}: on a click");
    }
}

#[test]
fn a_change_of_readability_of_the_clipboard_never_searches() {
    let now = Instant::now();
    let mut player = Player::new();
    // Shown by Ctrl+C: its first search is asked for, its block beats.
    assert_eq!(player.ctrl_c(&rare_ring("Woe Loop"), now), None);

    for event in [ClipboardEvent::Unreadable, ClipboardEvent::Readable] {
        let order = player
            .desk
            .apply_clipboard_event(event, now, &player.settings);
        assert_eq!(order, None);
    }

    assert_eq!(player.offers(), &OffersState::Idle);
    // The hotkey would search it.
    assert!(player.press(&rare_ring("Woe Loop"), now).is_some());
}

#[test]
fn the_item_shown_copied_again_while_its_search_runs_isnt_searched_twice() {
    let now = Instant::now();
    let mut player = Player::new();
    let ring = rare_ring("Woe Loop");
    assert!(player.press(&ring, now).is_some());

    assert_eq!(player.press(&ring, now), None);

    assert!(matches!(player.offers(), OffersState::Searching(_)));
    // Nor once its offers came.
    player.site_answers(no_offers(), now);
    assert_eq!(player.press(&ring, now), None);
}

#[test]
fn the_hotkey_sends_the_search_a_click_would_with_the_settings_and_the_filters_of_the_player() {
    let now = Instant::now();
    let mut player = Player::new();
    let ring = rare_ring("Woe Loop");
    // Shown by Ctrl+C first, which searches nothing, for the player to set a filter.
    assert_eq!(player.ctrl_c(&ring, now), None);
    player
        .settings
        .apply(SettingChange::Sellers(Sellers::InPerson));
    let start = FilterStart::try_from(70).expect("a share the setting offers");
    player.settings.apply(SettingChange::FilterStart(start));
    let without_the_filter = player.clicked_search().expect("an item to search");
    let life = FilterKey::Stat(StatKey {
        modifier: 0,
        line: 0,
    });
    filters(&mut player.desk).set(life, filter(true, "25"));

    let order = player.press(&ring, now);

    let clicked = player.clicked_search().expect("an item to search");
    assert_eq!(clicked.query.sellers(), Sellers::InPerson);
    assert_ne!(
        clicked, without_the_filter,
        "the filter of the player is searched"
    );
    // The total of life of the ring starts at the share of the setting, its line filtered or not.
    let at_the_default_start = player.desk.shown_search(
        Window::OverTheGame,
        FilterSettings::default(),
        player.settings.sellers(),
    );
    assert_ne!(
        Some(&clicked),
        at_the_default_start.as_ref(),
        "the start of the player is searched"
    );
    assert_eq!(order, Some(Order::Search(clicked)));
}

#[test]
fn after_a_refusal_the_hotkey_leaves_every_search_to_a_click_until_one_succeeds() {
    let now = Instant::now();
    let mut player = Player::new();
    assert!(player.press(&rare_ring("Woe Loop"), now).is_some());
    // The trade site refuses the search, the wait of its refusal already over.
    let refused = Outcome::Limited {
        until: now,
        cause: WaitCause::TooManyRequests,
    };
    player.site_answers(refused, now);

    // Another item, never searched, no wait left: its block beats, and nothing leaves.
    assert_eq!(player.press(&rare_ring("Doom Band"), now), None);
    assert_eq!(player.offers(), &OffersState::Idle);

    // A click searches it, and the trade site answers: the hotkey searches again.
    assert!(player.click(now).is_some());
    player.site_answers(no_offers(), now);
    assert!(player.press(&rare_ring("Grim Coil"), now).is_some());
}

#[test]
fn an_item_left_after_a_failure_isnt_searched_by_the_hotkey_when_it_comes_back() {
    let now = Instant::now();
    let mut player = Player::new();
    let (first, second) = (rare_ring("Woe Loop"), rare_ring("Doom Band"));
    assert!(player.press(&first, now).is_some());
    player.site_answers(Outcome::Failed(Failure::Unreachable), now);
    assert_eq!(player.press(&second, now), None);

    // Its failure forgotten, its search block beats again: for a click, not for the hotkey.
    assert_eq!(player.press(&first, now), None);

    assert_eq!(player.offers(), &OffersState::Idle);
    assert!(player.click(now).is_some());
}

#[test]
fn the_hotkey_searches_a_gem_a_waystone_and_a_normal_item_and_no_rare_jewel() {
    let now = Instant::now();
    // A skill gem and a waystone, compared by their own filters, and a normal item, by its base.
    // A magic item takes the names of the trade site, which this desk doesn't have: the rule it
    // shares with a rare is pinned on the rare ring.
    for text in [
        include_str!("../../item/test-items/en-owner-skill-gem.txt"),
        include_str!("../../item/test-items/en-owner-rare-waystone.txt"),
        include_str!("../../item/test-items/en-normal-helmet.txt"),
    ] {
        let mut player = Player::new();
        let copied = CopiedItem::from_text(text).expect("an item");

        let order = player.press(&copied, now);

        assert!(order.is_some(), "{text}");
        assert_eq!(order, player.clicked_search().map(Order::Search), "{text}");
    }

    // A rare jewel starts with no stat checked: its price block asks for one first.
    let jewel = include_str!("../../item/test-items/en-owner-rare-jewel-time-lost.txt");
    let mut player = Player::new();
    let copied = CopiedItem::from_text(jewel).expect("an item");
    assert_eq!(player.press(&copied, now), None);
    assert!(player.clicked_search().is_some(), "on a click");
}

#[test]
fn a_change_of_league_after_a_failure_still_leaves_the_searches_to_a_click() {
    let now = Instant::now();
    let mut player = Player::new();
    assert!(player.press(&rare_ring("Woe Loop"), now).is_some());
    player.site_answers(Outcome::Failed(Failure::Unreachable), now);

    // The offers of the other league are forgotten, not what the trade site answered last.
    player.desk.choose_league(League::new("Hardcore"));

    assert_eq!(player.press(&rare_ring("Doom Band"), now), None);
    assert_eq!(player.offers(), &OffersState::Idle);
    // A click searches in that league, and the trade site answers: the hotkey searches again.
    assert!(player.click(now).is_some());
    player.site_answers(no_offers(), now);
    assert!(player.press(&rare_ring("Grim Coil"), now).is_some());
}

#[test]
fn a_change_of_league_forgets_the_offers_of_every_item_but_not_their_filters() {
    let now = Instant::now();
    let mut player = Player::new();
    let life = FilterKey::Stat(StatKey {
        modifier: 0,
        line: 0,
    });
    for name in ["Woe Loop", "Doom Band"] {
        let _ = player.ctrl_c(&rare_ring(name), now);
        filters(&mut player.desk).set(life, filter(true, "25"));
        assert!(player.click(now).is_some());
        player.site_answers(no_offers(), now);
    }
    // The answer of a search of the league left belongs to no item any more.
    let _ = player.ctrl_c(&rare_ring("Grim Coil"), now);
    assert!(player.click(now).is_some());

    player.desk.choose_league(League::new("Hardcore"));
    player.site_answers(no_offers(), now);

    for name in ["Grim Coil", "Woe Loop", "Doom Band"] {
        let _ = player.ctrl_c(&rare_ring(name), now);
        assert_eq!(player.offers(), &OffersState::Idle, "{name}");
    }
    assert_eq!(
        filters(&mut player.desk).get(life, || filter(false, "")),
        filter(true, "25")
    );
}

/// What the window says of the offers of the item `text` after a search without account, refused,
/// then without any offer. It is priced as the currency `exchange_id`, or has no price.
fn hints_of(text: &str, exchange_id: Option<&str>) -> [Vec<String>; 3] {
    let none = Outcome::Found {
        offers: Vec::new(),
        total: 0,
        rest: Rest::new(Language::English, "Q1", &[]),
    };
    [
        Outcome::Failed(Failure::AccountNeeded),
        Outcome::Failed(Failure::Refused),
        none,
    ]
    .map(|outcome| {
        let now = Instant::now();
        let mut desk = Desk::new(Some(league()));
        let text = CopiedItem::from_text(text).expect("an item");
        let item = Item::parse(&text).expect("read");
        desk.take_in(copied(&text), now, SystemTime::now());
        let mut prices = prices_of(&item, 40);
        prices.uniques.clear();
        match exchange_id {
            Some(id) => id.clone_into(&mut prices.currencies[0].exchange_id),
            None => prices.currencies.clear(),
        }
        let _ = desk.apply_market(MarketEvent::Prices(prices), &[]);
        assert_eq!(
            desk.session.fixed_price(&item).is_ok(),
            exchange_id.is_some()
        );
        let search = desk
            .shown_search(
                Window::OverTheGame,
                FilterSettings::default(),
                Sellers::default(),
            )
            .expect("a search");
        assert!(matches!(search.query, Query::Items(_)));
        let order = desk.search(Window::OverTheGame, search, now);
        assert!(order.is_some(), "the search is allowed");
        let answered = SearchEvent::Answered(answer(outcome, now));
        desk.apply_search_event(answered, SystemTime::now());
        let texts = drawn_texts(&mut desk, Window::OverTheGame);
        assert_eq!(
            texts.iter().any(|text| text == "Check on trade"),
            exchange_id.is_none(),
            "the pill"
        );
        let title = texts.iter().position(|text| text == "OFFERS");
        texts[title.expect("the offers") + 1..].to_vec()
    })
}

const ACCOUNT: &str = "The trade site asks for an account.";
const SEARCHED: &str = "searched just now";
const REFUSED: &str = "The trade site refused this search.";
const LINK_HINT: &str =
    "Exile Market searches without one. See the offers in your browser, with Check on trade.";

/// The trade site lists a lineage gem among its items, not on its exchange: its offers are searched
/// as those of an item, under the block of a currency, which has neither filter nor link.
#[test]
fn the_offers_of_a_lineage_gem_name_nothing_its_block_lacks() {
    let gem = "Item Class: Support Gems\nRarity: Gem\nGarukhan's Resolve";

    let [account, refused, none] = hints_of(gem, Some("garukhans-resolve"));

    assert_eq!(account, [ACCOUNT, "Exile Market searches without one."]);
    assert_eq!(refused, [REFUSED, "If it happens again, report it."]);
    assert_eq!(none, [SEARCHED, "No offer for this item."]);
}

/// Without a price, a lineage gem has the block of an item, as another support gem and a currency
/// missing from the exchange: a link, and no filter.
#[test]
fn the_offers_of_an_item_without_filter_name_its_link_alone() {
    for item in [
        "Item Class: Support Gems\nRarity: Gem\nGarukhan's Resolve",
        "Item Class: Support Gems\nRarity: Gem\nScattershot",
        "Item Class: Stackable Currency\nRarity: Currency\nUnknown Orb of Nothing",
    ] {
        let [account, refused, none] = hints_of(item, None);

        assert_eq!(account, [ACCOUNT, LINK_HINT], "{item}");
        assert_eq!(
            refused,
            [REFUSED, "If it happens again, report it."],
            "{item}"
        );
        assert_eq!(none, [SEARCHED, "No offer for this item."], "{item}");
    }
}

/// A stat, or the tag of a state alone.
#[test]
fn the_offers_of_an_item_with_a_filter_name_it() {
    for item in [
        rare_ring("Woe Loop").text(),
        "Item Class: Support Gems\nRarity: Gem\nScattershot\n--------\nCorrupted",
    ] {
        let [account, refused, none] = hints_of(item, None);

        assert_eq!(account, [ACCOUNT, LINK_HINT], "{item}");
        assert_eq!(
            refused,
            [
                REFUSED,
                "Uncheck a filter and search again. If it happens again, report it."
            ],
            "{item}"
        );
        assert_eq!(
            none,
            [
                SEARCHED,
                "No offer with these filters.",
                "Uncheck a stat or lower a minimum, then search again."
            ],
            "{item}"
        );
    }
}

/// Ten minutes: prices of that age are those of a copy.
const TEN_MINUTES: Duration = Duration::from_mins(10);
/// Two hours: the price database gave others since.
const TWO_HOURS: Duration = Duration::from_hours(2);

/// What a price says in Exalted Orbs: of one unit of a currency.
fn exalted(price: &ItemPrice) -> f64 {
    match price {
        ItemPrice::Currency { snapshot, .. } => {
            let rates = snapshot.rates();
            snapshot.orbs() * rates.exalted_per(snapshot.orb())
        }
        ItemPrice::Unique(unique) => unique.exalted,
        ItemPrice::Estimated(estimate) => estimate.exalted,
    }
}

impl Player {
    /// The price kept with each item, in Exalted Orbs, the last one copied first.
    fn kept_prices(&mut self) -> Vec<Option<f64>> {
        let items = self.desk.history.items_mut();
        items.map(|item| item.price().map(exalted)).collect()
    }
}

/// The prices known are those of the copy, to the hour: the next ones change nothing.
#[test]
fn an_item_keeps_the_price_of_its_copy_until_it_is_copied_again() {
    let clock = SystemTime::now();
    for item in [vaal_orb(), andvarius()] {
        let mut player = Player::new();
        player.prices(10.0, clock, TEN_MINUTES);
        player.copies(&item, clock);
        player.prices(12.0, clock + TWO_HOURS, TEN_MINUTES);
        assert_eq!(player.kept_prices(), [Some(10.0)]);

        // Left for another item, then copied again: the latest known price.
        player.copies(&rare_ring("Woe Loop"), clock + TWO_HOURS);
        assert_eq!(player.kept_prices(), [None, Some(10.0)]);
        player.copies(&item, clock + TWO_HOURS);
        assert_eq!(player.kept_prices(), [Some(12.0), None]);
    }
}

#[test]
fn the_item_shown_copied_again_by_the_hotkey_or_ctrl_c_takes_the_latest_price() {
    let clock = SystemTime::now();
    let later = clock + TWO_HOURS;
    for hotkey in [None, Some(Instant::now())] {
        let mut player = Player::new();
        player.prices(10.0, clock, TEN_MINUTES);
        player.copies(&vaal_orb(), clock);
        player.prices(12.0, later, TEN_MINUTES);

        let again = ClipboardEvent::Copied {
            item: vaal_orb(),
            hotkey,
        };
        player.desk.take_in(again, Instant::now(), later);

        assert_eq!(player.kept_prices(), [Some(12.0)], "{hotkey:?}");
        let shown = player
            .desk
            .history
            .shown_in(Window::OverTheGame)
            .expect("an item copied");
        assert_eq!(shown.copied_at(), later, "{hotkey:?}");
    }
}

/// The item shown and one left before the prices came.
#[test]
fn an_item_copied_before_the_prices_takes_the_first_ones_known_after_it() {
    let clock = SystemTime::now();
    let mut player = Player::new();
    player.copies(&vaal_orb(), clock);
    player.copies(&andvarius(), clock);
    assert_eq!(player.kept_prices(), [None, None]);

    player.prices(10.0, clock + TEN_MINUTES, Duration::ZERO);
    assert_eq!(player.kept_prices(), [Some(10.0), Some(10.0)]);
    player.prices(12.0, clock + TWO_HOURS, Duration::ZERO);
    assert_eq!(player.kept_prices(), [Some(10.0), Some(10.0)]);
}

/// At a launch, the cache gives the prices of the day before, then the price database those of
/// now. Offline, the price of the cache stays.
#[test]
fn a_price_already_an_hour_old_at_the_copy_gives_way_to_the_next_one() {
    let clock = SystemTime::now();
    let next_price = |age| {
        let mut player = Player::new();
        player.prices(10.0, clock, age);
        player.copies(&vaal_orb(), clock);
        assert_eq!(player.kept_prices(), [Some(10.0)], "shown meanwhile");
        player.copies(&rare_ring("Woe Loop"), clock);

        player.prices(12.0, clock + TEN_MINUTES, Duration::ZERO);
        player.prices(14.0, clock + TWO_HOURS, Duration::ZERO);
        player.kept_prices()
    };

    let hour = Duration::from_hours(1);
    assert_eq!(next_price(hour), [None, Some(10.0)]);
    assert_eq!(
        next_price(hour + Duration::from_secs(1)),
        [None, Some(12.0)]
    );
}

#[test]
fn a_price_read_during_the_download_gives_way_to_the_complete_ones() {
    let clock = SystemTime::now();
    let mut player = Player::new();
    player.copies(&vaal_orb(), clock);
    let partial = |exalted| MarketEvent::PartialPrices {
        prices: market_of(&league(), exalted, clock),
        progress: 0.5,
    };

    let _ = player.desk.apply_market(partial(10.0), &[]);
    assert_eq!(player.kept_prices(), [Some(10.0)]);
    let _ = player.desk.apply_market(partial(11.0), &[]);
    player.prices(12.0, clock, Duration::ZERO);
    player.prices(14.0, clock, Duration::ZERO);

    assert_eq!(player.kept_prices(), [Some(12.0)]);
}

#[test]
fn a_price_known_stays_when_the_next_prices_no_longer_have_the_item() {
    let clock = SystemTime::now();
    let mut player = Player::new();
    player.prices(10.0, clock, TWO_HOURS);
    player.copies(&vaal_orb(), clock);

    let mut prices = market_of(&league(), 12.0, clock);
    prices.currencies.retain(|currency| currency.name != "vaal");
    let _ = player.desk.apply_market(MarketEvent::Prices(prices), &[]);

    assert_eq!(player.kept_prices(), [Some(10.0)]);
}

/// The item open in the main window is priced again; the others keep the price of their copy, that
/// of an hour ago too, and one never priced takes the first one known.
#[test]
fn another_league_prices_the_item_open_again_alone() {
    let clock = SystemTime::now();
    let hardcore = League::new("Hardcore");
    for (open, priced_again) in [
        (0, [Some(50.0), Some(10.0), None]),
        (1, [Some(10.0), Some(50.0), None]),
    ] {
        let mut player = Player::new();
        player.copies(&rare_ring("Woe Loop"), clock);
        player.prices(10.0, clock, TWO_HOURS);
        player.copies(&andvarius(), clock);
        player.copies(&vaal_orb(), clock);
        if open != 0 {
            player.desk.history.toggle(open);
        }

        player.desk.choose_league(hardcore.clone());
        assert_eq!(player.kept_prices()[open], None);
        let prices = market_of(&hardcore, 50.0, clock);
        let _ = player.desk.apply_market(MarketEvent::Prices(prices), &[]);

        assert_eq!(player.kept_prices(), priced_again);
    }
}

#[test]
fn an_estimate_is_kept_until_its_item_is_searched_again() {
    let now = Instant::now();
    let clock = SystemTime::now();
    let mut player = Player::new();
    player.prices(10.0, clock, TEN_MINUTES);
    assert!(player.press(&rare_ring("Woe Loop"), now).is_some());
    assert_eq!(player.kept_prices(), [None]);
    player.site_answers(found_at(&[2.0]), now);
    assert_eq!(player.kept_prices(), [Some(800.0)]);

    // Divine Orbs worth 500 ex an hour later: the estimate stays that of its search.
    let mut prices = market_of(&league(), 10.0, clock + TWO_HOURS);
    prices.rates.divine = 500.0;
    let _ = player.desk.apply_market(MarketEvent::Prices(prices), &[]);
    assert_eq!(player.kept_prices(), [Some(800.0)]);

    assert!(player.click(now).is_some());
    assert_eq!(player.kept_prices(), [None], "its search under way");
    player.site_answers(found_at(&[3.0]), now);
    assert_eq!(player.kept_prices(), [Some(1500.0)]);
}

#[test]
fn the_search_of_the_offers_of_a_unique_leaves_its_price() {
    let now = Instant::now();
    let clock = SystemTime::now();
    let mut player = Player::new();
    player.prices(10.0, clock, TEN_MINUTES);
    player.copies(&andvarius(), clock);
    player.prices(12.0, clock + TWO_HOURS, TEN_MINUTES);

    assert!(player.click(now).is_some());
    player.site_answers(found_at(&[3.0]), now);

    assert_eq!(player.kept_prices(), [Some(10.0)]);
}

#[test]
fn an_answer_prices_the_item_left_that_asked_for_it_and_outlives_its_offers() {
    let now = Instant::now();
    let clock = SystemTime::now();
    let mut player = Player::new();
    player.prices(10.0, clock, TEN_MINUTES);
    assert!(player.press(&rare_ring("Woe Loop"), now).is_some());
    player.copies(&rare_ring("Doom Band"), clock);

    player.site_answers(found_at(&[2.0]), now);
    assert_eq!(player.kept_prices(), [None, Some(800.0)]);

    player.desk.choose_league(League::new("Hardcore"));
    assert_eq!(player.kept_prices(), [None, Some(800.0)]);
}

/// Left in the league before, an item to estimate keeps the age of the search its estimate comes
/// from; a search without an estimate and the offers of a unique leave nothing to tell.
#[test]
fn another_league_keeps_the_age_of_an_estimate_until_its_item_is_copied_again() {
    let now = Instant::now();
    let clock = SystemTime::now();
    let mut player = Player::new();
    player.prices(10.0, clock, TEN_MINUTES);
    let answers = [
        (andvarius(), found_at(&[2.0])),
        (rare_ring("Doom Band"), no_offers()),
        (rare_ring("Woe Loop"), found_at(&[2.0])),
    ];
    for (item, outcome) in answers {
        player.copies(&item, clock);
        assert!(player.click(now).is_some());
        player.site_answers(outcome, now);
    }
    let searched = player.offers().searched().expect("found");
    player.copies(&vaal_orb(), clock);

    player.desk.choose_league(League::new("Hardcore"));
    player.desk.choose_league(league());

    let offers: Vec<_> = player
        .desk
        .history
        .offers_mut()
        .map(|offers| offers.clone())
        .collect();
    let forgotten = OffersState::Forgotten(searched);
    let none = OffersState::Idle;
    assert_eq!(offers, [none.clone(), forgotten, none.clone(), none]);
    assert_eq!(player.kept_prices(), [None, Some(800.0), None, Some(10.0)]);

    // Its estimate goes with the age: the hotkey searches it again.
    assert!(player.press(&rare_ring("Woe Loop"), now).is_some());
}

/// The names of the trade site find the price of a French unique.
#[test]
fn an_item_left_before_the_names_of_the_trade_site_is_priced_when_they_come() {
    let clock = SystemTime::now();
    let crossbow = include_str!("../../item/test-items/fr-unique-crossbow.txt");
    let mut player = Player::new();
    let mut prices = market_of(&league(), 10.0, clock);
    "Mist Whisper".clone_into(&mut prices.uniques[0].name);
    let _ = player.desk.apply_market(MarketEvent::Prices(prices), &[]);
    player.copies(&CopiedItem::from_text(crossbow).expect("an item"), clock);
    player.copies(&vaal_orb(), clock);
    assert_eq!(player.kept_prices(), [Some(10.0), None]);

    player.desk.apply_item_names(item_names());

    assert_eq!(player.kept_prices(), [Some(10.0), Some(10.0)]);
}

/// The names join the hybrid of the magic mace, shown or left: the filters of its lines no longer
/// fall on them, but its item level is where it was. Those of a ring stay on its lines.
#[test]
fn the_names_of_the_trade_site_read_every_item_again() {
    let mace = "Item Class: Two Hand Maces\nRarity: Magic\nCrackling Temple Maul of the Brute\n\
        --------\nItem Level: 32\n--------\n30% increased Physical Damage\n\
        +60 to Accuracy Rating\n+8 to Strength";
    let mace = CopiedItem::from_text(mace).expect("an item");
    let ring = rare_ring("Woe Loop");
    let line = FilterKey::Stat(StatKey {
        modifier: 0,
        line: 0,
    });
    let level = FilterKey::Property(crate::filters::Property::ItemLevel);
    let clock = SystemTime::now();
    for [left, shown] in [[&mace, &ring], [&ring, &mace]] {
        let mut player = Player::new();
        for item in [left, shown] {
            player.copies(item, clock);
            for key in [line, level] {
                filters(&mut player.desk).set(key, filter(true, "25"));
            }
        }

        player.desk.apply_item_names(item_names());

        let kept = |desk: &mut Desk| {
            let filters = filters(desk);
            [line, level].map(|key| filters.get(key, || filter(false, "")).checked)
        };
        for item in [shown, left] {
            player.copies(item, clock);
            let expected = [item == &ring, true];
            assert_eq!(kept(&mut player.desk), expected, "{}", item.text());
        }
    }
}

/// Its ranges come from the prices of the league shown: a league whose prices aren't known yet
/// takes them away from no item.
#[test]
fn the_prices_write_the_ranges_of_every_unique_copied_from_the_in_game_trade() {
    let belt = include_str!("../../item/test-items/en-owner-trade-unique-belt-mutated.txt");
    let clock = SystemTime::now();
    let mut player = Player::new();
    player.copies(&CopiedItem::from_text(belt).expect("an item"), clock);
    player.copies(&vaal_orb(), clock);
    let has_ranges = |player: &mut Player| {
        let belt = player.desk.history.items_mut().last().expect("the belt");
        let modifiers = belt.item().modifiers().iter();
        let mut rolls = modifiers
            .flat_map(|modifier| &modifier.lines)
            .flat_map(|line| &line.rolls);
        rolls.any(|roll| roll.range.is_some())
    };
    assert!(!has_ranges(&mut player));

    let mut prices = market_of(&league(), 10.0, clock);
    let unique = &mut prices.uniques[0];
    "Soul Tether".clone_into(&mut unique.name);
    "Long Belt".clone_into(&mut unique.base_type);
    unique.modifiers.explicit = vec!["+(40-60) to maximum Energy Shield".to_owned()];
    let _ = player.desk.apply_market(MarketEvent::Prices(prices), &[]);
    assert!(has_ranges(&mut player));

    player.desk.choose_league(League::new("Hardcore"));
    let late = market_of(&league(), 10.0, clock);
    let _ = player.desk.apply_market(MarketEvent::Prices(late), &[]);
    assert!(has_ranges(&mut player));
}

/// Two uniques have its base: neither price is its own.
#[test]
fn an_unidentified_unique_keeps_no_price_and_lists_the_latest_ones() {
    let clock = SystemTime::now();
    let emerald = "Item Class: Jewels\nRarity: Unique\nEmerald\n--------\nUnidentified";
    let mut player = Player::new();
    player.desk.apply_item_names(item_names());
    player.copies(&CopiedItem::from_text(emerald).expect("an item"), clock);

    for exalted in [10.0, 17.0] {
        let mut prices = market_of(&league(), exalted, clock);
        "Grand Spectrum".clone_into(&mut prices.uniques[0].name);
        let _ = player.desk.apply_market(MarketEvent::Prices(prices), &[]);

        assert_eq!(player.kept_prices(), [None]);
        let texts = drawn_texts(&mut player.desk, Window::Main);
        assert!(texts.contains(&exalted.to_string()), "{texts:?}");
    }
}

/// The block of the main window writes the price of the copy, not that of the last prices.
#[test]
fn the_block_of_an_item_shows_the_price_of_its_copy() {
    let clock = SystemTime::now();
    for item in [vaal_orb(), andvarius()] {
        let mut player = Player::new();
        player.prices(10.0, clock, TEN_MINUTES);
        player.copies(&item, clock);
        player.prices(17.0, clock + TWO_HOURS, TEN_MINUTES);

        let texts = drawn_texts(&mut player.desk, Window::Main);

        assert!(texts.iter().any(|text| text == "10"), "{texts:?}");
        assert!(!texts.iter().any(|text| text == "17"), "{texts:?}");
    }
}

/// The blocks of an item touch each other: nothing of the window shows over the offers, whose search
/// block fills the height of their band.
#[test]
fn the_search_block_reaches_the_block_over_the_offers() {
    let label = Translator::new(Language::English).text(Message::OffersSearchTooltip);
    for item in [vaal_orb(), andvarius(), rare_ring("Doom Band")] {
        for window in [Window::Main, Window::OverTheGame] {
            let mut player = Player::new();
            player.prices(4.0, SystemTime::now(), Duration::ZERO);
            player.copies(&item, SystemTime::now());
            let mut drawn = DrawnWindow::new(window, vec2(420.0, 900.0));
            let buttons = drawn.controls(&mut player.desk, Role::Button);
            let search = buttons.iter().find(|(other, _)| *other == label);
            let (_, search) = search.unwrap_or_else(|| panic!("{label} in {buttons:?}"));
            let bands = drawn.bands(&mut player.desk);
            // The last one, over the ground of the page.
            let offers = bands
                .iter()
                .rposition(|band| band.contains(search.center()))
                .expect("the band of the offers");
            let (price, offers) = (bands[offers - 1], bands[offers]);

            assert_eq!(offers.top(), price.bottom(), "{item:?}, {window:?}");
            assert_eq!(search.y_range(), offers.y_range(), "{item:?}, {window:?}");
        }
    }
}

/// Quits after two copies, and launches again a day later, a price higher.
#[test]
fn a_launch_brings_back_the_items_folded_at_the_price_of_their_copy() {
    let now = Instant::now();
    let copied_at = SystemTime::now();
    let mut player = Player::new();
    player.copies(&rare_ring("Doom Band"), copied_at);
    player.prices(10.0, copied_at, TEN_MINUTES);
    player.copies(&rare_ring("Woe Loop"), copied_at);
    assert!(player.click(now).is_some());
    player.site_answers(found_at(&[2.0]), now);
    let searched = player.offers().searched().expect("found");
    player.copies(&vaal_orb(), copied_at);
    let kept = player.desk.history_to_keep();

    let mut player = Player::new();
    player.desk.restore_history(kept);
    let a_day_later = copied_at + Duration::from_hours(24);
    player.prices(99.0, a_day_later, TEN_MINUTES);

    assert_eq!(player.desk.history.place_in(Window::Main), None);
    assert_eq!(player.kept_prices(), [Some(10.0), Some(800.0), None]);
    let offers: Vec<_> = player.desk.history.offers_mut().collect();
    assert_eq!(*offers[1], OffersState::Forgotten(searched));

    // Copied again, it has the price of today.
    player.copies(&vaal_orb(), a_day_later);
    assert_eq!(player.kept_prices()[0], Some(99.0));
    assert_eq!(player.desk.history.place_in(Window::Main), Some(0));
}
