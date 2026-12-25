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
//! Taken or not, a press is told to the application, which closes the window at a press on the
//! veil: what the hook notes at each event is here too ([`Heard`]), so that a click is never
//! taken without being told.
//!
//! One press is taken per answer of the application: the hook answers Windows by itself, on its
//! own thread, and an application whose interface no longer runs (frozen, the window pinned)
//! would otherwise have every click on the window of the game taken, from every program, for as
//! long. So a press taken is the last, until the application says again where the veil is, as
//! it does after each press it is told ([`crate::overlay::PointerWatch::watch`]): frozen, it
//! costs the player one click, two at most (an order sent just before, read after the first),
//! and the next ones go where they were made (security audit of 2026-12-25).
//!
//! Without the system, so that the rules are tested on Linux too: the hook only gives the
//! events of the buttons, and the thread takes what was noted at each of its ticks.

use super::{Point, VeilZone};

/// A button of the mouse that counts as a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Middle,
    Right,
}

/// What a button of the mouse did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Press,
    Release,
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
struct VeilClicks {
    /// Where the veil is, while the window over the game is pinned; none once a press on it
    /// was taken, until the application says where it is again.
    veil: Option<VeilZone>,
    /// The buttons whose press was taken: their release is owed.
    taken: Taken,
}

impl VeilClicks {
    /// No veil, and no press taken.
    const fn new() -> Self {
        Self {
            veil: None,
            taken: Taken::NONE,
        }
    }

    /// The veil is at `veil` from now on, none once the window over the game is no longer
    /// pinned: the next press on it is taken, again after one that was ([`Self::pressed`]). A
    /// press taken before keeps its release owed.
    fn cover(&mut self, veil: Option<VeilZone>) {
        self.veil = veil;
    }

    /// `button` was pressed at `pointer`, none when the system couldn't tell where: whether the
    /// press is taken from the game, as it is on the veil. Its release then goes the same way
    /// ([`Self::released`]), whatever an earlier press of the button left owed. A press taken
    /// is the last, the veil forgotten with it, until the application says where the veil is
    /// again ([`Self::cover`]).
    fn pressed(&mut self, button: Button, pointer: Option<Point>) -> bool {
        let is_taken = self
            .veil
            .take_if(|veil| pointer.is_some_and(|pointer| veil.contains(pointer)))
            .is_some();
        *self.taken.of(button) = is_taken;
        is_taken
    }

    /// `button` was released: whether the release is taken from the game, as its press was.
    fn released(&mut self, button: Button) -> bool {
        std::mem::take(self.taken.of(button))
    }

    /// Whether a press taken still waits for its release, which the hook must stay for.
    fn owes_release(&self) -> bool {
        self.taken != Taken::NONE
    }
}

/// What the hook noted since the last tick of its thread, which takes it then.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Noted {
    /// The presses, taken from the game or not, each where the pointer was, `None` where it
    /// couldn't be read: the application is told of each one.
    pub presses: Vec<Option<Point>>,
    /// What was taken from the game, for the log: the hook itself answers at once.
    pub taken: Vec<(Button, Action)>,
}

/// What the hook of the mouse hears: each event of a button is noted for the thread of the
/// hook, and taken from the game or not.
#[derive(Debug)]
pub struct Heard {
    /// What was noted since the last tick, or since the hook was installed.
    noted: Noted,
    /// The clicks on the veil, taken from the game.
    veil_clicks: VeilClicks,
}

impl Heard {
    /// Nothing noted, no veil, and no press taken.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            noted: Noted {
                presses: Vec::new(),
                taken: Vec::new(),
            },
            veil_clicks: VeilClicks::new(),
        }
    }

    /// The veil is at `veil` from now on, none once the window over the game is no longer
    /// pinned: the next press on it is taken, again after one that was. A press taken before
    /// keeps its release owed.
    pub fn cover(&mut self, veil: Option<VeilZone>) {
        self.veil_clicks.cover(veil);
    }

    /// Notes what `button` did, a press where the pointer is (`pointer`, none when the system
    /// couldn't tell): whether it is taken from the game. A press is noted for the application
    /// whether it is taken or not, and a release never is.
    pub fn button(&mut self, button: Button, action: Action, pointer: Option<Point>) -> bool {
        let is_taken = match action {
            Action::Press => {
                self.noted.presses.push(pointer);
                self.veil_clicks.pressed(button, pointer)
            }
            Action::Release => self.veil_clicks.released(button),
        };
        if is_taken {
            self.noted.taken.push((button, action));
        }
        is_taken
    }

    /// What was noted since the last call, which forgets it.
    pub fn take_noted(&mut self) -> Noted {
        std::mem::take(&mut self.noted)
    }

    /// Whether a press taken still waits for its release, which the hook must stay for.
    #[must_use]
    pub fn owes_release(&self) -> bool {
        self.veil_clicks.owes_release()
    }
}

impl Default for Heard {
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
    /// The same once the content of the window grew.
    const GROWN: VeilZone = VeilZone {
        window: Some(ScreenRect {
            x: 600,
            y: 200,
            width: 420,
            height: 600,
        }),
        ..VEIL
    };
    const ON_THE_VEIL: Option<Point> = Some(Point { x: 1500, y: 700 });
    const IN_THE_WINDOW: Option<Point> = Some(Point { x: 700, y: 300 });
    const ON_ANOTHER_SCREEN: Option<Point> = Some(Point { x: 2500, y: 700 });
    /// Under the window, on the veil, until the window grew over it.
    const UNDER_THE_GROWN_WINDOW: Option<Point> = Some(Point { x: 700, y: 650 });

    /// The clicks heard while the window over the game is pinned.
    fn pinned() -> VeilClicks {
        let mut clicks = VeilClicks::new();
        clicks.cover(Some(VEIL));
        clicks
    }

    /// The clicks heard once the application answered a press taken whose button is still held,
    /// the window still pinned: the veil known again, the release of the left button owed.
    fn answered_while_held() -> VeilClicks {
        let mut clicks = pinned();
        clicks.pressed(Button::Left, ON_THE_VEIL);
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

        // The middle button and the right one are told apart too.
        let mut clicks = pinned();
        clicks.pressed(Button::Middle, ON_THE_VEIL);
        assert!(!clicks.released(Button::Right));
        assert!(clicks.released(Button::Middle));
    }

    #[test]
    fn a_press_taken_is_the_last_until_the_application_says_where_the_veil_is() {
        // An application whose interface no longer runs is told the press and never answers:
        // the next clicks are left to the game, and to the other programs.
        let mut clicks = pinned();
        assert!(clicks.pressed(Button::Left, ON_THE_VEIL));
        // Its button still held, the next press is already left to the game.
        assert!(!clicks.pressed(Button::Right, ON_THE_VEIL));
        assert!(clicks.released(Button::Left));

        assert!(!clicks.pressed(Button::Left, ON_THE_VEIL));
        assert!(!clicks.released(Button::Left));
        assert!(!clicks.pressed(Button::Right, ON_THE_VEIL));
        assert!(!clicks.owes_release());

        // Its answer, the window still pinned.
        clicks.cover(Some(VEIL));
        assert!(clicks.pressed(Button::Left, ON_THE_VEIL));
    }

    #[test]
    fn a_press_left_to_the_game_leaves_the_veil_where_it_is() {
        // Only a press taken waits for the answer of the application.
        let mut clicks = pinned();
        for elsewhere in [IN_THE_WINDOW, ON_ANOTHER_SCREEN, None] {
            assert!(!clicks.pressed(Button::Left, elsewhere));
        }

        assert!(clicks.pressed(Button::Left, ON_THE_VEIL));
    }

    #[test]
    fn two_buttons_pressed_on_the_veil_are_owed_until_the_last_release() {
        let mut clicks = answered_while_held();
        clicks.pressed(Button::Middle, ON_THE_VEIL);
        // The last one taken, as a first press is, the release of the left button still owed.
        assert!(!clicks.pressed(Button::Right, ON_THE_VEIL));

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
        // Its content grew, no press taken meanwhile: a click where the veil was is now in the
        // window.
        assert!(pinned().pressed(Button::Left, UNDER_THE_GROWN_WINDOW));
        let mut clicks = pinned();

        clicks.cover(Some(GROWN));

        assert!(!clicks.pressed(Button::Left, UNDER_THE_GROWN_WINDOW));
        assert!(clicks.pressed(Button::Left, ON_THE_VEIL));
    }

    #[test]
    fn the_veil_told_replaces_the_one_before_while_a_release_is_owed() {
        // The window grows, the button still held: a click where the veil was is now in the
        // window, and one on the veil is taken once the button is released.
        let mut clicks = answered_while_held();
        clicks.cover(Some(GROWN));
        assert!(!clicks.pressed(Button::Right, UNDER_THE_GROWN_WINDOW));
        assert!(clicks.released(Button::Left));
        assert!(clicks.pressed(Button::Right, ON_THE_VEIL));

        // Or the window closes (Esc), the button still held.
        let mut clicks = answered_while_held();
        clicks.cover(None);
        assert!(!clicks.pressed(Button::Right, ON_THE_VEIL));
        assert!(clicks.released(Button::Left));
    }

    /// What the hook hears while the window over the game is pinned.
    fn heard_pinned() -> Heard {
        let mut heard = Heard::new();
        heard.cover(Some(VEIL));
        heard
    }

    #[test]
    fn a_press_taken_on_the_veil_is_still_told_to_the_application() {
        // Taken without being told, the click would close nothing, and the game would be deaf
        // to every click on the veil while the window stays pinned.
        let mut heard = heard_pinned();

        assert!(heard.button(Button::Left, Action::Press, ON_THE_VEIL));

        assert_eq!(
            heard.take_noted(),
            Noted {
                presses: vec![ON_THE_VEIL],
                taken: vec![(Button::Left, Action::Press)],
            }
        );
        // Taken once by the thread.
        assert_eq!(heard.take_noted(), Noted::default());
    }

    #[test]
    fn a_press_in_the_window_over_the_game_is_told_and_left_to_it() {
        let mut heard = heard_pinned();

        assert!(!heard.button(Button::Right, Action::Press, IN_THE_WINDOW));

        assert_eq!(
            heard.take_noted(),
            Noted {
                presses: vec![IN_THE_WINDOW],
                taken: Vec::new(),
            }
        );
    }

    #[test]
    fn a_release_is_never_told_as_a_press() {
        let mut heard = heard_pinned();
        heard.button(Button::Left, Action::Press, ON_THE_VEIL);
        heard.take_noted();

        // The release of the press taken, then one the game gets.
        assert!(heard.button(Button::Left, Action::Release, None));
        assert_eq!(
            heard.take_noted(),
            Noted {
                presses: Vec::new(),
                taken: vec![(Button::Left, Action::Release)],
            }
        );
        assert!(!heard.button(Button::Left, Action::Release, None));
        assert_eq!(heard.take_noted(), Noted::default());
    }

    #[test]
    fn a_press_whose_place_cant_be_read_is_noted_without_place_and_left_to_the_game() {
        // The thread writes it to the log as lost: it closes nothing.
        let mut heard = heard_pinned();

        assert!(!heard.button(Button::Left, Action::Press, None));

        assert_eq!(
            heard.take_noted(),
            Noted {
                presses: vec![None],
                taken: Vec::new(),
            }
        );
    }

    #[test]
    fn what_the_hook_heard_owes_the_release_of_a_press_it_took_the_veil_gone() {
        // The thread keeps the hook for as long: stopped before, the release would reach the
        // game, which would hold a button it never saw pressed.
        let mut heard = heard_pinned();
        assert!(!heard.owes_release());
        heard.button(Button::Middle, Action::Press, ON_THE_VEIL);

        heard.cover(None);

        assert!(heard.owes_release());
        assert!(heard.button(Button::Middle, Action::Release, None));
        assert!(!heard.owes_release());
    }
}
