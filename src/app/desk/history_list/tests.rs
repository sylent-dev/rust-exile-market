use std::time::Duration;

use super::*;
use crate::app::desk::fixtures::{
    DrawnWindow, Player, andvarius, drawn_in_place, drawn_texts, found_at, rare_ring, vaal_orb,
};
use crate::filters::Window;
use crate::item::CopiedItem;
use crate::offers_state::OffersState;

const MINUTE: Duration = Duration::from_mins(1);

/// The texts of `texts` from the first one that is `start`.
fn from<'a>(texts: &'a [String], start: &str) -> &'a [String] {
    let place = texts.iter().position(|text| text == start);
    &texts[place.unwrap_or_else(|| panic!("{start} in {texts:?}"))..]
}

/// The texts of a row, whatever their places in it.
fn sorted(row: &[String]) -> Vec<&str> {
    let mut texts: Vec<&str> = row.iter().map(String::as_str).collect();
    texts.sort_unstable();
    texts
}

/// An item without its rarity.
fn unreadable() -> CopiedItem {
    CopiedItem::from_text("Item Class: Rings\nWoe Loop").expect("an item")
}

/// The last item copied comes first, its blocks under its row: its name once, its facts, its price
/// and its offers; the others keep a row each, with the age of their copy.
#[test]
fn each_item_has_its_row_and_the_last_one_unfolds_under_its_own() {
    let clock = SystemTime::now();
    let mut player = Player::new();
    player.prices(10.0, clock, MINUTE);
    player.copies(&vaal_orb(), clock - 90 * MINUTE);
    player.copies(&andvarius(), clock - 5 * MINUTE);
    player.copies(&rare_ring("Doom Band"), clock);

    let texts = drawn_texts(&mut player.desk, Window::Main);

    assert_eq!(texts[0], "3 items");
    assert_eq!(texts[1], "Clear history");
    let first: Vec<&str> = texts[2..].iter().take(3).map(String::as_str).collect();
    assert_eq!(first.len(), 3);
    for written in ["Doom Band", "Ruby Ring", "<1m"] {
        assert!(first.contains(&written), "{written} in {texts:?}");
        assert_eq!(texts.iter().filter(|text| *text == written).count(), 1);
    }
    let unfolded = from(&texts, "ilvl 80");
    assert!(unfolded.contains(&"Check on trade".to_owned()), "{texts:?}");
    // Under them, a row each: its name, its price, its age and its base or its class.
    let rows = from(from(unfolded, "OFFERS"), "Andvarius");
    let (andvarius, vaal_orb) = rows.split_at(4);
    assert_eq!(sorted(andvarius), ["10", "5m", "Andvarius", "Gold Ring"]);
    assert_eq!(sorted(vaal_orb), ["10", "1h", "Currency", "Vaal Orb"]);
}

#[test]
fn an_item_that_cant_be_read_has_its_message_over_the_list_all_folded() {
    let mut player = Player::new();
    player.copies(&rare_ring("Doom Band"), SystemTime::now());
    player.copies(&unreadable(), SystemTime::now());

    let texts = drawn_texts(&mut player.desk, Window::Main);

    let (message, row) = texts.split_at(4);
    assert_eq!(
        message,
        [
            "1 item",
            "Clear history",
            "This item couldn't be read.",
            "Copy it again, or copy another item."
        ]
    );
    assert_eq!(
        sorted(row),
        ["<1m", "Doom Band", "Not searched", "Ruby Ring"]
    );
}

/// Alone in its window, whose height it decides: with its name and its base in its block.
#[test]
fn the_window_over_the_game_shows_the_last_item_alone() {
    let mut player = Player::new();
    player.copies(&rare_ring("Woe Loop"), SystemTime::now());
    player.copies(&rare_ring("Doom Band"), SystemTime::now());

    let texts = drawn_texts(&mut player.desk, Window::OverTheGame);

    assert!(texts.contains(&"Doom Band".to_owned()), "{texts:?}");
    assert!(texts.contains(&"Ruby Ring · Rings".to_owned()), "{texts:?}");
    for of_the_list in ["2 items", "Woe Loop", "<1m"] {
        assert!(!texts.contains(&of_the_list.to_owned()), "{texts:?}");
    }
}

#[test]
fn the_title_of_the_open_item_stays_at_the_top_until_its_blocks_end() {
    let row = |top| Rect::from_min_size(pos2(0.0, top), vec2(420.0, 46.0));
    let title = |top, bottom| kept_in_view(row(top), 100.0, bottom).top();
    let close = |one: f32, other: f32| (one - other).abs() < f32::EPSILON;

    // At its place, then held at the top, then pushed out by the end of its blocks.
    assert!(close(title(150.0, 600.0), 150.0));
    assert!(close(title(-200.0, 250.0), 100.0));
    assert!(close(title(-300.0, 120.0), 74.0));
}

/// The rows end at the edges of the window: nothing runs out of it, nor over another text.
#[test]
fn no_text_of_a_row_covers_another() {
    let long =
        "Item Class: Rings\nRarity: Magic\nGlimmering Sapphire Ring of the Longest Lynx Ever Named";
    let mut player = Player::new();
    player.copies(
        &CopiedItem::from_text(long).expect("an item"),
        SystemTime::now(),
    );
    player.copies(&rare_ring("Doom Band"), SystemTime::now());

    let texts = drawn_in_place(&mut player.desk, Window::Main);

    for (index, (text, room)) in texts.iter().enumerate() {
        assert!(
            room.left() >= 0.0 && room.right() <= 420.0,
            "{text}: {room}"
        );
        for (other, other_room) in &texts[..index] {
            let shared = room.shrink(1.0).intersect(other_room.shrink(1.0));
            assert!(!shared.is_positive(), "{text} over {other}: {shared}");
        }
    }
}

/// A player who copied the rare rings `Ring 0`, `Ring 1`… up to `count` of them, the last one open
/// in the main window, `height` points high.
fn rings(count: usize, height: f32) -> (Player, DrawnWindow) {
    let mut player = Player::new();
    for index in 0..count {
        player.copies(&rare_ring(&format!("Ring {index}")), SystemTime::now());
    }
    let mut window = DrawnWindow::new(Window::Main, vec2(420.0, height));
    let _ = window.frame(&mut player.desk, Vec::new());
    (player, window)
}

/// Where `text` is among `texts`; drawn once.
fn room_of(texts: &[(String, Rect)], text: &str) -> Rect {
    let mut rooms = texts.iter().filter(|(other, _)| other == text);
    let (_, room) = rooms
        .next()
        .unwrap_or_else(|| panic!("{text} in {texts:?}"));
    assert!(rooms.next().is_none(), "{text} twice in {texts:?}");
    *room
}

/// The names of the rings, from top to bottom, and "OFFERS" where the blocks of the open one are.
fn outline(texts: &[(String, Rect)]) -> Vec<&str> {
    let mut outline: Vec<(f32, &str)> = texts
        .iter()
        .filter(|(text, _)| text.starts_with("Ring ") || text == "OFFERS")
        .map(|(text, room)| (room.top(), text.as_str()))
        .collect();
    outline.sort_by(|(one, _), (other, _)| one.total_cmp(other));
    outline.into_iter().map(|(_, text)| text).collect()
}

#[test]
fn a_click_on_a_row_opens_its_item_in_place_and_another_click_folds_it() {
    let (mut player, mut window) = rings(3, 900.0);
    let desk = &mut player.desk;
    let texts = window.frame(desk, Vec::new());
    assert_eq!(outline(&texts), ["Ring 2", "OFFERS", "Ring 1", "Ring 0"]);

    let texts = window.click(desk, room_of(&texts, "Ring 1").center());
    assert_eq!(outline(&texts), ["Ring 2", "Ring 1", "OFFERS", "Ring 0"]);
    // The window over the game still shows the last item copied.
    let over = drawn_texts(desk, Window::OverTheGame);
    assert!(over.contains(&"Ring 2".to_owned()), "{over:?}");

    let texts = window.click(desk, room_of(&texts, "Ring 1").center());
    assert_eq!(outline(&texts), ["Ring 2", "Ring 1", "Ring 0"]);
}

#[test]
fn a_copy_opens_its_item_at_the_first_place_whatever_was_open() {
    let (mut player, mut window) = rings(3, 900.0);
    let texts = window.frame(&mut player.desk, Vec::new());
    let ring_1 = room_of(&texts, "Ring 1").center();

    let _ = window.click(&mut player.desk, ring_1);
    let _ = player.press(&rare_ring("Ring 0"), Instant::now());
    let texts = window.frame(&mut player.desk, Vec::new());
    assert_eq!(outline(&texts), ["Ring 0", "OFFERS", "Ring 2", "Ring 1"]);

    // The last one copied again by the hotkey, while another one is open: back to it, at the top.
    let _ = player.desk.take_scroll_to_top();
    let ring_2 = room_of(&texts, "Ring 2").center();
    let _ = window.click(&mut player.desk, ring_2);
    let _ = player.press(&rare_ring("Ring 0"), Instant::now());
    assert!(player.desk.scroll_to_top);
    let texts = window.frame(&mut player.desk, Vec::new());
    assert_eq!(outline(&texts), ["Ring 0", "OFFERS", "Ring 2", "Ring 1"]);
}

/// The item open over it folds; at the top of the list alone, the row goes up with it.
#[test]
fn the_row_clicked_stays_under_the_pointer() {
    let (mut player, mut window) = rings(40, 500.0);
    let desk = &mut player.desk;
    desk.scroll_to = Some(600.0);
    let _ = window.frame(desk, Vec::new());
    // Under the item open until then, over it, then the same one, to fold it.
    for ring in ["Ring 29", "Ring 30", "Ring 30"] {
        let before = room_of(&window.frame(desk, Vec::new()), ring);
        let after = room_of(&window.click(desk, before.center()), ring);
        let moved = after.top() - before.top();
        assert!(moved.abs() < 1.0, "{ring} moved by {moved}");
    }

    // Under the message of a copy that can't be read.
    player.copies(&unreadable(), SystemTime::now());
    let desk = &mut player.desk;
    let before = room_of(&window.frame(desk, Vec::new()), "Ring 38");
    let after = room_of(&window.click(desk, before.center()), "Ring 38");
    assert!((after.top() - before.top()).abs() < 1.0);
}

#[test]
fn the_title_of_the_open_item_folds_it_from_the_top_of_the_list() {
    let (mut player, mut window) = rings(40, 500.0);
    let desk = &mut player.desk;
    let at_first = room_of(&window.frame(desk, Vec::new()), "Ring 39");
    desk.scroll_to = Some(120.0);
    let scrolled = room_of(&window.frame(desk, Vec::new()), "Ring 39");
    assert!(
        (scrolled.top() - at_first.top()).abs() < 1.0,
        "held at the top"
    );

    let texts = window.click(desk, scrolled.center());

    let folded = room_of(&texts, "Ring 39");
    assert!((folded.top() - at_first.top()).abs() < 1.0);
    assert!(!outline(&texts).contains(&"OFFERS"));
}

#[test]
fn an_older_item_open_is_the_one_searched_from_the_main_window() {
    let now = Instant::now();
    let (mut player, _) = rings(2, 900.0);
    player.desk.toggle(&Context::default(), 1);
    let filters = player.settings.filter_settings();
    let sellers = player.settings.sellers();
    let search = player.desk.shown_search(Window::Main, filters, sellers);
    let order = player
        .desk
        .search(Window::Main, search.expect("a search"), now);
    assert!(order.is_some());
    player.site_answers(found_at(&[2.0]), now);

    let offers = |place| &player.desk.history.item_at(place).expect("an item").offers;
    assert!(matches!(offers(1), OffersState::Found(_)), "the older one");
    assert_eq!(*offers(0), OffersState::Idle, "the last one copied");
}

/// The item the player looks at, rather than the last one copied.
#[test]
fn a_bug_report_joins_the_item_open_or_else_the_last_copy() {
    let (mut player, _) = rings(2, 900.0);
    let reported = |desk: &Desk| {
        let name = desk.reported_item().map(|item| item.title().to_owned());
        assert_eq!(
            desk.reported_copy().map(|copy| copy.text().to_owned()),
            name.as_ref().map(|name| rare_ring(name).text().to_owned())
        );
        name
    };
    assert_eq!(reported(&player.desk).as_deref(), Some("Ring 1"));

    player.desk.toggle(&Context::default(), 1);
    assert_eq!(reported(&player.desk).as_deref(), Some("Ring 0"));
    player.desk.toggle(&Context::default(), 1);
    assert_eq!(reported(&player.desk).as_deref(), Some("Ring 1"), "folded");
}

#[test]
fn clear_history_empties_the_window_and_undo_brings_every_item_back() {
    let (mut player, mut window) = rings(3, 900.0);
    let desk = &mut player.desk;
    let texts = window.frame(desk, Vec::new());
    let texts = window.click(desk, room_of(&texts, "Ring 1").center());
    let before = outline(&texts);

    let _ = window.click(desk, room_of(&texts, "Clear history").center());
    // egui measures the bubble in its first frame, and draws it from the next one.
    let cleared = window.frame(desk, Vec::new());
    let written: Vec<&str> = cleared.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(written, ["3 items cleared.", "Undo"]);
    assert!(desk.reported_copy().is_none(), "nothing shown to report");
    assert_eq!(drawn_texts(desk, Window::OverTheGame), Vec::<String>::new());

    let back = window.click(desk, room_of(&cleared, "Undo").center());
    assert_eq!(outline(&back), before);
}

#[test]
fn a_copy_after_clear_history_starts_another_one() {
    let (mut player, mut window) = rings(3, 900.0);
    player.desk.history.clear();

    // Copied before too, by the hotkey: a new item, shown from its top.
    let _ = player.desk.take_scroll_to_top();
    let _ = player.press(&rare_ring("Ring 2"), Instant::now());
    assert!(player.desk.scroll_to_top);

    let texts = window.frame(&mut player.desk, Vec::new());
    assert_eq!(outline(&texts), ["Ring 2", "OFFERS"]);
    assert!(texts.iter().any(|(text, _)| text == "1 item"), "{texts:?}");
    assert!(!texts.iter().any(|(text, _)| text == "Undo"), "{texts:?}");
}

/// In a narrow window, the name of a magic item is cut: its row shows it whole, once the pointer
/// stays there for a moment.
#[test]
fn a_row_shows_its_name_whole_under_the_pointer_when_it_is_cut() {
    let name = "Glimmering Sapphire Ring of the Longest Lynx Ever Named";
    let magic = format!("Item Class: Rings\nRarity: Magic\n{name}");
    let mut player = Player::new();
    let magic = CopiedItem::from_text(&magic).expect("an item");
    player.copies(&magic, SystemTime::now());
    player.copies(&rare_ring("Doom Band"), SystemTime::now());
    let mut window = DrawnWindow::new(Window::Main, vec2(360.0, 900.0));
    let desk = &mut player.desk;
    let texts = window.frame(desk, Vec::new());
    let row = room_of(&texts, "Rings").center();
    let shown = |texts: &[(String, Rect)]| {
        let rooms = texts.iter().filter(|(text, _)| text == name);
        rooms.map(|(_, room)| *room).collect::<Vec<_>>()
    };
    // The text of the row is cut where it is drawn, not in what it holds.
    let in_its_row = shown(&texts).len();

    let _ = window.frame(desk, vec![egui::Event::PointerMoved(row)]);
    let texts = window.frame(desk, Vec::new());
    assert_eq!(shown(&texts).len(), in_its_row, "too soon");
    for _ in 0..8 {
        let _ = window.frame(desk, Vec::new());
    }
    let texts = window.frame(desk, Vec::new());
    let rooms = shown(&texts);
    assert_eq!(rooms.len(), in_its_row + 1, "{texts:?}");
    // Under the row, in the window.
    let tooltip = rooms.last().expect("the tooltip is drawn last");
    assert!(tooltip.top() > row.y, "{tooltip}");
    assert!(
        tooltip.left() >= 0.0 && tooltip.right() <= 360.0,
        "{tooltip}"
    );
}
