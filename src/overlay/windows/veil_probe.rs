//! PROBE of step 20c5a, thrown away: the veil over the game on Windows, in three ways the name of
//! the executable picks (`exile-market-1.exe`…):
//!
//! 1. a transparent window the clicks go through, the hook of the mouse taking the click;
//! 2. the same, translucent by its layered attributes rather than by its own pixels;
//! 3. a transparent window that takes the click, the focus then given back to the game.

use std::cell::{Cell, RefCell};
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;

use egui::{Color32, Context, ViewportBuilder, ViewportId, WindowLevel, pos2, vec2};
use winsafe::{COLORREF, HWND, HwndPlace, POINT, SIZE, co};

use super::super::game_focus::Desktop as _;
use super::WindowsDesktop;
use crate::overlay::{Point, ScreenRect};

pub const OVERLAY_TITLE: &str = "Exile Market over the game (probe)";
const VEIL_TITLE: &str = "Exile Market veil (probe)";
/// 20 % of black.
const ALPHA: u8 = 51;

/// Esc was pressed while the window is pinned.
pub static ESCAPED: AtomicBool = AtomicBool::new(false);

/// What the hook reads: the game and the window over it, while the veil is shown.
static VEIL: Mutex<Option<(ScreenRect, Option<ScreenRect>)>> = Mutex::new(None);

thread_local! {
    /// The buttons whose press the hook took, their release to take too.
    static TAKEN: Cell<u8> = const { Cell::new(0) };
    /// What the hook did, written to the log at the next tick.
    static SAID: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// The way tried, from the name of the executable; the first by default.
pub fn mode() -> u8 {
    static MODE: OnceLock<u8> = OnceLock::new();
    *MODE.get_or_init(|| {
        let name = std::env::current_exe()
            .ok()
            .and_then(|path| Some(path.file_stem()?.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let mode = match name.chars().last() {
            Some('2') => 2,
            Some('3') => 3,
            _ => 1,
        };
        log::info!("PROBE: veil, way {mode}");
        mode
    })
}

fn foreground() -> &'static str {
    match HWND::GetForegroundWindow() {
        None => "none",
        Some(window) if super::is_ours(&window) => "ours",
        Some(window) => {
            let class = window.GetClassName().unwrap_or_default();
            let title = window.GetWindowText().unwrap_or_default();
            if crate::game_window::is_game_window(&title, &class) {
                "the game"
            } else {
                "another window"
            }
        }
    }
}

/// The hook: whether it takes this event, a press on the veil or the release of one it took.
pub fn takes(message: usize, pointer: Option<Point>) -> bool {
    if mode() == 3 {
        return false;
    }
    let is = |code: co::WM| usize::try_from(code.raw()) == Ok(message);
    let (button, press) = if is(co::WM::LBUTTONDOWN) {
        (1, true)
    } else if is(co::WM::RBUTTONDOWN) {
        (2, true)
    } else if is(co::WM::MBUTTONDOWN) {
        (4, true)
    } else if is(co::WM::LBUTTONUP) {
        (1, false)
    } else if is(co::WM::RBUTTONUP) {
        (2, false)
    } else if is(co::WM::MBUTTONUP) {
        (4, false)
    } else {
        return false;
    };
    let taken = TAKEN.get();
    if press {
        let on_veil = pointer.is_some_and(|point| {
            VEIL.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .is_some_and(|(game, window)| {
                    game.contains(point) && !window.is_some_and(|window| window.contains(point))
                })
        });
        if on_veil {
            TAKEN.set(taken | button);
            say(format!("press of button {button} taken at {pointer:?}"));
        }
        on_veil
    } else {
        let ours = taken & button != 0;
        if ours {
            TAKEN.set(taken & !button);
            say(format!("release of button {button} taken at {pointer:?}"));
        }
        ours
    }
}

fn say(what: String) {
    SAID.with_borrow_mut(|said| said.push(what));
}

/// Whether the release of a press the hook took is still to come.
pub fn waits_for_release() -> bool {
    TAKEN.get() != 0
}

pub fn forget_taken() {
    TAKEN.set(0);
}

/// Writes what the hook did, at a tick of its thread.
pub fn log_said() {
    for what in SAID.with_borrow_mut(std::mem::take) {
        log::info!("PROBE: {what}, in front: {}", foreground());
    }
}

/// The veil as the interface drives it.
#[derive(Default)]
pub struct Veil {
    /// It was shown at the last frame.
    shown: bool,
    /// Way 3: closed by a click, its release waited for.
    releasing: bool,
    /// The order of the windows was written since it shows.
    order_told: bool,
    game: Option<ScreenRect>,
}

impl Veil {
    /// Draws the veil over the `game` while the window over the game, at `window`, is pinned.
    pub fn show(
        &mut self,
        ctx: &Context,
        pinned: Option<ScreenRect>,
        window: Option<ScreenRect>,
        scale: f32,
    ) {
        *VEIL.lock().unwrap_or_else(PoisonError::into_inner) = pinned.map(|game| (game, window));
        let held = [co::VK::LBUTTON, co::VK::RBUTTON, co::VK::MBUTTON]
            .into_iter()
            .any(winsafe::GetAsyncKeyState);
        if pinned.is_some() {
            self.game = pinned;
            self.releasing = false;
        } else if self.shown && mode() == 3 && held {
            if !self.releasing {
                log::info!("PROBE: closed, button held, in front: {}", foreground());
            }
            self.releasing = true;
        } else {
            self.releasing = false;
        }
        let shown = pinned.is_some() || self.releasing;
        if shown != self.shown {
            log::info!(
                "PROBE: veil {}, over {:?}, scale {scale}, in front: {}",
                if shown { "shown" } else { "hidden" },
                self.game,
                foreground()
            );
        }
        let was_shown = std::mem::replace(&mut self.shown, shown);
        self.draw(ctx, shown, scale);
        if shown {
            self.place_under_the_window(was_shown);
            if self.releasing {
                ctx.request_repaint_after(Duration::from_millis(10));
            }
        } else if was_shown && mode() == 3 {
            let given = foreground() == "ours" && WindowsDesktop.activate_game();
            log::info!(
                "PROBE: focus given back: {given}, in front: {}",
                foreground()
            );
        }
    }

    fn draw(&self, ctx: &Context, shown: bool, scale: f32) {
        let mut builder = ViewportBuilder::default()
            .with_title(VEIL_TITLE)
            .with_decorations(false)
            .with_active(false)
            .with_taskbar(false)
            .with_resizable(false)
            .with_transparent(mode() != 2)
            .with_mouse_passthrough(mode() != 3)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_visible(shown);
        if let Some(game) = self.game {
            #[expect(clippy::cast_precision_loss, reason = "a position of the screen")]
            let points = |pixels: i32| pixels as f32 / scale;
            builder = builder
                .with_position(pos2(points(game.x), points(game.y)))
                // A row less than the screen: a window of OpenGL that covers it whole may be
                // drawn without the compositor, opaque.
                .with_inner_size(vec2(points(game.width), points(game.height - 1)));
        }
        let color = if mode() == 2 {
            Color32::BLACK
        } else {
            Color32::from_black_alpha(ALPHA)
        };
        ctx.show_viewport_immediate(ViewportId::from_hash_of("veil-probe"), builder, |ui, _| {
            let rect = ui.ctx().content_rect();
            ui.painter().rect_filled(rect, 0.0, color);
        });
    }

    /// Puts the veil just under the window over the game, and writes how it was before.
    fn place_under_the_window(&mut self, was_shown: bool) {
        if !was_shown {
            self.order_told = false;
        }
        let (Some(veil), Some(window)) = (find(VEIL_TITLE), find(OVERLAY_TITLE)) else {
            log::warn!("PROBE: the veil or the window over the game not found");
            return;
        };
        if mode() == 2
            && !was_shown
            && let Err(error) =
                veil.SetLayeredWindowAttributes(COLORREF::from_rgb(0, 0, 0), ALPHA, co::LWA::ALPHA)
        {
            log::warn!("PROBE: the veil can't be made translucent: {error}");
        }
        if !self.order_told {
            self.order_told = true;
            log::info!(
                "PROBE: the veil came {} the window over the game; its place {:?}",
                if is_above(&veil, &window) {
                    "ABOVE"
                } else {
                    "under"
                },
                veil.GetWindowRect()
                    .map(|rect| (rect.left, rect.top, rect.right, rect.bottom)),
            );
        }
        if let Err(error) = veil.SetWindowPos(
            HwndPlace::Hwnd(window),
            POINT::default(),
            SIZE::default(),
            co::SWP::NOMOVE | co::SWP::NOSIZE | co::SWP::NOACTIVATE,
        ) {
            log::warn!("PROBE: the veil can't be placed: {error}");
        }
    }
}

fn find(title: &str) -> Option<HWND> {
    HWND::FindWindow(None, Some(title)).ok().flatten()
}

/// Whether `above` is above `under` in the stack.
fn is_above(above: &HWND, under: &HWND) -> bool {
    let mut next = under.GetWindow(co::GW::HWNDPREV).ok();
    while let Some(window) = next {
        if window == *above {
            return true;
        }
        next = window.GetWindow(co::GW::HWNDPREV).ok();
    }
    false
}

/// At a press of the hotkey, before its keys: way 3 hides the veil, which takes the pointer from
/// the game, and lets the game see it again.
pub fn before_copy() {
    let shown = VEIL
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some();
    if !shown {
        return;
    }
    if mode() == 3
        && let Some(veil) = find(VEIL_TITLE)
    {
        veil.ShowWindow(co::SW::HIDE);
        std::thread::sleep(Duration::from_millis(60));
    }
    log::info!(
        "PROBE: hotkey pressed while pinned, in front: {}",
        foreground()
    );
}
