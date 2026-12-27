//! The window of the veil on Windows ([`layered_veil`]), through the safe Win32 calls of
//! `winsafe`: eframe gives no handle of a window it draws, so the veil is found by its title
//! among the windows of the thread that draws them, then made translucent by its layered
//! attributes and put under the window over the game (`docs/technical-choices.md`, Veil over the
//! game on Windows).

use std::error::Error;
use std::time::{Duration, Instant};

use winsafe::{COLORREF, HWND, HwndPlace, POINT, SIZE, co};

use super::is_ours;
use crate::overlay::layered_veil::{self, TITLE, VeilWindow};
use crate::overlay::{Overlay, ScreenRect};

/// How opaque the veil is, of 255: 20 % of black (`specs.md`, Visual style).
const OPACITY: u8 = 51;

/// The veil over the game on Windows, its window drawn by the application.
pub type Veil = layered_veil::Veil<LayeredWindow>;

impl Veil {
    /// The veil, hidden.
    #[must_use]
    pub fn new() -> Self {
        Self::with(LayeredWindow)
    }

    /// Follows `overlay`, the window over the game, last drawn at `place`, at each frame, before
    /// the application draws the veil: the veil shows while that window is pinned. Never waits
    /// for a frame.
    pub fn follow_overlay(
        &mut self,
        overlay: &Overlay,
        place: Option<ScreenRect>,
        _now: Instant,
    ) -> Option<Duration> {
        self.follow(overlay.is_pinned(), place);
        None
    }
}

impl Default for Veil {
    fn default() -> Self {
        Self::new()
    }
}

/// The window of the veil among those of the application.
pub struct LayeredWindow;

impl VeilWindow for LayeredWindow {
    fn prepare(&mut self, overlay: Option<ScreenRect>) -> Result<(), Box<dyn Error>> {
        let veil = find()?;
        // While it is still hidden: set once it shows, the veil flashed opaque at its first
        // pin (the probe of step 20c5a). Set again at each pin, should eframe ever make the
        // window again, which would lose them.
        veil.SetLayeredWindowAttributes(COLORREF::from_rgb(0, 0, 0), OPACITY, co::LWA::ALPHA)
            .map_err(|error| format!("its window can't be made translucent: {error}"))?;
        put_under_overlay(&veil, overlay);
        Ok(())
    }
}

/// The window of the veil: the one with its title among the windows of this thread, which draws
/// every window of the application.
fn find() -> Result<HWND, Box<dyn Error>> {
    let mut found = None;
    // Every window is looked at: Windows tells an enumeration stopped as one that failed.
    let listed = winsafe::EnumThreadWindows(winsafe::GetCurrentThreadId(), |window| {
        if window.GetWindowText().is_ok_and(|title| title == TITLE) {
            found = Some(window);
        }
        true
    });
    match (found, listed) {
        (Some(window), _) => Ok(window),
        (None, Ok(())) => Err("its window isn't found".into()),
        (None, Err(error)) => {
            Err(format!("the windows of the application can't be listed: {error}").into())
        }
    }
}

/// Puts the `veil` just under the window over the game: the window of this application in the
/// middle of `overlay`, where it was last drawn, the veil still hidden (Windows finds no hidden
/// window at a point). The veil is left where it is when that window isn't found there: created
/// before it, it is under it already unless something raised it since, and above it, it would
/// only darken it, the clicks going through.
fn put_under_overlay(veil: &HWND, overlay: Option<ScreenRect>) {
    let window = overlay
        .and_then(|place| {
            let middle = POINT::with(place.x + place.width / 2, place.y + place.height / 2);
            HWND::WindowFromPoint(middle)
        })
        .filter(|window| is_ours(window) && window != veil);
    let Some(window) = window else {
        log::info!(
            "The window over the game isn't found at its place: the veil is left where it is \
             among the windows"
        );
        return;
    };
    if let Err(error) = veil.SetWindowPos(
        HwndPlace::Hwnd(window),
        POINT::default(),
        SIZE::default(),
        co::SWP::NOMOVE | co::SWP::NOSIZE | co::SWP::NOACTIVATE,
    ) {
        log::warn!("The veil can't be put under the window over the game: {error}");
    }
}
