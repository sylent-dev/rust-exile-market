//! The stand-ins of what a system lacks of the window over the game, with the interface of the
//! real ones and no state: the activation of Linux elsewhere, and everything on macOS, where
//! nothing is built yet for the client of the game (`backlog.md`, Features).

use std::time::{Duration, Instant};

use super::Overlay;
#[cfg(not(target_os = "windows"))]
use super::{PointerEvent, ScreenRect, Watched};

/// The window over the game never becomes the active window on this system: only Wine holds
/// the pointer of the game, on Linux.
#[derive(Default)]
pub struct Activation;

#[expect(
    clippy::unused_self,
    reason = "the interface of the activation of Linux, without its state"
)]
impl Activation {
    /// The stand-in, which never makes the window the active window.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Nothing to carry: the window never becomes the active window.
    pub fn hotkey(&mut self) {}

    /// Never the active window.
    #[must_use]
    pub fn holds(&self) -> bool {
        false
    }

    /// Nothing to follow.
    pub fn editing(&mut self, _editing: bool) {}

    /// Esc is left to the game.
    #[must_use]
    pub fn escape_closes(&self) -> bool {
        false
    }

    /// Never the active window, never lost.
    #[must_use]
    pub fn lost(&self) -> bool {
        false
    }

    /// Nothing to wait for: the window never becomes the active window by this activation. But
    /// it is the one that takes that the player left `overlay` without a click that the desktop
    /// sees, as on Linux: on Windows, where a field edited gives the window the focus, the game
    /// then gets it back.
    pub fn follow_overlay(
        &mut self,
        overlay: &mut Overlay,
        _pending: impl Fn() -> bool,
        _now: Instant,
    ) -> Option<Duration> {
        if overlay.take_back_to_game() {
            #[cfg(target_os = "windows")]
            super::windows::give_back_once_left();
        }
        None
    }
}

/// No veil over the game on this system (macOS).
#[cfg(not(target_os = "windows"))]
pub struct Veil;

#[cfg(not(target_os = "windows"))]
#[expect(
    clippy::unused_self,
    reason = "the interface of the veil of Linux, without its state"
)]
impl Veil {
    /// The stand-in, which never shows.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Nothing to show, and nothing to wait for.
    pub fn follow_overlay(
        &mut self,
        _overlay: &Overlay,
        _place: Option<ScreenRect>,
        _now: Instant,
    ) -> Option<Duration> {
        None
    }
}

/// No window over the game on this system (macOS): no pointer to watch.
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub struct PointerWatch;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
#[expect(
    clippy::unused_self,
    reason = "the interface of the pointer watch of Linux and Windows, without its state"
)]
impl PointerWatch {
    /// The stand-in, without thread: the pointer isn't read.
    #[must_use]
    pub fn start(_wake: impl Fn() + Send + 'static) -> Self {
        Self
    }

    /// No pointer to read.
    pub fn watch(&mut self, _watched: Option<Watched>) {}

    /// No click nor move, and nothing that stopped.
    pub fn receive(&mut self, _handle: impl FnMut(PointerEvent)) -> bool {
        true
    }
}

/// No window over the game on this system (macOS): no keyboard to give.
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
#[derive(Default)]
pub struct KeyboardFocus;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
#[expect(
    clippy::unused_self,
    reason = "the interface of the keyboard of Linux, without its state"
)]
impl KeyboardFocus {
    /// The stand-in, which never holds the keyboard.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Never held.
    pub fn follow(&mut self, _editing: bool) -> bool {
        false
    }

    /// Never held.
    #[must_use]
    pub fn held(&self) -> bool {
        false
    }
}

/// Probe 26a2, throwaway: nothing to read on this system (macOS).
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
#[derive(Default)]
pub struct ProbeDesktop;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
#[expect(clippy::unused_self, reason = "the interface of the probe of Linux")]
impl ProbeDesktop {
    /// The stand-in.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// No key read.
    pub fn keys_down(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// Nothing to tell.
    pub fn report(&mut self) -> String {
        String::new()
    }

    /// Nothing asked.
    pub fn take_foreground(&mut self, _place: Option<super::ScreenRect>) -> Option<String> {
        None
    }
}
