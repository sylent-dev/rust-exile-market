//! The clicks in the game while the window over the game is open: each press of a button of the
//! mouse, heard from the system (its buttons read a few dozen times per second on X11).
//!
//! The game keeps the focus, so that its clicks never reach the application: the system tells
//! them instead ([`super::system::press_source`]), which needs no grab and leaves every click to
//! the game, only while the window is open.

use std::error::Error;
use std::thread;
use std::time::Duration;

use super::Point;
use super::system;
use crate::worker::{OnDrop, Outbox, Waited, Worker};

/// Shorter than a click of a mouse: a press and its release are about 100 ms apart.
const POLL_INTERVAL: Duration = Duration::from_millis(20);
/// The wait of the thread while nothing is watched: it only ends with an order.
const IDLE_WAIT: Duration = Duration::from_secs(3600);

/// Where the thread hears the presses of the buttons: the system, or a fake one in the tests.
pub(super) trait PressSource {
    /// Starts hearing the presses, the window open: a button already held is no press.
    fn start(&mut self) -> Result<(), Box<dyn Error>>;
    /// Waits a short while, about [`POLL_INTERVAL`], and gives each press heard meanwhile,
    /// where it was, in order.
    fn presses(&mut self) -> Result<Vec<Point>, Box<dyn Error>>;
    /// Stops hearing them, the window closed.
    fn stop(&mut self);
}

/// Where a polled source reads the pointer: the system, or a fake one in the tests.
pub(super) trait PointerSource {
    /// Where the pointer is, and whether a button is held.
    fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>>;
}

/// The presses of a pointer read every [`POLL_INTERVAL`]: a press shorter than that between two
/// readings is missed.
pub(super) struct Polled<P> {
    pointer: P,
    /// A button was held at the last reading.
    held: bool,
}

impl<P: PointerSource> Polled<P> {
    pub(super) fn new(pointer: P) -> Self {
        Self {
            pointer,
            held: true,
        }
    }
}

impl<P: PointerSource> PressSource for Polled<P> {
    fn start(&mut self) -> Result<(), Box<dyn Error>> {
        self.held = true;
        Ok(())
    }

    fn presses(&mut self) -> Result<Vec<Point>, Box<dyn Error>> {
        thread::sleep(POLL_INTERVAL);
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

/// What the thread tells the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Read {
    /// A button pressed, where.
    Click(Point),
    /// The presses can no longer be heard (the X server out of reach), which the thread wrote to
    /// the log; the thread then waits to be stopped.
    Unreadable,
}

/// The thread that tells the clicks, each where it was pressed, for as long as this value lives.
pub struct ClickWatch {
    worker: Worker<Read, bool>,
    watching: bool,
    /// The thread stopped: the clicks can no longer be read.
    stopped: bool,
}

impl ClickWatch {
    /// Starts the thread, idle until [`ClickWatch::watch`]; `wake` is called after each click,
    /// and when the thread stops.
    #[must_use]
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        Self::spawn(system::press_source, wake)
    }

    /// Hears the presses of the source that `open` gives, on the thread, where it is opened.
    fn spawn<S: PressSource>(
        open: impl FnOnce() -> Result<S, Box<dyn Error>> + Send + 'static,
        wake: impl Fn() + Send + 'static,
    ) -> Self {
        let worker = Worker::spawn("clicks", OnDrop::Detach, wake, |outbox, wake| {
            let error = match open() {
                Ok(mut source) => match watch(&mut source, outbox, wake) {
                    Some(error) => error,
                    None => return,
                },
                Err(error) => error,
            };
            log::warn!("The clicks in the game can't be read: {error}");
            if outbox.send(Read::Unreadable) {
                wake();
                // Ends when the application stops it: a lasting thread that ends by itself is
                // logged as lost, while the warning above already says why.
                while outbox.wait_for_order(IDLE_WAIT) != Waited::Stop {}
            }
        });
        Self {
            worker,
            watching: false,
            stopped: false,
        }
    }

    /// Reads the clicks while `watching`, the window open.
    pub fn watch(&mut self, watching: bool) {
        if self.watching != watching {
            self.watching = watching;
            self.worker.order(watching);
        }
    }

    /// Gives each click since the last call to `handle`, without waiting; `false` once the
    /// clicks can no longer be read (the X server out of reach, or the thread gone without being
    /// asked to stop), which the thread or the worker wrote to the log.
    pub fn receive(&mut self, mut handle: impl FnMut(Point)) -> bool {
        let mut unreadable = false;
        let lost = self.worker.receive(|read| match read {
            Read::Click(point) => handle(point),
            Read::Unreadable => unreadable = true,
        });
        if lost || unreadable {
            self.stopped = true;
        }
        !self.stopped
    }
}

/// Sends each press of a button while the application watches, until it stops the thread (or
/// stops listening), or the presses can't be heard: why, then.
fn watch(
    source: &mut impl PressSource,
    outbox: &Outbox<Read, bool>,
    wake: &dyn Fn(),
) -> Option<Box<dyn Error>> {
    let mut watching = false;
    loop {
        let waited = if watching {
            outbox.pending_order()
        } else {
            Some(outbox.wait_for_order(IDLE_WAIT))
        };
        match waited {
            Some(Waited::Stop) => return None,
            Some(Waited::Order(order)) => {
                watching = order;
                if order {
                    if let Err(error) = source.start() {
                        return Some(error);
                    }
                } else {
                    source.stop();
                }
            }
            Some(Waited::Elapsed) | None => {}
        }
        if !watching {
            continue;
        }
        let presses = match source.presses() {
            Ok(presses) => presses,
            Err(error) => return Some(error),
        };
        for point in presses {
            if !outbox.send(Read::Click(point)) {
                return None;
            }
            wake();
        }
    }
}

/// A button pressed since the last reading, where none was.
fn is_click(held: bool, down: bool) -> bool {
    down && !held
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::mpsc;

    /// A pointer that gives prepared readings, then fails.
    struct FakePointer(VecDeque<(Point, bool)>);

    impl PointerSource for FakePointer {
        fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>> {
            self.0.pop_front().ok_or_else(|| "no more readings".into())
        }
    }

    const AT: Point = Point { x: 4000, y: 500 };

    /// The clicks the thread sends for `readings` while watched, until it stops.
    fn clicks(readings: &[bool]) -> Vec<Point> {
        let readings = readings.iter().map(|&down| (AT, down)).collect();
        let (woken, wakes) = mpsc::channel();
        let mut watch = ClickWatch::spawn(
            move || Ok(Polled::new(FakePointer(readings))),
            move || {
                let _ = woken.send(());
            },
        );
        watch.watch(true);
        let mut clicks = Vec::new();
        // Woken after each click, and once more when the readings run out.
        while wakes.recv_timeout(Duration::from_secs(5)).is_ok() {
            if !watch.receive(|point| clicks.push(point)) {
                break;
            }
        }
        clicks
    }

    #[test]
    fn a_click_is_a_button_pressed_where_none_was() {
        assert!(is_click(false, true));
        assert!(!is_click(true, true));
        assert!(!is_click(false, false));
        assert!(!is_click(true, false));
    }

    #[test]
    fn sends_each_press_once_where_it_was() {
        assert_eq!(clicks(&[false, true, true, false, true, false]), [AT, AT]);
    }

    #[test]
    fn a_button_held_when_the_watch_starts_is_no_click() {
        assert_eq!(clicks(&[true, true, false, true]), [AT]);
    }

    /// A pointer read from the test, one reading at a time.
    struct ChannelPointer(mpsc::Receiver<bool>);

    impl PointerSource for ChannelPointer {
        fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>> {
            let down = self.0.recv()?;
            Ok((AT, down))
        }
    }

    #[test]
    fn a_button_held_when_the_watch_starts_again_is_no_click() {
        let (woken, wakes) = mpsc::channel();
        let (readings, pointer) = mpsc::channel::<bool>();
        let mut watch = ClickWatch::spawn(
            move || Ok(Polled::new(ChannelPointer(pointer))),
            move || {
                let _ = woken.send(());
            },
        );
        watch.watch(true);
        readings.send(false).unwrap();
        readings.send(true).unwrap();
        wakes
            .recv_timeout(Duration::from_secs(5))
            .expect("woken up by the click");
        let mut clicks = Vec::new();
        assert!(watch.receive(|point| clicks.push(point)));
        assert_eq!(clicks, [AT]);

        // The window closed by that click, then opened again while the button is still held:
        // the thread may take the first of these readings before or after the orders, and in
        // both orders the button is still held when the watch starts again.
        watch.watch(false);
        watch.watch(true);
        for down in [true, true, false, true] {
            readings.send(down).unwrap();
        }
        // No more readings: the thread then tells that the pointer can't be read, after every
        // click of these readings.
        drop(readings);
        while watch.receive(|point| clicks.push(point)) {
            wakes
                .recv_timeout(Duration::from_secs(10))
                .expect("woken up by a click or by the end of the readings");
        }
        assert_eq!(clicks, [AT, AT]);
    }

    #[test]
    fn tells_once_the_pointer_can_no_longer_be_read() {
        let (woken, wakes) = mpsc::channel();
        let mut watch = ClickWatch::spawn(
            || Ok(Polled::new(FakePointer(VecDeque::new()))),
            move || {
                let _ = woken.send(());
            },
        );
        assert!(watch.receive(|_| {}));
        watch.watch(true);
        wakes
            .recv_timeout(Duration::from_secs(5))
            .expect("woken up when the thread stops");

        assert!(!watch.receive(|_| {}));
        assert!(!watch.receive(|_| {}));
    }
}
