//! Esc taken from the game while the window over the game is pinned (`specs.md`, Closing by
//! moving away). Where the game keeps the keyboard (two screens on Linux; on Windows, unless a
//! field of the window is edited), Esc left to it would close its panels while the window and
//! its veil stay. The application grabs the key as it grabs the price-check hotkey, only while
//! the window asks for it, and tells the window of each press through the events of the game
//! ([`super::GameEvent::Esc`]), which closes it.
//!
//! Without the system, so that the rules are tested: the grab and the release come as closures,
//! carried out by a thread of its own under X11, where they wait for `global-hotkey`, and at
//! once on Windows, on the thread of the window.

use std::fmt::Display;

use global_hotkey::hotkey::{Code, HotKey};
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};

/// Esc alone, as the hotkeys of the system grab it: with Ctrl, Shift, Alt or Super held, the
/// key stays the game's.
pub fn hotkey() -> HotKey {
    HotKey::new(None, Code::Escape)
}

/// Whether `event` is of Esc, its press or its release, rather than of the price-check hotkey.
pub fn is_escape(event: GlobalHotKeyEvent) -> bool {
    event.id == hotkey().id()
}

/// Whether `event` is the press of Esc, which the window is told of: the game would take the
/// key at its press too. Its release tells nothing.
pub fn is_press(event: GlobalHotKeyEvent) -> bool {
    is_escape(event) && event.state == HotKeyState::Pressed
}

/// What the window over the game asks of Esc, at each of its frames: the system is told of each
/// change only, so that a grab or a release that failed is tried again at the next change, not
/// at each frame.
#[derive(Debug, Default)]
pub struct Asked {
    wanted: bool,
}

impl Asked {
    /// Whether `wanted` changes what was asked last, which it replaces.
    pub fn changes(&mut self, wanted: bool) -> bool {
        std::mem::replace(&mut self.wanted, wanted) != wanted
    }
}

/// Whether Esc is grabbed, followed each time the window over the game asks for it, or no
/// longer does.
#[derive(Debug, Default)]
pub struct EscapeGrab {
    held: bool,
}

impl EscapeGrab {
    /// Takes Esc with `grab` when it is `wanted`, and gives it back with `release` when it no
    /// longer is; nothing when it is so already. A grab that fails (the key taken by another
    /// application) leaves Esc to the game, and is tried again the next time it is wanted. A
    /// release that fails keeps the key taken, and is only tried again once the key, wanted
    /// again meanwhile, no longer is: after the next pin, since this is asked at each change
    /// only ([`Asked`]). `global-hotkey` 0.9.0 fails to release a key under X11 only when it
    /// can no longer read its keycode, the connection lost, where the X server gave the key
    /// back already (`unregister_hotkey` in its `src/platform_impl/x11/mod.rs`); on Windows,
    /// when `UnregisterHotKey` refuses (`unregister` in its `src/platform_impl/windows/mod.rs`;
    /// both read on 2026-12-24). That function frees a key "registered by the calling thread",
    /// as the thread of the window, which registers Esc and releases it, is; Microsoft Learn
    /// lists no case where it refuses, and none is known that leaves the key taken.
    pub fn follow<E: Display>(
        &mut self,
        wanted: bool,
        grab: impl FnOnce() -> Result<(), E>,
        release: impl FnOnce() -> Result<(), E>,
    ) {
        if wanted == self.held {
            return;
        }
        if wanted {
            match grab() {
                Ok(()) => {
                    self.held = true;
                    log::info!("Esc is taken from the game while the window over it is pinned");
                }
                Err(error) => log::warn!("Esc can't be taken from the game: {error}"),
            }
        } else {
            match release() {
                Ok(()) => {
                    self.held = false;
                    log::info!("Esc is given back to the game");
                }
                Err(error) => log::warn!("Esc can't be given back to the game: {error}"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::hotkey::Shortcut;

    #[test]
    fn the_press_and_the_release_of_esc_are_of_esc_and_those_of_the_hotkey_arent() {
        for state in [HotKeyState::Pressed, HotKeyState::Released] {
            let id = hotkey().id();
            assert!(is_escape(GlobalHotKeyEvent { id, state }));
            let id = Shortcut::default().hotkey().id();
            assert!(!is_escape(GlobalHotKeyEvent { id, state }));
        }
    }

    #[test]
    fn the_window_is_told_of_the_press_of_esc_only() {
        let esc = hotkey().id();
        let ctrl_d = Shortcut::default().hotkey().id();
        let event = |id, state| GlobalHotKeyEvent { id, state };

        assert!(is_press(event(esc, HotKeyState::Pressed)));
        // Its release, taken from the game with its press, closes nothing more.
        assert!(!is_press(event(esc, HotKeyState::Released)));
        assert!(!is_press(event(ctrl_d, HotKeyState::Pressed)));
    }

    #[test]
    fn of_what_is_asked_at_each_frame_only_a_change_is_told() {
        let mut asked = Asked::default();

        // Not pinned, pinned for three frames, closed for two, pinned again.
        let told: Vec<_> = [false, true, true, true, false, false, true]
            .into_iter()
            .filter(|&wanted| asked.changes(wanted))
            .collect();

        assert_eq!(told, [true, false, true]);
    }

    #[test]
    fn a_grab_that_fails_isnt_tried_again_at_each_frame() {
        // As Windows carries it out, at each frame of the pinned window: once, then once more
        // at the next pin.
        let mut asked = Asked::default();
        let mut grab = EscapeGrab::default();
        let calls = RefCell::default();

        for wanted in [true, true, true, false, false, true, true] {
            if asked.changes(wanted) {
                followed(&mut grab, wanted, true, &calls);
            }
        }

        assert_eq!(*calls.borrow(), [true, true]);
    }

    /// Follows `wanted` with a grab and a release that write themselves in `calls`, in order
    /// (`true` for a grab), and fail or not.
    fn followed(grab: &mut EscapeGrab, wanted: bool, fails: bool, calls: &RefCell<Vec<bool>>) {
        let answer = |call: bool| {
            calls.borrow_mut().push(call);
            if fails { Err("refused") } else { Ok(()) }
        };
        grab.follow(wanted, || answer(true), || answer(false));
    }

    #[test]
    fn esc_is_grabbed_once_while_it_is_wanted_and_released_once_after() {
        let mut grab = EscapeGrab::default();
        let calls = RefCell::default();

        // Never wanted: nothing to release.
        followed(&mut grab, false, false, &calls);
        assert_eq!(*calls.borrow(), [false; 0]);

        followed(&mut grab, true, false, &calls);
        followed(&mut grab, true, false, &calls);
        assert_eq!(*calls.borrow(), [true]);

        followed(&mut grab, false, false, &calls);
        followed(&mut grab, false, false, &calls);
        assert_eq!(*calls.borrow(), [true, false]);
    }

    #[test]
    fn a_grab_that_fails_leaves_nothing_to_release_and_is_tried_again() {
        let mut grab = EscapeGrab::default();
        let calls = RefCell::default();

        followed(&mut grab, true, true, &calls);
        followed(&mut grab, false, false, &calls);
        assert_eq!(*calls.borrow(), [true]);

        followed(&mut grab, true, false, &calls);
        followed(&mut grab, false, false, &calls);
        assert_eq!(*calls.borrow(), [true, true, false]);
    }

    #[test]
    fn a_release_that_fails_keeps_the_key_taken_and_is_tried_again() {
        let mut grab = EscapeGrab::default();
        let calls = RefCell::default();
        followed(&mut grab, true, false, &calls);

        followed(&mut grab, false, true, &calls);
        // Still taken: not grabbed twice.
        followed(&mut grab, true, false, &calls);
        followed(&mut grab, false, false, &calls);

        assert_eq!(*calls.borrow(), [true, false, false]);
    }
}
