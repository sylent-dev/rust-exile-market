//! The price-check hotkey: Ctrl+D (or the keys of the settings, [`Shortcut`]) pressed in the
//! game copies the item under the cursor, so that the player no longer presses Ctrl+C.
//!
//! The application sends Ctrl+C to the game itself, and the item arrives through the clipboard
//! like any copy ([`crate::clipboard`]). On Linux through X11 (XWayland under Wayland), like the
//! game run by Proton, and on Windows. None on macOS yet (`backlog.md`, Features).
//!
//! The key is grabbed only while the game is the active window, so that Ctrl+D stays to the other
//! windows.
//!
//! Each hotkey tells the application where it was pressed, so that the item it copied opens the
//! window over the game there ([`crate::overlay`]). The game left for another window closes that
//! window: it is told through the channel of the presses, so that the application reads both in
//! the order they were told ([`GameEvent`]), by the thread that follows the active window on
//! Linux, and on Windows by the thread of the window, which takes in the foreground window a
//! thread of its own reads.
//!
//! While the window over the game is pinned, the application takes Esc from the game too, and
//! tells the window of its press the same way (`escape`).
//!
//! A press becomes a copy in `copier`; each system follows the game in its `in_game` (`x11`,
//! `windows`), and the rules of the grab are written without the system in `grab`.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::clipboard::CopyMarker;
use crate::overlay::Target;

mod shortcut;

pub use shortcut::Shortcut;

/// How long the item may take to reach the clipboard after the hotkey prepared it for its copy:
/// past it, the hotkey copied nothing (an empty cell of the inventory). It counts from the
/// marker written to the clipboard, so it holds what the copy waits for before its keys (under
/// X11, the veil over the game gone from under the pointer, the game made the active window
/// again), the keys, the game, and the next reading of the clipboard. The clipboard watching
/// takes an item read within it for the copy of the hotkey, and tells it with [`Press::copy`].
pub const COPY_WAIT: Duration = Duration::from_secs(1);

/// A press of the hotkey, told just before its keys, so that its item never comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Press {
    /// Where it was pressed, when the system could tell it.
    pub target: Option<Target>,
    /// When the clipboard was prepared for its copy, which the clipboard watching gives back
    /// with the item it copied ([`crate::clipboard::ClipboardEvent::Copied`]); none when it
    /// couldn't be prepared (then its item only shows in the main window).
    pub copy: Option<Instant>,
}

/// What happened in the game, as the hotkey tells the window: a press of its key, a press of
/// Esc and the game left, told through one channel, in the order they were told, by two threads
/// on Linux (the one that hears the keys, the one that follows the active window) and by the
/// thread of the window on Windows: a press of the hotkey right before its keys are sent, so a
/// moment after it was heard.
#[cfg_attr(
    all(not(any(target_os = "linux", target_os = "windows")), not(test)),
    expect(dead_code, reason = "no hotkey on this system")
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    /// The hotkey was pressed.
    Press(Press),
    /// The game was left: another window became the active window of the desktop, which closes
    /// the window over the game (`specs.md`, Closing).
    GameLeft,
    /// Esc was pressed in the game while the application takes it from the game
    /// ([`PriceCheckHotkey::follow_escape`]): it closes the pinned window over the game
    /// (`specs.md`, Closing by moving away).
    Esc,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
mod copier;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod escape;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod grab;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod sent_keys;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
mod x11;

#[cfg(any(target_os = "linux", target_os = "windows"))]
use global_hotkey::GlobalHotKeyManager;

// What each system does: `CopySender` (`connect` once at the start, `send_copy` at each
// hotkey), `SENT_AT`, the press or the release of D at which the copy is sent, and `InGame`,
// the hotkey grabbed only while the game is the active window.
#[cfg(target_os = "windows")]
use self::windows as system;
#[cfg(target_os = "linux")]
use self::x11 as system;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use copier::Copier;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use system::InGame;

/// What the hotkey does now, which the window tells the player (`specs.md`, Settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyState {
    /// On: its key is grabbed while the game is the active window, or will be the next time.
    Listening,
    /// Turned off in the settings.
    Off,
    /// On, but its key couldn't be grabbed the last time the game became the active window:
    /// taken by another application (Exiled Exchange 2 takes Ctrl+D too).
    Taken,
    /// None on this system (macOS), or it couldn't start (written to the log).
    Unavailable,
}

/// The hotkey listened to for as long as this value lives.
pub struct PriceCheckHotkey {
    /// Whether the player wants it, as the settings say: also read by the handler of the hotkey
    /// events, which ignores a press while it is off (its key not released yet after a failure).
    on: Arc<AtomicBool>,
    /// Listens until it is dropped, its key grabbed only while the game is the active window;
    /// none when it couldn't start.
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    in_game: Option<InGame>,
    /// Each press of the hotkey, each press of Esc taken from the game and each time the game
    /// was left, in their order; none when it couldn't start.
    events: Option<Receiver<GameEvent>>,
    /// The presses on their way: counted by the handler of the hotkey events before it touches
    /// the active window (on a single screen, it makes the game active again), and until the
    /// window receives them, so that the window over the game doesn't take the game made active
    /// for a copy for a window the player went to.
    on_their_way: OnTheirWay,
    /// Its keys, also read by the handler of the hotkey events, which only copies at a press of
    /// them: the keys replaced, a press of the previous ones still on its way is ignored.
    shortcut: SharedShortcut,
}

/// The presses on their way, shared with the handler of the hotkey events.
type OnTheirWay = Arc<AtomicUsize>;

/// Connects what a press needs: the keys of the copy, then the grab of the hotkey.
#[cfg(any(target_os = "linux", target_os = "windows"))]
fn connect_hotkey() -> Result<(system::CopySender, GlobalHotKeyManager), Box<dyn std::error::Error>>
{
    Ok((system::CopySender::connect()?, GlobalHotKeyManager::new()?))
}

/// Tells the window what happened in the game, and wakes it: one channel for the handler of the
/// hotkey events and for what follows the active window (`InGame`), so that the window reads the
/// presses and the game left in the order they were told.
#[cfg(any(target_os = "linux", target_os = "windows"))]
#[derive(Clone)]
struct EventSender {
    events: Sender<GameEvent>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl EventSender {
    /// Sends `event` and wakes the window; `false` once the application stopped listening.
    fn send(&self, event: GameEvent) -> bool {
        let is_heard = self.events.send(event).is_ok();
        if is_heard {
            self.wake();
        }
        is_heard
    }

    /// Wakes the window, which reads what changed besides the events: whether the key is taken,
    /// the foreground window on Windows.
    fn wake(&self) {
        (self.wake)();
    }
}

/// The keys of the hotkey, shared with the handler of the hotkey events.
type SharedShortcut = Arc<Mutex<Shortcut>>;

impl PriceCheckHotkey {
    /// Starts listening to `shortcut`, only while the game is the active window, and only once
    /// turned on when it starts `on` off (the settings). A key taken by another application, such
    /// as Exiled Exchange 2, is written to the log and told by [`Self::state`]: the player can
    /// still copy with Ctrl+C.
    /// `marker` prepares the clipboard before each copy; `wake` is called after each hotkey,
    /// after each press of Esc taken from the game ([`Self::follow_escape`]) and
    /// each time the game is left for another window, on Linux when the key becomes taken or
    /// free, and on Windows at each change of the foreground window, which [`Self::follow_game`]
    /// then takes in.
    ///
    /// Called once: the handler of the hotkey events can only be set once. Called on the thread
    /// of the window: on Windows, the hotkey is heard by a hidden window of that thread, through
    /// its event loop, and registered there.
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    #[must_use]
    pub fn start(
        marker: CopyMarker,
        on: bool,
        shortcut: Shortcut,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let (copy_sender, manager) = match connect_hotkey() {
            Ok(listening) => listening,
            Err(error) => {
                log::warn!("The price-check hotkey can't listen: {error}");
                return Self::unavailable(on, shortcut);
            }
        };
        log::info!("Price-check hotkey: {shortcut}");
        let on = Arc::new(AtomicBool::new(on));
        let keys = Arc::new(Mutex::new(shortcut));
        let on_their_way = OnTheirWay::default();
        let (sender, receiver) = std::sync::mpsc::channel();
        let events = EventSender {
            events: sender,
            wake: Arc::new(wake),
        };
        Copier::new(
            copy_sender,
            marker,
            events.clone(),
            Arc::clone(&on_their_way),
        )
        .listen(Arc::clone(&on), Arc::clone(&keys));
        let in_game = InGame::start(manager, shortcut, on.load(Ordering::Relaxed), events);
        Self {
            on,
            in_game: Some(in_game),
            events: Some(receiver),
            on_their_way,
            shortcut: keys,
        }
    }

    /// Nothing to listen to on this system.
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    #[must_use]
    pub fn start(
        _marker: CopyMarker,
        on: bool,
        shortcut: Shortcut,
        _wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        log::info!("No price-check hotkey on this system");
        Self::unavailable(on, shortcut)
    }

    /// A hotkey that listens to nothing, `on` or off as the settings say, with the keys of
    /// `shortcut`: none on this system, or it couldn't start.
    fn unavailable(on: bool, shortcut: Shortcut) -> Self {
        Self {
            on: Arc::new(AtomicBool::new(on)),
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            in_game: None,
            events: None,
            on_their_way: OnTheirWay::default(),
            shortcut: Arc::new(Mutex::new(shortcut)),
        }
    }

    /// Its keys.
    #[must_use]
    pub fn shortcut(&self) -> Shortcut {
        *self.shortcut.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Replaces its keys with `keys`, as the player chooses them: the previous ones released at
    /// once, the new ones grabbed at once while the game is the active window, otherwise the next
    /// time it becomes it. When the previous ones can't be released, they stay and still copy;
    /// the new ones wait for the next launch, which reads them from the settings.
    pub fn change_keys(&mut self, keys: Shortcut) {
        // The keys the grab holds, or will hold, written for the handler once it decided: the
        // keys it grabs and the keys it copies at stay the same.
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        let keys = self
            .in_game
            .as_mut()
            .map_or(keys, |in_game| in_game.change_keys(keys));
        *self.shortcut.lock().unwrap_or_else(PoisonError::into_inner) = keys;
    }

    /// Turns the hotkey on or off, as the player sets it: off, its key is released at once, left
    /// to the game and to the other applications; on, it is grabbed at once while the game is the
    /// active window.
    pub fn turn(&mut self, on: bool) {
        self.on.store(on, Ordering::Relaxed);
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        if let Some(in_game) = &mut self.in_game {
            in_game.turn(on);
        }
    }

    /// What the hotkey does now.
    #[must_use]
    pub fn state(&self) -> HotkeyState {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        let taken = self.in_game.as_ref().is_some_and(InGame::taken);
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let taken = false;
        let available = self.events.is_some();
        let on = self.on.load(Ordering::Relaxed);
        state_of(available, on, taken)
    }

    /// At each frame, on the thread of the window: on Windows, registers the key while the game
    /// is the foreground window, or the window over the game after a click in it; unregisters it
    /// otherwise, as for the main window when it has the keyboard (`main_focused`), and tells
    /// the game left for such a window, which the next [`Self::receive`] gives: called before
    /// it, the window over the game closes in the same frame. Nothing on the other systems,
    /// which follow the game on a thread of their own.
    #[cfg_attr(
        not(target_os = "windows"),
        expect(clippy::unused_self, reason = "the same call on every system")
    )]
    pub fn follow_game(&mut self, main_focused: bool) {
        #[cfg(target_os = "windows")]
        if let Some(in_game) = &mut self.in_game {
            in_game.follow(main_focused);
        }
        #[cfg(not(target_os = "windows"))]
        let _ = main_focused;
    }

    /// Takes Esc from the game while `wanted`, and gives it back otherwise, without waiting
    /// for it: asked at each frame by the window over the game, while it is pinned and the
    /// keyboard is the game's. Each press of Esc taken is told with the presses of the hotkey
    /// ([`GameEvent::Esc`]). Nothing where there is no hotkey (macOS).
    #[cfg_attr(
        not(any(target_os = "linux", target_os = "windows")),
        expect(clippy::unused_self, reason = "the same call on every system")
    )]
    pub fn follow_escape(&mut self, wanted: bool) {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        if let Some(in_game) = &mut self.in_game {
            in_game.follow_escape(wanted);
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let _ = wanted;
    }

    /// Gives what happened in the game since the last call to `handle`, in its order, without
    /// waiting: each press of the hotkey, each press of Esc taken from the game, and each time
    /// the game was left.
    pub fn receive(&mut self, mut handle: impl FnMut(GameEvent)) {
        if let Some(events) = &self.events {
            // Never disconnected: a sender lives in the handler of the hotkey events, which
            // `global-hotkey` keeps in a static, set once and never dropped.
            while let Ok(event) = events.try_recv() {
                match event {
                    // The window received it: only its keys may still be on their way.
                    GameEvent::Press(_) => {
                        self.on_their_way.fetch_sub(1, Ordering::SeqCst);
                    }
                    GameEvent::GameLeft | GameEvent::Esc => {}
                }
                handle(event);
            }
        }
    }

    /// Whether a press is on its way: its keys are being sent, or the window hasn't received it
    /// yet ([`Self::receive`]). Read after the active window, which the copy may have changed.
    #[must_use]
    pub fn on_its_way(&self) -> bool {
        self.on_their_way.load(Ordering::SeqCst) > 0
    }
}

/// What the hotkey does, `available` when it started, `on` as the settings say, its key `taken`
/// or not: a hotkey that didn't start says nothing of its setting.
fn state_of(available: bool, on: bool, taken: bool) -> HotkeyState {
    match (available, on, taken) {
        (false, _, _) => HotkeyState::Unavailable,
        (true, false, _) => HotkeyState::Off,
        (true, true, true) => HotkeyState::Taken,
        (true, true, false) => HotkeyState::Listening,
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "windows")))]
mod tests {
    use super::copier::OnItsWay;
    use super::*;

    /// A hotkey that started, told through the sender, which counts its wakes.
    fn hotkey_told() -> (PriceCheckHotkey, EventSender, Arc<AtomicUsize>) {
        let (sender, receiver) = std::sync::mpsc::channel();
        let wakes = Arc::new(AtomicUsize::new(0));
        let woken = Arc::clone(&wakes);
        let events = EventSender {
            events: sender,
            wake: Arc::new(move || {
                woken.fetch_add(1, Ordering::SeqCst);
            }),
        };
        let hotkey = PriceCheckHotkey {
            events: Some(receiver),
            ..PriceCheckHotkey::unavailable(true, Shortcut::default())
        };
        (hotkey, events, wakes)
    }

    #[test]
    fn the_window_reads_the_presses_and_the_game_left_in_the_order_they_were_told() {
        let (mut hotkey, copier, wakes) = hotkey_told();
        // What follows the active window tells through the same channel.
        let follower = copier.clone();
        let press = Press {
            target: None,
            copy: Some(Instant::now()),
        };

        // Alt+Tab away from the game, a press once back, Alt+Tab again before its item.
        follower.send(GameEvent::GameLeft);
        {
            let mut on_its_way = OnItsWay::new(&hotkey.on_their_way);
            assert!(copier.send(GameEvent::Press(press)));
            on_its_way.told();
        }
        follower.send(GameEvent::GameLeft);
        assert!(hotkey.on_its_way(), "the window hasn't received the press");

        let mut received = Vec::new();
        hotkey.receive(|event| received.push(event));

        assert_eq!(
            received,
            [
                GameEvent::GameLeft,
                GameEvent::Press(press),
                GameEvent::GameLeft
            ]
        );
        // Only a press was on its way: the game left gives no count back.
        assert!(!hotkey.on_its_way());
        assert_eq!(wakes.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn a_press_of_esc_is_read_in_its_order_and_isnt_a_press_on_its_way() {
        let (mut hotkey, events, _) = hotkey_told();

        events.send(GameEvent::Esc);
        events.send(GameEvent::GameLeft);
        let mut received = Vec::new();
        hotkey.receive(|event| received.push(event));

        assert_eq!(received, [GameEvent::Esc, GameEvent::GameLeft]);
        assert!(!hotkey.on_its_way());
    }

    #[test]
    fn nothing_is_told_once_the_application_stopped_listening() {
        let (hotkey, events, wakes) = hotkey_told();
        drop(hotkey);

        assert!(!events.send(GameEvent::GameLeft));
        assert_eq!(wakes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn the_state_told_goes_from_what_started_to_the_setting_then_to_the_key() {
        // Not started: unavailable, whatever the setting.
        assert_eq!(state_of(false, true, false), HotkeyState::Unavailable);
        assert_eq!(state_of(false, false, true), HotkeyState::Unavailable);
        // Off: never taken.
        assert_eq!(state_of(true, false, true), HotkeyState::Off);
        assert_eq!(state_of(true, true, true), HotkeyState::Taken);
        assert_eq!(state_of(true, true, false), HotkeyState::Listening);
    }

    #[test]
    fn a_hotkey_that_didnt_start_is_unavailable_even_when_on() {
        let hotkey = PriceCheckHotkey::unavailable(true, Shortcut::default());

        assert_eq!(hotkey.state(), HotkeyState::Unavailable);
    }
}
