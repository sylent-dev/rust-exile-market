//! Esc taken from the game while the window over the game is pinned (`specs.md`, Closing by
//! moving away). On two screens, the game keeps the keyboard: left to it, Esc would close its
//! panels while the window and its veil stay. The application grabs the key as it grabs the
//! price-check hotkey, only while the window asks for it, and tells the window of each press
//! through the events of the game ([`super::GameEvent::Esc`]), which closes it.
//!
//! Without the system, so that the rules are tested: the grab and the release come as closures.

#[cfg(target_os = "linux")]
use std::fmt::Display;

use global_hotkey::GlobalHotKeyEvent;
use global_hotkey::hotkey::{Code, HotKey};

/// Esc alone, as the hotkeys of the system grab it: with Ctrl, Shift, Alt or Super held, the
/// key stays the game's.
pub fn hotkey() -> HotKey {
    HotKey::new(None, Code::Escape)
}

/// Whether `event` is of Esc, its press or its release, rather than of the price-check hotkey.
pub fn is_escape(event: GlobalHotKeyEvent) -> bool {
    event.id == hotkey().id()
}

/// Whether Esc is grabbed, followed each time the window over the game asks for it, or no
/// longer does.
#[cfg(target_os = "linux")]
#[derive(Debug, Default)]
pub struct EscapeGrab {
    held: bool,
}

#[cfg(target_os = "linux")]
impl EscapeGrab {
    /// Takes Esc with `grab` when it is `wanted`, and gives it back with `release` when it no
    /// longer is; nothing when it is so already. A grab that fails (the key taken by another
    /// application) leaves Esc to the game, and is tried again the next time it is wanted; a
    /// release that fails keeps the key taken, and is tried again the next time it isn't.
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
    #[cfg(target_os = "linux")]
    use std::cell::RefCell;

    use global_hotkey::HotKeyState;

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

    /// Follows `wanted` with a grab and a release that write themselves in `calls`, in order
    /// (`true` for a grab), and fail or not.
    #[cfg(target_os = "linux")]
    fn followed(grab: &mut EscapeGrab, wanted: bool, fails: bool, calls: &RefCell<Vec<bool>>) {
        let answer = |call: bool| {
            calls.borrow_mut().push(call);
            if fails { Err("refused") } else { Ok(()) }
        };
        grab.follow(wanted, || answer(true), || answer(false));
    }

    #[cfg(target_os = "linux")]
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

    #[cfg(target_os = "linux")]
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

    #[cfg(target_os = "linux")]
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
