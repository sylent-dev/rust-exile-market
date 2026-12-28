//! Probe 26a2, throwaway, never merged: the keys held, the foreground window, and the
//! foreground asked of Windows for the search of the market.

use winsafe::{HWND, POINT, co};

use super::is_ours;
use crate::overlay::ScreenRect;

/// The keys the probe reads: `GetAsyncKeyState` takes a named key (a raw one is `unsafe` in
/// `winsafe`).
const KEYS: [(&str, co::VK); 40] = [
    ("Ctrl", co::VK::CONTROL),
    ("Shift", co::VK::SHIFT),
    ("Alt", co::VK::MENU),
    ("Space", co::VK::SPACE),
    ("A", co::VK::CHAR_A),
    ("B", co::VK::CHAR_B),
    ("C", co::VK::CHAR_C),
    ("D", co::VK::CHAR_D),
    ("E", co::VK::CHAR_E),
    ("F", co::VK::CHAR_F),
    ("G", co::VK::CHAR_G),
    ("H", co::VK::CHAR_H),
    ("I", co::VK::CHAR_I),
    ("J", co::VK::CHAR_J),
    ("K", co::VK::CHAR_K),
    ("L", co::VK::CHAR_L),
    ("M", co::VK::CHAR_M),
    ("N", co::VK::CHAR_N),
    ("O", co::VK::CHAR_O),
    ("P", co::VK::CHAR_P),
    ("Q", co::VK::CHAR_Q),
    ("R", co::VK::CHAR_R),
    ("S", co::VK::CHAR_S),
    ("T", co::VK::CHAR_T),
    ("U", co::VK::CHAR_U),
    ("V", co::VK::CHAR_V),
    ("W", co::VK::CHAR_W),
    ("X", co::VK::CHAR_X),
    ("Y", co::VK::CHAR_Y),
    ("Z", co::VK::CHAR_Z),
    ("0", co::VK::CHAR_0),
    ("1", co::VK::CHAR_1),
    ("2", co::VK::CHAR_2),
    ("3", co::VK::CHAR_3),
    ("4", co::VK::CHAR_4),
    ("5", co::VK::CHAR_5),
    ("6", co::VK::CHAR_6),
    ("7", co::VK::CHAR_7),
    ("8", co::VK::CHAR_8),
    ("9", co::VK::CHAR_9),
];

/// What the probe reads of the desktop.
#[derive(Default)]
pub struct ProbeDesktop;

#[expect(clippy::unused_self, reason = "the interface of the probe of Linux")]
impl ProbeDesktop {
    /// Nothing to connect to.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The keys held now, among the letters, the digits, Space and the modifiers.
    pub fn keys_down(&mut self) -> Vec<String> {
        KEYS.iter()
            .filter(|&&(_, key)| winsafe::GetAsyncKeyState(key))
            .map(|&(name, _)| name.to_owned())
            .collect()
    }

    /// Whether a window of this application is the foreground window.
    pub fn report(&mut self) -> String {
        match HWND::GetForegroundWindow() {
            Some(window) => format!("foreground window ours: {}", is_ours(&window)),
            None => "no foreground window".to_owned(),
        }
    }

    /// Asks Windows for the foreground, for the window of this application at `place`
    /// (`SetForegroundWindow`, with no trick): what it answered.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "the interface of the probe of Linux, which asks nothing"
    )]
    pub fn take_foreground(&mut self, place: Option<ScreenRect>) -> Option<String> {
        let window = place
            .and_then(|place| {
                let middle = POINT::with(place.x + place.width / 2, place.y + place.height / 2);
                HWND::WindowFromPoint(middle)
            })
            .filter(is_ours);
        Some(match window {
            Some(window) => format!(
                "SetForegroundWindow answered {}",
                window.SetForegroundWindow()
            ),
            None => "the window over the game isn't found at its place".to_owned(),
        })
    }
}
