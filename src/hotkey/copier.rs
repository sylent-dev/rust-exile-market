//! A press of the hotkey becomes a copy: the handler of the hotkey events sends the keys of
//! the copy to the game, the clipboard prepared before them, and tells the window where the
//! press was made. The same handler hears Esc while the application takes it from the game,
//! and tells the window of its press.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use global_hotkey::{GlobalHotKeyEvent, HotKeyState};

use super::{EventSender, GameEvent, OnTheirWay, Press, SharedShortcut, Shortcut, escape, system};
use crate::clipboard::CopyMarker;

/// A press on its way, counted twice while it lives: once for its keys, given back when it is
/// dropped, once more for the window, given back when the window receives it
/// ([`super::PriceCheckHotkey::receive`]), or when it is dropped without being told. Dropped also
/// when the copy panics, so that the window over the game is never left waiting.
pub struct OnItsWay<'a> {
    count: &'a AtomicUsize,
    told: bool,
}

impl<'a> OnItsWay<'a> {
    /// A press on its way, added twice to `count`.
    pub fn new(count: &'a AtomicUsize) -> Self {
        count.fetch_add(2, Ordering::SeqCst);
        Self { count, told: false }
    }

    /// The press is told to the window, which gives its count back once it receives it.
    pub fn told(&mut self) {
        self.told = true;
    }
}

impl Drop for OnItsWay<'_> {
    fn drop(&mut self) {
        let back = if self.told { 1 } else { 2 };
        self.count.fetch_sub(back, Ordering::SeqCst);
    }
}

/// What a press of the hotkey copies with, kept by the handler of the hotkey events: the keys of
/// the copy, the clipboard prepared before them, what tells and wakes the window, and the count
/// of the presses on their way.
pub struct Copier {
    copy_sender: system::CopySender,
    marker: CopyMarker,
    events: EventSender,
    on_their_way: OnTheirWay,
}

impl Copier {
    /// What copies with the keys of `copy_sender`, the clipboard prepared by `marker`, the window
    /// told and woken through `events`, each press counted in `on_their_way`.
    pub fn new(
        copy_sender: system::CopySender,
        marker: CopyMarker,
        events: EventSender,
        on_their_way: OnTheirWay,
    ) -> Self {
        Self {
            copy_sender,
            marker,
            events,
            on_their_way,
        }
    }

    /// Copies the item under the pointer with `shortcut`, counted among the presses on their way
    /// until the window receives it, which is woken once told.
    fn copy(&mut self, shortcut: Shortcut) {
        let Self {
            copy_sender,
            marker,
            events,
            on_their_way,
        } = self;
        // Counted before the active window changes, until its keys are sent and the window
        // received it.
        let mut on_its_way = OnItsWay::new(on_their_way);
        copy_sender.send_copy(
            shortcut,
            // Once the keys are sure to leave: a copy that doesn't leave would leave the marker in
            // place of the item of the player.
            || marker.before_copy(),
            |target, copy| {
                // The application stopped listening: nothing left to tell, and no window to give
                // the count of the press back (the guard gives both).
                if events.send(GameEvent::Press(Press { target, copy })) {
                    on_its_way.told();
                }
            },
        );
    }

    /// Becomes the handler of the hotkey events, which copies at a press of the keys `keys`
    /// holds while the hotkey is `on` ([`copies_at`]), and tells the window of a press of Esc
    /// taken from the game, the hotkey on or off: the game would take it at its press too, and
    /// its release tells nothing. Once: `global-hotkey` keeps the first handler set.
    pub fn listen(self, on: Arc<AtomicBool>, keys: SharedShortcut) {
        let events = self.events.clone();
        let copier = Mutex::new(self);
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if escape::is_escape(event) {
                if event.state == HotKeyState::Pressed {
                    events.send(GameEvent::Esc);
                }
                return;
            }
            let shortcut = *keys.lock().unwrap_or_else(PoisonError::into_inner);
            if copies_at(event, shortcut, on.load(Ordering::Relaxed)) {
                copier
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .copy(shortcut);
            }
        }));
    }
}

/// Whether `event` sends the copy, the hotkey of `keys` turned `on` or off: a press of these keys
/// only, so that a press of the previous ones still on its way once they are replaced is ignored;
/// at the press or at the release of D, as each system lets the keys sent reach the game; none
/// while the hotkey is off.
fn copies_at(event: GlobalHotKeyEvent, keys: Shortcut, on: bool) -> bool {
    on && event.id == keys.hotkey().id() && event.state == system::SENT_AT
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An event of the hotkey of `keys`, in `state`.
    fn event(keys: &str, state: HotKeyState) -> GlobalHotKeyEvent {
        let keys: Shortcut = keys.parse().expect("keys the hotkey can have");
        GlobalHotKeyEvent {
            id: keys.hotkey().id(),
            state,
        }
    }

    /// The state of the key at which the copy isn't sent.
    fn not_sent_at() -> HotKeyState {
        match system::SENT_AT {
            HotKeyState::Pressed => HotKeyState::Released,
            HotKeyState::Released => HotKeyState::Pressed,
        }
    }

    #[test]
    fn a_press_told_is_on_its_way_until_its_keys_are_sent_and_the_window_received_it() {
        let count = AtomicUsize::new(0);
        let mut on_its_way = OnItsWay::new(&count);
        on_its_way.told();
        // The window received it (`PriceCheckHotkey::receive`), the keys not sent yet.
        count.fetch_sub(1, Ordering::SeqCst);
        assert_eq!(count.load(Ordering::SeqCst), 1);

        drop(on_its_way);

        assert_eq!(count.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_press_never_told_is_no_longer_on_its_way_once_given_up() {
        let count = AtomicUsize::new(0);

        drop(OnItsWay::new(&count));

        assert_eq!(count.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_copy_that_panics_leaves_no_press_on_its_way() {
        let count = AtomicUsize::new(0);

        let panicked = std::panic::catch_unwind(|| {
            let _on_its_way = OnItsWay::new(&count);
            panic!("the copy failed");
        });

        assert!(panicked.is_err());
        assert_eq!(count.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_press_of_the_keys_copies() {
        let ctrl_g = "Ctrl+G".parse().unwrap();
        assert!(copies_at(event("Ctrl+G", system::SENT_AT), ctrl_g, true));
    }

    #[test]
    fn a_press_of_the_previous_keys_still_on_its_way_copies_nothing() {
        let ctrl_g = "Ctrl+G".parse().unwrap();
        assert!(!copies_at(event("Ctrl+D", system::SENT_AT), ctrl_g, true));
    }

    #[test]
    fn the_other_state_of_the_key_copies_nothing() {
        let ctrl_d = Shortcut::default();
        assert!(!copies_at(event("Ctrl+D", not_sent_at()), ctrl_d, true));
    }

    #[test]
    fn the_hotkey_off_copies_nothing() {
        let ctrl_d = Shortcut::default();
        assert!(!copies_at(event("Ctrl+D", system::SENT_AT), ctrl_d, false));
    }
}
