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
//!
//! While the window over the game is pinned, the hook also takes from the game the click on the
//! veil, which the clicks go through: it answers Windows that it handled the press, and its
//! release, so that neither reaches the game ([`VeilClicks`], its rule). The thread keeps
//! reading it once the window is closed, until that release
//! ([`crate::overlay::pointer`]): Windows calls the hook only while its thread waits in
//! `GetMessage`.

use std::cell::RefCell;
use std::error::Error;

use winsafe::prelude::*;
use winsafe::{HHOOK, HINSTANCE, HWND, MSG, co};

use crate::overlay::pointer::{PointerSource, TICK, Tick};
use crate::overlay::veil_clicks::{Button, VeilClicks};
use crate::overlay::{Point, VeilZone};

/// The code a low-level hook of the mouse is called with for an event of the mouse (`HC_ACTION`),
/// which `winsafe` doesn't name.
const HC_ACTION: i32 = 0;

/// What a low-level hook of the mouse answers for an event it takes: any value but zero, and
/// Windows passes the event neither to the hooks after it nor to the window under the pointer
/// (`LowLevelMouseProc`).
const TAKEN: isize = 1;

/// What a button of the mouse did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Press,
    Release,
}

/// The messages of the buttons that count as a click, left, middle and right, with what each
/// tells. Every other event is the game's: the moves, the wheel, and the side buttons, whose
/// messages don't tell one from the other (the struct of the event does, read with `unsafe`
/// only).
const BUTTONS: [(co::WM, Button, Action); 6] = [
    (co::WM::LBUTTONDOWN, Button::Left, Action::Press),
    (co::WM::LBUTTONUP, Button::Left, Action::Release),
    (co::WM::MBUTTONDOWN, Button::Middle, Action::Press),
    (co::WM::MBUTTONUP, Button::Middle, Action::Release),
    (co::WM::RBUTTONDOWN, Button::Right, Action::Press),
    (co::WM::RBUTTONUP, Button::Right, Action::Release),
];

thread_local! {
    /// What the hook of this thread heard since the last tick, and the clicks it takes.
    static HEARD: RefCell<Heard> = const { RefCell::new(Heard::new()) };
}

/// What the hook hears between two ticks of its thread, which reads it then. Windows calls the
/// hook on that thread, within a call the thread makes to it (`GetMessage`): the thread never
/// calls Windows while it borrows what was heard, so the hook never finds it borrowed.
struct Heard {
    /// The presses noted since the last tick, or since the hook was installed, each where the
    /// pointer was, `None` where it couldn't be read.
    presses: Vec<Option<Point>>,
    /// The clicks on the veil, taken from the game.
    veil: VeilClicks,
    /// What was taken from the game since the last tick, written to the log at the tick: the
    /// hook itself answers at once.
    took: Vec<(Button, Action)>,
}

impl Heard {
    /// Nothing heard, no veil, and no press taken.
    const fn new() -> Self {
        Self {
            presses: Vec::new(),
            veil: VeilClicks::new(),
            took: Vec::new(),
        }
    }

    /// Notes what `button` did, a press where the pointer is (`pointer`); whether it is taken
    /// from the game.
    fn button(&mut self, button: Button, action: Action, pointer: Option<Point>) -> bool {
        let taken = match action {
            Action::Press => {
                self.presses.push(pointer);
                self.veil.pressed(button, pointer)
            }
            Action::Release => self.veil.released(button),
        };
        if taken {
            self.took.push((button, action));
        }
        taken
    }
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
            // What the last hook left is forgotten: a press would close the window that opens
            // now, where the pointer was then, and a release it waited for in vain would be
            // taken from a click the game got whole since. Nothing is heard before the next
            // `GetMessage`, within which Windows calls the hook.
            HEARD.with_borrow_mut(|heard| *heard = Heard::new());
        }
        Ok(())
    }

    fn tick(&mut self) -> Result<Tick, Box<dyn Error>> {
        if self.listening.is_none() {
            return Err("the hook of the mouse isn't installed".into());
        }
        wait_for_tick()?;
        let (noted, took) = HEARD.with_borrow_mut(|heard| {
            (
                std::mem::take(&mut heard.presses),
                std::mem::take(&mut heard.took),
            )
        });
        for (button, action) in took {
            log_taken(button, action);
        }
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
        self.listening = None;
    }

    fn take_presses_on(&mut self, veil: Option<VeilZone>) {
        HEARD.with_borrow_mut(|heard| heard.veil.cover(veil));
    }

    fn owes_release(&self) -> bool {
        HEARD.with_borrow(|heard| heard.veil.owes_release())
    }
}

/// Writes to the log what the hook took from the game.
fn log_taken(button: Button, action: Action) {
    let button = match button {
        Button::Left => "left",
        Button::Middle => "middle",
        Button::Right => "right",
    };
    let what = match action {
        Action::Press => "A press",
        Action::Release => "The release",
    };
    log::info!("{what} of the {button} button on the veil over the game was taken from the game");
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
/// where the pointer is, and takes from the game the press on the veil and its release
/// ([`Heard::button`]). The point of the event, in its struct (`lparam`), can only be read with
/// `unsafe`; the probe of #277 found the pointer, read by its thread just after its hook
/// returned, at that point within the same millisecond (2026-11-26), and the probe of step
/// 20c5a took four clicks of a mouse on the veil by the pointer read within the hook
/// (2026-12-24); a tap wasn't measured: one in the game right after one in the window, read in
/// the window, would leave it open and reach the game (`docs/tests/windows/overlay-window.md`,
/// step 23).
extern "system" fn on_mouse(code: i32, wparam: usize, lparam: isize) -> isize {
    if code == HC_ACTION
        && let Some((button, action)) = button_event(wparam)
    {
        // Read before what the hook heard is borrowed, and only where it tells something.
        let pointer = match action {
            Action::Press => pointer(),
            Action::Release => None,
        };
        if HEARD.with_borrow_mut(|heard| heard.button(button, action, pointer)) {
            return TAKEN;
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

/// The button and what it did, for the message of an event of the mouse that counts as a click;
/// none for any other event.
fn button_event(message: usize) -> Option<(Button, Action)> {
    BUTTONS
        .into_iter()
        .find(|(code, ..)| usize::try_from(code.raw()) == Ok(message))
        .map(|(_, button, action)| (button, action))
}
