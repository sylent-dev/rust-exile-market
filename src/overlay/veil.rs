//! The veil over the game while the window over the game is pinned (`specs.md`, Closing by
//! moving away): a window of the application of its own, over the window of the game and under
//! the window over the game, which takes the click outside the window whole, its press and its
//! release, so that the click that closes the window never reaches the game.

#![expect(
    dead_code,
    reason = "followed by the window over the game in the next commit"
)]

use x11rb::protocol::xproto::Window;

use super::ScreenRect;
use crate::x11::Result;

mod x_window;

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
