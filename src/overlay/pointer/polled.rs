//! The presses and the place of a pointer read every [`TICK`], as X11 gives them: a press
//! shorter than that between two readings is missed.

use std::error::Error;
use std::thread;

use super::{PointerSource, TICK, Tick};
use crate::overlay::Point;

/// Where a polled source reads the pointer: the system, or a fake one in the tests.
pub(in crate::overlay) trait PolledPointer {
    /// Where the pointer is, and whether a button is held.
    fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>>;
}

/// The presses and the place of a pointer read every [`TICK`].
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

    fn tick(&mut self) -> Result<Tick, Box<dyn Error>> {
        thread::sleep(TICK);
        let (point, down) = self.pointer.read()?;
        let held = std::mem::replace(&mut self.held, down);
        let presses = if is_click(held, down) {
            vec![point]
        } else {
            Vec::new()
        };
        Ok(Tick {
            presses,
            pointer: Some(point),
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

    /// A pointer read at these places in turn, a button held at the second.
    struct MovingPointer(std::vec::IntoIter<(Point, bool)>);

    impl PolledPointer for MovingPointer {
        fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>> {
            self.0.next().ok_or_else(|| "no more readings".into())
        }
    }

    #[test]
    fn each_tick_tells_where_the_pointer_is_and_a_press_there() {
        let from = Point { x: 4000, y: 500 };
        let to = Point { x: 3900, y: 520 };
        let readings = vec![(from, false), (to, true)];
        let mut polled = Polled::new(MovingPointer(readings.into_iter()));
        polled.start().unwrap();

        let ticks = [polled.tick().unwrap(), polled.tick().unwrap()];

        let moved = Tick {
            presses: Vec::new(),
            pointer: Some(from),
        };
        let pressed = Tick {
            presses: vec![to],
            pointer: Some(to),
        };
        assert_eq!(ticks, [moved, pressed]);
    }

    #[test]
    fn a_click_is_a_button_pressed_where_none_was() {
        assert!(is_click(false, true));
        assert!(!is_click(true, true));
        assert!(!is_click(false, false));
        assert!(!is_click(true, false));
    }
}
