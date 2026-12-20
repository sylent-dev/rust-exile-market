//! The clicks in the game while the window over the game is open: each press of a button of the
//! mouse, heard from the system (its buttons read a few dozen times per second on X11, a hook of
//! the mouse on Windows).
//!
//! The game keeps the focus, so that its clicks never reach the application: the system tells
//! them instead ([`super::system::pointer_source`]), which needs no grab and leaves every click to
//! the game, only while the window is open.

use std::error::Error;
use std::time::Duration;

use super::Point;
use super::system;
use crate::worker::{OnDrop, Outbox, Waited, Worker};

// The buttons read every few dozen milliseconds, on X11; tested on every system.
#[cfg(any(target_os = "linux", test))]
mod polled;

#[cfg(any(target_os = "linux", test))]
pub(super) use self::polled::{Polled, PolledPointer};

/// How often the presses are taken, shorter than a click of a mouse, a press and its release
/// about 100 ms apart: the pointer read that often on X11, the presses of the hook sent on that
/// often on Windows.
pub(super) const TICK: Duration = Duration::from_millis(20);
/// The wait of the thread while nothing is watched: it only ends with an order.
const IDLE_WAIT: Duration = Duration::from_secs(3600);

/// Where the thread hears the presses of the buttons: the system, or a fake one in the tests.
pub(super) trait PointerSource {
    /// Starts hearing the presses, the window open: a button already held is no press.
    fn start(&mut self) -> Result<(), Box<dyn Error>>;
    /// Waits a short while, about [`TICK`], and gives each press heard meanwhile,
    /// where it was, in order.
    fn presses(&mut self) -> Result<Vec<Point>, Box<dyn Error>>;
    /// Stops hearing them, the window closed.
    fn stop(&mut self);
}

/// What the thread tells the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Read {
    /// A button pressed, where.
    Click(Point),
    /// The presses can no longer be heard (the X server out of reach, the hook of Windows not
    /// installed), which the thread wrote to the log; the thread then waits to be stopped.
    Unreadable,
}

/// The thread that tells the clicks, each where it was pressed, for as long as this value lives.
pub struct PointerWatch {
    worker: Worker<Read, bool>,
    watching: bool,
    /// The thread stopped: the clicks can no longer be read.
    stopped: bool,
}

impl PointerWatch {
    /// Starts the thread, idle until [`PointerWatch::watch`]; `wake` is called after each click,
    /// and when the thread stops.
    #[must_use]
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        Self::spawn(system::pointer_source, wake)
    }

    /// Hears the presses of the source that `open` gives, on the thread, where it is opened.
    fn spawn<S: PointerSource>(
        open: impl FnOnce() -> Result<S, Box<dyn Error>> + Send + 'static,
        wake: impl Fn() + Send + 'static,
    ) -> Self {
        let worker = Worker::spawn("pointer", OnDrop::Detach, wake, |outbox, wake| {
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
    /// clicks can no longer be heard (the X server out of reach, the hook of Windows not
    /// installed, or the thread gone without being asked to stop), which the thread or the worker
    /// wrote to the log.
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
    source: &mut impl PointerSource,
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::mpsc;

    /// A pointer that gives prepared readings, then fails.
    struct FakePointer(VecDeque<(Point, bool)>);

    impl PolledPointer for FakePointer {
        fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>> {
            self.0.pop_front().ok_or_else(|| "no more readings".into())
        }
    }

    const AT: Point = Point { x: 4000, y: 500 };

    /// The clicks the thread sends for `readings` of a polled pointer while watched, until it
    /// stops.
    fn clicks(readings: &[bool]) -> Vec<Point> {
        let readings = readings.iter().map(|&down| (AT, down)).collect();
        clicks_of(Polled::new(FakePointer(readings)))
    }

    /// The clicks the thread sends for the presses of `source` while watched, until it stops.
    fn clicks_of(source: impl PointerSource + Send + 'static) -> Vec<Point> {
        let (woken, wakes) = mpsc::channel();
        let mut watch = PointerWatch::spawn(
            move || Ok(source),
            move || {
                let _ = woken.send(());
            },
        );
        watch.watch(true);
        let mut clicks = Vec::new();
        // Woken after each click, and once more when the source fails.
        while wakes.recv_timeout(Duration::from_secs(5)).is_ok() {
            if !watch.receive(|point| clicks.push(point)) {
                break;
            }
        }
        clicks
    }

    /// A source that tells prepared presses, those of each tick together, as the hook of Windows
    /// does, then fails; or fails to start.
    struct ToldPresses {
        ticks: VecDeque<Vec<Point>>,
        starts: bool,
    }

    impl PointerSource for ToldPresses {
        fn start(&mut self) -> Result<(), Box<dyn Error>> {
            if self.starts {
                Ok(())
            } else {
                Err("no hook".into())
            }
        }

        fn presses(&mut self) -> Result<Vec<Point>, Box<dyn Error>> {
            self.ticks.pop_front().ok_or_else(|| "no more ticks".into())
        }

        fn stop(&mut self) {}
    }

    #[test]
    fn sends_each_press_once_where_it_was() {
        assert_eq!(clicks(&[false, true, true, false, true, false]), [AT, AT]);
    }

    /// A source that sends each call it gets, and tells no press.
    struct RecordedCalls(mpsc::Sender<&'static str>);

    impl PointerSource for RecordedCalls {
        fn start(&mut self) -> Result<(), Box<dyn Error>> {
            let _ = self.0.send("start");
            Ok(())
        }

        fn presses(&mut self) -> Result<Vec<Point>, Box<dyn Error>> {
            std::thread::sleep(TICK);
            let _ = self.0.send("presses");
            Ok(Vec::new())
        }

        fn stop(&mut self) {
            let _ = self.0.send("stop");
        }
    }

    /// Adds the calls of `recorded` to `seen`, the readings that follow each other as one, until
    /// the source is read after its start number `starts`.
    fn record_until_read(
        recorded: &mpsc::Receiver<&'static str>,
        seen: &mut Vec<&'static str>,
        starts: usize,
    ) {
        loop {
            let call = recorded
                .recv_timeout(Duration::from_secs(5))
                .expect("a call of the source");
            if !(call == "presses" && seen.last() == Some(&"presses")) {
                seen.push(call);
            }
            let started = seen.iter().filter(|&&call| call == "start").count();
            if call == "presses" && started == starts {
                return;
            }
        }
    }

    #[test]
    fn the_source_is_stopped_when_the_window_closes_and_never_read_while_stopped() {
        // A hook left installed while the thread waits outside of `GetMessage` would make the
        // mouse of the whole system lag.
        let (calls, recorded) = mpsc::channel();
        let mut watch = PointerWatch::spawn(move || Ok(RecordedCalls(calls)), || {});
        let mut seen = Vec::new();
        watch.watch(true);
        record_until_read(&recorded, &mut seen, 1);
        watch.watch(false);
        watch.watch(true);
        record_until_read(&recorded, &mut seen, 2);
        assert_eq!(seen, ["start", "presses", "stop", "start", "presses"]);
    }

    #[test]
    fn each_press_told_is_a_click_in_order() {
        // As the hook of Windows tells them, two in one tick too. That a tap of a touchscreen,
        // pressed and released within 1 to 3 ms (issue #277), is told at all is checked by hand
        // only (`docs/tests/windows/overlay-window.md`, step 23).
        let other = Point { x: 10, y: 20 };
        let ticks = [vec![], vec![AT, other], vec![], vec![AT]].into();
        let source = ToldPresses {
            ticks,
            starts: true,
        };
        assert_eq!(clicks_of(source), [AT, other, AT]);
    }

    #[test]
    fn a_source_that_cant_start_tells_the_clicks_unreadable() {
        let (woken, wakes) = mpsc::channel();
        let mut watch = PointerWatch::spawn(
            || {
                Ok(ToldPresses {
                    ticks: VecDeque::from([vec![AT]]),
                    starts: false,
                })
            },
            move || {
                let _ = woken.send(());
            },
        );
        watch.watch(true);
        wakes
            .recv_timeout(Duration::from_secs(5))
            .expect("woken up when the thread stops");

        let mut clicks = Vec::new();
        assert!(!watch.receive(|point| clicks.push(point)));
        assert_eq!(clicks, []);
    }

    #[test]
    fn a_button_held_when_the_watch_starts_is_no_click() {
        assert_eq!(clicks(&[true, true, false, true]), [AT]);
    }

    /// A pointer read from the test, one reading at a time.
    struct ChannelPointer(mpsc::Receiver<bool>);

    impl PolledPointer for ChannelPointer {
        fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>> {
            let down = self.0.recv()?;
            Ok((AT, down))
        }
    }

    #[test]
    fn a_button_held_when_the_watch_starts_again_is_no_click() {
        let (woken, wakes) = mpsc::channel();
        let (readings, pointer) = mpsc::channel::<bool>();
        let mut watch = PointerWatch::spawn(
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
        let mut watch = PointerWatch::spawn(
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
