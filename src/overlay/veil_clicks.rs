//! The clicks on the veil that the hook of the mouse takes from the game, on Windows (`specs.md`,
//! Closing by moving away): there, the veil is a window the clicks go through, so the hook
//! answers for a press on it, and for its release, that it handled them, and the game gets
//! neither.
//!
//! A press and its release go the same way: the game picks an item up at the release of a
//! button (a probe in the owner's game on 2026-12-20), and would hold a button whose release it
//! never got. So the release of a press taken is taken wherever it comes, the window closed by
//! then and its veil gone, and the release of a press left to the game is left to it. The hook
//! keeps the buttons it took itself: Windows doesn't say what the state of a button is once a
//! hook took its press (`docs/technical-choices.md`, Veil over the game on Windows).
//!
//! Without the system, so that the rule is tested on Linux too.

use super::{Point, VeilZone};

/// A button of the mouse that counts as a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Middle,
    Right,
}

/// The buttons whose press was taken from the game, until their release.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Taken {
    left: bool,
    middle: bool,
    right: bool,
}

impl Taken {
    /// No button taken.
    const NONE: Self = Self {
        left: false,
        middle: false,
        right: false,
    };

    /// Whether the press of `button` was taken, to read or to set.
    fn of(&mut self, button: Button) -> &mut bool {
        match button {
            Button::Left => &mut self.left,
            Button::Middle => &mut self.middle,
            Button::Right => &mut self.right,
        }
    }
}

/// The clicks on the veil taken from the game, as the hook of the mouse hears them.
#[derive(Debug)]
pub struct VeilClicks {
    /// Where the veil is, while the window over the game is pinned.
    veil: Option<VeilZone>,
    /// The buttons whose press was taken: their release is owed.
    taken: Taken,
}

impl VeilClicks {
    /// No veil, and no press taken.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            veil: None,
            taken: Taken::NONE,
        }
    }

    /// The veil is at `veil` from now on, none once the window over the game is no longer
    /// pinned: a press taken before keeps its release owed.
    pub fn cover(&mut self, veil: Option<VeilZone>) {
        self.veil = veil;
    }

    /// `button` was pressed at `pointer`, none when the system couldn't tell where: whether the
    /// press is taken from the game, as it is on the veil. Its release then goes the same way
    /// ([`Self::released`]), whatever an earlier press of the button left owed.
    pub fn pressed(&mut self, button: Button, pointer: Option<Point>) -> bool {
        let on_veil = self
            .veil
            .zip(pointer)
            .is_some_and(|(veil, pointer)| veil.contains(pointer));
        *self.taken.of(button) = on_veil;
        on_veil
    }

    /// `button` was released: whether the release is taken from the game, as its press was.
    pub fn released(&mut self, button: Button) -> bool {
        std::mem::take(self.taken.of(button))
    }

    /// Whether a press taken still waits for its release, which the hook must stay for.
    #[must_use]
    pub fn owes_release(&self) -> bool {
        self.taken != Taken::NONE
    }
}

impl Default for VeilClicks {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay::ScreenRect;

    /// A game of 1920 × 1080, the window over it at its left.
    const VEIL: VeilZone = VeilZone {
        game: ScreenRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        },
        window: Some(ScreenRect {
            x: 600,
            y: 200,
            width: 420,
            height: 300,
        }),
    };
    const ON_THE_VEIL: Option<Point> = Some(Point { x: 1500, y: 700 });
    const IN_THE_WINDOW: Option<Point> = Some(Point { x: 700, y: 300 });
    const ON_ANOTHER_SCREEN: Option<Point> = Some(Point { x: 2500, y: 700 });

    /// The clicks heard while the window over the game is pinned.
    fn pinned() -> VeilClicks {
        let mut clicks = VeilClicks::new();
        clicks.cover(Some(VEIL));
        clicks
    }

    #[test]
    fn a_press_on_the_veil_is_taken_with_its_release() {
        let mut clicks = pinned();

        assert!(clicks.pressed(Button::Left, ON_THE_VEIL));
        assert!(clicks.owes_release());
        assert!(clicks.released(Button::Left));
        assert!(!clicks.owes_release());
    }

    #[test]
    fn a_click_in_the_window_over_the_game_or_out_of_the_game_is_left_whole() {
        let mut clicks = pinned();

        for elsewhere in [IN_THE_WINDOW, ON_ANOTHER_SCREEN] {
            assert!(!clicks.pressed(Button::Left, elsewhere));
            assert!(!clicks.owes_release());
            assert!(!clicks.released(Button::Left));
        }
    }

    #[test]
    fn the_release_is_taken_once_the_window_closed_and_its_veil_is_gone() {
        // The press closes the window: the release comes about 100 ms later.
        let mut clicks = pinned();
        clicks.pressed(Button::Left, ON_THE_VEIL);

        clicks.cover(None);

        assert!(clicks.owes_release());
        assert!(clicks.released(Button::Left));
        assert!(!clicks.owes_release());
    }

    #[test]
    fn no_press_is_taken_without_veil() {
        let mut clicks = VeilClicks::new();
        assert!(!clicks.pressed(Button::Left, ON_THE_VEIL));
        assert!(!clicks.released(Button::Left));

        // Once the window is no longer pinned.
        let mut clicks = pinned();
        clicks.cover(None);
        assert!(!clicks.pressed(Button::Left, ON_THE_VEIL));
        assert!(!clicks.owes_release());
        assert!(!clicks.released(Button::Left));
    }

    #[test]
    fn a_release_is_taken_once() {
        let mut clicks = pinned();
        clicks.pressed(Button::Right, ON_THE_VEIL);

        assert!(clicks.released(Button::Right));
        assert!(!clicks.released(Button::Right));
    }

    #[test]
    fn each_button_owes_its_own_release() {
        // The left button pressed on the veil and held; the window closed by then, the right
        // one clicks in the game.
        let mut clicks = pinned();
        clicks.pressed(Button::Left, ON_THE_VEIL);
        clicks.cover(None);

        assert!(!clicks.pressed(Button::Right, ON_THE_VEIL));
        assert!(!clicks.released(Button::Right));
        assert!(!clicks.released(Button::Middle));
        assert!(clicks.owes_release());
        assert!(clicks.released(Button::Left));
    }

    #[test]
    fn two_buttons_pressed_on_the_veil_are_owed_until_the_last_release() {
        let mut clicks = pinned();
        clicks.pressed(Button::Left, ON_THE_VEIL);
        clicks.pressed(Button::Middle, ON_THE_VEIL);

        assert!(clicks.released(Button::Left));
        assert!(clicks.owes_release());
        assert!(clicks.released(Button::Middle));
        assert!(!clicks.owes_release());
    }

    #[test]
    fn a_press_left_to_the_game_has_its_release_left_too_whatever_was_owed() {
        // A release that never came (the session locked while the button was held): the next
        // press of that button, in the game, must not have its release taken, which would
        // leave the button held in the game.
        let mut clicks = pinned();
        clicks.pressed(Button::Left, ON_THE_VEIL);
        clicks.cover(None);

        assert!(!clicks.pressed(Button::Left, ON_THE_VEIL));

        assert!(!clicks.owes_release());
        assert!(!clicks.released(Button::Left));
    }

    #[test]
    fn a_press_whose_place_cant_be_read_is_left_to_the_game() {
        let mut clicks = pinned();

        assert!(!clicks.pressed(Button::Left, None));
        assert!(!clicks.released(Button::Left));
    }

    #[test]
    fn the_veil_follows_the_window_over_the_game() {
        // Its content grew: a click where the veil was is now in the window.
        let grown = VeilZone {
            window: Some(ScreenRect {
                x: 600,
                y: 200,
                width: 420,
                height: 600,
            }),
            ..VEIL
        };
        let under_the_window = Some(Point { x: 700, y: 650 });
        let mut clicks = pinned();
        assert!(clicks.pressed(Button::Left, under_the_window));
        assert!(clicks.released(Button::Left));

        clicks.cover(Some(grown));

        assert!(!clicks.pressed(Button::Left, under_the_window));
    }
}
