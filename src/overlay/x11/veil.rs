//! The veil over the game under X11, while the window over the game is pinned (`specs.md`,
//! Closing by moving away): a window of the application of its own, over the window of the game
//! and under the window over the game, which takes the click outside the window whole, its press
//! and its release, so that the click that closes the window never reaches the game.
//!
//! One judge: [`Overlay`] says where the veil shows, while the window is pinned
//! ([`Overlay::veil`]), and the thread of the pointer tells it the click on the veil as any
//! other click, read on the root window, which closes the window. This module only follows, at
//! each frame: it shows the veil, and hides it once the window is no longer pinned and no button
//! of the mouse is held. Hidden at the press, the veil would leave the release to the game, which
//! picks an item of the inventory up at the release (a probe in the owner's game on 2026-12-20).

use std::time::{Duration, Instant};

use x11rb::protocol::xproto::Window;

use crate::overlay::pointer::TICK;
use crate::overlay::{Overlay, ScreenRect};
use crate::x11::{LazyConnection, Result};

mod x_window;

use x_window::XVeil;

/// How long the window over the game may take to be found on the desktop, once pinned, before
/// the veil is given up: the click that closes the window then reaches the game, as without a
/// veil.
const TIMEOUT: Duration = Duration::from_secs(1);
/// How often the window over the game is looked for meanwhile.
const STEP_POLL: Duration = Duration::from_millis(30);

/// The desktop as the veil sees it, or a fake one in the tests.
pub trait Screen {
    /// The window over the game, once it is shown.
    fn overlay(&mut self) -> Result<Option<Window>>;
    /// Shows the veil over `game`, the window of the game, just under the `overlay`.
    fn show(&mut self, game: ScreenRect, overlay: Window) -> Result<()>;
    /// Whether a button of the mouse that counts as a click is held.
    fn button_held(&mut self) -> Result<bool>;
    /// Hides the veil.
    fn hide(&mut self) -> Result<()>;
}

/// Where the veil is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Hidden: the window over the game isn't pinned.
    Hidden,
    /// The window is pinned, but not found on the desktop yet: looked for until `until`.
    Waiting { until: Instant },
    /// Shown over the window of the game, which is there.
    Shown(ScreenRect),
    /// It couldn't be shown: given up until the window is no longer pinned.
    GivenUp,
}

/// Shows the veil over the game while the window over the game is pinned.
pub struct Veil<S: Screen = XVeil> {
    /// The connection to the X server: made when the veil first shows, and again at the next pin
    /// once it failed.
    screen: LazyConnection<S>,
    state: State,
}

impl Veil {
    /// The veil, hidden, connected to the X server when it first shows.
    #[must_use]
    pub fn new() -> Self {
        Self::with(XVeil::connect)
    }
}

impl Default for Veil {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: Screen> Veil<S> {
    /// The veil, its screen opened by `connect` when it first shows: the X server, or a fake one
    /// in the tests.
    fn with(connect: fn() -> Result<S>) -> Self {
        Self {
            screen: LazyConnection::new(connect, "The veil over the game can't be shown"),
            state: State::Hidden,
        }
    }

    /// Follows `overlay`, the window over the game, at each frame, at `now`: the veil shows while
    /// that window is pinned, just under it, the desktop telling where it is. When the next frame
    /// should come, while the veil waits ([`Self::follow`]): eframe takes these frames in while
    /// the main window is hidden too, without drawing.
    pub fn follow_overlay(
        &mut self,
        overlay: &Overlay,
        _place: Option<ScreenRect>,
        now: Instant,
    ) -> Option<Duration> {
        self.follow(overlay.veil(), now)
    }

    /// Follows the window over the game at each frame, at `now`: the veil shows over `game`, the
    /// window of the game, while the window is pinned (none otherwise), and hides once it no
    /// longer is and no button of the mouse is held. When the next frame should come, while the
    /// veil waits for the window to be found or for the buttons to be released.
    fn follow(&mut self, game: Option<ScreenRect>, now: Instant) -> Option<Duration> {
        self.state = match (self.state, game) {
            (State::Hidden | State::Waiting { .. } | State::GivenUp, None) => State::Hidden,
            (State::GivenUp, Some(_)) => State::GivenUp,
            (State::Hidden, Some(game)) => self.step(|screen| show(screen, game, now + TIMEOUT)),
            (State::Waiting { until }, Some(_)) if now > until => {
                log::warn!("The window over the game isn't found on the desktop: no veil");
                State::GivenUp
            }
            (State::Waiting { until }, Some(game)) => self.step(|screen| show(screen, game, until)),
            (State::Shown(shown), Some(game)) if shown == game => State::Shown(shown),
            // The window of the game moved, or the window is pinned over another one, before
            // the buttons of the click that closed it over the first were released.
            (State::Shown(_), Some(game)) => self.step(|screen| {
                screen.hide()?;
                show(screen, game, now + TIMEOUT)
            }),
            (State::Shown(shown), None) => self.step(|screen| hide_once_released(screen, shown)),
        };
        match (self.state, game) {
            (State::Waiting { .. }, _) => Some(STEP_POLL),
            // Kept until the buttons are released, read as often as the thread of the pointer
            // reads them.
            (State::Shown(_), None) => Some(TICK),
            (State::Shown(_), Some(_)) | (State::Hidden | State::GivenUp, _) => None,
        }
    }

    /// The state that `advance` reaches on the desktop. On a failure, written to the log, the
    /// veil is given up until the window is no longer pinned, and the connection dropped, which
    /// takes the veil with it (the X server destroys the windows of a connection that ends),
    /// then made again at the next pin.
    fn step(&mut self, advance: impl FnOnce(&mut S) -> Result<State>) -> State {
        let Some(screen) = self.screen.get_or_connect() else {
            return State::GivenUp;
        };
        match advance(screen) {
            Ok(state) => state,
            Err(error) => {
                log::warn!("The veil over the game can't be followed: {error}");
                self.screen.forget();
                State::GivenUp
            }
        }
    }
}

/// The veil shown over `game`, under the window over the game; while that window isn't found on
/// the desktop, it is looked for again until `until`.
fn show(screen: &mut impl Screen, game: ScreenRect, until: Instant) -> Result<State> {
    let Some(overlay) = screen.overlay()? else {
        return Ok(State::Waiting { until });
    };
    screen.show(game, overlay)?;
    Ok(State::Shown(game))
}

/// The veil hidden once no button of the mouse is held, and `shown` until then: it takes the
/// release of the click that closed the window, as it took its press.
fn hide_once_released(screen: &mut impl Screen, shown: ScreenRect) -> Result<State> {
    if screen.button_held()? {
        return Ok(State::Shown(shown));
    }
    screen.hide()?;
    Ok(State::Hidden)
}

#[cfg(test)]
mod tests;
