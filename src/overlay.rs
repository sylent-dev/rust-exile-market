//! The window over the game: the price beside the panel of the game the item is in, opened by
//! the price-check hotkey and closed by a click in the game, once the game is left, or, with
//! its setting, once the pointer moves away (`specs.md`, Window over the game).
//!
//! This module decides where the window goes, and when it opens and closes, without the system:
//! the pointer and the game window come with the hotkey ([`crate::hotkey`]), the clicks and the
//! moves of the pointer from a thread that reads them from each system ([`PointerWatch`]), and
//! the application draws the window. The keyboard goes to the window while one of its fields is
//! edited ([`KeyboardFocus`]); on Windows, the game gets it back after each other click in the
//! window. On Linux, while the game holds the pointer (a single screen), the window becomes the
//! active window ([`Activation`]). While the window is pinned, a veil shows over the game
//! ([`Veil`]), and the click on it, which closes the window, never reaches the game: on Linux,
//! the veil takes it; on Windows, the clicks go through the veil, and the hook of the mouse takes
//! it ([`VeilZone`]).

#[cfg(any(target_os = "linux", target_os = "windows"))]
mod pointer;
// The rules of the focus given back on Windows, tested on Linux too.
#[cfg(any(target_os = "windows", test))]
mod game_focus;
mod keep_zone;
// The rule of the veil of Windows, tested on Linux too.
#[cfg(any(target_os = "windows", test))]
mod layered_veil;
#[cfg(not(target_os = "linux"))]
mod unsupported;
// The rule of the clicks the hook of the mouse takes on Windows, tested on Linux too.
#[cfg(any(target_os = "windows", test))]
mod veil_clicks;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
mod x11;

// The presses of the buttons and the place of the pointer of each system, read by the pointer
// watch.
#[cfg(target_os = "windows")]
use self::windows as system;
#[cfg(target_os = "linux")]
use self::x11 as system;

#[cfg(target_os = "windows")]
pub use self::game_focus::{Frame, KeyboardBack};
#[cfg(any(target_os = "windows", test))]
pub use self::layered_veil::TITLE as VEIL_TITLE;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub use self::pointer::PointerWatch;
#[cfg(not(target_os = "linux"))]
pub use self::unsupported::Activation;
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub use self::unsupported::ProbeDesktop;
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub use self::unsupported::{KeyboardFocus, PointerWatch, Veil};
#[cfg(target_os = "windows")]
pub use self::windows::{KeyboardFocus, ProbeDesktop, Veil, give_keyboard_back, is_ours};
#[cfg(target_os = "linux")]
pub use self::x11::{Activation, KeyboardFocus, ProbeDesktop, Veil};

use std::time::{Duration, Instant};

use crate::hotkey::{COPY_WAIT, GameEvent};

/// How long a hotkey waits for its item before it is forgotten: the clipboard watching takes an
/// item for its copy within [`COPY_WAIT`], then the item reaches the window at the next frame, up
/// to 200 ms later while the main window is minimized. Only for the log: the item of a hotkey
/// is known by the instant it carries.
const FORGOTTEN_AFTER: Duration = COPY_WAIT.saturating_add(Duration::from_secs(1));

/// How long the window stays once the pointer that went in it is out of it, unless it comes back
/// meanwhile (`specs.md`, Closing by moving away): the value of the mock-up, kept after a first
/// try in the owner's game on 2026-12-20 ([`keep_zone`]).
const GRACE: Duration = Duration::from_millis(250);

/// The width of the window, in points: the one of the narrow layout.
pub const WIDTH: f32 = 420.0;
/// The width of a panel of the game (inventory, stash) for its height: 370 for 600, the ratio
/// Exiled Exchange 2 uses (`uiSidebarWidth` in `main/src/windowing/GameWindow.ts`).
const PANEL_WIDTH_PER_HEIGHT: (i32, i32) = (370, 600);

/// The darkness of the veil over the game, of 255: 20 % of black (`specs.md`, Visual style).
#[cfg(any(target_os = "linux", target_os = "windows"))]
const VEIL_DARKNESS: u8 = 51;

/// A point of the screen, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// What the pointer did, told by the thread that watches it ([`PointerWatch`]).
#[cfg_attr(
    not(any(test, target_os = "linux", target_os = "windows")),
    expect(dead_code, reason = "no pointer watched on this system")
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerEvent {
    /// A button of the mouse pressed, where.
    Press(Point),
    /// The pointer moved, where to.
    Move(Point),
}

/// What the thread of the pointer watches while the window is open, as the window needs it
/// ([`PointerWatch::watch`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Watched {
    /// The presses of the buttons: the window stays until a click outside it.
    Presses,
    /// The presses and the moves: the window closes when the pointer moves away.
    PressesAndMoves {
        /// Which opening of the window. Opened again on another item, it is asked for anew, so
        /// that the thread tells where the pointer is: away from the new item already, maybe,
        /// without a move to come that would say so.
        opening: u64,
    },
    /// The presses of the buttons, with where the veil is: the window is pinned, and stays
    /// until a click outside it, which never reaches the game on the veil.
    PressesWithVeil(VeilZone),
}

/// What closes the window that opens, besides the game left: its setting (`specs.md`, Closing
/// by moving away).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closing {
    /// A click outside it.
    OnClick,
    /// The pointer moving away, until a click in it pins it; a click outside it too.
    ByMovingAway,
}

/// A rectangle of the screen, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl ScreenRect {
    /// The first column past its right edge.
    fn right(&self) -> i32 {
        self.x + self.width
    }

    /// The first row past its bottom edge.
    fn bottom(&self) -> i32 {
        self.y + self.height
    }

    /// Whether `point` is inside it.
    #[must_use]
    pub fn contains(&self, point: Point) -> bool {
        (self.x..self.right()).contains(&point.x) && (self.y..self.bottom()).contains(&point.y)
    }
}

/// Where the veil is while the window is pinned: over the window of the game, but for the window
/// over the game, which keeps its clicks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VeilZone {
    /// The window of the game, which the veil covers.
    pub game: ScreenRect,
    /// The window over the game, where it was last drawn.
    pub window: Option<ScreenRect>,
}

impl VeilZone {
    /// Whether `point` is on the veil: a click there closes the window, and never reaches the
    /// game.
    #[must_use]
    pub fn contains(&self, point: Point) -> bool {
        self.game.contains(point) && !self.window.is_some_and(|window| window.contains(point))
    }
}

/// Where the hotkey was pressed: the pointer, and the window of the game, which has the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub pointer: Point,
    pub game: ScreenRect,
}

impl Target {
    /// The place of the window, `width` wide, with its content `content_height` high (physical
    /// pixels): beside the panel of the game the item is in, which it never covers (left of the
    /// inventory when the pointer is on the right half of the game, right of the stash
    /// otherwise), its top level with the pointer, moved up as much as the game needs; at most
    /// the height of the game, its content then scrolls.
    #[must_use]
    pub fn place(&self, width: i32, content_height: i32) -> ScreenRect {
        let game = self.game;
        let (panel_width, per_height) = PANEL_WIDTH_PER_HEIGHT;
        let panel = game.height * panel_width / per_height;
        let height = content_height.min(game.height).max(1);
        let x = if self.pointer.x - game.x > game.width / 2 {
            game.right() - panel - width
        } else {
            game.x + panel
        };
        let y = self.pointer.y.min(game.bottom() - height).max(game.y);
        ScreenRect {
            x,
            y,
            width,
            height,
        }
    }
}

/// A hotkey whose item hasn't arrived yet.
#[derive(Debug, Clone, Copy)]
struct Pending {
    target: Option<Target>,
    /// When it prepared the clipboard, which its item carries.
    copy: Instant,
    told: Instant,
    /// Probe 26a2: the market opened for it, no item having come in time.
    market_opened: bool,
}

/// The window, open.
#[derive(Debug, Clone, Copy)]
struct Shown {
    /// Where the hotkey that opened it was pressed.
    target: Target,
    /// What closes it.
    state: State,
}

impl Shown {
    /// Pins a window that the pointer moving away would close, after `what` the player did in
    /// it: it stays until a click outside it.
    fn pin(&mut self, what: &str) {
        if self.state.closes_by_moving_away() {
            self.state = State::Pinned;
            log::info!("{what} in the window over the game pins it");
        }
    }
}

/// What closes the open window, besides the game left and an item that isn't the one of its
/// hotkey (`specs.md`, Closing by moving away).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// A click outside it: its setting off ([`Closing::OnClick`]).
    OnClick,
    /// Opened by the hotkey, the pointer not in it yet: the pointer leaving the zone that keeps
    /// it ([`keep_zone`]), or a click outside it.
    Opened,
    /// The pointer went in it: the pointer out of it for [`GRACE`], or a click outside it.
    Entered {
        /// Since when the pointer is out of it, while it is.
        left: Option<Instant>,
    },
    /// Pinned by a click or a turn of the wheel in it: a click outside it, which the veil over
    /// the game takes ([`Overlay::veil`]).
    Pinned,
}

impl State {
    /// Whether the pointer moving away closes the window.
    fn closes_by_moving_away(self) -> bool {
        matches!(self, Self::Opened | Self::Entered { .. })
    }
}

/// When the window shows: from the item the hotkey copied until the player leaves the window or
/// the game.
#[expect(
    clippy::struct_excessive_bools,
    reason = "probe 26a2, throwaway: one more for the market"
)]
#[derive(Debug, Default)]
pub struct Overlay {
    /// Where the window shows and what closes it, while it is open.
    shown: Option<Shown>,
    /// The last hotkey that prepared the clipboard, until its item arrives.
    pending: Option<Pending>,
    /// Turned off for good: it would no longer close.
    is_off: bool,
    /// The hotkey was pressed since the last frame of the window: it gave the keyboard back to
    /// the game, so that the field edited in the window is left.
    leave_field: bool,
    /// How many times the window opened, or opened again on another item.
    openings: u64,
    /// The player left the window without a click that the desktop sees
    /// ([`Self::close_and_give_back`]) since [`Self::take_back_to_game`] was last asked.
    back_to_game: bool,
    /// Probe 26a2: the open window shows the search of the market, not an item.
    market: bool,
}

impl Overlay {
    /// Takes in what the hotkey tells of the game, at `now`: a press, the game left for another
    /// window ([`Self::game_left`]), or Esc taken from the game ([`Self::escaped_in_game`]).
    /// Whether it is a press of the hotkey.
    pub fn told(&mut self, event: GameEvent, now: Instant) -> bool {
        match event {
            GameEvent::Press(press) => {
                self.hotkey(press.target, press.copy, now);
                true
            }
            GameEvent::GameLeft => {
                self.game_left();
                false
            }
            GameEvent::Esc => {
                self.escaped_in_game();
                false
            }
        }
    }

    /// The hotkey, told at `now`, prepared the clipboard for its copy at `copy`: the window
    /// opens at `target` when its item arrives. Without target (the pointer or the game couldn't
    /// be read) or without copy (the clipboard couldn't be prepared), its item only shows in
    /// the main window; it replaces the hotkey before it all the same, whose item would
    /// otherwise open the window at the wrong place. A pinned window closes at the press, and
    /// its veil with it, which hides the pointer from the game: the game sees the pointer again
    /// before the keys of the copy, which wait for it ([`crate::hotkey`]), and the window opens
    /// on the item it copies, if any (`specs.md`, Closing by moving away).
    fn hotkey(&mut self, target: Option<Target>, copy: Option<Instant>, now: Instant) {
        self.leave_field = true;
        if self.is_pinned() {
            self.shown = None;
            log::info!("The price-check hotkey closes the pinned window over the game");
        }
        self.pending = copy.map(|copy| Pending {
            target,
            copy,
            told: now,
            market_opened: false,
        });
    }

    /// An item arrived, which the hotkey that prepared the clipboard at `hotkey` copied, if
    /// any (the clipboard watching tells it). The item of the last hotkey opens the window
    /// where it was pressed, or moves it there (`true`); any other item (copied with Ctrl+C)
    /// only shows in the main window, and closes the window over the game, which would show it
    /// beside an item it isn't. So does the item of an older hotkey, arriving after a newer one
    /// was told (two quick hotkeys while the main window is minimized): the window then opens
    /// again with the item of the newer one, without ever showing an item at the wrong place.
    /// The window that opens, or opens again on another item, closes as `closing` says, its
    /// setting then: changed while the window is open, it applies at the next opening.
    pub fn copied(&mut self, hotkey: Option<Instant>, closing: Closing) -> bool {
        match self.pending {
            Some(Pending { target, copy, .. }) if hotkey == Some(copy) => {
                self.pending = None;
                // Without target, the window would show the item at the place of another: it
                // closes. A hotkey pressed just before the window was turned off opens nothing.
                if !self.is_off {
                    let state = match closing {
                        Closing::OnClick => State::OnClick,
                        Closing::ByMovingAway => State::Opened,
                    };
                    self.shown = target.map(|target| Shown { target, state });
                    self.openings += 1;
                    self.market = false;
                }
                true
            }
            _ => {
                self.shown = None;
                false
            }
        }
    }

    /// Whether the field edited in the window is left, once per press of the hotkey, which gave
    /// the keyboard back to the game.
    pub fn take_leave_field(&mut self) -> bool {
        std::mem::take(&mut self.leave_field)
    }

    /// Closes the window and never opens it again, when the clicks that close it can no longer
    /// be read; `true` the first time.
    pub fn turn_off(&mut self) -> bool {
        self.shown = None;
        !std::mem::replace(&mut self.is_off, true)
    }

    /// Forgets a hotkey that copied nothing; while one is pending, the time left before it is
    /// forgotten.
    pub fn expire(&mut self, now: Instant) -> Option<Duration> {
        let pending = self.pending?;
        let left = FORGOTTEN_AFTER.checked_sub(now.saturating_duration_since(pending.told));
        if left.is_none() {
            self.pending = None;
            log::info!("No item came from the price-check hotkey (an empty cell?)");
        }
        left
    }

    /// Probe 26a2: opens the market once the last hotkey has waited `wait` for its item, where
    /// it was pressed; an item that comes later takes its place ([`Self::copied`]). The window
    /// stays until a click outside it or Esc. While the hotkey waits, the time left.
    pub fn open_market_after(&mut self, wait: Duration, now: Instant) -> Option<Duration> {
        let pending = self.pending.as_mut()?;
        if pending.market_opened || self.is_off {
            return None;
        }
        let target = pending.target?;
        let waited = now.saturating_duration_since(pending.told);
        let left = wait.checked_sub(waited).filter(|left| !left.is_zero());
        if left.is_none() {
            pending.market_opened = true;
            self.shown = Some(Shown {
                target,
                state: State::OnClick,
            });
            self.market = true;
            self.openings += 1;
            log::info!("Probe: no item after {waited:?}, the market opens");
        }
        left
    }

    /// Probe 26a2: while the window shows the market, a number that changes each time it opens.
    #[must_use]
    pub fn market_opening(&self) -> Option<u64> {
        (self.market && self.shown.is_some()).then_some(self.openings)
    }

    /// Takes in what the thread of the pointer tells, at `now`, the window at `window`:
    /// a press ([`Self::clicked`]) or a move ([`Self::moved`]).
    pub fn pointer_told(&mut self, event: PointerEvent, window: Option<ScreenRect>, now: Instant) {
        match event {
            PointerEvent::Press(point) => self.clicked(point, window),
            PointerEvent::Move(point) => self.moved(point, window, now),
        }
    }

    /// A button of the mouse pressed at `point`: outside the `window` (in the game), it closes
    /// it; in it, the window takes the click, which pins a window that the pointer moving away
    /// would close. On the veil of a pinned window, the click never reaches the game, so that
    /// the desktop activates nothing: the game is made the active window again, as when the
    /// player leaves the window without a click.
    fn clicked(&mut self, point: Point, window: Option<ScreenRect>) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        if window.is_some_and(|window| window.contains(point)) {
            shown.pin("A click");
        } else if self
            .veil_zone(window)
            .is_some_and(|veil| veil.contains(point))
        {
            self.close_and_give_back();
            log::info!("A click in the game closes the pinned window over the game");
        } else {
            self.shown = None;
        }
    }

    /// The wheel turned in the window, told by its frame: it pins a window that the pointer
    /// moving away would close, as a click in it does.
    pub fn scrolled(&mut self) {
        if let Some(shown) = &mut self.shown {
            shown.pin("A turn of the wheel");
        }
    }

    /// The pointer moved to `point`, told at `now`, the window at `window`. Opened by the
    /// hotkey, the window closes once the pointer leaves the zone that keeps it
    /// ([`keep_zone`]), unless it goes in the window; from then on, it closes once the pointer
    /// has been out of it for [`GRACE`] ([`Self::close_once_left`]). Pinned, or its setting
    /// off, it stays wherever the pointer goes.
    fn moved(&mut self, point: Point, window: Option<ScreenRect>, now: Instant) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        let is_in_window = window.is_some_and(|window| window.contains(point));
        match shown.state {
            State::Opened | State::Entered { .. } if is_in_window => {
                shown.state = State::Entered { left: None };
            }
            State::Opened => {
                if !keep_zone::holds(shown.target, window, point) {
                    self.close_and_give_back();
                    log::info!("The pointer moved away: the window over the game closes");
                }
            }
            State::Entered { left: None } => shown.state = State::Entered { left: Some(now) },
            // Out of it already, the grace runs; pinned, or its setting off, it stays.
            State::Entered { left: Some(_) } | State::OnClick | State::Pinned => {}
        }
    }

    /// Closes the window once the pointer that went in it has been out of it for [`GRACE`], at
    /// `now`; while the pointer is out of it, the time left until then.
    pub fn close_once_left(&mut self, now: Instant) -> Option<Duration> {
        let State::Entered { left: Some(left) } = self.shown?.state else {
            return None;
        };
        let time_left = GRACE
            .checked_sub(now.saturating_duration_since(left))
            .filter(|time_left| !time_left.is_zero());
        if time_left.is_none() {
            self.close_and_give_back();
            log::info!("The pointer left the window over the game: it closes");
        }
        time_left
    }

    /// Closes the window the player leaves without a click that the desktop sees (Esc, the
    /// pointer moved away, a click on the veil): the active window of the desktop stays where
    /// it was, so the game is made it again ([`Self::take_back_to_game`]).
    fn close_and_give_back(&mut self) {
        if self.shown.take().is_some() {
            self.back_to_game = true;
        }
    }

    /// Whether the player left the window since the last call without a click that the desktop
    /// sees ([`Self::close_and_give_back`]): where the window was the active one (a single screen
    /// on Linux; a field edited on Windows), the game becomes it again. Not after a click that
    /// the desktop sees, where it activates the window clicked, nor once the game is left. Told
    /// once, so asked by [`Activation::follow_overlay`] alone, on every system.
    fn take_back_to_game(&mut self) -> bool {
        std::mem::take(&mut self.back_to_game)
    }

    /// What the thread of the pointer watches while the window, last drawn at `window`, is
    /// open: its presses, with its moves while one of them can close the window, and with where
    /// the veil is while the window is pinned.
    #[must_use]
    pub fn watched(&self, window: Option<ScreenRect>) -> Option<Watched> {
        if let Some(veil) = self.veil_zone(window) {
            return Some(Watched::PressesWithVeil(veil));
        }
        Some(if self.shown?.state.closes_by_moving_away() {
            Watched::PressesAndMoves {
                opening: self.openings,
            }
        } else {
            Watched::Presses
        })
    }

    /// Whether the open window closes once the pointer moves away: its setting on, until a
    /// click or a turn of the wheel in it pins it.
    #[must_use]
    pub fn moving_away_closes(&self) -> bool {
        self.shown
            .is_some_and(|shown| shown.state.closes_by_moving_away())
    }

    /// The open window, while it is pinned.
    fn pinned(&self) -> Option<Shown> {
        self.shown.filter(|shown| shown.state == State::Pinned)
    }

    /// Whether the window is pinned, by a click or a turn of the wheel in it: it stays until a
    /// click outside it, the hotkey or Esc, with a veil over the game ([`Self::veil`]).
    #[must_use]
    pub fn is_pinned(&self) -> bool {
        self.pinned().is_some()
    }

    /// Where the veil shows, while the window is pinned: over the window of the game, under the
    /// window, where it takes the click that closes it (`specs.md`, Closing by moving away).
    #[must_use]
    pub fn veil(&self) -> Option<ScreenRect> {
        self.pinned().map(|shown| shown.target.game)
    }

    /// Where the veil is, while the window, last drawn at `window`, is pinned: where a click
    /// closes the window without reaching the game.
    fn veil_zone(&self, window: Option<ScreenRect>) -> Option<VeilZone> {
        self.veil().map(|game| VeilZone { game, window })
    }

    /// The game is left: its windows are gone, or another window became the active window of the
    /// desktop. The window closes, and the hotkey that waits for its item is forgotten, so that
    /// its item only shows in the main window (`specs.md`, Closing).
    pub fn game_left(&mut self) {
        if self.shown.take().is_some() {
            log::info!("The game was left: the window over the game closes");
        }
        if self.pending.take().is_some() {
            log::info!(
                "The game was left: the item of the price-check hotkey only shows in the main window"
            );
        }
    }

    /// A hotkey waits for its item; probe 26a2: no longer once the market opened for it, so
    /// that the window becomes the active one on a single screen.
    #[must_use]
    pub fn waiting(&self) -> bool {
        self.pending.is_some_and(|pending| !pending.market_opened)
    }

    /// Where the window shows, while it is open.
    #[must_use]
    pub fn shown(&self) -> Option<Target> {
        self.shown.map(|shown| shown.target)
    }

    /// While the window is open, a number that changes each time it opens, or opens again on the
    /// item of another hotkey.
    #[cfg_attr(
        not(any(test, target_os = "linux")),
        expect(dead_code, reason = "only the activation of Linux asks for it")
    )]
    fn opened(&self) -> Option<u64> {
        self.shown.map(|_| self.openings)
    }

    /// Esc pressed in the window, while it is the active window on a single screen: it closes,
    /// and the game becomes the active window again.
    pub fn escaped(&mut self) {
        self.close_and_give_back();
    }

    /// Esc pressed in the game and taken from it, which the application asks for while the
    /// window is pinned and the keyboard is the game's (two screens on Linux; on Windows,
    /// unless a field of the window is edited): the pinned window closes, and its veil with
    /// it. Taken just before the window was no longer pinned and told after, it closes
    /// nothing: opened or entered, Esc is the game's, and the window closes once the pointer
    /// moves away.
    fn escaped_in_game(&mut self) {
        if self.is_pinned() {
            self.close_and_give_back();
            log::info!("Esc closes the pinned window over the game");
        } else {
            log::info!("Esc was taken from the game for a window that is no longer pinned");
        }
    }
}

#[cfg(test)]
mod tests;
