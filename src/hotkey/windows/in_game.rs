//! The hotkey registered under Windows only while the game is the foreground window, on the
//! thread of the window, which also tells the window when the game is left, and registers Esc
//! while the window over the game asks for it ([`crate::hotkey::escape`]).

use std::sync::mpsc::Receiver;

use global_hotkey::GlobalHotKeyManager;

use super::follow_foreground;
use crate::hotkey::escape::{self, Asked, EscapeGrab};
use crate::hotkey::{EventSender, GameEvent, Shortcut, grab};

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
    /// What the window over the game asked last of Esc: registered at each change only.
    escape_asked: Asked,
    /// Esc, taken from the game while the window over the game asks for it.
    escape: EscapeGrab,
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
            escape_asked: Asked::default(),
            escape: EscapeGrab::default(),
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

    /// Takes Esc from the game while `wanted`, and gives it back otherwise, at once: Windows
    /// registers it on this thread, as the hotkey, for every window, so only while the window
    /// over the game asks for it. Asked at each frame, carried out at each change.
    pub fn follow_escape(&mut self, wanted: bool) {
        if !self.escape_asked.changes(wanted) {
            return;
        }
        let manager = &self.manager;
        self.escape.follow(
            wanted,
            || manager.register(escape::hotkey()),
            || manager.unregister(escape::hotkey()),
        );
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

    /// Whether its key couldn't be grabbed the last time it was tried.
    pub fn taken(&self) -> bool {
        self.follow.taken()
    }
}
