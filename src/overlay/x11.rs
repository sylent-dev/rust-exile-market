//! The window over the game under X11: the pointer read by the pointer watch
//! ([`super::PointerWatch`]), with `QueryPointer` on the root window, which needs no grab; the
//! window made the active window on a single screen ([`activation`]), the keyboard given to it
//! while one of its fields is edited ([`keyboard`]), and the window of the veil shown while it
//! is pinned ([`veil`]).

use std::error::Error;
use std::time::Duration;

use x11rb::protocol::xproto::KeyButMask;

use super::Point;
use super::pointer::{PointerSource, Polled, PolledPointer};
use crate::x11::Session;

mod activation;
mod keyboard;
mod probe;
mod veil;

pub use self::activation::Activation;
pub use self::keyboard::KeyboardFocus;
pub use self::probe::ProbeDesktop;
pub use self::veil::Veil;

/// How long the desktop may take to show the window over the game, or to do what it was asked for
/// it, before what waits is given up: a guess, whose failure is written to the log. The veil then
/// doesn't show, or the window doesn't become the active one, as on two screens.
const TIMEOUT: Duration = Duration::from_secs(1);
/// How often the desktop is looked at meanwhile.
const STEP_POLL: Duration = Duration::from_millis(30);

/// The presses of the buttons and the place of the pointer, read every few dozen milliseconds.
pub(super) fn pointer_source() -> Result<impl PointerSource, Box<dyn Error>> {
    Ok(Polled::new(SystemPointer::connect()?))
}

/// The buttons that count as a click: left, middle and right.
const BUTTONS: [KeyButMask; 3] = [
    KeyButMask::BUTTON1,
    KeyButMask::BUTTON2,
    KeyButMask::BUTTON3,
];

/// Whether a button that counts as a click is held, by the buttons and modifiers the pointer
/// tells (`mask`).
fn is_button_held(mask: KeyButMask) -> bool {
    BUTTONS.into_iter().any(|button| mask.contains(button))
}

/// The pointer of the X server.
struct SystemPointer {
    session: Session,
}

impl SystemPointer {
    /// Connects to the X server.
    fn connect() -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            session: Session::connect()?,
        })
    }
}

impl PolledPointer for SystemPointer {
    fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>> {
        self.session.drop_events();
        let reply = self.session.pointer()?;
        let point = Point {
            x: i32::from(reply.root_x),
            y: i32::from(reply.root_y),
        };
        Ok((point, is_button_held(reply.mask)))
    }
}
