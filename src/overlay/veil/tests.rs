use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

/// The owner's game on 2026-11-01: 2560 × 1440, on the second screen, right of the first.
const GAME: ScreenRect = ScreenRect {
    x: 2560,
    y: 0,
    width: 2560,
    height: 1440,
};
/// The same game once moved to the first screen.
const MOVED: ScreenRect = ScreenRect { x: 0, ..GAME };
const OVERLAY: Window = 20;

/// What the fake desktop did, and how it answers.
#[derive(Debug, Default)]
struct Desk {
    /// The window over the game, once shown.
    overlay: Option<Window>,
    /// A button of the mouse is held.
    button_held: bool,
    /// Where the veil shows, and under which window.
    veil: Option<(ScreenRect, Window)>,
    /// Each time the veil was shown, and each time it was hidden.
    shown: Vec<ScreenRect>,
    hidden: usize,
    /// How many times the window over the game was looked for.
    looks: usize,
    /// The call that fails, by its name.
    fails: Option<&'static str>,
    /// How many connections were made.
    connections: usize,
}

struct FakeScreen(Rc<RefCell<Desk>>);

impl FakeScreen {
    fn call(&self, name: &'static str) -> Result<()> {
        if self.0.borrow().fails == Some(name) {
            return Err(format!("{name} failed").into());
        }
        Ok(())
    }
}

impl Screen for FakeScreen {
    fn overlay(&mut self) -> Result<Option<Window>> {
        self.call("overlay")?;
        let mut desk = self.0.borrow_mut();
        desk.looks += 1;
        Ok(desk.overlay)
    }
    fn show(&mut self, game: ScreenRect, overlay: Window) -> Result<()> {
        self.call("show")?;
        let mut desk = self.0.borrow_mut();
        assert_eq!(desk.veil, None, "shown while it shows already");
        desk.veil = Some((game, overlay));
        desk.shown.push(game);
        Ok(())
    }
    fn button_held(&mut self) -> Result<bool> {
        self.call("button_held")?;
        Ok(self.0.borrow().button_held)
    }
    fn hide(&mut self) -> Result<()> {
        self.call("hide")?;
        let mut desk = self.0.borrow_mut();
        desk.veil = None;
        desk.hidden += 1;
        Ok(())
    }
}

/// The X server destroys the windows of a connection that ends.
impl Drop for FakeScreen {
    fn drop(&mut self) {
        self.0.borrow_mut().veil = None;
    }
}

thread_local! {
    /// The fake desktop of the test, for the connection, a function that can't capture it.
    static DESK: RefCell<Option<Rc<RefCell<Desk>>>> = const { RefCell::new(None) };
}

type Desktop = Rc<RefCell<Desk>>;

/// A veil on a fake desktop where the window over the game shows.
fn veil() -> (Veil<FakeScreen>, Desktop) {
    let desk = Rc::new(RefCell::new(Desk {
        overlay: Some(OVERLAY),
        ..Desk::default()
    }));
    DESK.with(|cell| *cell.borrow_mut() = Some(Rc::clone(&desk)));
    let veil = Veil::with(|| {
        let desk = DESK.with(|cell| cell.borrow().clone().expect("a fake desktop"));
        desk.borrow_mut().connections += 1;
        Ok(FakeScreen(desk))
    });
    (veil, desk)
}

/// The same veil, once the window was pinned at `now`: shown over [`GAME`].
fn shown(now: Instant) -> (Veil<FakeScreen>, Desktop) {
    let (mut veil, desk) = veil();
    assert_eq!(veil.follow(Some(GAME), now), None);
    assert_eq!(desk.borrow().veil, Some((GAME, OVERLAY)));
    (veil, desk)
}

fn later(now: Instant, millis: u64) -> Instant {
    now + Duration::from_millis(millis)
}

#[test]
fn while_the_window_is_pinned_the_veil_covers_the_game_under_it() {
    let now = Instant::now();
    let (mut veil, desk) = veil();

    assert_eq!(veil.follow(Some(GAME), now), None);
    assert_eq!(veil.follow(Some(GAME), later(now, 5000)), None);

    let desk = desk.borrow();
    assert_eq!(desk.veil, Some((GAME, OVERLAY)));
    // Shown once, and left alone while the window stays pinned.
    assert_eq!(desk.shown, [GAME]);
    assert_eq!((desk.looks, desk.hidden), (1, 0));
}

#[test]
fn a_window_never_pinned_connects_to_nothing() {
    let now = Instant::now();
    let (mut veil, desk) = veil();

    assert_eq!(veil.follow(None, now), None);
    assert_eq!(veil.follow(None, later(now, 100)), None);

    assert_eq!(desk.borrow().connections, 0);
}

#[test]
fn it_stays_until_the_buttons_of_the_click_that_closed_the_window_are_released() {
    let now = Instant::now();
    let (mut veil, desk) = shown(now);
    // The press on the veil closed the window.
    desk.borrow_mut().button_held = true;

    assert_eq!(veil.follow(None, later(now, 1000)), Some(TICK));
    assert_eq!(veil.follow(None, later(now, 1020)), Some(TICK));
    assert_eq!(desk.borrow().veil, Some((GAME, OVERLAY)));

    desk.borrow_mut().button_held = false;
    assert_eq!(veil.follow(None, later(now, 1040)), None);
    assert_eq!(desk.borrow().veil, None);
    assert_eq!(desk.borrow().hidden, 1);
    // Hidden, nothing is read any more.
    desk.borrow_mut().fails = Some("button_held");
    assert_eq!(veil.follow(None, later(now, 1060)), None);
    assert_eq!(desk.borrow().connections, 1);
}

#[test]
fn it_hides_at_once_when_the_window_closes_without_a_button_held() {
    // Esc, or the game left for another window.
    let now = Instant::now();
    let (mut veil, desk) = shown(now);

    assert_eq!(veil.follow(None, later(now, 1000)), None);

    assert_eq!(desk.borrow().veil, None);
}

#[test]
fn pinned_again_before_the_release_it_stays_as_it_is() {
    let now = Instant::now();
    let (mut veil, desk) = shown(now);
    desk.borrow_mut().button_held = true;
    assert_eq!(veil.follow(None, later(now, 1000)), Some(TICK));

    assert_eq!(veil.follow(Some(GAME), later(now, 1020)), None);

    let desk = desk.borrow();
    assert_eq!(desk.veil, Some((GAME, OVERLAY)));
    assert_eq!((desk.shown.len(), desk.hidden), (1, 0));
}

#[test]
fn pinned_over_a_game_that_moved_it_shows_there() {
    let now = Instant::now();
    let (mut veil, desk) = shown(now);

    assert_eq!(veil.follow(Some(MOVED), later(now, 1000)), None);

    let desk = desk.borrow();
    assert_eq!(desk.veil, Some((MOVED, OVERLAY)));
    assert_eq!(desk.shown, [GAME, MOVED]);
    assert_eq!(desk.hidden, 1);
}

#[test]
fn a_window_not_found_yet_is_looked_for_then_the_veil_shows() {
    let now = Instant::now();
    let (mut veil, desk) = veil();
    desk.borrow_mut().overlay = None;

    assert_eq!(veil.follow(Some(GAME), now), Some(STEP_POLL));
    assert_eq!(veil.follow(Some(GAME), later(now, 30)), Some(STEP_POLL));
    assert_eq!(desk.borrow().veil, None);

    desk.borrow_mut().overlay = Some(OVERLAY);
    assert_eq!(veil.follow(Some(GAME), later(now, 60)), None);
    assert_eq!(desk.borrow().veil, Some((GAME, OVERLAY)));
}

#[test]
fn a_window_never_found_gives_the_veil_up_until_the_next_pin() {
    let now = Instant::now();
    let (mut veil, desk) = veil();
    desk.borrow_mut().overlay = None;
    assert_eq!(veil.follow(Some(GAME), now), Some(STEP_POLL));

    // Still looked for at the end of the wait, then no longer.
    assert_eq!(veil.follow(Some(GAME), now + TIMEOUT), Some(STEP_POLL));
    let looks = desk.borrow().looks;
    assert_eq!(looks, 2);
    assert_eq!(veil.follow(Some(GAME), later(now + TIMEOUT, 1)), None);
    desk.borrow_mut().overlay = Some(OVERLAY);
    assert_eq!(veil.follow(Some(GAME), later(now + TIMEOUT, 31)), None);
    assert_eq!(desk.borrow().looks, looks);
    assert_eq!(desk.borrow().veil, None);

    // The window closed, then pinned again.
    assert_eq!(veil.follow(None, later(now, 5000)), None);
    assert_eq!(veil.follow(Some(GAME), later(now, 6000)), None);
    assert_eq!(desk.borrow().veil, Some((GAME, OVERLAY)));
}

#[test]
fn the_wait_for_the_window_counts_from_the_pin() {
    let now = Instant::now();
    let (mut veil, desk) = veil();
    desk.borrow_mut().overlay = None;
    assert_eq!(veil.follow(Some(GAME), now), Some(STEP_POLL));
    // Unpinned, then pinned again much later: a new wait.
    assert_eq!(veil.follow(None, later(now, 100)), None);
    let again = later(now, 60_000);
    assert_eq!(veil.follow(Some(GAME), again), Some(STEP_POLL));

    assert_eq!(veil.follow(Some(GAME), again + TIMEOUT), Some(STEP_POLL));

    assert_eq!(desk.borrow().looks, 3);
}

#[test]
fn unpinned_while_the_window_is_looked_for_nothing_shows() {
    let now = Instant::now();
    let (mut veil, desk) = veil();
    desk.borrow_mut().overlay = None;
    assert_eq!(veil.follow(Some(GAME), now), Some(STEP_POLL));

    assert_eq!(veil.follow(None, later(now, 30)), None);
    desk.borrow_mut().overlay = Some(OVERLAY);
    assert_eq!(veil.follow(None, later(now, 60)), None);

    let desk = desk.borrow();
    assert_eq!(desk.shown, Vec::<ScreenRect>::new());
    assert_eq!(desk.hidden, 0);
}

#[test]
fn a_veil_that_cant_be_shown_is_given_up_until_the_next_pin() {
    let now = Instant::now();
    let (mut veil, desk) = veil();
    desk.borrow_mut().fails = Some("show");

    assert_eq!(veil.follow(Some(GAME), now), None);
    // Not tried again while the window stays pinned, even once it would work.
    desk.borrow_mut().fails = None;
    assert_eq!(veil.follow(Some(GAME), later(now, 100)), None);
    assert_eq!(desk.borrow().veil, None);
    assert_eq!(desk.borrow().connections, 1);

    // The next pin connects again.
    assert_eq!(veil.follow(None, later(now, 5000)), None);
    assert_eq!(veil.follow(Some(GAME), later(now, 6000)), None);
    assert_eq!(desk.borrow().veil, Some((GAME, OVERLAY)));
    assert_eq!(desk.borrow().connections, 2);
}

#[test]
fn a_failure_while_the_window_is_looked_for_gives_the_veil_up() {
    let now = Instant::now();
    let (mut veil, desk) = veil();
    desk.borrow_mut().fails = Some("overlay");

    assert_eq!(veil.follow(Some(GAME), now), None);
    desk.borrow_mut().fails = None;
    assert_eq!(veil.follow(Some(GAME), later(now, 30)), None);

    assert_eq!(desk.borrow().veil, None);
    assert_eq!(desk.borrow().looks, 0);
}

#[test]
fn a_failure_while_it_waits_for_the_release_takes_the_veil_away_with_its_connection() {
    let now = Instant::now();
    let (mut veil, desk) = shown(now);
    {
        let mut desk = desk.borrow_mut();
        desk.button_held = true;
        desk.fails = Some("button_held");
    }

    assert_eq!(veil.follow(None, later(now, 1000)), None);

    // Never left over the game: gone with the connection, which the next pin makes again.
    assert_eq!(desk.borrow().veil, None);
    desk.borrow_mut().fails = None;
    assert_eq!(veil.follow(None, later(now, 1020)), None);
    assert_eq!(veil.follow(Some(GAME), later(now, 2000)), None);
    assert_eq!(desk.borrow().veil, Some((GAME, OVERLAY)));
    assert_eq!(desk.borrow().connections, 2);
}

#[test]
fn a_veil_that_cant_be_hidden_goes_with_its_connection() {
    let now = Instant::now();
    let (mut veil, desk) = shown(now);
    desk.borrow_mut().fails = Some("hide");

    assert_eq!(veil.follow(None, later(now, 1000)), None);

    assert_eq!(desk.borrow().veil, None);
    assert_eq!(desk.borrow().hidden, 0);
}

#[test]
fn a_veil_that_cant_be_moved_goes_with_its_connection() {
    let now = Instant::now();
    let (mut veil, desk) = shown(now);
    desk.borrow_mut().fails = Some("show");

    assert_eq!(veil.follow(Some(MOVED), later(now, 1000)), None);

    // Hidden where it was, not shown where the game is: none is left behind.
    assert_eq!(desk.borrow().veil, None);
    assert_eq!(desk.borrow().shown, [GAME]);
}

#[test]
fn without_an_x_server_the_connection_is_tried_once() {
    static ATTEMPTS: AtomicUsize = AtomicUsize::new(0);
    let mut veil = Veil::<FakeScreen>::with(|| {
        ATTEMPTS.fetch_add(1, Ordering::Relaxed);
        Err("no display".into())
    });
    let now = Instant::now();

    for (game, millis) in [(Some(GAME), 0), (None, 100), (Some(GAME), 200), (None, 300)] {
        assert_eq!(veil.follow(game, later(now, millis)), None);
    }

    assert_eq!(ATTEMPTS.load(Ordering::Relaxed), 1);
}
