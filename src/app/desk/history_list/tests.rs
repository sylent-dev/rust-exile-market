use std::time::Duration;

use super::*;
use crate::app::desk::fixtures::{
    Player, andvarius, drawn_in_place, drawn_texts, rare_ring, vaal_orb,
};
use crate::filters::Window;
use crate::item::CopiedItem;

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
    let first: Vec<&str> = texts[1..].iter().take(3).map(String::as_str).collect();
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
    let broken = CopiedItem::from_text("Item Class: Rings\nWoe Loop").expect("an item");
    let mut player = Player::new();
    player.copies(&rare_ring("Doom Band"), SystemTime::now());
    player.copies(&broken, SystemTime::now());

    let texts = drawn_texts(&mut player.desk, Window::Main);

    let (message, row) = texts.split_at(3);
    assert_eq!(
        message,
        [
            "1 item",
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
