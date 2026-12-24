//! The window over the game on Windows: the presses of the mouse and the place of the pointer
//! told to the pointer watch ([`super::PointerWatch`], [`mouse_hook`]), which takes the click on
//! the veil from the game, the focus given back to the game after a click in the window, kept
//! while one of its fields is edited ([`super::game_focus`]), and the window of the veil shown
//! while the window is pinned ([`veil`]), through the safe Win32 calls of `winsafe`.

use std::sync::{Mutex, PoisonError};

use winsafe::HWND;

use super::Overlay;
use super::game_focus::{self, Desktop, Frame, GameFocus, KeyboardBack};

mod mouse_hook;
mod veil;

pub(super) use self::mouse_hook::pointer_source;
pub use self::veil::Veil;

/// The game, shared with the price-check hotkey, which gives it the focus back before its copy
/// while a field of the window over the game is edited ([`give_keyboard_back`]). A static
/// rather than an `Arc` given to both: the hotkey starts with the same signature on every
/// system, and the handle of the game, which can't be copied without `unsafe` (`raw_copy` of
/// `winsafe`), stays in one place. The window over the game and the hotkey, on the thread of the
/// window, take it in turn ([`with_game`]).
static GAME: Mutex<Game> = Mutex::new(Game {
    window: None,
    keyboard_held: false,
});

/// What the window over the game and the hotkey share of the game ([`GAME`]).
struct Game {
    /// The foreground window while the window over the game showed without the focus: the
    /// game, where the hotkey was pressed.
    window: Option<HWND>,
    /// The window over the game has the focus while one of its fields is edited.
    keyboard_held: bool,
}

/// Runs `f` with the game, the lock released before it returns: never call Windows within `f`,
/// since a call that sends messages to the windows of this thread (activating a window) could
/// have their handling take the lock again.
fn with_game<R>(f: impl FnOnce(&mut Game) -> R) -> R {
    f(&mut GAME.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Whether `window` belongs to this application.
pub fn is_ours(window: &HWND) -> bool {
    let (_, process) = window.GetWindowThreadProcessId();
    process == std::process::id()
}

/// At the price-check hotkey, before the keys of its copy: gives the focus back to the game
/// while a field of the window over the game is edited ([`game_focus::give_keyboard_back`]).
pub fn give_keyboard_back() -> KeyboardBack {
    let held = with_game(|game| std::mem::take(&mut game.keyboard_held));
    game_focus::give_keyboard_back(&mut WindowsDesktop, held)
}

/// The windows of Windows, the game remembered in [`GAME`].
struct WindowsDesktop;

impl Desktop for WindowsDesktop {
    fn foreground_is_ours(&mut self) -> bool {
        HWND::GetForegroundWindow().is_some_and(|window| is_ours(&window))
    }

    fn remember_game(&mut self) {
        if let Some(window) = HWND::GetForegroundWindow().filter(|window| !is_ours(window)) {
            with_game(|game| game.window = Some(window));
        }
    }

    /// Allowed while this application has the foreground, as after a click in its window.
    fn activate_game(&mut self) -> bool {
        // Taken out of the lock while Windows activates it.
        let Some(window) = with_game(|game| game.window.take()) else {
            return false;
        };
        let given = window.IsWindow() && window.SetForegroundWindow();
        // Unless another game was seen meanwhile.
        with_game(|game| {
            game.window.get_or_insert(window);
        });
        given
    }
}

/// The keyboard of the window over the game on Windows: the game keeps it, given back after each
/// click in the window, except while one of its fields is edited.
pub struct KeyboardFocus {
    game: GameFocus<WindowsDesktop>,
    /// The window has the focus while one of its fields is edited.
    held: bool,
}

impl Default for KeyboardFocus {
    fn default() -> Self {
        Self::new()
    }
}

impl KeyboardFocus {
    /// The keyboard left to the game, no field edited yet.
    #[must_use]
    pub fn new() -> Self {
        Self {
            game: GameFocus::new(WindowsDesktop),
            held: false,
        }
    }

    /// Follows `overlay`, the window over the game, at each frame, once it took in what happened
    /// since the last one: left without a click that the desktop sees (a click on the veil,
    /// which the hook of the mouse takes from the game), the game gets the foreground back when
    /// the window has it ([`GameFocus::back_to_game`]).
    pub fn follow_overlay(&mut self, overlay: &mut Overlay) {
        if overlay.take_back_to_game() {
            self.game.back_to_game();
        }
    }

    /// Whether the window has the keyboard, which [`Self::give_back`] followed during the frame:
    /// a click in a field took it already.
    pub fn follow(&mut self, _editing: bool) -> bool {
        self.held
    }

    /// The window over the game has the keyboard: it has the focus, and one of its fields is
    /// edited.
    #[must_use]
    pub fn held(&self) -> bool {
        self.held
    }

    /// At each frame of the window over the game, once its content is drawn: gives the focus
    /// back to the game once a click in the window took it and its buttons are released, unless
    /// the click opens a link, the browser then coming to the front, or one of its fields is
    /// edited, until it is left.
    pub fn give_back(&mut self, frame: Frame) {
        self.game.follow(frame);
        let held = frame.holds_keyboard();
        with_game(|game| game.keyboard_held = held);
        if held && !self.held {
            log::info!("The window over the game took the keyboard");
        }
        self.held = held;
    }
}
