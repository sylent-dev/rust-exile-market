//! The presses of a pointer whose buttons are read every [`TICK`], as X11 gives them: a press
//! shorter than that between two readings is missed.

use std::error::Error;
use std::thread;

use super::{PointerSource, TICK};
use crate::overlay::Point;

/// Where a polled source reads the pointer: the system, or a fake one in the tests.
pub(in crate::overlay) trait PolledPointer {
    /// Where the pointer is, and whether a button is held.
    fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>>;
}

/// The presses of a pointer read every [`TICK`].
pub(in crate::overlay) struct Polled<P> {
    pointer: P,
    /// A button was held at the last reading.
    held: bool,
}

impl<P: PolledPointer> Polled<P> {
    /// Reads `pointer`; a button held when it starts is no press.
    pub(in crate::overlay) fn new(pointer: P) -> Self {
        Self {
            pointer,
            held: true,
        }
    }
}

impl<P: PolledPointer> PointerSource for Polled<P> {
    fn start(&mut self) -> Result<(), Box<dyn Error>> {
        self.held = true;
        Ok(())
    }

    fn presses(&mut self) -> Result<Vec<Point>, Box<dyn Error>> {
        thread::sleep(TICK);
        let (point, down) = self.pointer.read()?;
        let held = std::mem::replace(&mut self.held, down);
        Ok(if is_click(held, down) {
            vec![point]
        } else {
            Vec::new()
        })
    }

    fn stop(&mut self) {}
}

/// A button pressed since the last reading, where none was.
fn is_click(held: bool, down: bool) -> bool {
    down && !held
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_is_a_button_pressed_where_none_was() {
        assert!(is_click(false, true));
        assert!(!is_click(true, true));
        assert!(!is_click(false, false));
        assert!(!is_click(true, false));
    }
}
