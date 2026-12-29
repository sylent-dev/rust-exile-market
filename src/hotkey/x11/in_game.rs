//! The hotkey grabbed under X11 only while the game is the active window, followed by a thread
//! of its own, which also tells the window when the game is left.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use global_hotkey::GlobalHotKeyManager;

use super::active_window::follow_active_window;
use super::escape::EscapeKey;
use super::system_hotkeys::SystemHotkeys;
use crate::hotkey::{EventSender, GameEvent, Shortcut, grab};

/// The hotkeys of the system, shared on Linux with the thread that grabs the key while the game is
/// the active window, which stops at the next change of the active window once they are dropped.
type SharedHotkeys = Arc<SystemHotkeys>;

/// The grab of the key, shared on Linux between the thread that follows the active window and the
/// thread of the window, which turns the hotkey on or off and reads whether its key is taken.
/// Held across the grab and the release, which wait for the thread of `global-hotkey`, so that
/// whether the hotkey is on, its key held and its failure change together; never locked by the
/// handler of the hotkey events, nor while calling out (the wake of the window).
type SharedGrab = Arc<Mutex<grab::Grab>>;

/// The hotkey grabbed only while the game is the active window, followed by a thread of its own
/// until it is dropped.
pub struct InGame {
    hotkeys: SharedHotkeys,
    grab: SharedGrab,
    /// [`grab::Grab::taken`], written under the lock of the grab and read by each frame without
    /// it: the follow thread holds the lock while `global-hotkey` answers, up to 50 ms an order,
    /// two for a grab refused, which is released.
    taken: SharedTaken,
    /// Esc, taken from the game while the window over the game asks for it.
    escape: EscapeKey,
}

/// Whether the key is taken, published on Linux by whoever changes the grab.
type SharedTaken = Arc<AtomicBool>;

impl InGame {
    /// Starts following the active window, the hotkey `on` or off: the window is told through
    /// `events` when the game is left, and woken when its key becomes taken or free.
    pub fn start(
        manager: GlobalHotKeyManager,
        shortcut: Shortcut,
        on: bool,
        events: EventSender,
    ) -> Self {
        let hotkeys = Arc::new(SystemHotkeys::new(manager));
        let grab = Arc::new(Mutex::new(grab::Grab::new(on, shortcut)));
        let taken = SharedTaken::default();
        grab_in_game(&hotkeys, &grab, &taken, events);
        let escape = EscapeKey::start(&hotkeys);
        Self {
            hotkeys,
            grab,
            taken,
            escape,
        }
    }

    /// Takes Esc from the game while `wanted`, and gives it back otherwise, without waiting
    /// for it.
    pub fn follow_escape(&mut self, wanted: bool) {
        self.escape.follow(wanted);
    }

    /// Turns the hotkey on or off at once.
    pub fn turn(&mut self, on: bool) {
        let hotkeys = &self.hotkeys;
        let mut grab = self.lock();
        let hotkey = grab.keys().hotkey();
        grab.turn(on, || hotkeys.grab(hotkey), || hotkeys.release(hotkey));
        self.taken.store(grab.taken(), Ordering::Relaxed);
    }

    /// Replaces its keys at once; the keys of the grab after the change, the previous ones when
    /// they couldn't be released.
    pub fn change_keys(&mut self, keys: Shortcut) -> Shortcut {
        let hotkeys = &self.hotkeys;
        let mut grab = self.lock();
        let previous = grab.keys().hotkey();
        grab.change_keys(
            keys,
            || hotkeys.grab(keys.hotkey()),
            || hotkeys.release(previous),
        );
        self.taken.store(grab.taken(), Ordering::Relaxed);
        grab.keys()
    }

    /// The grab, held by the thread of the window (see [`SharedGrab`]).
    fn lock(&self) -> std::sync::MutexGuard<'_, grab::Grab> {
        self.grab.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether its key couldn't be grabbed the last time it was tried.
    pub fn taken(&self) -> bool {
        self.taken.load(Ordering::Relaxed)
    }
}

/// Grabs the keys of `grab` only while the game is the active window, followed on a thread of its
/// own until `hotkeys` is dropped, so that Ctrl+D stays to the other windows; the window is told
/// through `events` when the game is left for another window ([`grab::leaves_game`]), which
/// closes the window over the game, and woken when its key becomes taken or free, which it
/// tells. When the X server can't be reached, the hotkey stays off, written to the log; when
/// the desktop doesn't tell its active window, it is grabbed for every window.
fn grab_in_game(
    hotkeys: &SharedHotkeys,
    grab: &SharedGrab,
    taken: &SharedTaken,
    events: EventSender,
) {
    let hotkeys = Arc::downgrade(hotkeys);
    let grab = Arc::clone(grab);
    let taken = Arc::clone(taken);
    let mut last_active = grab::LastActive::default();
    let followed = follow_active_window(move |active| {
        let Some(hotkeys) = hotkeys.upgrade() else {
            return false;
        };
        // Told before the key is released, which waits for `global-hotkey`: the window over the
        // game closes at once. A press heard meanwhile is told after it.
        if last_active.told(active) == grab::ActiveChange::GameLeft {
            events.send(GameEvent::GameLeft);
        }
        // The window woken once the grab is released (see `SharedGrab`).
        let changed = {
            let mut grab = grab.lock().unwrap_or_else(PoisonError::into_inner);
            // The keys of the moment: the player may have replaced them.
            let hotkey = grab.keys().hotkey();
            grab.follow(active, || hotkeys.grab(hotkey), || hotkeys.release(hotkey));
            let now = grab.taken();
            taken.swap(now, Ordering::Relaxed) != now
        };
        if changed {
            events.wake();
        }
        true
    });
    if let Err(error) = followed {
        log::warn!("The price-check hotkey can't follow the game window: {error}");
    }
}
