use super::*;
use crate::hotkey::Press;

/// The owner's game on 2026-11-01: 2560 × 1440, on the second screen, right of the first.
const GAME: ScreenRect = ScreenRect {
    x: 2560,
    y: 0,
    width: 2560,
    height: 1440,
};
/// The panels of that game: 888 px wide.
const PANEL: i32 = 888;

fn target(x: i32, y: i32) -> Target {
    Target {
        pointer: Point { x, y },
        game: GAME,
    }
}

#[test]
fn opens_left_of_the_inventory_for_an_item_on_the_right_half() {
    // The owner's pointer on 2026-11-01, on an item of the inventory.
    let place = target(4557, 966).place(420, 300);

    assert_eq!(place.x, 2560 + 2560 - PANEL - 420);
    assert_eq!(place.width, 420);
}

#[test]
fn opens_right_of_the_stash_for_an_item_on_the_left_half() {
    let place = target(2560 + 300, 500).place(420, 300);

    assert_eq!(place.x, 2560 + PANEL);
}

#[test]
fn the_middle_of_the_game_counts_as_its_left_half() {
    assert_eq!(target(2560 + 1280, 500).place(420, 300).x, 2560 + PANEL);
    assert_eq!(
        target(2560 + 1281, 500).place(420, 300).x,
        2560 + 2560 - PANEL - 420
    );
}

#[test]
fn its_top_is_level_with_the_pointer() {
    let place = target(4400, 398).place(420, 600);

    assert_eq!((place.y, place.height), (398, 600));
}

#[test]
fn moves_up_as_much_as_the_game_needs() {
    let place = target(4400, 1200).place(420, 600);

    assert_eq!((place.y, place.height), (1440 - 600, 600));
}

#[test]
fn is_at_most_the_height_of_the_game() {
    let place = target(4400, 700).place(420, 2000);

    assert_eq!((place.y, place.height), (0, 1440));
}

#[test]
fn stays_in_a_game_moved_down_and_never_above_it() {
    let game = ScreenRect { y: 100, ..GAME };
    let place = Target {
        pointer: Point { x: 4400, y: 50 },
        game,
    }
    .place(420, 600);

    assert_eq!(place.y, 100);
}

#[test]
fn a_window_of_no_height_is_one_pixel_high() {
    assert_eq!(target(4400, 700).place(420, 0).height, 1);
}

#[test]
fn contains_the_points_inside_it_only() {
    let rect = ScreenRect {
        x: 10,
        y: 20,
        width: 30,
        height: 40,
    };

    assert!(rect.contains(Point { x: 10, y: 20 }));
    assert!(rect.contains(Point { x: 39, y: 59 }));
    assert!(!rect.contains(Point { x: 40, y: 30 }));
    assert!(!rect.contains(Point { x: 20, y: 60 }));
    assert!(!rect.contains(Point { x: 9, y: 30 }));
}

#[test]
fn opens_when_the_item_of_the_hotkey_arrives() {
    let mut overlay = Overlay::default();
    let now = Instant::now();

    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    assert_eq!(overlay.shown(), None);
    assert!(overlay.copied(Some(now), Closing::OnClick));
    assert_eq!(overlay.shown(), Some(target(4557, 966)));
}

#[test]
fn an_item_copied_with_ctrl_c_opens_nothing() {
    let mut overlay = Overlay::default();

    assert!(!overlay.copied(None, Closing::OnClick));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn an_item_copied_with_ctrl_c_closes_the_open_window() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);

    assert!(!overlay.copied(None, Closing::OnClick));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn a_hotkey_without_copy_replaces_the_one_before() {
    let mut overlay = Overlay::default();
    let empty_cell = Instant::now();
    let now = empty_cell + Duration::from_millis(500);
    overlay.hotkey(Some(target(4400, 900)), Some(empty_cell), empty_cell);
    overlay.hotkey(Some(target(4557, 966)), None, now);

    // An item the clipboard watching still took for the copy of the empty cell.
    assert!(!overlay.copied(Some(empty_cell), Closing::OnClick));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn an_item_copied_with_ctrl_c_while_a_hotkey_waits_opens_nothing() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);

    assert!(!overlay.copied(None, Closing::OnClick));
    assert_eq!(overlay.shown(), None);
    // The item of the hotkey may still come.
    assert!(overlay.copied(Some(now), Closing::OnClick));
    assert_eq!(overlay.shown(), Some(target(4557, 966)));
}

#[test]
fn the_item_of_an_older_hotkey_opens_nothing() {
    let mut overlay = Overlay::default();
    let older = Instant::now();
    let now = older + Duration::from_secs(2);
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);

    assert!(!overlay.copied(Some(older), Closing::OnClick));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn a_hotkey_that_copied_nothing_is_forgotten() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);

    assert_eq!(
        overlay.expire(now + Duration::from_millis(400)),
        Some(Duration::from_millis(1600))
    );
    assert_eq!(overlay.expire(now + Duration::from_millis(2100)), None);
    assert!(!overlay.copied(Some(now), Closing::OnClick));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn the_hotkey_on_another_item_moves_the_open_window() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    let later = now + Duration::from_secs(5);
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);

    overlay.hotkey(Some(target(2860, 500)), Some(later), later);
    assert_eq!(overlay.shown(), Some(target(4557, 966)));
    overlay.copied(Some(later), Closing::OnClick);
    assert_eq!(overlay.shown(), Some(target(2860, 500)));
}

#[test]
fn the_hotkey_on_an_empty_cell_keeps_the_open_window() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);

    overlay.hotkey(
        Some(target(4400, 900)),
        Some(now + Duration::from_secs(5)),
        now + Duration::from_secs(5),
    );
    overlay.expire(now + Duration::from_secs(8));
    assert_eq!(overlay.shown(), Some(target(4557, 966)));
}

#[test]
fn a_hotkey_without_target_copies_without_opening() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(None, Some(now), now);

    assert!(overlay.copied(Some(now), Closing::OnClick));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn a_hotkey_without_target_closes_the_open_window() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    let later = now + Duration::from_secs(5);
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);

    overlay.hotkey(None, Some(later), later);
    assert!(overlay.copied(Some(later), Closing::OnClick));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn the_item_of_an_older_hotkey_closes_the_window_until_the_newer_one_arrives() {
    let mut overlay = Overlay::default();
    let first = Instant::now();
    let second = first + Duration::from_millis(400);
    overlay.hotkey(Some(target(4557, 966)), Some(first), first);
    overlay.copied(Some(first), Closing::OnClick);
    overlay.hotkey(Some(target(4557, 966)), Some(second), first);
    overlay.hotkey(
        Some(target(2860, 500)),
        Some(second + Duration::from_millis(1)),
        second,
    );

    // The item of the second hotkey (the first arrives late) closes it, the third opens it.
    assert!(!overlay.copied(Some(second), Closing::OnClick));
    assert_eq!(overlay.shown(), None);
    assert!(overlay.copied(Some(second + Duration::from_millis(1)), Closing::OnClick));
    assert_eq!(overlay.shown(), Some(target(2860, 500)));
}

#[test]
fn a_hotkey_without_copy_waits_for_nothing() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), None, now);

    assert_eq!(overlay.expire(now), None);
}

#[test]
fn turned_off_it_closes_and_never_opens_again() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);

    assert!(overlay.turn_off());
    assert_eq!(overlay.shown(), None);
    assert!(!overlay.turn_off());
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    // The item still counts as copied by the hotkey.
    assert!(overlay.copied(Some(now), Closing::OnClick));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn a_hotkey_pressed_just_before_it_was_turned_off_opens_nothing() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.turn_off();

    assert!(overlay.copied(Some(now), Closing::OnClick));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn each_hotkey_leaves_the_field_edited_once() {
    let mut overlay = Overlay::default();
    assert!(!overlay.take_leave_field());
    overlay.hotkey(None, None, Instant::now());
    assert!(overlay.take_leave_field());
    assert!(!overlay.take_leave_field());
}

#[test]
fn a_click_in_the_game_closes_it_and_a_click_in_it_doesnt() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);
    let window = target(4557, 966).place(420, 300);

    overlay.clicked(
        Point {
            x: window.x + 5,
            y: window.y + 5,
        },
        Some(window),
    );
    assert!(overlay.shown().is_some());
    overlay.clicked(Point { x: 4557, y: 966 }, Some(window));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn the_game_left_closes_it() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);

    overlay.game_left();

    assert_eq!(overlay.shown(), None);
    assert_eq!(overlay.opened(), None);
}

/// A press of the hotkey at `target`, as the hotkey tells it at `now`.
fn press(target: Target, now: Instant) -> GameEvent {
    GameEvent::Press(Press {
        target: Some(target),
        copy: Some(now),
    })
}

#[test]
fn the_item_of_a_hotkey_pressed_before_the_game_was_left_only_shows_in_the_main_window() {
    let mut overlay = Overlay::default();
    let now = Instant::now();

    // Alt+Tab right after Ctrl+D, as the hotkey tells them.
    assert!(overlay.told(press(target(4557, 966), now), now));
    assert!(!overlay.told(GameEvent::GameLeft, now));

    assert!(!overlay.waiting());
    assert!(!overlay.copied(Some(now), Closing::OnClick));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn a_hotkey_pressed_once_back_in_the_game_opens_it_again() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.told(press(target(4557, 966), now), now);
    overlay.copied(Some(now), Closing::OnClick);

    // Alt+Tab, then Ctrl+D once back, as the hotkey tells them.
    let later = now + Duration::from_secs(3);
    assert!(!overlay.told(GameEvent::GameLeft, later));
    assert_eq!(overlay.shown(), None);
    assert!(overlay.told(press(target(3000, 400), later), later));

    assert!(overlay.copied(Some(later), Closing::OnClick));
    assert_eq!(overlay.shown(), Some(target(3000, 400)));
}

#[test]
fn a_click_before_the_window_was_drawn_closes_it() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);

    overlay.clicked(Point { x: 4000, y: 500 }, None);
    assert_eq!(overlay.shown(), None);
}

#[test]
fn each_opening_has_its_own_number() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    assert_eq!(overlay.opened(), None);
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);
    let first = overlay.opened();

    // Opened again on another item, without closing in between.
    let later = now + Duration::from_millis(500);
    overlay.hotkey(Some(target(3000, 400)), Some(later), later);
    overlay.copied(Some(later), Closing::OnClick);

    assert!(first.is_some());
    assert!(overlay.opened().is_some());
    assert_ne!(overlay.opened(), first);
}

#[test]
fn esc_closes_it() {
    let mut overlay = Overlay::default();
    let now = Instant::now();
    overlay.hotkey(Some(target(4557, 966)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);

    overlay.escaped();

    assert_eq!(overlay.shown(), None);
    assert_eq!(overlay.opened(), None);
}

// Closing by moving away (`specs.md`, Closing by moving away): the item of the inventory of the
// owner's game, the window left of the inventory, 300 high, from (3812, 966) to (4232, 1266).

/// Where the hotkey is pressed.
const ITEM: Point = Point { x: 4557, y: 966 };
/// In the game, 55 px from the item: within the radius of 105 px.
const BY_THE_ITEM: Point = Point { x: 4600, y: 1000 };
/// In the game, halfway from the item to the window: past the radius, in the funnel.
const ON_THE_WAY: Point = Point { x: 4394, y: 1041 };
const IN_THE_WINDOW: Point = Point { x: 4000, y: 1100 };
/// In the game, away from the item and from the window.
const AWAY: Point = Point { x: 4800, y: 700 };

const GRACE_MS: u64 = 250;

fn ms(milliseconds: u64) -> Duration {
    Duration::from_millis(milliseconds)
}

/// A window that closes when the pointer moves away, opened by the hotkey on [`ITEM`] at `now`,
/// and where it is drawn.
fn opened_by_the_hotkey(now: Instant) -> (Overlay, Option<ScreenRect>) {
    let mut overlay = Overlay::default();
    overlay.hotkey(Some(target(ITEM.x, ITEM.y)), Some(now), now);
    overlay.copied(Some(now), Closing::ByMovingAway);
    (overlay, Some(target(ITEM.x, ITEM.y).place(420, 300)))
}

/// The same window, once the pointer went in it at `now`.
fn entered(now: Instant) -> (Overlay, Option<ScreenRect>) {
    let (mut overlay, window) = opened_by_the_hotkey(now);
    overlay.moved(IN_THE_WINDOW, window, now);
    (overlay, window)
}

/// The same window, once a click in it pinned it.
fn pinned(now: Instant) -> (Overlay, Option<ScreenRect>) {
    let (mut overlay, window) = opened_by_the_hotkey(now);
    overlay.clicked(IN_THE_WINDOW, window);
    (overlay, window)
}

/// The presses watched with the veil over [`GAME`], the window over the game drawn at `window`.
fn with_veil(window: Option<ScreenRect>) -> Watched {
    Watched::PressesWithVeil(VeilZone { game: GAME, window })
}

#[test]
fn opened_by_the_hotkey_it_stays_while_the_pointer_stays_by_the_item() {
    let now = Instant::now();
    let (mut overlay, window) = opened_by_the_hotkey(now);

    overlay.moved(BY_THE_ITEM, window, now + ms(100));

    assert!(overlay.shown().is_some());
    // However long: no grace runs for a pointer that never went in the window.
    assert_eq!(
        overlay.close_once_left(now + Duration::from_secs(3600)),
        None
    );
    assert!(overlay.shown().is_some());
}

#[test]
fn opened_by_the_hotkey_it_closes_once_the_pointer_moves_away() {
    let now = Instant::now();
    let (mut overlay, window) = opened_by_the_hotkey(now);

    overlay.moved(AWAY, window, now + ms(100));

    assert_eq!(overlay.shown(), None);
}

#[test]
fn the_pointer_going_to_the_window_keeps_it_open() {
    let now = Instant::now();
    let (mut overlay, window) = opened_by_the_hotkey(now);

    overlay.moved(ON_THE_WAY, window, now + ms(100));
    assert!(overlay.shown().is_some());
    overlay.moved(Point { x: 4233, y: 1116 }, window, now + ms(200));
    assert!(overlay.shown().is_some());
    overlay.moved(IN_THE_WINDOW, window, now + ms(300));
    assert!(overlay.shown().is_some());
}

#[test]
fn the_zone_follows_the_window_as_it_grows() {
    // Its offers arrived: 600 high, it moved up, from 840 to 1440. Before its near edge, 166 px
    // above the item: past the funnel of the window 300 high, in the one of the window that
    // grew.
    let above = Point { x: 4233, y: 800 };
    let now = Instant::now();
    let grown = Some(target(ITEM.x, ITEM.y).place(420, 600));

    let (mut overlay, window) = opened_by_the_hotkey(now);
    overlay.moved(above, window, now + ms(100));
    assert_eq!(overlay.shown(), None);

    let (mut overlay, _) = opened_by_the_hotkey(now);
    overlay.moved(above, grown, now + ms(100));
    assert!(overlay.shown().is_some());
}

#[test]
fn a_move_before_the_window_was_drawn_keeps_it_within_the_radius_only() {
    let now = Instant::now();
    let (mut overlay, _) = opened_by_the_hotkey(now);

    overlay.moved(BY_THE_ITEM, None, now + ms(10));
    assert!(overlay.shown().is_some());
    overlay.moved(ON_THE_WAY, None, now + ms(20));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn once_entered_it_closes_250_ms_after_the_pointer_left_it() {
    let now = Instant::now();
    let (mut overlay, window) = entered(now);
    let left = now + ms(1000);

    overlay.moved(AWAY, window, left);

    assert!(overlay.shown().is_some());
    assert_eq!(
        overlay.close_once_left(left + ms(GRACE_MS - 1)),
        Some(ms(1))
    );
    assert!(overlay.shown().is_some());
    assert_eq!(overlay.close_once_left(left + ms(GRACE_MS)), None);
    assert_eq!(overlay.shown(), None);
}

#[test]
fn once_entered_the_zone_around_the_item_no_longer_keeps_it() {
    let now = Instant::now();
    let (mut overlay, window) = entered(now);
    let left = now + ms(1000);

    overlay.moved(BY_THE_ITEM, window, left);

    assert_eq!(overlay.close_once_left(left + ms(GRACE_MS)), None);
    assert_eq!(overlay.shown(), None);
}

#[test]
fn the_pointer_back_in_the_window_before_the_end_of_the_grace_keeps_it() {
    let now = Instant::now();
    let (mut overlay, window) = entered(now);
    let left = now + ms(1000);
    overlay.moved(AWAY, window, left);

    overlay.moved(IN_THE_WINDOW, window, left + ms(200));

    assert_eq!(overlay.close_once_left(left + ms(GRACE_MS)), None);
    assert!(overlay.shown().is_some());
    // Left again, the grace starts again.
    let left_again = left + ms(5000);
    overlay.moved(AWAY, window, left_again);
    assert_eq!(
        overlay.close_once_left(left_again + ms(GRACE_MS - 1)),
        Some(ms(1))
    );
    assert_eq!(overlay.close_once_left(left_again + ms(GRACE_MS)), None);
    assert_eq!(overlay.shown(), None);
}

#[test]
fn the_grace_counts_from_the_move_that_left_the_window() {
    let now = Instant::now();
    let (mut overlay, window) = entered(now);
    let left = now + ms(1000);
    overlay.moved(ON_THE_WAY, window, left);

    // Still out of it, farther.
    overlay.moved(AWAY, window, left + ms(200));

    assert_eq!(overlay.close_once_left(left + ms(GRACE_MS)), None);
    assert_eq!(overlay.shown(), None);
}

#[test]
fn a_click_in_it_pins_it_wherever_the_pointer_goes() {
    let now = Instant::now();
    for (mut overlay, window) in [opened_by_the_hotkey(now), entered(now)] {
        overlay.clicked(IN_THE_WINDOW, window);

        overlay.moved(AWAY, window, now + ms(1000));
        assert_eq!(
            overlay.close_once_left(now + Duration::from_secs(3600)),
            None
        );
        assert!(overlay.shown().is_some());
    }
}

#[test]
fn a_click_in_it_during_the_grace_pins_it() {
    // The pointer back in the window and pressed within a tick: on Windows, the press is told
    // before the move.
    let now = Instant::now();
    let (mut overlay, window) = entered(now);
    let left = now + ms(1000);
    overlay.moved(AWAY, window, left);

    overlay.clicked(IN_THE_WINDOW, window);

    assert_eq!(overlay.close_once_left(left + ms(GRACE_MS)), None);
    assert!(overlay.shown().is_some());
}

#[test]
fn a_press_told_by_the_thread_is_a_click_and_a_move_is_a_move() {
    let now = Instant::now();
    // By the item, where a move keeps the window and a click, in the game, closes it.
    let (mut overlay, window) = opened_by_the_hotkey(now);

    overlay.pointer_told(PointerEvent::Move(BY_THE_ITEM), window, now + ms(100));
    assert!(overlay.shown().is_some());
    overlay.pointer_told(PointerEvent::Press(BY_THE_ITEM), window, now + ms(200));
    assert_eq!(overlay.shown(), None);

    // Away from it, where a move closes it; in it, where a press pins it.
    let (mut overlay, window) = opened_by_the_hotkey(now);
    overlay.pointer_told(PointerEvent::Move(AWAY), window, now + ms(100));
    assert_eq!(overlay.shown(), None);
    let (mut overlay, window) = opened_by_the_hotkey(now);
    overlay.pointer_told(PointerEvent::Press(IN_THE_WINDOW), window, now + ms(100));
    assert!(!overlay.moving_away_closes());
    assert!(overlay.shown().is_some());
}

#[test]
fn a_turn_of_the_wheel_in_it_pins_it_as_a_click_does() {
    let now = Instant::now();
    // Before the thread of the pointer told that it is in the window, and after.
    for (mut overlay, window) in [opened_by_the_hotkey(now), entered(now)] {
        overlay.scrolled();

        assert_eq!(overlay.watched(window), Some(with_veil(window)));
        overlay.moved(AWAY, window, now + ms(100));
        assert_eq!(overlay.close_once_left(now + ms(100 + 2 * GRACE_MS)), None);
        assert!(overlay.shown().is_some());
        overlay.clicked(AWAY, window);
        assert_eq!(overlay.shown(), None);
    }
}

#[test]
fn a_turn_of_the_wheel_during_the_grace_pins_it() {
    let now = Instant::now();
    let (mut overlay, window) = entered(now);
    overlay.moved(AWAY, window, now + ms(100));

    overlay.scrolled();

    assert_eq!(overlay.close_once_left(now + ms(100 + GRACE_MS)), None);
    assert!(overlay.shown().is_some());
}

#[test]
fn a_turn_of_the_wheel_changes_nothing_closed_or_with_the_setting_off() {
    let now = Instant::now();
    let mut closed = Overlay::default();
    closed.scrolled();
    assert_eq!(closed.shown(), None);

    let mut overlay = Overlay::default();
    overlay.hotkey(Some(target(ITEM.x, ITEM.y)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);
    overlay.scrolled();
    assert_eq!(overlay.watched(None), Some(Watched::Presses));
    assert!(overlay.shown().is_some());
}

#[test]
fn while_it_is_pinned_the_veil_covers_the_game() {
    let now = Instant::now();
    assert_eq!(pinned(now).0.veil(), Some(GAME));
    // Pinned by a turn of the wheel as by a click.
    let (mut overlay, _) = entered(now);
    overlay.scrolled();
    assert_eq!(overlay.veil(), Some(GAME));

    assert_eq!(Overlay::default().veil(), None);
    assert_eq!(opened_by_the_hotkey(now).0.veil(), None);
    assert_eq!(entered(now).0.veil(), None);
    // Its setting off, a click in it pins nothing: the click outside it reaches the game.
    let mut overlay = Overlay::default();
    overlay.hotkey(Some(target(ITEM.x, ITEM.y)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);
    overlay.clicked(IN_THE_WINDOW, Some(target(ITEM.x, ITEM.y).place(420, 300)));
    assert!(overlay.shown().is_some());
    assert_eq!(overlay.veil(), None);
}

#[test]
fn the_veil_goes_once_the_window_is_no_longer_pinned() {
    let now = Instant::now();

    let (mut overlay, window) = pinned(now);
    overlay.clicked(AWAY, window);
    assert_eq!(overlay.veil(), None);

    let (mut overlay, _) = pinned(now);
    overlay.escaped();
    assert_eq!(overlay.veil(), None);

    let (mut overlay, _) = pinned(now);
    overlay.game_left();
    assert_eq!(overlay.veil(), None);
}

#[test]
fn pinned_a_click_on_the_veil_closes_it_and_gives_the_active_window_back_to_the_game() {
    // A click outside it, in the game: the veil takes it, so that the desktop sees none and
    // activates nothing.
    let (mut overlay, window) = pinned(Instant::now());

    overlay.clicked(AWAY, window);

    assert_eq!(overlay.shown(), None);
    assert!(overlay.take_back_to_game());
}

#[test]
fn pinned_a_click_out_of_the_game_leaves_the_active_window_to_the_desktop() {
    // On the first screen, left of the game, which the veil doesn't cover: the main window, or
    // another application, which the desktop activates.
    let on_the_other_screen = Point { x: 1300, y: 700 };
    let (mut overlay, window) = pinned(Instant::now());

    overlay.clicked(on_the_other_screen, window);

    assert_eq!(overlay.shown(), None);
    assert!(!overlay.take_back_to_game());
}

#[test]
fn pinned_the_hotkey_closes_it_at_once_then_its_item_opens_it_there() {
    // On another item, on the left half of the game: right of the stash.
    let other = target(2860, 500);
    let now = Instant::now();
    let later = now + ms(5000);
    let (mut overlay, _) = pinned(now);

    // At the press, before any item: the veil gone, the game sees the pointer again.
    overlay.hotkey(Some(other), Some(later), later);
    assert_eq!(overlay.shown(), None);
    assert_eq!(overlay.veil(), None);
    // Closed by a key, with the game the active window for its copy: nothing to give back.
    assert!(!overlay.take_back_to_game());

    assert!(overlay.copied(Some(later), Closing::ByMovingAway));
    assert_eq!(overlay.shown(), Some(other));
    // Opened, not pinned: it closes again once the pointer moves away.
    assert_eq!(overlay.veil(), None);
    assert!(overlay.moving_away_closes());
}

#[test]
fn before_it_is_pinned_the_hotkey_keeps_it_until_its_item() {
    // No veil hides the pointer from the game: the window moves without closing.
    let now = Instant::now();
    let later = now + ms(5000);
    let (mut overlay, _) = entered(now);

    overlay.hotkey(Some(target(2860, 500)), Some(later), later);

    assert_eq!(overlay.shown(), Some(target(ITEM.x, ITEM.y)));
}

#[test]
fn pinned_the_hotkey_on_an_empty_cell_leaves_it_closed() {
    let now = Instant::now();
    let later = now + ms(5000);
    let (mut overlay, _) = pinned(now);

    overlay.hotkey(Some(target(2860, 500)), Some(later), later);
    assert_eq!(overlay.expire(later + FORGOTTEN_AFTER + ms(1)), None);

    assert_eq!(overlay.shown(), None);
}

#[test]
fn pinned_a_hotkey_that_couldnt_prepare_the_clipboard_closes_it_too() {
    // Its keys leave all the same: the game must see the pointer.
    let now = Instant::now();
    let (mut overlay, _) = pinned(now);

    overlay.hotkey(Some(target(2860, 500)), None, now + ms(5000));

    assert_eq!(overlay.shown(), None);
}

#[test]
fn pinned_esc_taken_from_the_game_closes_it_and_its_veil() {
    let now = Instant::now();
    let (mut overlay, _) = pinned(now);

    // Not a press of the hotkey.
    assert!(!overlay.told(GameEvent::Esc, now + ms(5000)));

    assert_eq!(overlay.shown(), None);
    assert_eq!(overlay.veil(), None);
    // As Esc on a single screen: the game is the active window again where it wasn't.
    assert!(overlay.take_back_to_game());
}

#[test]
fn before_it_is_pinned_esc_taken_from_the_game_closes_nothing() {
    // Taken while the window was pinned, told once another item opened it again.
    let now = Instant::now();
    for (mut overlay, _) in [opened_by_the_hotkey(now), entered(now)] {
        assert!(!overlay.told(GameEvent::Esc, now + ms(100)));

        assert!(overlay.shown().is_some());
        assert!(!overlay.take_back_to_game());
    }
    // And with no window open.
    let mut overlay = Overlay::default();
    overlay.told(GameEvent::Esc, now);
    assert_eq!(overlay.shown(), None);
}

#[test]
fn a_click_in_the_game_closes_it_before_it_is_pinned_too() {
    let now = Instant::now();
    // By the item, where the pointer alone would keep it.
    let (mut overlay, window) = opened_by_the_hotkey(now);
    overlay.clicked(BY_THE_ITEM, window);
    assert_eq!(overlay.shown(), None);

    let (mut overlay, window) = entered(now);
    overlay.clicked(AWAY, window);
    assert_eq!(overlay.shown(), None);
}

#[test]
fn the_game_left_closes_it_in_each_state() {
    let now = Instant::now();
    for (mut overlay, _) in [opened_by_the_hotkey(now), entered(now), pinned(now)] {
        overlay.game_left();

        assert_eq!(overlay.shown(), None);
    }
}

#[test]
fn the_hotkey_on_another_item_opens_it_there_as_any_hotkey_does() {
    let now = Instant::now();
    let later = now + ms(5000);
    // An item of the stash; the window right of the stash, its near edge at 3448.
    let other = target(2860, 500);
    for (mut overlay, _) in [opened_by_the_hotkey(now), entered(now), pinned(now)] {
        overlay.hotkey(Some(other), Some(later), later);
        overlay.copied(Some(later), Closing::ByMovingAway);
        let window = Some(other.place(420, 300));

        assert_eq!(overlay.shown(), Some(other));
        // Around the new item, the pointer keeps it; where the first one is, it closes it.
        overlay.moved(Point { x: 2900, y: 530 }, window, later + ms(100));
        assert!(overlay.shown().is_some());
        overlay.moved(BY_THE_ITEM, window, later + ms(200));
        assert_eq!(overlay.shown(), None);
    }
}

#[test]
fn its_setting_off_it_stays_wherever_the_pointer_goes_until_a_click_outside_it() {
    let now = Instant::now();
    let mut overlay = Overlay::default();
    overlay.hotkey(Some(target(ITEM.x, ITEM.y)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);
    let window = Some(target(ITEM.x, ITEM.y).place(420, 300));

    overlay.moved(AWAY, window, now + ms(100));
    overlay.moved(IN_THE_WINDOW, window, now + ms(200));
    overlay.moved(AWAY, window, now + ms(300));

    assert_eq!(
        overlay.close_once_left(now + Duration::from_secs(3600)),
        None
    );
    assert!(overlay.shown().is_some());
    overlay.clicked(AWAY, window);
    assert_eq!(overlay.shown(), None);
}

#[test]
fn left_without_a_click_the_game_gets_the_active_window_back_once() {
    let now = Instant::now();

    // The pointer moved away from the item.
    let (mut overlay, window) = opened_by_the_hotkey(now);
    assert!(!overlay.take_back_to_game());
    overlay.moved(AWAY, window, now + ms(100));
    assert!(overlay.take_back_to_game());
    assert!(!overlay.take_back_to_game(), "told once");

    // The pointer left the window for longer than the grace.
    let (mut overlay, window) = entered(now);
    overlay.moved(AWAY, window, now + ms(100));
    assert!(!overlay.take_back_to_game(), "still open");
    overlay.close_once_left(now + ms(100 + GRACE_MS));
    assert!(overlay.take_back_to_game());

    // Esc, in each state.
    for (mut overlay, _) in [opened_by_the_hotkey(now), entered(now), pinned(now)] {
        overlay.escaped();
        assert!(overlay.take_back_to_game());
    }
    // Esc once it is closed gives nothing back.
    let mut closed = Overlay::default();
    closed.escaped();
    assert!(!closed.take_back_to_game());
}

#[test]
fn closed_by_a_click_or_the_game_left_the_active_window_stays_where_it_went() {
    let now = Instant::now();

    let (mut overlay, window) = opened_by_the_hotkey(now);
    overlay.clicked(AWAY, window);
    assert_eq!(overlay.shown(), None);
    assert!(!overlay.take_back_to_game());

    let (mut overlay, _) = entered(now);
    overlay.game_left();
    assert!(!overlay.take_back_to_game());

    // An item copied with Ctrl+C, which only shows in the main window.
    let (mut overlay, _) = opened_by_the_hotkey(now);
    overlay.copied(None, Closing::ByMovingAway);
    assert_eq!(overlay.shown(), None);
    assert!(!overlay.take_back_to_game());

    let (mut overlay, _) = pinned(now);
    overlay.turn_off();
    assert!(!overlay.take_back_to_game());
}

#[test]
fn the_line_of_the_status_bar_knows_while_moving_away_closes_it() {
    let now = Instant::now();
    assert!(!Overlay::default().moving_away_closes());
    assert!(opened_by_the_hotkey(now).0.moving_away_closes());
    assert!(entered(now).0.moving_away_closes());
    assert!(!pinned(now).0.moving_away_closes());

    // Its setting off.
    let mut overlay = Overlay::default();
    overlay.hotkey(Some(target(ITEM.x, ITEM.y)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);
    assert!(!overlay.moving_away_closes());
}

#[test]
fn each_opening_closes_as_its_setting_says_then() {
    let now = Instant::now();
    let later = now + ms(5000);
    let open = |overlay: &mut Overlay, at: Instant, closing| {
        overlay.hotkey(Some(target(ITEM.x, ITEM.y)), Some(at), at);
        overlay.copied(Some(at), closing);
    };

    // Its setting on.
    let (mut overlay, window) = opened_by_the_hotkey(now);
    overlay.moved(AWAY, window, now + ms(100));
    assert_eq!(overlay.shown(), None);
    // Turned off since: the next window stays wherever the pointer goes.
    open(&mut overlay, later, Closing::OnClick);
    overlay.moved(AWAY, window, later + ms(100));
    assert!(overlay.shown().is_some());

    // Turned on while that window is open: it stays, until it opens again on another item.
    let last = later + ms(5000);
    overlay.moved(AWAY, window, later + ms(200));
    assert!(overlay.shown().is_some());
    open(&mut overlay, last, Closing::ByMovingAway);
    overlay.moved(AWAY, window, last + ms(100));
    assert_eq!(overlay.shown(), None);
}

#[test]
fn the_moves_of_the_pointer_are_watched_only_while_one_can_close_it() {
    let now = Instant::now();
    let closed = Overlay::default();
    assert_eq!(closed.watched(None), None);

    let moves = Some(Watched::PressesAndMoves { opening: 1 });
    let (overlay, window) = opened_by_the_hotkey(now);
    assert_eq!(overlay.watched(window), moves);
    let (mut overlay, window) = entered(now);
    assert_eq!(overlay.watched(window), moves);
    overlay.moved(AWAY, window, now + ms(100));
    assert_eq!(overlay.watched(window), moves);
    overlay.close_once_left(now + ms(100 + GRACE_MS));
    assert_eq!(overlay.watched(window), None);

    // Its setting off.
    let mut overlay = Overlay::default();
    overlay.hotkey(Some(target(ITEM.x, ITEM.y)), Some(now), now);
    overlay.copied(Some(now), Closing::OnClick);
    assert_eq!(overlay.watched(window), Some(Watched::Presses));
}

#[test]
fn opened_again_on_another_item_the_moves_are_asked_for_anew() {
    // The pointer may have stopped away from the new item before its window opens: no move
    // would tell it, unless the thread is asked again where the pointer is.
    let now = Instant::now();
    let (mut overlay, window) = opened_by_the_hotkey(now);
    let first = overlay.watched(window);
    overlay.moved(BY_THE_ITEM, window, now + ms(100));
    assert_eq!(overlay.watched(window), first, "the same opening");

    let later = now + ms(500);
    overlay.hotkey(Some(target(3000, 400)), Some(later), later);
    assert_eq!(overlay.watched(window), first, "its item not there yet");
    overlay.copied(Some(later), Closing::ByMovingAway);

    assert_eq!(
        overlay.watched(window),
        Some(Watched::PressesAndMoves { opening: 2 })
    );
}

#[test]
fn pinned_its_presses_are_watched_with_where_the_veil_is() {
    let now = Instant::now();
    let (mut overlay, window) = pinned(now);
    assert_eq!(overlay.watched(window), Some(with_veil(window)));

    // Where the window is drawn now: its content grew.
    let grown = Some(target(ITEM.x, ITEM.y).place(420, 500));
    assert_ne!(grown, window);
    assert_eq!(overlay.watched(grown), Some(with_veil(grown)));

    // No veil once it is no longer pinned: closed by a click on it.
    overlay.clicked(AWAY, grown);
    assert_eq!(overlay.watched(grown), None);
}

#[test]
fn the_veil_is_the_game_but_for_the_window_over_it() {
    let window = target(ITEM.x, ITEM.y).place(420, 300);
    let veil = VeilZone {
        game: GAME,
        window: Some(window),
    };

    assert!(veil.contains(AWAY));
    assert!(!veil.contains(IN_THE_WINDOW));
    // Its corners, and the first pixels out of it.
    let last = Point {
        x: window.x + window.width - 1,
        y: window.y + window.height - 1,
    };
    assert!(!veil.contains(last));
    assert!(veil.contains(Point {
        x: last.x + 1,
        ..last
    }));
    assert!(veil.contains(Point {
        y: last.y + 1,
        ..last
    }));
    // On the first screen, left of the game.
    assert!(!veil.contains(Point { x: 1300, y: 700 }));
    assert!(veil.contains(Point { x: GAME.x, y: 0 }));
    assert!(!veil.contains(Point {
        x: GAME.x - 1,
        y: 0
    }));
}

#[test]
fn before_the_window_is_drawn_the_veil_is_the_whole_game() {
    let veil = VeilZone {
        game: GAME,
        window: None,
    };

    assert!(veil.contains(IN_THE_WINDOW));
    assert!(veil.contains(AWAY));
    assert!(!veil.contains(Point { x: 1300, y: 700 }));
}
