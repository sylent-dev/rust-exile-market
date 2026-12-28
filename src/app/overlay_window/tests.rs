use egui::{Context, Modifiers, vec2};

use super::*;
use crate::hotkey::{GameEvent, Press};
use crate::overlay::Point;

/// A frame of egui with `events`, `content` drawing it.
fn egui_frame(
    ctx: &Context,
    time: f64,
    events: Vec<egui::Event>,
    content: impl FnMut(&mut egui::Ui),
) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            vec2(420.0, 300.0),
        )),
        time: Some(time),
        events,
        ..Default::default()
    };
    crate::ui::fixtures::run_frame(ctx, input, content);
}

fn key(key: Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

/// After Tab (the map of the game), Tab then Space (its dodge), then 1 (a flask): whether a
/// widget has the keyboard, whether the button was pressed, the text of the field; only Esc
/// left to the frames when `keep`.
fn after_game_keys(keep: bool) -> (bool, bool, String) {
    let ctx = Context::default();
    let mut text = String::new();
    let mut clicked = false;
    let frames = [
        vec![],
        vec![key(Key::Tab)],
        vec![key(Key::Tab), key(Key::Space)],
        vec![key(Key::Num1), egui::Event::Text("1".to_owned())],
    ];
    for (at, events) in (0_u32..).zip(frames) {
        egui_frame(&ctx, f64::from(at) * 0.2, events, |ui| {
            if keep {
                keep_only_esc(ui);
            }
            clicked |= ui.button("Search").clicked();
            ui.text_edit_singleline(&mut text);
        });
    }
    let focused = ctx.memory(egui::Memory::focused).is_some();
    (focused, clicked, text)
}

#[test]
fn the_keys_of_the_game_neither_move_the_keyboard_nor_press_nor_type() {
    assert_eq!(after_game_keys(true), (false, false, String::new()));
    // What egui does with them otherwise.
    assert_ne!(after_game_keys(false), (false, false, String::new()));
}

#[test]
fn esc_leaves_a_field_before_the_frame_reads_it() {
    let ctx = Context::default();
    let mut text = String::new();
    let field = egui::Id::NULL.with("field");
    let mut draw = |ui: &mut egui::Ui| {
        ui.add(egui::TextEdit::singleline(&mut text).id(field));
    };
    egui_frame(&ctx, 0.0, vec![], &mut draw);
    ctx.memory_mut(|memory| memory.request_focus(field));
    egui_frame(&ctx, 0.2, vec![], &mut draw);
    assert!(ctx.text_edit_focused());

    // So the window reads whether a field was edited at the last frame
    // (`Activation::escape_closes`): this one already left it, its Esc still there.
    let mut seen = None;
    egui_frame(&ctx, 0.4, vec![key(Key::Escape)], |ui| {
        seen = Some((
            ui.ctx().text_edit_focused(),
            ui.input(|input| input.key_pressed(Key::Escape)),
        ));
        draw(ui);
    });

    assert_eq!(seen, Some((false, true)));
}

/// Whether the frame of the window sees a turn of the wheel among `events`, the keys of the
/// game taken out of it first, as on a single screen.
fn sees_the_wheel(events: Vec<egui::Event>) -> bool {
    let mut turned = false;
    egui_frame(&Context::default(), 0.0, events, |ui| {
        keep_only_esc(ui);
        turned = wheel_turned(ui);
    });
    turned
}

#[test]
fn a_frame_tells_the_turn_of_the_wheel_and_nothing_else_as_one() {
    let wheel = crate::ui::fixtures::wheel(egui::MouseWheelUnit::Line, vec2(0.0, -1.0));
    let over = egui::Event::PointerMoved(egui::pos2(100.0, 100.0));

    assert!(sees_the_wheel(vec![over.clone(), wheel]));
    // The pointer over it, a key of the game, a click (told by the thread of the pointer).
    assert!(!sees_the_wheel(vec![
        over,
        key(Key::Space),
        crate::ui::fixtures::pointer_press(egui::pos2(100.0, 100.0)),
    ]));
    assert!(!sees_the_wheel(vec![]));
}

#[test]
fn esc_is_taken_from_the_game_only_while_the_window_is_pinned_and_the_keyboard_the_games() {
    assert!(takes_escape(true, false, false));
    // Opened or entered, Esc is the game's.
    assert!(!takes_escape(false, false, false));
    // A field edited: Esc leaves it, in the window.
    assert!(!takes_escape(true, true, false));
    // A single screen: Esc comes to the window, the active one.
    assert!(!takes_escape(true, false, true));
}

#[test]
fn paints_while_hidden_only_for_the_window_over_the_game_and_a_hidden_main_window() {
    assert!(paint_while_hidden(true, Some(false)));
    assert!(!paint_while_hidden(true, Some(true)));
    assert!(!paint_while_hidden(true, None));
    assert!(!paint_while_hidden(false, Some(false)));
}

#[test]
fn the_window_is_as_high_as_the_game_until_it_is_laid_out_then_as_its_content() {
    // The pointer on the left half of a game 1000 pixels high: right of its stash, 616 pixels
    // wide; on a screen of 2 pixels per point.
    let target = Target {
        pointer: Point { x: 100, y: 200 },
        game: ScreenRect {
            x: 0,
            y: 0,
            width: 2000,
            height: 1000,
        },
    };

    assert_eq!(
        place(Some(target), None, 2.0),
        Some(ScreenRect {
            x: 616,
            y: 0,
            width: 840,
            height: 1000,
        })
    );
    assert_eq!(
        place(Some(target), Some(300.0), 2.0),
        Some(ScreenRect {
            x: 616,
            y: 200,
            width: 840,
            // (300 + 28) × 2.
            height: 656,
        })
    );
    assert_eq!(place(None, Some(300.0), 2.0), None);
}

/// The window opened by the hotkey on an item of the inventory of a game of 2560 × 1440, the
/// pointer moving away closing it: left of the inventory, its near edge at 1672.
fn opened_by_the_hotkey(now: Instant) -> Overlay {
    let target = Target {
        pointer: Point { x: 1997, y: 966 },
        game: ScreenRect {
            x: 0,
            y: 0,
            width: 2560,
            height: 1440,
        },
    };
    let mut overlay = Overlay::default();
    let press = Press {
        target: Some(target),
        copy: Some(now),
    };
    overlay.told(GameEvent::Press(press), now);
    overlay.copied(Some(now), Closing::ByMovingAway);
    overlay
}

/// The window opened by the hotkey, drawn once with the item before, `height_before` points
/// high, its own item `height` points high; then what the pointer did, `event`.
fn after_its_first_frame(height_before: f32, height: f32, event: PointerEvent) -> Overlay {
    let now = Instant::now();
    let mut overlay = opened_by_the_hotkey(now);
    let drawn = place(overlay.shown(), Some(height_before), 1.0);
    let next = place(overlay.shown(), Some(height), 1.0);
    overlay.pointer_told(event, judged_at(event, drawn, next), now);
    overlay
}

#[test]
fn a_move_is_judged_where_the_item_just_drawn_is_about_to_show() {
    // By the top of the taller of the two items, away from the other one.
    let by_the_taller = PointerEvent::Move(Point { x: 1700, y: 600 });

    let taller = after_its_first_frame(300.0, 900.0, by_the_taller);
    assert!(taller.shown().is_some());
    let shorter = after_its_first_frame(900.0, 300.0, by_the_taller);
    assert_eq!(shorter.shown(), None);
}

#[test]
fn a_press_is_judged_where_the_window_was_drawn() {
    // In the taller of the two items, above the other one.
    let in_the_taller = PointerEvent::Press(Point { x: 1500, y: 600 });

    let shorter = after_its_first_frame(900.0, 300.0, in_the_taller);
    assert!(shorter.is_pinned());
    let taller = after_its_first_frame(300.0, 900.0, in_the_taller);
    assert_eq!(taller.shown(), None);
}

#[test]
fn the_window_opens_moves_and_closes_without_being_created_again() {
    let at = |x| {
        Some(ScreenRect {
            x,
            y: 100,
            width: 840,
            height: 600,
        })
    };
    // Created hidden with the first frame, as eframe keeps it.
    let mut window = viewport_builder(None, false, 1.0);

    // Opened before it is laid out, laid out, moved to another item on another screen, closed
    // (its height kept until it opens again).
    let created_again: Vec<bool> = [
        viewport_builder(at(10), false, 1.0),
        viewport_builder(at(10), true, 1.0),
        viewport_builder(at(900), true, 1.5),
        viewport_builder(None, true, 1.5),
    ]
    .into_iter()
    .map(|frame| window.patch(frame).1)
    .collect();

    assert_eq!(created_again, [false; 4]);
}

#[test]
fn the_window_shows_once_laid_out_and_hides_where_it_was() {
    let place = Some(ScreenRect {
        x: 10,
        y: 100,
        width: 840,
        height: 600,
    });
    let mut window = viewport_builder(None, false, 1.0);

    // Opened before it is laid out, laid out, closed.
    let commands: Vec<Vec<ViewportCommand>> = [
        viewport_builder(place, false, 1.0),
        viewport_builder(place, true, 1.0),
        viewport_builder(None, true, 1.0),
    ]
    .into_iter()
    .map(|frame| window.patch(frame).0)
    .collect();

    assert_eq!(
        commands,
        [
            vec![
                ViewportCommand::OuterPosition(pos2(10.0, 100.0)),
                ViewportCommand::InnerSize(vec2(420.0, 600.0)),
            ],
            vec![ViewportCommand::Visible(true)],
            vec![ViewportCommand::Visible(false)],
        ]
    );
}

#[test]
fn a_window_told_unfocused_when_it_shows_loses_no_keyboard() {
    use egui::Event::WindowFocused;
    // Probe 26a2: winit tells the focus again when the window is mapped, then the keyboard
    // it took.
    assert_eq!(
        loses_focus(false, &[WindowFocused(false), WindowFocused(true)]),
        (false, true)
    );
    assert_eq!(loses_focus(false, &[WindowFocused(false)]), (false, false));
    // Only a window that had the keyboard loses it.
    assert_eq!(loses_focus(true, &[WindowFocused(false)]), (true, false));
    assert_eq!(
        loses_focus(false, &[WindowFocused(true), WindowFocused(false)]),
        (true, false)
    );
    assert_eq!(loses_focus(true, &[]), (false, true));
}
