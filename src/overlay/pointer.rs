//! The pointer while the window over the game is open: each press of a button of the mouse, and
//! where the pointer goes, read from the system a few dozen times per second (its buttons and
//! its place on X11; on Windows, a hook of the mouse for the presses, and its place at each tick
//! of the thread).
//!
//! The game keeps the focus, so that its clicks never reach the application: the system tells
//! them instead ([`super::system::pointer_source`]), which needs no grab and leaves every click to
//! the game, only while the window is open. The moves are told only while the window asks for
//! them ([`Watched::PressesAndMoves`]): each one wakes the interface up.
//!
//! But for the click on the veil of a pinned window ([`Watched::PressesWithVeil`]), which never
//! reaches the game. On X11, the veil is a window that takes it. On Windows, the clicks go
//! through the veil, and the source takes them ([`PointerSource::take_presses_on`]): it then
//! owes the game the release of each press it took, which comes once the window is closed, so
//! the thread keeps reading it until then ([`RELEASE_WAIT`]). It takes one press per answer of
//! the application ([`PointerWatch::watch`]): its interface frozen, one click is lost, two at
//! most, and the next ones go to the game again.

use std::error::Error;
use std::time::{Duration, Instant};

use super::system;
use super::{Point, PointerEvent, VeilZone, Watched};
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
/// How long the thread keeps reading its source once the window is closed, for the release of a
/// press the source took: far longer than a click, so that only a release that never comes
/// ends it (the session locked while the button was held), the source then stopped all the same.
const RELEASE_WAIT: Duration = Duration::from_secs(30);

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
    /// Takes from the game the next press on `veil` and its release, while the window is
    /// pinned; none otherwise. One press a call: the application calls again after each press
    /// it is told ([`PointerWatch::watch`]), and a source that took them all would take them
    /// from every program for as long as the interface no longer runs. Nothing by default: on
    /// X11, the veil is a window, which takes them itself.
    fn take_presses_on(&mut self, _veil: Option<VeilZone>) {}
    /// Whether a press it took still waits for its release, which it must take too: asked while
    /// it hears the presses, it is then kept until that release, the window closed. Never by
    /// default.
    fn owes_release(&self) -> bool {
        false
    }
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
    /// A press was told since the last order: the next one answers it ([`Self::watch`]).
    press_unanswered: bool,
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
            press_unanswered: false,
            stopped: false,
        }
    }

    /// Reads what is `watched` of the pointer while the window is open; nothing while it is
    /// closed. Asked at each frame, once what the pointer did is taken in ([`Self::receive`]):
    /// the thread is told when what is watched changed, and after each press it told, changed
    /// or not, which answers that press. An interface that no longer runs never answers.
    /// Each time it is told that the moves are asked for, the window opened again on another
    /// item included, the thread first tells where the pointer is.
    pub fn watch(&mut self, watched: Option<Watched>) {
        let answers = std::mem::take(&mut self.press_unanswered);
        if answers || self.watched != watched {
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
        let mut pressed = false;
        let lost = self.worker.receive(|read| match read {
            Read::Pointer(event) => {
                pressed |= is_answered(event);
                handle(event);
            }
            Read::Unreadable => unreadable = true,
        });
        self.press_unanswered |= pressed;
        if lost || unreadable {
            self.stopped = true;
        }
        !self.stopped
    }
}

/// Whether the application answers `event` with an order: a press, which the source may have
/// taken. Not a move: the thread tells where the pointer is at each order that asks for the
/// moves, and would be answered for ever.
fn is_answered(event: PointerEvent) -> bool {
    match event {
        PointerEvent::Press(_) => true,
        PointerEvent::Move(_) => false,
    }
}

/// What the thread does with its source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Nothing: the window is closed, the source stopped.
    Idle,
    /// It tells the application what it watches of the pointer, the window open.
    Watching(Watched),
    /// The window is closed, and the source still owes the release of a press it took: it is
    /// read, and what the pointer does told to no one, until that release, or `until` at most.
    OwedRelease { until: Instant },
}

/// Sends what the pointer does while the application watches it, until it stops the thread (or
/// stops listening), or the pointer can't be read: why, then.
fn watch(
    source: &mut impl PointerSource,
    outbox: &Outbox<Read, Option<Watched>>,
    wake: &dyn Fn(),
) -> Option<Box<dyn Error>> {
    let mut mode = Mode::Idle;
    // Where the last move told left the pointer, since the last order: an order that asks for
    // the moves is first told where the pointer is.
    let mut told = None;
    loop {
        let mut waited = match mode {
            Mode::Idle => Some(outbox.wait_for_order(IDLE_WAIT)),
            // Without waiting: the source does, at each tick.
            Mode::Watching(_) | Mode::OwedRelease { .. } => outbox.pending_order(),
        };
        // Every order sent since the last tick, each in its turn: what is watched says where
        // the veil is, at each frame its window changes, faster than the ticks come. One order
        // a tick, the source would take the clicks on the veil of several ticks before.
        while let Some(Waited::Order(order)) = waited {
            mode = match switch(source, mode, order, Instant::now()) {
                Ok(mode) => mode,
                Err(error) => return Some(error),
            };
            told = None;
            waited = outbox.pending_order();
        }
        if waited == Some(Waited::Stop) {
            return None;
        }
        match mode {
            Mode::Idle => {}
            Mode::Watching(watched) => {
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
            Mode::OwedRelease { until } => {
                // A press heard meanwhile is no click: the window is closed.
                if let Err(error) = source.tick() {
                    return Some(error);
                }
                mode = once_released(source, until, Instant::now());
            }
        }
    }
}

/// What the thread does once the application asks for `order`, at `now`: `source` starts when
/// the application starts watching, is told where the veil is at each order that watches
/// something, changed or not, and that the veil is gone at the order that ends the watching; it
/// stops then, once it owes no release ([`once_released`]). What is watched changing meanwhile
/// leaves it running, a button held still no press; so does the window opening again while a
/// release is owed.
fn switch(
    source: &mut impl PointerSource,
    was: Mode,
    order: Option<Watched>,
    now: Instant,
) -> Result<Mode, Box<dyn Error>> {
    match (was, order) {
        (Mode::Idle, None) => Ok(Mode::Idle),
        (Mode::Idle, Some(watched)) => {
            source.start()?;
            source.take_presses_on(veil(watched));
            Ok(Mode::Watching(watched))
        }
        (Mode::Watching(_) | Mode::OwedRelease { .. }, Some(watched)) => {
            source.take_presses_on(veil(watched));
            Ok(Mode::Watching(watched))
        }
        (Mode::Watching(_), None) => {
            source.take_presses_on(None);
            Ok(once_released(source, now + RELEASE_WAIT, now))
        }
        (Mode::OwedRelease { until }, None) => Ok(Mode::OwedRelease { until }),
    }
}

/// What the thread does at `now`, the window closed: it stops `source` once it owes no release,
/// and reads it until then, `until` at most.
fn once_released(source: &mut impl PointerSource, until: Instant, now: Instant) -> Mode {
    let owed = source.owes_release();
    if owed && now < until {
        return Mode::OwedRelease { until };
    }
    if owed {
        log::warn!(
            "The release of a click on the veil over the game never came: it is no longer \
             waited for"
        );
    }
    source.stop();
    Mode::Idle
}

/// Where the veil is, by what is `watched`: while the window is pinned.
fn veil(watched: Watched) -> Option<VeilZone> {
    match watched {
        Watched::Presses | Watched::PressesAndMoves { .. } => None,
        Watched::PressesWithVeil(veil) => Some(veil),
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
        Watched::PressesAndMoves { .. } => tick.pointer.filter(|pointer| *told != Some(*pointer)),
    };
    if let Some(pointer) = moved {
        *told = Some(pointer);
        events.push(PointerEvent::Move(pointer));
    }
    events
}

#[cfg(test)]
mod tests;
