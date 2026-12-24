//! The hotkey registered under Windows only while the game is the foreground window, on the
//! thread of the window, which also tells the window when the game is left.

use std::sync::mpsc::Receiver;

use global_hotkey::GlobalHotKeyManager;

use super::follow_foreground;
use crate::hotkey::{EventSender, GameEvent, Shortcut, grab};

/// PROBE: Esc alone.
pub fn escape() -> global_hotkey::hotkey::HotKey {
    global_hotkey::hotkey::HotKey::new(None, global_hotkey::hotkey::Code::Escape)
}

/// The hotkey registered only while the game is the foreground window, on the thread of the
/// window (Windows registers it only for a window of the thread that calls it), followed by
/// [`crate::hotkey::PriceCheckHotkey::follow_game`], which tells the window when the game is left
/// too.
pub struct InGame {
    /// The hotkeys of the system, heard by a hidden window of the thread of the window.
    manager: GlobalHotKeyManager,
    /// The foreground window, read by a thread of its own; none once it can't be followed.
    foreground: Option<Receiver<grab::Foreground>>,
    follow: grab::ForegroundFollow,
    /// Tells the window when the game is left for another window.
    events: EventSender,
    /// PROBE: Esc is registered.
    escape: std::cell::Cell<bool>,
}

impl InGame {
    /// Starts following the foreground window, the window woken through `events` at each change,
    /// and told through them when the game is left; when it can't be followed, the key is
    /// registered for every window. The hotkey `on` or off.
    pub fn start(
        manager: GlobalHotKeyManager,
        shortcut: Shortcut,
        on: bool,
        events: EventSender,
    ) -> Self {
        let woken = events.clone();
        let foreground = follow_foreground(move || woken.wake())
            .inspect_err(|error| {
                log::warn!("The price-check hotkey can't follow the game window: {error}");
            })
            .ok();
        let mut follow = grab::ForegroundFollow::new(on, shortcut);
        if foreground.is_none() {
            follow.lose();
        }
        let mut in_game = Self {
            manager,
            foreground,
            follow,
            events,
            escape: std::cell::Cell::new(false),
        };
        // At once when the key falls back to every window; otherwise the first window told
        // follows.
        in_game.follow(false);
        in_game
    }

    /// Takes in the changes of the foreground window, then registers or unregisters the key for
    /// the active window they and `main_focused` make, and tells the window when the game is
    /// left for it: on this thread, as each press is, so after the presses told so far.
    pub fn follow(&mut self, main_focused: bool) {
        if let Some(foreground) = &self.foreground {
            loop {
                match foreground.try_recv() {
                    Ok(window) => self.follow.told(window),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        log::warn!("The price-check hotkey can't follow the game window any more");
                        self.foreground = None;
                        self.follow.lose();
                        break;
                    }
                }
            }
        }
        let (manager, hotkey) = (&self.manager, self.follow.keys().hotkey());
        let followed = self.follow.follow(
            main_focused,
            || manager.register(hotkey),
            || manager.unregister(hotkey),
        );
        if followed.leaves_game {
            self.events.send(GameEvent::GameLeft);
        }
    }

    /// Turns the hotkey on or off at once.
    pub fn turn(&mut self, on: bool) {
        let (manager, hotkey) = (&self.manager, self.follow.keys().hotkey());
        self.follow.turn(
            on,
            || manager.register(hotkey),
            || manager.unregister(hotkey),
        );
    }

    /// Replaces its keys at once; the keys of the grab after the change, the previous ones when
    /// they couldn't be released.
    pub fn change_keys(&mut self, keys: Shortcut) -> Shortcut {
        let (manager, previous) = (&self.manager, self.follow.keys().hotkey());
        self.follow.change_keys(
            keys,
            || manager.register(keys.hotkey()),
            || manager.unregister(previous),
        );
        self.follow.keys()
    }

    /// PROBE: registers Esc while `wanted`.
    pub fn take_escape(&self, wanted: bool) {
        if self.escape.replace(wanted) == wanted {
            return;
        }
        let escape = escape();
        let done = if wanted {
            self.manager.register(escape)
        } else {
            self.manager.unregister(escape)
        };
        log::info!("PROBE: Esc taken from the game: {wanted}, {done:?}");
    }

    /// Whether its key couldn't be grabbed the last time it was tried.
    pub fn taken(&self) -> bool {
        self.follow.taken()
    }
}
