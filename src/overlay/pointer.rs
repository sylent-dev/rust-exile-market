//! The pointer while the window over the game is open: each press of a button of the mouse, and
//! where the pointer goes, read from the system a few dozen times per second (its buttons and
//! its place on X11; on Windows, a hook of the mouse for the presses, and its place at each tick
//! of the thread).
//!
//! The game keeps the focus, so that its clicks never reach the application: the system tells
//! them instead ([`super::system::pointer_source`]), which needs no grab and leaves every click to
//! the game, only while the window is open. The moves are told only while the window asks for
//! them ([`Watched::PressesAndMoves`]): each one wakes the interface up.

use std::error::Error;
use std::time::Duration;

use super::system;
use super::{Point, PointerEvent, Watched};
use crate::worker::{OnDrop, Outbox, Waited, Worker};

// The buttons read every few dozen milliseconds, on X11; tested on every system.
#[cfg(any(target_os = "linux", test))]
mod polled;

#[cfg(any(target_os = "linux", test))]
pub(super) use self::polled::{Polled, PolledPointer};

/// How often the pointer is read, shorter than a click of a mouse, a press and its release
/// about 100 ms apart: its buttons and its place read that often on X11; on Windows, the presses
/// of the hook sent on and its place read that often.
pub(super) const TICK: Duration = Duration::from_millis(20);
/// The wait of the thread while nothing is watched: it only ends with an order.
const IDLE_WAIT: Duration = Duration::from_secs(3600);

/// What the pointer did during a tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Tick {
    /// Each press of a button heard meanwhile, where it was, in order.
    pub presses: Vec<Point>,
    /// Where the pointer is at its end; none when the system couldn't tell.
    pub pointer: Option<Point>,
}

/// Where the thread reads the pointer: the system, or a fake one in the tests.
pub(super) trait PointerSource {
    /// Starts hearing the presses, the window open: a button already held is no press.
    fn start(&mut self) -> Result<(), Box<dyn Error>>;
    /// Waits a short while, about [`TICK`], and gives what the pointer did meanwhile.
    fn tick(&mut self) -> Result<Tick, Box<dyn Error>>;
    /// Stops hearing them, the window closed.
    fn stop(&mut self);
}

/// What the thread tells the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Read {
    /// What the pointer did.
    Pointer(PointerEvent),
    /// The pointer can no longer be read (the X server out of reach, the hook of Windows not
    /// installed), which the thread wrote to the log; the thread then waits to be stopped.
    Unreadable,
}

/// The thread that tells the clicks, each where it was pressed, and the moves of the pointer, for
/// as long as this value lives.
pub struct PointerWatch {
    worker: Worker<Read, Option<Watched>>,
    /// What the thread was last asked to watch; nothing while the window is closed.
    watched: Option<Watched>,
    /// The thread stopped: the clicks can no longer be read.
    stopped: bool,
}

impl PointerWatch {
    /// Starts the thread, idle until [`PointerWatch::watch`]; `wake` is called after each click
    /// and each move told, and when the thread stops.
    #[must_use]
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        Self::spawn(system::pointer_source, wake)
    }

    /// Reads the pointer of the source that `open` gives, on the thread, where it is opened.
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
            watched: None,
            stopped: false,
        }
    }

    /// Reads what is `watched` of the pointer while the window is open; nothing while it is
    /// closed.
    /// Each time its moves are asked for, the thread first tells where the pointer is.
    pub fn watch(&mut self, watched: Option<Watched>) {
        if self.watched != watched {
            self.watched = watched;
            self.worker.order(watched);
        }
    }

    /// Gives to `handle` what the pointer did since the last call, in order, without waiting;
    /// `false` once the pointer can no longer be read (the X server out of reach, the hook of
    /// Windows not installed, or the thread gone without being asked to stop), which the thread
    /// or the worker wrote to the log.
    pub fn receive(&mut self, mut handle: impl FnMut(PointerEvent)) -> bool {
        let mut unreadable = false;
        let lost = self.worker.receive(|read| match read {
            Read::Pointer(event) => handle(event),
            Read::Unreadable => unreadable = true,
        });
        if lost || unreadable {
            self.stopped = true;
        }
        !self.stopped
    }
}

/// Sends what the pointer does while the application watches it, until it stops the thread (or
/// stops listening), or the pointer can't be read: why, then.
fn watch(
    source: &mut impl PointerSource,
    outbox: &Outbox<Read, Option<Watched>>,
    wake: &dyn Fn(),
) -> Option<Box<dyn Error>> {
    let mut watched = None;
    // Where the last move told left the pointer, since the last order: an order that asks for
    // the moves is first told where the pointer is.
    let mut told = None;
    loop {
        let waited = if watched.is_some() {
            outbox.pending_order()
        } else {
            Some(outbox.wait_for_order(IDLE_WAIT))
        };
        match waited {
            Some(Waited::Stop) => return None,
            Some(Waited::Order(order)) => {
                if let Err(error) = switch(source, watched, order) {
                    return Some(error);
                }
                watched = order;
                told = None;
            }
            Some(Waited::Elapsed) | None => {}
        }
        let Some(watched) = watched else {
            continue;
        };
        let tick = match source.tick() {
            Ok(tick) => tick,
            Err(error) => return Some(error),
        };
        for event in events(tick, watched, &mut told) {
            if !outbox.send(Read::Pointer(event)) {
                return None;
            }
            wake();
        }
    }
}

/// Starts `source` when the application starts watching, and stops it once it watches nothing:
/// what it watches changing meanwhile leaves the source as it is, a button held still no press.
fn switch(
    source: &mut impl PointerSource,
    was: Option<Watched>,
    order: Option<Watched>,
) -> Result<(), Box<dyn Error>> {
    match (was, order) {
        (None, Some(_)) => source.start(),
        (Some(_), None) => {
            source.stop();
            Ok(())
        }
        (None, None) | (Some(_), Some(_)) => Ok(()),
    }
}

/// What `tick` tells of what is `watched`: each press, then, with the moves, where
/// the pointer is once it is no longer where the last move `told` left it. The presses come
/// first: those of the hook of Windows were heard before the end of the tick, and a press read
/// on X11 is where the pointer is.
fn events(tick: Tick, watched: Watched, told: &mut Option<Point>) -> Vec<PointerEvent> {
    let mut events: Vec<_> = tick.presses.into_iter().map(PointerEvent::Press).collect();
    let moved = match watched {
        Watched::Presses | Watched::PressesWithVeil(_) => None,
        Watched::PressesAndMoves => tick.pointer.filter(|pointer| *told != Some(*pointer)),
    };
    if let Some(pointer) = moved {
        *told = Some(pointer);
        events.push(PointerEvent::Move(pointer));
    }
    events
}

#[cfg(test)]
mod tests;
