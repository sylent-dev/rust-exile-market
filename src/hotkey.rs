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

/// How long the game may take to copy the item after the hotkey: past it, the hotkey copied
/// nothing (an empty cell of the inventory). The clipboard watching takes an item read within it
/// for the copy of the hotkey, and tells it with [`Press::copy`].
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

/// What happened in the game, as the hotkey tells the window: a press of its key and the game
/// left, told through one channel, in the order they were told, by two threads on Linux (the one
/// that hears the key, the one that follows the active window) and by the thread of the window
/// on Windows: a press right before its keys are sent, so a moment after it was heard.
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
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
mod grab;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod sent_keys;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
mod x11;

#[cfg(any(target_os = "linux", target_os = "windows"))]
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager};

// The copy of each system: `CopySender` (`connect` once at the start, `send_copy` at each
// hotkey) and `SENT_AT`, the press or the release of D at which the copy is sent.
#[cfg(target_os = "windows")]
use self::windows as system;
#[cfg(target_os = "linux")]
use self::x11 as system;

/// The hotkeys of the system, shared on Linux with the thread that grabs the key while the game is
/// the active window, which stops at the next change of the active window once they are dropped.
#[cfg(target_os = "linux")]
type Manager = Arc<GlobalHotKeyManager>;
/// The hotkeys of the system, heard by a hidden window of the thread of the window.
#[cfg(target_os = "windows")]
type Manager = GlobalHotKeyManager;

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
    /// Each press of the hotkey and each time the game was left, in their order; none when it
    /// couldn't start.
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

/// A press on its way, counted twice while it lives: once for its keys, given back when it is
/// dropped, once more for the window, given back when the window receives it
/// ([`PriceCheckHotkey::receive`]), or when it is dropped without being told. Dropped also when
/// the copy panics, so that the window over the game is never left waiting.
#[cfg(any(target_os = "linux", target_os = "windows"))]
struct OnItsWay<'a> {
    count: &'a AtomicUsize,
    told: bool,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl<'a> OnItsWay<'a> {
    /// A press on its way, added twice to `count`.
    fn new(count: &'a AtomicUsize) -> Self {
        count.fetch_add(2, Ordering::SeqCst);
        Self { count, told: false }
    }

    /// The press is told to the window, which gives its count back once it receives it.
    fn told(&mut self) {
        self.told = true;
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl Drop for OnItsWay<'_> {
    fn drop(&mut self) {
        let back = if self.told { 1 } else { 2 };
        self.count.fetch_sub(back, Ordering::SeqCst);
    }
}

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

/// What a press of the hotkey copies with, kept by the handler of the hotkey events: the keys of
/// the copy, the clipboard prepared before them, what tells and wakes the window, and the count
/// of the presses on their way.
#[cfg(any(target_os = "linux", target_os = "windows"))]
struct Copier {
    copy_sender: system::CopySender,
    marker: CopyMarker,
    events: EventSender,
    on_their_way: OnTheirWay,
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl Copier {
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
    /// holds while the hotkey is `on` ([`copies_at`]). Once: `global-hotkey` keeps the first
    /// handler set.
    fn listen(self, on: Arc<AtomicBool>, keys: SharedShortcut) {
        let copier = Mutex::new(self);
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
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

/// The keys of the hotkey, shared with the handler of the hotkey events.
type SharedShortcut = Arc<Mutex<Shortcut>>;

/// The grab of the key, shared on Linux between the thread that follows the active window and the
/// thread of the window, which turns the hotkey on or off and reads whether its key is taken.
/// Held across `register` and `unregister`, which wait for the thread of `global-hotkey`, so that
/// whether the hotkey is on, its key held and its failure change together; never locked by the
/// handler of the hotkey events, nor while calling out (the wake of the window).
#[cfg(target_os = "linux")]
type SharedGrab = Arc<Mutex<grab::Grab>>;

/// The hotkey grabbed only while the game is the active window, followed by a thread of its own
/// until it is dropped.
#[cfg(target_os = "linux")]
struct InGame {
    manager: Manager,
    grab: SharedGrab,
    /// [`grab::Grab::taken`], written under the lock of the grab and read by each frame without
    /// it: the follow thread holds the lock while `global-hotkey` answers, up to 50 ms.
    taken: SharedTaken,
}

/// Whether the key is taken, published on Linux by whoever changes the grab.
#[cfg(target_os = "linux")]
type SharedTaken = Arc<AtomicBool>;

#[cfg(target_os = "linux")]
impl InGame {
    /// Starts following the active window, the hotkey `on` or off: the window is told through
    /// `events` when the game is left, and woken when its key becomes taken or free.
    fn start(
        manager: GlobalHotKeyManager,
        shortcut: Shortcut,
        on: bool,
        events: EventSender,
    ) -> Self {
        let manager = Arc::new(manager);
        let grab = Arc::new(Mutex::new(grab::Grab::new(on, shortcut)));
        let taken = SharedTaken::default();
        grab_in_game(&manager, &grab, &taken, events);
        Self {
            manager,
            grab,
            taken,
        }
    }

    /// Turns the hotkey on or off at once.
    fn turn(&mut self, on: bool) {
        let manager = &self.manager;
        let mut grab = self.lock();
        let hotkey = grab.keys().hotkey();
        grab.turn(
            on,
            || manager.register(hotkey),
            || manager.unregister(hotkey),
        );
        self.taken.store(grab.taken(), Ordering::Relaxed);
    }

    /// Replaces its keys at once; the keys of the grab after the change, the previous ones when
    /// they couldn't be released.
    fn change_keys(&mut self, keys: Shortcut) -> Shortcut {
        let manager = &self.manager;
        let mut grab = self.lock();
        let previous = grab.keys().hotkey();
        grab.change_keys(
            keys,
            || manager.register(keys.hotkey()),
            || manager.unregister(previous),
        );
        self.taken.store(grab.taken(), Ordering::Relaxed);
        grab.keys()
    }

    /// The grab, held by the thread of the window (see [`SharedGrab`]).
    fn lock(&self) -> std::sync::MutexGuard<'_, grab::Grab> {
        self.grab.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether its key couldn't be grabbed the last time it was tried.
    fn taken(&self) -> bool {
        self.taken.load(Ordering::Relaxed)
    }
}

/// The hotkey registered only while the game is the foreground window, on the thread of the
/// window (Windows registers it only for a window of the thread that calls it), followed by
/// [`PriceCheckHotkey::follow_game`], which tells the window when the game is left too.
#[cfg(target_os = "windows")]
struct InGame {
    manager: Manager,
    /// The foreground window, read by a thread of its own; none once it can't be followed.
    foreground: Option<Receiver<grab::Foreground>>,
    follow: grab::ForegroundFollow,
    /// Tells the window when the game is left for another window.
    events: EventSender,
}

#[cfg(target_os = "windows")]
impl InGame {
    /// Starts following the foreground window, the window woken through `events` at each change,
    /// and told through them when the game is left; when it can't be followed, the key is
    /// registered for every window, as before step 14c2. The hotkey `on` or off.
    fn start(manager: Manager, shortcut: Shortcut, on: bool, events: EventSender) -> Self {
        let woken = events.clone();
        let foreground = system::follow_foreground(move || woken.wake())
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
        };
        // At once when the key falls back to every window; otherwise the first window told
        // follows.
        in_game.follow(false);
        in_game
    }

    /// Takes in the changes of the foreground window, then registers or unregisters the key for
    /// the active window they and `main_focused` make, and tells the window when the game is
    /// left for it: on this thread, as each press is, so after the presses told so far.
    fn follow(&mut self, main_focused: bool) {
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
    fn turn(&mut self, on: bool) {
        let (manager, hotkey) = (&self.manager, self.follow.keys().hotkey());
        self.follow.turn(
            on,
            || manager.register(hotkey),
            || manager.unregister(hotkey),
        );
    }

    /// Replaces its keys at once; the keys of the grab after the change, the previous ones when
    /// they couldn't be released.
    fn change_keys(&mut self, keys: Shortcut) -> Shortcut {
        let (manager, previous) = (&self.manager, self.follow.keys().hotkey());
        self.follow.change_keys(
            keys,
            || manager.register(keys.hotkey()),
            || manager.unregister(previous),
        );
        self.follow.keys()
    }

    /// Whether its key couldn't be grabbed the last time it was tried.
    fn taken(&self) -> bool {
        self.follow.taken()
    }
}

impl PriceCheckHotkey {
    /// Starts listening to `shortcut`, only while the game is the active window, and only once
    /// turned on when it starts `on` off (the settings). A key taken by another application, such
    /// as Exiled Exchange 2, is written to the log and told by [`Self::state`]: the player can
    /// still copy with Ctrl+C.
    /// `marker` prepares the clipboard before each copy; `wake` is called after each hotkey and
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
        Copier {
            copy_sender,
            marker,
            events: events.clone(),
            on_their_way: Arc::clone(&on_their_way),
        }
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

    /// Gives what happened in the game since the last call to `handle`, in its order, without
    /// waiting: each press of the hotkey, and each time the game was left.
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
                    GameEvent::GameLeft => {}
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

/// Grabs the keys of `grab` only while the game is the active window, followed on a thread of its
/// own until `manager` is dropped, so that Ctrl+D stays to the other windows; the window is told
/// through `events` when the game is left for another window ([`grab::leaves_game`]), which
/// closes the window over the game, and woken when its key becomes taken or free, which it
/// tells. When the X server can't be reached, the hotkey stays off, written to the log; when
/// the desktop doesn't tell its active window, it is grabbed for every window.
#[cfg(target_os = "linux")]
fn grab_in_game(manager: &Manager, grab: &SharedGrab, taken: &SharedTaken, events: EventSender) {
    let manager = Arc::downgrade(manager);
    let grab = Arc::clone(grab);
    let taken = Arc::clone(taken);
    // The active window told before this one, none at the start.
    let mut before = None;
    let followed = system::follow_game(move |active| {
        let Some(manager) = manager.upgrade() else {
            return false;
        };
        // Told before the key is released, which waits for `global-hotkey`: the window over the
        // game closes at once. A press heard meanwhile is told after it.
        if grab::leaves_game(before.replace(active), active) {
            events.send(GameEvent::GameLeft);
        }
        // The window woken once the grab is released (see `SharedGrab`).
        let changed = {
            let mut grab = grab.lock().unwrap_or_else(PoisonError::into_inner);
            // The keys of the moment: the player may have replaced them.
            let hotkey = grab.keys().hotkey();
            grab.follow(
                active,
                || manager.register(hotkey),
                || manager.unregister(hotkey),
            );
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

/// Whether `event` sends the copy, the hotkey of `keys` turned `on` or off: a press of these keys
/// only, so that a press of the previous ones still on its way once they are replaced is ignored;
/// at the press or at the release of D, as each system lets the keys sent reach the game; none
/// while the hotkey is off.
#[cfg(any(target_os = "linux", target_os = "windows"))]
fn copies_at(event: GlobalHotKeyEvent, keys: Shortcut, on: bool) -> bool {
    on && event.id == keys.hotkey().id() && event.state == system::SENT_AT
}

#[cfg(all(test, any(target_os = "linux", target_os = "windows")))]
mod tests {
    use super::*;
    use global_hotkey::HotKeyState;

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
    fn nothing_is_told_once_the_application_stopped_listening() {
        let (hotkey, events, wakes) = hotkey_told();
        drop(hotkey);

        assert!(!events.send(GameEvent::GameLeft));
        assert_eq!(wakes.load(Ordering::SeqCst), 0);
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
