//! Probe 26a2, throwaway, never merged: the keys held and who has the keyboard, read on the X
//! server for the search of the market.

use x11rb::protocol::xproto::ConnectionExt as _;

use crate::overlay::ScreenRect;
use crate::x11::{Result, Session};

/// What the probe reads of the desktop.
pub struct ProbeDesktop {
    session: Option<Session>,
}

impl Default for ProbeDesktop {
    fn default() -> Self {
        Self::new()
    }
}

impl ProbeDesktop {
    /// Connected to the X server; reads nothing when it can't.
    #[must_use]
    pub fn new() -> Self {
        let session = Session::connect()
            .map_err(|error| log::warn!("Probe: no X connection: {error}"))
            .ok();
        Self { session }
    }

    /// The keys held now, by keycode (37 is the left Ctrl, 50 the left Shift, 65 Space; a letter
    /// is its place on the keyboard, 8 more than its evdev code).
    pub fn keys_down(&mut self) -> Vec<String> {
        let Some(session) = &self.session else {
            return Vec::new();
        };
        let keys = match keymap(session) {
            Ok(keys) => keys,
            Err(error) => {
                log::warn!("Probe: the keys held can't be read: {error}");
                return Vec::new();
            }
        };
        (0..=255_u8)
            .filter(|&code| keys[usize::from(code / 8)] & (1 << (code % 8)) != 0)
            .map(name)
            .collect()
    }

    /// Who has the keyboard: the window over the game, the active window, and the one focused.
    pub fn report(&mut self) -> String {
        let Some(session) = &self.session else {
            return "no X connection".to_owned();
        };
        let overlay = session.overlay().ok().flatten();
        let focused = session.focused().ok();
        let active = session.active_window().ok().flatten();
        format!(
            "X focus on the window over the game: {}; focused {focused:x?}, window over the game \
             {overlay:x?}, active window {active:x?}",
            focused.is_some() && focused == overlay,
        )
    }

    /// Nothing under X11: the window takes the keyboard as for a field edited
    /// (`KeyboardFocus`).
    #[expect(clippy::unused_self, reason = "the interface of the probe of Windows")]
    pub fn take_foreground(&mut self, _place: Option<ScreenRect>) -> Option<String> {
        None
    }
}

/// The 256 keys of the keyboard, a bit each.
fn keymap(session: &Session) -> Result<[u8; 32]> {
    Ok(session.connection().query_keymap()?.reply()?.keys)
}

/// A keycode as the log writes it.
fn name(code: u8) -> String {
    match code {
        9 => "Esc".to_owned(),
        37 => "Ctrl".to_owned(),
        50 => "Shift".to_owned(),
        64 => "Alt".to_owned(),
        65 => "Space".to_owned(),
        105 => "CtrlRight".to_owned(),
        _ => format!("kc{code}"),
    }
}
