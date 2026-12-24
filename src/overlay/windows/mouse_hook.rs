//! The pointer on Windows while the window over the game is open: the presses of the buttons of
//! the mouse, told by a low-level hook of the mouse (`WH_MOUSE_LL`), and the place of the
//! pointer, read at each tick of the thread, through the safe calls of `winsafe`.
//!
//! Windows sends the press and the release of a tap on a touchscreen within 1 to 3 ms, and a long
//! press as a right click as short, which the buttons read every 20 ms miss; the hook is told of
//! each one (issue #277: 7 taps of 7 over the game, measured by its reporter on a ROG Ally on
//! 2026-11-25 and 2026-11-26).
//!
//! Every event of the mouse of the system, its moves too, waits for the hook to return: the
//! thread waits in `GetMessage`, within which Windows calls the hook, rather than polling, and the
//! hook only notes the press, since Windows removes a hook that answers too slowly without a word.
//! The thread wakes at each tick of a timer of its own, to send the presses noted on, to read
//! where the pointer is and to read the orders of the application: `PostThreadMessage`, which
//! would wake it at once, and `DispatchMessage` are `unsafe` in `winsafe`. The moves are read at
//! the tick rather than noted by the hook, which is called for each one: the application takes
//! them in at each tick all the same, and the hook does no more than before.

use std::cell::RefCell;
use std::error::Error;

use winsafe::prelude::*;
use winsafe::{HHOOK, HINSTANCE, HWND, MSG, co};

use crate::overlay::Point;
use crate::overlay::pointer::{PointerSource, TICK, Tick};

/// The code a low-level hook of the mouse is called with for an event of the mouse (`HC_ACTION`),
/// which `winsafe` doesn't name.
const HC_ACTION: i32 = 0;

/// The messages of a press that count as a click: left, middle and right.
const PRESSES: [co::WM; 3] = [
    co::WM::LBUTTONDOWN,
    co::WM::MBUTTONDOWN,
    co::WM::RBUTTONDOWN,
];

thread_local! {
    /// The presses the hook of this thread noted since the last tick, or since it was installed,
    /// each where the pointer was, `None` where it couldn't be read.
    static NOTED: RefCell<Vec<Option<Point>>> = const { RefCell::new(Vec::new()) };
}

/// The presses of the buttons, told by the hook while the window over the game is open, and the
/// place of the pointer.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the interface of the pointer of X11, whose connection may fail"
)]
pub(in crate::overlay) fn pointer_source() -> Result<impl PointerSource, Box<dyn Error>> {
    Ok(MouseHook { listening: None })
}

/// The hook of the mouse, installed while the presses are heard.
struct MouseHook {
    listening: Option<Listening>,
}

impl PointerSource for MouseHook {
    fn start(&mut self) -> Result<(), Box<dyn Error>> {
        if self.listening.is_none() {
            self.listening = Some(Listening::install()?);
            // A press left from the last hook would close the window that opens now, where the
            // pointer was then. None is noted before the next `GetMessage`, within which Windows
            // calls the hook.
            NOTED.with_borrow_mut(Vec::clear);
            super::veil_probe::forget_taken();
        }
        Ok(())
    }

    fn tick(&mut self) -> Result<Tick, Box<dyn Error>> {
        if self.listening.is_none() {
            return Err("the hook of the mouse isn't installed".into());
        }
        wait_for_tick()?;
        super::veil_probe::log_said();
        let noted = NOTED.with_borrow_mut(std::mem::take);
        let presses = noted
            .into_iter()
            .filter_map(|point| {
                if point.is_none() {
                    log::warn!("A click in the game was lost: the pointer couldn't be read");
                }
                point
            })
            .collect();
        // A place that can't be read tells no move, without a word: written at each tick, it
        // would fill the log.
        Ok(Tick {
            presses,
            pointer: pointer(),
        })
    }

    fn stop(&mut self) {
        // PROBE: the hook stays until the release of the press it took.
        let since = std::time::Instant::now();
        while self.listening.is_some()
            && super::veil_probe::waits_for_release()
            && since.elapsed() < std::time::Duration::from_secs(5)
            && wait_for_tick().is_ok()
        {}
        super::veil_probe::log_said();
        self.listening = None;
    }
}

/// The hook and the timer of the thread, removed when dropped.
struct Listening {
    hook: HHOOK,
    timer: usize,
}

impl Listening {
    /// Installs the hook of the mouse and its timer on this thread; why it failed otherwise.
    fn install() -> Result<Self, Box<dyn Error>> {
        let tick_ms = u32::try_from(TICK.as_millis()).expect("a tick of 20 ms");
        let timer = HWND::NULL
            .SetTimer(0, tick_ms, None)
            .map_err(|error| format!("the timer of the pointer can't be set: {error}"))?;
        // The module of this executable, as the probe of #277 gave it.
        let hook = HINSTANCE::GetModuleHandle(None).and_then(|module| {
            HHOOK::SetWindowsHookEx(co::WH::MOUSE_LL, on_mouse, Some(&module), None)
        });
        match hook {
            Ok(hook) => Ok(Self { hook, timer }),
            Err(error) => {
                kill_timer(timer);
                Err(format!("the hook of the mouse can't be installed: {error}").into())
            }
        }
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        if let Err(error) = self.hook.UnhookWindowsHookEx() {
            log::warn!("The hook of the mouse can't be removed: {error}");
        }
        kill_timer(self.timer);
    }
}

/// Removes the timer of the thread; a tick already posted still ends a wait, which is harmless.
fn kill_timer(timer: usize) {
    if let Err(error) = HWND::NULL.KillTimer(timer) {
        log::warn!("The timer of the pointer can't be removed: {error}");
    }
}

/// Waits for the next tick of the timer, the hook called meanwhile within `GetMessage`.
fn wait_for_tick() -> Result<(), Box<dyn Error>> {
    let mut message = MSG::default();
    loop {
        if !winsafe::GetMessage(&mut message, None, 0, 0)? {
            return Err("the thread of the pointer was asked to quit".into());
        }
        if message.message == co::WM::TIMER {
            return Ok(());
        }
    }
}

/// The hook, called by Windows on this thread for each event of the mouse: notes each press,
/// where the pointer is. The point of the event, in its struct (`lparam`), can only be read with
/// `unsafe`; the probe of #277 found the pointer, read by its thread just after its hook
/// returned, at that point within the same millisecond (2026-11-26), but the pointer read within
/// the hook wasn't measured: a tap in the game right after a tap in the window, read in the
/// window, would leave it open (`docs/tests/windows/overlay-window.md`, step 23).
extern "system" fn on_mouse(code: i32, wparam: usize, lparam: isize) -> isize {
    if code == HC_ACTION {
        let point = pointer();
        if is_press(wparam) {
            NOTED.with_borrow_mut(|noted| noted.push(point));
        }
        if super::veil_probe::takes(wparam, point) {
            return 1;
        }
    }
    winsafe::CallNextHookEx(code, wparam, lparam)
}

/// Where the pointer is; none when Windows can't tell.
fn pointer() -> Option<Point> {
    winsafe::GetCursorPos().ok().map(|point| Point {
        x: point.x,
        y: point.y,
    })
}

/// Whether the message of an event of the mouse is a press of a button that counts as a click.
fn is_press(message: usize) -> bool {
    PRESSES
        .into_iter()
        .any(|press| usize::try_from(press.raw()) == Ok(message))
}
