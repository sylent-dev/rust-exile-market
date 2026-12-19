use super::*;
use crate::language::Language;
use crate::ui::fixtures::{click_frames, wheel};
use egui::{Event, RawInput};

/// The button, at the top left of the window.
const BUTTON: Rect = Rect {
    min: pos2(200.0, 100.0),
    max: pos2(280.0, 122.0),
};

/// Draws the list alone, one frame per call, with a clock that goes past the animations.
struct Window {
    ctx: Context,
    i18n: Translator,
    time: std::cell::Cell<f64>,
    /// The keys of the hotkey.
    chosen: Shortcut,
}

impl Window {
    fn new() -> Self {
        Self::with(Shortcut::default())
    }

    /// The keys of the hotkey `chosen`.
    fn with(chosen: Shortcut) -> Self {
        let ctx = Context::default();
        crate::ui::install(&ctx);
        Self {
            ctx,
            i18n: Translator::new(Language::English),
            time: std::cell::Cell::new(0.0),
            chosen,
        }
    }

    fn frame(&self, open: bool, events: Vec<Event>) -> Option<HotkeyListAction> {
        // Past the animation of a frame, and short of the longest click.
        self.time.set(self.time.get() + 0.2);
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(420.0, 720.0))),
            time: Some(self.time.get()),
            events,
            ..Default::default()
        };
        let list = HotkeyList::new(self.chosen, &self.i18n);
        let mut action = None;
        crate::ui::fixtures::run_frame(&self.ctx, input, |ui| {
            let button = ui.interact(BUTTON, button_id(), Sense::click());
            action = list.show(ui.ctx(), &button, open);
        });
        action
    }

    /// The action of `keys` pressed one per frame, the list opened from the keyboard (the
    /// button having it).
    fn keys(&self, keys: &[Key]) -> Option<HotkeyListAction> {
        self.frame(false, vec![]);
        self.ctx
            .memory_mut(|memory| memory.request_focus(button_id()));
        self.frame(true, vec![]);
        self.frame(true, vec![]);
        keys.iter()
            .map(|&key| self.frame(true, vec![press(key)]))
            .last()
            .flatten()
    }

    /// Whether the button has the keyboard.
    fn button_focused(&self) -> bool {
        self.ctx.memory(|memory| memory.has_focus(button_id()))
    }

    /// The actions of a click at `at`, the list `open`, after it finished moving.
    fn click(&self, open: bool, at: Pos2) -> Vec<Option<HotkeyListAction>> {
        self.frame(open, vec![]);
        self.frame(open, vec![]);
        click_frames(at)
            .map(|events| self.frame(open, events))
            .into()
    }
}

fn button_id() -> Id {
    Id::NULL.with("button")
}

fn press(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

/// The middle of the row `index` from the top, near the right edge of the list, which is the
/// right edge of the button.
fn row(index: f32) -> Pos2 {
    pos2(
        BUTTON.right() - 20.0,
        BUTTON.bottom() + GAP_UNDER_BUTTON + LIST_PADDING + (index + 0.5) * ROW_HEIGHT,
    )
}

#[test]
fn a_click_on_keys_chooses_them() {
    let actions = Window::new().click(true, row(2.0));

    assert_eq!(
        actions.last(),
        Some(&Some(HotkeyListAction::Choose(Shortcut::CHOICES[2])))
    );
}

#[test]
fn a_click_outside_closes_the_list() {
    let actions = Window::new().click(true, pos2(200.0, 600.0));

    assert_eq!(actions.last(), Some(&Some(HotkeyListAction::Close)));
}

#[test]
fn the_wheel_closes_the_list() {
    let window = Window::new();
    window.frame(true, vec![]);
    window.frame(true, vec![]);
    let wheel = wheel(egui::MouseWheelUnit::Line, vec2(0.0, -1.0));

    assert_eq!(
        window.frame(true, vec![Event::PointerMoved(pos2(40.0, 600.0)), wheel]),
        Some(HotkeyListAction::Close)
    );
}

#[test]
fn a_closed_list_takes_no_click() {
    let actions = Window::new().click(false, row(0.0));

    assert_eq!(actions, [None, None, None]);
}

#[test]
fn the_keyboard_starts_on_the_chosen_keys_and_the_arrows_go_from_row_to_row() {
    let window = Window::new();
    assert_eq!(
        window.keys(&[Key::Enter]),
        Some(HotkeyListAction::Choose(Shortcut::CHOICES[0]))
    );

    let window = Window::new();
    assert_eq!(
        window.keys(&[Key::ArrowDown, Key::ArrowDown, Key::Enter]),
        Some(HotkeyListAction::Choose(Shortcut::CHOICES[2]))
    );
}

#[test]
fn the_arrows_stop_at_the_first_and_the_last_rows() {
    let window = Window::new();
    assert_eq!(
        window.keys(&[Key::ArrowUp, Key::ArrowLeft, Key::Enter]),
        Some(HotkeyListAction::Choose(Shortcut::CHOICES[0]))
    );

    let window = Window::new();
    let mut keys = vec![Key::ArrowDown; Shortcut::CHOICES.len() + 2];
    keys.push(Key::Enter);
    assert_eq!(
        window.keys(&keys),
        Some(HotkeyListAction::Choose(*Shortcut::CHOICES.last().unwrap()))
    );
}

#[test]
fn keys_written_by_hand_start_the_keyboard_on_the_first_row() {
    let window = Window::with("Ctrl+Shift+D".parse().unwrap());
    assert_eq!(
        window.keys(&[Key::ArrowUp, Key::Enter]),
        Some(HotkeyListAction::Choose(Shortcut::CHOICES[0]))
    );
}

#[test]
fn escape_gives_the_keyboard_back_to_the_button() {
    let window = Window::new();
    window.keys(&[Key::ArrowDown]);
    assert!(!window.button_focused());

    // egui takes the keyboard away at Escape, before the list closes in that same frame.
    window.frame(false, vec![press(Key::Escape)]);
    assert!(window.button_focused());
}

#[test]
fn keys_chosen_with_enter_give_the_keyboard_back_to_the_button() {
    let window = Window::new();
    assert_eq!(
        window.keys(&[Key::ArrowDown, Key::Enter]),
        Some(HotkeyListAction::Choose(Shortcut::CHOICES[1]))
    );

    window.frame(false, vec![]);
    assert!(window.button_focused());
}

#[test]
fn a_list_opened_with_the_mouse_leaves_the_button_unlit_once_closed() {
    let window = Window::new();
    // A click on the chosen keys, which the pointer leaves the keyboard on.
    let actions = window.click(true, row(0.0));
    assert_eq!(
        actions.last(),
        Some(&Some(HotkeyListAction::Choose(Shortcut::CHOICES[0])))
    );

    window.frame(false, vec![]);
    assert!(!window.button_focused());
}

#[test]
fn a_list_forgotten_open_doesnt_fade_out_and_starts_on_the_chosen_keys_again() {
    let window = Window::new();
    // Opened from the keyboard: a row has it.
    window.keys(&[]);
    // The chevron turned down, as the button draws it over an open list.
    window.ctx.animate_bool_with_time(chevron_id(), true, 0.0);
    forget(&window.ctx);

    // Read without moving: no time passes in an endless animation.
    let value = |id| window.ctx.animate_bool_with_time(id, true, f32::INFINITY);
    assert_eq!(value(shown_id()), 0.0);
    assert_eq!(value(chevron_id()), 0.0);
    // Forgotten open: the keyboard doesn't go back to the button, which would stay lit.
    window.frame(false, vec![]);
    assert!(!window.button_focused());
    // Opened again: the keyboard on the chosen keys, Enter chooses them.
    assert_eq!(
        window.keys(&[Key::Enter]),
        Some(HotkeyListAction::Choose(Shortcut::CHOICES[0]))
    );
}

#[test]
fn the_list_grows_with_its_longest_row_from_its_narrowest() {
    let window = Window::new();
    window.frame(true, vec![]);
    let rows = |language| {
        HotkeyList::new(Shortcut::default(), &Translator::new(language)).rows(&window.ctx)
    };

    let english = rows(Language::English);
    assert_eq!(english.len(), Shortcut::CHOICES.len());
    assert_eq!(english[0].note.as_deref(), Some("Default"));
    assert!(english[1..].iter().all(|row| row.note.is_none()));
    assert!(english.iter().all(|row| row.width < LIST_MIN_WIDTH));
    assert_eq!(list_width(&english), LIST_MIN_WIDTH);
    // "Par défaut" is longer than "Default".
    let french = rows(Language::French);
    assert!(french[0].width > english[0].width);
    let mut long = rows(Language::French);
    long[0].width = LIST_MIN_WIDTH + 30.0;
    assert_eq!(list_width(&long), LIST_MIN_WIDTH + 30.0);
}
