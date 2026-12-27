//! The veil over the game on Windows (`specs.md`, Closing by moving away): a window of the
//! application of its own, black, which the clicks go through and which Windows makes
//! translucent as a whole (a layered window), drawn by the application over the window of the
//! game, under the window over the game, while that window is pinned.
//!
//! One judge: [`Overlay`](super::Overlay) says when the veil shows, while the window is pinned
//! ([`super::Overlay::is_pinned`]), and where the application draws it, over the window of the
//! game. This module only follows, at each frame, before the application draws the veil: it has
//! its window made translucent each time the veil starts to show, and gives the veil up until
//! the next pin when it can't be. An opaque veil would hide the game: it never shows.
//!
//! Without the system, so that the rule is tested on Linux too: the window comes from a
//! [`VeilWindow`].

use std::error::Error;

use super::ScreenRect;

/// The title of the window of the veil, which no other window of the application has: the
/// application draws the window with it, and the system finds the window by it, eframe giving no
/// handle of a window it draws. The window has no title bar and never takes the focus.
pub const TITLE: &str = "Exile Market veil";

/// The window of the veil on the desktop, or a fake one in the tests.
pub trait VeilWindow {
    /// Makes the veil translucent while it is still hidden, and puts it just under the window
    /// over the game, last drawn at `overlay`; why it couldn't be made translucent otherwise.
    fn prepare(&mut self, overlay: Option<ScreenRect>) -> Result<(), Box<dyn Error>>;
}

/// Whether the veil shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Hidden: the window over the game isn't pinned.
    Hidden,
    /// Shown, its window translucent.
    Shown,
    /// It couldn't be made translucent: given up until the window is no longer pinned.
    GivenUp,
}

/// Shows the veil over the game while the window over the game is pinned.
pub struct Veil<W: VeilWindow> {
    window: W,
    state: State,
}

impl<W: VeilWindow> Veil<W> {
    /// The veil, hidden, whose window is `window`: the one of the desktop, or a fake one in the
    /// tests.
    pub fn with(window: W) -> Self {
        Self {
            window,
            state: State::Hidden,
        }
    }

    /// Follows the window over the game at each frame, before the veil is drawn: the veil shows
    /// while that window, last drawn at `overlay`, is pinned (`is_pinned`), once its own window
    /// is translucent, and hides as soon as it no longer is.
    pub(super) fn follow(&mut self, is_pinned: bool, overlay: Option<ScreenRect>) {
        self.state = match (self.state, is_pinned) {
            (State::Hidden | State::GivenUp, false) => State::Hidden,
            (State::Shown, false) => {
                log::info!("The veil over the game hides");
                State::Hidden
            }
            (State::Hidden, true) => match self.window.prepare(overlay) {
                Ok(()) => {
                    log::info!("The veil shows over the game");
                    State::Shown
                }
                Err(error) => {
                    log::warn!("No veil over the game while the window is pinned: {error}");
                    State::GivenUp
                }
            },
            // Translucent since it showed, and given up until the next pin.
            (State::Shown | State::GivenUp, true) => self.state,
        };
    }

    /// Whether the veil shows: the application then draws its window over the window of the
    /// game.
    pub fn is_shown(&self) -> bool {
        match self.state {
            State::Shown => true,
            State::Hidden | State::GivenUp => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A window that notes where the window over the game was each time it is prepared, and
    /// can't be made translucent while it `fails`.
    #[derive(Default)]
    struct FakeWindow {
        prepared: Vec<Option<ScreenRect>>,
        fails: bool,
    }

    impl VeilWindow for FakeWindow {
        fn prepare(&mut self, overlay: Option<ScreenRect>) -> Result<(), Box<dyn Error>> {
            self.prepared.push(overlay);
            if self.fails {
                Err("refused".into())
            } else {
                Ok(())
            }
        }
    }

    const OVERLAY: ScreenRect = ScreenRect {
        x: 600,
        y: 200,
        width: 525,
        height: 700,
    };

    fn veil() -> Veil<FakeWindow> {
        Veil::with(FakeWindow::default())
    }

    #[test]
    fn the_veil_shows_once_its_window_is_translucent() {
        let mut veil = veil();
        assert!(!veil.is_shown());

        veil.follow(true, Some(OVERLAY));

        assert!(veil.is_shown());
        assert_eq!(veil.window.prepared, [Some(OVERLAY)]);
    }

    #[test]
    fn the_veil_is_prepared_once_per_pin() {
        let mut veil = veil();

        veil.follow(true, Some(OVERLAY));
        veil.follow(true, Some(OVERLAY));
        assert!(veil.is_shown());
        assert_eq!(veil.window.prepared, [Some(OVERLAY)]);

        veil.follow(false, None);
        let pinned_again = ScreenRect { y: 300, ..OVERLAY };
        veil.follow(true, Some(pinned_again));
        assert_eq!(veil.window.prepared, [Some(OVERLAY), Some(pinned_again)]);
    }

    #[test]
    fn the_veil_hides_as_soon_as_the_window_is_no_longer_pinned() {
        let mut veil = veil();
        veil.follow(true, Some(OVERLAY));

        veil.follow(false, Some(OVERLAY));

        assert!(!veil.is_shown());
    }

    #[test]
    fn a_veil_that_cant_be_made_translucent_never_shows_until_the_next_pin() {
        let mut veil = veil();
        veil.window.fails = true;

        veil.follow(true, Some(OVERLAY));
        assert!(!veil.is_shown());

        // Not tried again while the window stays pinned, even once it would work.
        veil.window.fails = false;
        veil.follow(true, Some(OVERLAY));
        assert!(!veil.is_shown());
        assert_eq!(veil.window.prepared, [Some(OVERLAY)]);

        veil.follow(false, None);
        veil.follow(true, Some(OVERLAY));
        assert!(veil.is_shown());
        assert_eq!(veil.window.prepared, [Some(OVERLAY), Some(OVERLAY)]);
    }
}
