use std::time::Duration;

use egui::accesskit::Role;
use egui::{Rect, pos2, vec2};

use super::*;
use crate::app::desk::fixtures::{
    DrawnWindow, Player, andvarius, drawn_in_place, drawn_texts, found_at, rare_ring,
    rare_ring_with, vaal_orb,
};
use crate::filters::Window;
use crate::i18n::Message;
use crate::item::CopiedItem;
use crate::language::Language;
use crate::offers_state::OffersState;
use crate::trade::search::{Order, Outcome, Rest};
use crate::ui::fixtures::{pointer_press, pointer_release};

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

/// What the invitation to copy writes, its keys aside.
const INVITATION: [&str; 2] = ["Copy an item in the game", "The price shows up here."];

/// Whether the main window invites to copy at the head of its list.
fn invites(player: &mut Player) -> bool {
    let texts = drawn_texts(&mut player.desk, Window::Main);
    let written = INVITATION.map(|words| texts.iter().any(|text| text == words));
    assert_eq!(written[0], written[1], "{texts:?}");
    written[0]
}

#[test]
fn a_launch_invites_to_copy_over_the_items_kept_all_folded() {
    let (player, _) = rings(2, 900.0);
    let mut player = player.launches_again();

    let texts = drawn_texts(&mut player.desk, Window::Main);

    let (band, list) = texts.split_at(2);
    assert_eq!(band, ["2 items", "Clear history"]);
    let (invitation, rows) = list.split_at(5);
    let [copy, price] = INVITATION;
    assert_eq!(sorted(invitation), ["+", copy, "Ctrl", "D", price]);
    let row = |name| ["<1m", "Not searched", name, "Ruby Ring"];
    let (first, second) = rows.split_at(4);
    assert_eq!(sorted(first), row("Ring 1"));
    assert_eq!(sorted(second), row("Ring 0"));
}

/// It isn't one of the items: opening one of them, or bringing them back, is no copy.
#[test]
fn the_invitation_stays_over_the_list_until_the_first_copy() {
    let (player, _) = rings(2, 900.0);
    let mut copying = player.launches_again();
    copying.copies(&rare_ring("Ring 1"), SystemTime::now());
    assert!(!invites(&mut copying), "copied again");

    let mut player = player.launches_again();
    player.desk.toggle(&Context::default(), 1);
    assert!(invites(&mut player), "an older item open");
    player.desk.history.clear();
    player.desk.history.undo_clear();
    assert!(invites(&mut player), "cleared, then brought back");

    // One that can't be read is a copy too: its message takes the place of the invitation.
    player.copies(&unreadable(), SystemTime::now());
    assert!(!invites(&mut player));
}

/// The rows keep the place they have under the invitation when one is clicked.
#[test]
fn a_row_under_the_invitation_opens_and_folds_in_place() {
    let (player, mut window) = rings(3, 900.0);
    let desk = &mut player.launches_again().desk;
    let texts = window.frame(desk, Vec::new());
    let place = room_of(&texts, "Ring 1");

    let texts = window.click(desk, place.center());
    assert_eq!(outline(&texts), ["Ring 2", "Ring 1", "OFFERS", "Ring 0"]);
    assert_eq!(room_of(&texts, "Ring 1"), place);

    let texts = window.click(desk, place.center());
    assert_eq!(outline(&texts), ["Ring 2", "Ring 1", "Ring 0"]);
    assert_eq!(room_of(&texts, "Ring 1"), place);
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

/// The item open in the main window is searched, and the trade site finds offers at `amounts`.
fn offers_found(player: &mut Player, amounts: &[f64]) {
    let now = Instant::now();
    let filters = player.settings.filter_settings();
    let sellers = player.settings.sellers();
    let search = player.desk.shown_search(Window::Main, filters, sellers);
    let order = player
        .desk
        .search(Window::Main, search.expect("a search"), now);
    assert!(order.is_some());
    player.site_answers(found_at(amounts), now);
}

/// The list ends sooner once the offers are folded.
#[test]
fn the_row_clicked_over_long_offers_stays_under_the_pointer_at_the_end_of_the_list() {
    let (mut player, mut window) = rings(12, 500.0);
    player.desk.toggle(&Context::default(), 11);
    offers_found(&mut player, &[1.0; 10]);
    let desk = &mut player.desk;
    // At the top of the list, the offers of the last one filling the rest of it.
    desk.scroll_to = Some(top_of(10));
    let _ = window.frame(desk, Vec::new());
    let texts = window.frame(desk, Vec::new());
    assert!(outline(&texts).ends_with(&["Ring 1", "Ring 0", "OFFERS"]));
    let before = room_of(&texts, "Ring 1");

    let clicked = window.click(desk, before.center());

    // A place past the end of the list would hold for one frame.
    for texts in [clicked, window.frame(desk, Vec::new())] {
        assert!(outline(&texts).ends_with(&["Ring 1", "OFFERS", "Ring 0"]));
        let moved = room_of(&texts, "Ring 1").top() - before.top();
        assert!(moved.abs() < 1.0, "moved by {moved}");
    }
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
    let (mut player, _) = rings(2, 900.0);
    player.desk.toggle(&Context::default(), 1);

    offers_found(&mut player, &[2.0]);

    let offers = |place| &player.desk.history.item_at(place).expect("an item").offers;
    assert!(matches!(offers(1), OffersState::Found(_)), "the older one");
    assert_eq!(*offers(0), OffersState::Idle, "the last one copied");
}

/// From the click itself to the item: the search, the next offers and a filter of a window are those
/// of the item it shows, never of the one the other window shows.
#[test]
fn a_click_in_the_blocks_of_a_window_reaches_the_item_it_shows() {
    let i18n = Translator::new(Language::English);
    let modifiers = ["+30 to maximum Life", "+90 to maximum Life"];
    let rings = modifiers.map(|modifier| rare_ring_with("Doom Band", modifier));
    // Which ring each window shows, the older one open in the main window; and its place.
    for (window, ring, place) in [(Window::Main, 0, 1), (Window::OverTheGame, 1, 0)] {
        let mut player = Player::new();
        for ring in &rings {
            player.copies(ring, SystemTime::now());
        }
        player.desk.toggle(&Context::default(), 1);
        player.desk.stats_open = true;
        let desk = &mut player.desk;
        let mut drawn = DrawnWindow::new(window, vec2(420.0, 1200.0));
        let _ = drawn.frame(desk, Vec::new());
        let checked = |desk: &Desk, place| {
            let entry = desk.history.item_at(place).expect("a ring");
            format!("{:?}", entry.filters)
        };

        // A filter.
        let as_copied = [checked(desk, 0), checked(desk, 1)];
        let request = drawn.click_control(desk, Role::CheckBox, modifiers[ring]);
        assert_eq!(request, None, "{window:?}");
        assert_ne!(checked(desk, place), as_copied[place], "{window:?}");
        assert_eq!(checked(desk, 1 - place), as_copied[1 - place], "{window:?}");

        // The search, with that filter.
        let label = i18n.text(Message::OffersSearchTooltip);
        let request = drawn.click_control(desk, Role::Button, &label);
        let Some(DeskRequest::Search(Order::Search(search))) = request else {
            panic!("{window:?}: {request:?}");
        };
        let mut alone = Player::new();
        alone.copies(&rings[ring], SystemTime::now());
        alone.desk.stats_open = true;
        let mut its_window = DrawnWindow::new(window, vec2(420.0, 1200.0));
        let _ = its_window.frame(&mut alone.desk, Vec::new());
        let _ = its_window.click_control(&mut alone.desk, Role::CheckBox, modifiers[ring]);
        assert_eq!(Some(search), alone.clicked_search(), "{window:?}");
        let offers = |desk: &Desk, place| {
            let entry = desk.history.item_at(place).expect("a ring");
            entry.offers.clone()
        };
        assert!(matches!(offers(desk, place), OffersState::Searching(_)));
        assert_eq!(offers(desk, 1 - place), OffersState::Idle, "{window:?}");

        // The next offers.
        let rest = Rest::new(Language::English, "Q1", &["k"]);
        let Outcome::Found { offers, total, .. } = found_at(&[2.0]) else {
            unreachable!("offers found");
        };
        let found = Outcome::Found {
            offers,
            total,
            rest: rest.clone(),
        };
        player.site_answers(found, Instant::now());
        let label = i18n.text(Message::OffersMoreTooltip);
        let request = drawn.click_control(&mut player.desk, Role::Button, &label);
        let more = DeskRequest::Search(Order::More(rest));
        assert_eq!(request, Some(more), "{window:?}");
    }
}

/// The fields that scroll under the title held at the top neither take the caret nor show their
/// tooltip: the pointer is over the title.
#[test]
fn the_title_held_at_the_top_keeps_the_pointer_from_what_is_under_it() {
    let (mut player, mut window) = rings(40, 500.0);
    let desk = &mut player.desk;
    desk.stats_open = true;
    let title = room_of(&window.frame(desk, Vec::new()), "Ring 39");
    let fields = window.controls(desk, Role::TextInput);
    let (_, field) = fields.last().expect("the maximum of the life");
    let written = |texts: Vec<(String, Rect)>| -> Vec<String> {
        texts.into_iter().map(|(text, _)| text).collect()
    };
    // The pointer over `at` for a while: what is drawn.
    let pointed = |window: &mut DrawnWindow, desk: &mut Desk, at| {
        let _ = window.frame(desk, vec![egui::Event::PointerMoved(at)]);
        for _ in 0..10 {
            let _ = window.frame(desk, Vec::new());
        }
        written(window.frame(desk, Vec::new()))
    };
    let without_pointer = written(window.frame(desk, Vec::new()));
    let with_its_tooltip = pointed(&mut window, desk, field.center());
    assert_ne!(with_its_tooltip, without_pointer, "in view, it has one");
    let _ = window.frame(desk, vec![egui::Event::PointerGone]);

    let at = pos2(field.center().x, title.center().y);
    desk.scroll_to = Some(field.center().y - at.y);
    let before = written(window.frame(desk, Vec::new()));
    let under = window.controls(desk, Role::TextInput);
    let is_under = |(_, room): &(String, Rect)| room.contains(at);
    assert!(under.is_empty() || under.iter().any(is_under), "{under:?}");

    assert_eq!(pointed(&mut window, desk, at), before, "no tooltip");

    let _ = window.frame(desk, vec![pointer_press(at)]);
    let dragged = at + vec2(12.0, 0.0);
    let _ = window.frame(desk, vec![egui::Event::PointerMoved(dragged)]);
    let _ = window.frame(desk, vec![pointer_release(dragged)]);
    assert!(!window.is_typing());
}

/// Once folded, a list as short as the window has nowhere to scroll: it is at its place at once.
#[test]
fn the_last_item_of_a_short_list_folds_without_a_jump() {
    let (mut player, mut window) = rings(5, 330.0);
    let desk = &mut player.desk;
    // The row of the middle, drawn all along.
    let middle = |texts: &[(String, Rect)]| room_of(texts, "Ring 2").top();
    desk.toggle(&Context::default(), 0);
    let at_the_top = middle(&window.frame(desk, Vec::new()));
    // The last one open, scrolled a little: its blocks don't fit in the window.
    desk.toggle(&Context::default(), 4);
    desk.scroll_to = Some(100.0);
    let texts = window.frame(desk, Vec::new());
    let scrolled = middle(&texts) - at_the_top;
    assert!((scrolled + 100.0).abs() < 1.0, "scrolled by {scrolled}");

    let folded = window.click(desk, room_of(&texts, "Ring 0").center());

    assert!(!outline(&folded).contains(&"OFFERS"));
    let jump = middle(&folded) - at_the_top;
    assert!(jump.abs() < 1.0, "drawn {jump} away from its place");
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

/// Every item is folded, and the last one may be of another day.
#[test]
fn a_bug_report_opened_after_a_launch_joins_no_item_until_one_is_open_or_copied() {
    let (player, _) = rings(2, 900.0);
    let mut player = player.launches_again();
    let reported = |desk: &Desk| {
        let copy = desk.reported_copy().map(CopiedItem::text);
        let item = desk.reported_item().map(|item| rare_ring(item.title()));
        assert_eq!(copy, item.as_ref().map(CopiedItem::text));
        item
    };
    assert_eq!(reported(&player.desk), None);

    player.desk.toggle(&Context::default(), 1);
    assert_eq!(reported(&player.desk), Some(rare_ring("Ring 0")));
    player.desk.toggle(&Context::default(), 1);
    assert_eq!(reported(&player.desk), None, "folded");

    let _ = player.ctrl_c(&rare_ring("Ring 2"), Instant::now());
    player.desk.toggle(&Context::default(), 0);
    assert_eq!(reported(&player.desk), Some(rare_ring("Ring 2")), "folded");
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
