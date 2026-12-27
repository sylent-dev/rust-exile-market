use super::*;
use crate::overlay::ScreenRect;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

/// A pointer that gives prepared readings, then fails.
struct FakePointer(VecDeque<(Point, bool)>);

impl PolledPointer for FakePointer {
    fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>> {
        self.0.pop_front().ok_or_else(|| "no more readings".into())
    }
}

const AT: Point = Point { x: 4000, y: 500 };
const OTHER: Point = Point { x: 10, y: 20 };

/// The presses and the moves watched, the window opened once.
const MOVES: Watched = Watched::PressesAndMoves { opening: 1 };

/// The veil of a pinned window over a game of 1920 × 1080.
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

/// A tick with these `presses`, the pointer at `pointer` at its end.
fn tick(presses: &[Point], pointer: Point) -> Tick {
    Tick {
        presses: presses.to_vec(),
        pointer: Some(pointer),
    }
}

/// What the thread sends for `readings` of the buttons of a polled pointer that stays at [`AT`],
/// its presses watched, until it stops.
fn clicks(readings: &[bool]) -> Vec<PointerEvent> {
    let readings = readings.iter().map(|&down| (AT, down)).collect();
    events_of(Polled::new(FakePointer(readings)), Watched::Presses)
}

/// What the thread sends of what is `watched` of the pointer of `source`, until it stops.
fn events_of(source: impl PointerSource + Send + 'static, watched: Watched) -> Vec<PointerEvent> {
    let (woken, wakes) = mpsc::channel();
    let mut watch = PointerWatch::spawn(
        move || Ok(source),
        move || {
            let _ = woken.send(());
        },
    );
    watch.watch(Some(watched));
    let mut events = Vec::new();
    // Woken after each event, and once more when the source fails.
    while wakes.recv_timeout(Duration::from_secs(5)).is_ok() {
        if !watch.receive(|event| events.push(event)) {
            break;
        }
    }
    events
}

/// A source that tells prepared ticks, the presses of each together, as the hook of Windows
/// does, then fails; or fails to start.
struct ToldTicks {
    ticks: VecDeque<Tick>,
    starts: bool,
}

impl ToldTicks {
    /// A source that starts, then tells `ticks`.
    fn of(ticks: impl Into<VecDeque<Tick>>) -> Self {
        Self {
            ticks: ticks.into(),
            starts: true,
        }
    }
}

impl PointerSource for ToldTicks {
    fn start(&mut self) -> Result<(), Box<dyn Error>> {
        if self.starts {
            Ok(())
        } else {
            Err("no hook".into())
        }
    }

    fn tick(&mut self) -> Result<Tick, Box<dyn Error>> {
        self.ticks.pop_front().ok_or_else(|| "no more ticks".into())
    }

    fn stop(&mut self) {}
}

#[test]
fn sends_each_press_once_where_it_was() {
    assert_eq!(
        clicks(&[false, true, true, false, true, false]),
        [PointerEvent::Press(AT), PointerEvent::Press(AT)]
    );
}

/// What a source was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Call {
    Start,
    Stop,
    /// To take the presses on this veil, or none.
    Veil(Option<VeilZone>),
    /// For a tick, which it then waits for.
    Tick,
}

/// A source that sends the test what it is asked, a tick before it waits for it: its ticks come
/// from the test, one at a time, and it owes a release while the test says so.
struct SentCalls {
    calls: mpsc::Sender<Call>,
    ticks: mpsc::Receiver<Tick>,
    owes: Arc<AtomicBool>,
}

impl PointerSource for SentCalls {
    fn start(&mut self) -> Result<(), Box<dyn Error>> {
        let _ = self.calls.send(Call::Start);
        Ok(())
    }

    fn tick(&mut self) -> Result<Tick, Box<dyn Error>> {
        let _ = self.calls.send(Call::Tick);
        Ok(self.ticks.recv()?)
    }

    fn stop(&mut self) {
        let _ = self.calls.send(Call::Stop);
    }

    fn take_presses_on(&mut self, veil: Option<VeilZone>) {
        let _ = self.calls.send(Call::Veil(veil));
    }

    fn owes_release(&self) -> bool {
        self.owes.load(Ordering::SeqCst)
    }
}

/// A watch whose source sends the test what it is asked and takes its ticks from it
/// ([`SentCalls`]): the thread is driven one call at a time. Once it asks for a tick, it has
/// told what the ticks before did, and reads the orders sent meanwhile after that tick.
struct Driven {
    watch: PointerWatch,
    calls: mpsc::Receiver<Call>,
    ticks: mpsc::Sender<Tick>,
    owes: Arc<AtomicBool>,
    wakes: mpsc::Receiver<()>,
}

impl Driven {
    /// The thread started, idle until the test asks it to watch.
    fn start() -> Self {
        let (calls, asked) = mpsc::channel();
        let (ticks, source) = mpsc::channel();
        let (woken, wakes) = mpsc::channel();
        let owes = Arc::new(AtomicBool::new(false));
        let source = SentCalls {
            calls,
            ticks: source,
            owes: Arc::clone(&owes),
        };
        let watch = PointerWatch::spawn(
            move || Ok(source),
            move || {
                let _ = woken.send(());
            },
        );
        Self {
            watch,
            calls: asked,
            ticks,
            owes,
            wakes,
        }
    }

    /// The next things the source was asked, as many as the test compares.
    fn next_calls<const COUNT: usize>(&self) -> [Call; COUNT] {
        std::array::from_fn(|_| {
            self.calls
                .recv_timeout(Duration::from_secs(5))
                .expect("a call of the source")
        })
    }

    /// Gives the source the `tick` the thread waits for.
    fn tell(&self, tick: Tick) {
        self.ticks.send(tick).expect("a source that takes its tick");
    }

    /// Whether the source `owes` the release of a press it took, from now on.
    fn set_owes_release(&self, owes: bool) {
        self.owes.store(owes, Ordering::SeqCst);
    }

    /// What the thread told the application since the last call, once it woke it up.
    fn told(&mut self) -> Vec<PointerEvent> {
        self.wakes
            .recv_timeout(Duration::from_secs(5))
            .expect("woken up by what the pointer did");
        let mut events = Vec::new();
        assert!(self.watch.receive(|event| events.push(event)));
        events
    }
}

#[test]
fn the_source_is_stopped_when_the_window_closes_and_never_read_while_stopped() {
    // A hook left installed while the thread waits outside of `GetMessage` would make the
    // mouse of the whole system lag.
    let mut driven = Driven::start();
    let opened = [Call::Start, Call::Veil(None), Call::Tick];
    driven.watch.watch(Some(Watched::Presses));
    assert_eq!(driven.next_calls(), opened);

    driven.watch.watch(None);
    driven.tell(tick(&[], AT));
    assert_eq!(driven.next_calls(), [Call::Veil(None), Call::Stop]);

    // No tick asked for in between.
    driven.watch.watch(Some(Watched::Presses));
    assert_eq!(driven.next_calls(), opened);
}

#[test]
fn the_source_keeps_running_while_what_is_watched_changes() {
    // Started again, it would take a button still held for no press, and on Windows install its
    // hook again: only the window closed stops it.
    let mut driven = Driven::start();
    driven.watch.watch(Some(Watched::Presses));
    assert_eq!(
        driven.next_calls(),
        [Call::Start, Call::Veil(None), Call::Tick]
    );

    for watched in [MOVES, Watched::Presses] {
        driven.watch.watch(Some(watched));
        driven.tell(tick(&[], AT));
        assert_eq!(driven.next_calls(), [Call::Veil(None), Call::Tick]);
    }

    // Closed, then opened again during one tick.
    driven.watch.watch(None);
    driven.watch.watch(Some(MOVES));
    driven.tell(tick(&[], AT));
    assert_eq!(
        driven.next_calls(),
        [
            Call::Veil(None),
            Call::Stop,
            Call::Start,
            Call::Veil(None),
            Call::Tick
        ]
    );
}

#[test]
fn each_press_told_is_a_click_in_order() {
    // As the hook of Windows tells them, two in one tick too. That a tap of a touchscreen,
    // pressed and released within 1 to 3 ms (issue #277), is told at all is checked by hand
    // only (`docs/tests/windows/overlay-window.md`, step 23).
    let ticks = [
        tick(&[], AT),
        tick(&[AT, OTHER], OTHER),
        tick(&[], OTHER),
        tick(&[AT], AT),
    ];
    assert_eq!(
        events_of(ToldTicks::of(ticks), Watched::Presses),
        [
            PointerEvent::Press(AT),
            PointerEvent::Press(OTHER),
            PointerEvent::Press(AT)
        ]
    );
}

#[test]
fn the_moves_are_told_between_the_presses_in_order() {
    // The pointer where it is when the watch starts, then each time it is elsewhere at the end
    // of a tick, after the presses of that tick.
    let ticks = [
        tick(&[], AT),
        tick(&[], AT),
        tick(&[OTHER], OTHER),
        tick(&[OTHER], OTHER),
        tick(&[], AT),
    ];
    assert_eq!(
        events_of(ToldTicks::of(ticks), MOVES),
        [
            PointerEvent::Move(AT),
            PointerEvent::Press(OTHER),
            PointerEvent::Move(OTHER),
            PointerEvent::Press(OTHER),
            PointerEvent::Move(AT)
        ]
    );
}

#[test]
fn a_tick_tells_its_presses_then_where_the_pointer_went() {
    let mut told = Some(AT);

    let events = events(tick(&[AT], OTHER), MOVES, &mut told);

    assert_eq!(events, [PointerEvent::Press(AT), PointerEvent::Move(OTHER)]);
    assert_eq!(told, Some(OTHER));
}

#[test]
fn a_pointer_that_stays_where_it_was_told_is_no_move() {
    let mut told = Some(AT);

    assert_eq!(events(tick(&[], AT), MOVES, &mut told), []);
    assert_eq!(told, Some(AT));
}

#[test]
fn a_pointer_that_cant_be_read_is_no_move() {
    let unread = Tick {
        presses: vec![OTHER],
        pointer: None,
    };
    let mut told = Some(AT);

    assert_eq!(
        events(unread, MOVES, &mut told),
        [PointerEvent::Press(OTHER)]
    );
    assert_eq!(told, Some(AT));
}

#[test]
fn no_move_is_told_while_only_the_presses_are_watched() {
    // Each move told wakes the interface up, for nothing while the window stays until a click.
    // Nor while it is pinned, with its veil.
    for watched in [Watched::Presses, Watched::PressesWithVeil(VEIL)] {
        let mut told = None;

        assert_eq!(
            events(tick(&[AT], OTHER), watched, &mut told),
            [PointerEvent::Press(AT)]
        );
        assert_eq!(told, None);
    }
}

#[test]
fn the_place_of_the_pointer_is_told_again_each_time_its_moves_are_asked_for() {
    // The window pinned, then opened on another item: a pointer that didn't move since the last
    // move told is told where it is, which may be away from the new item already.
    let mut driven = Driven::start();
    driven.watch.watch(Some(MOVES));
    driven.tell(tick(&[], AT));
    assert_eq!(
        driven.next_calls(),
        [Call::Start, Call::Veil(None), Call::Tick, Call::Tick]
    );
    assert_eq!(driven.told(), [PointerEvent::Move(AT)]);

    for watched in [Watched::Presses, MOVES] {
        driven.watch.watch(Some(watched));
        driven.tell(tick(&[], AT));
        assert_eq!(driven.next_calls(), [Call::Veil(None), Call::Tick]);
    }
    // The first tick after the order that asks for the moves again.
    driven.tell(tick(&[], AT));
    assert_eq!(driven.next_calls(), [Call::Tick]);
    assert_eq!(driven.told(), [PointerEvent::Move(AT)]);
}

#[test]
fn opened_again_on_another_item_the_place_of_the_pointer_is_told_without_a_move() {
    // The window neither pinned nor closed in between: only its opening changed.
    let mut driven = Driven::start();
    driven.watch.watch(Some(MOVES));
    driven.tell(tick(&[], AT));
    assert_eq!(
        driven.next_calls(),
        [Call::Start, Call::Veil(None), Call::Tick, Call::Tick]
    );
    assert_eq!(driven.told(), [PointerEvent::Move(AT)]);

    driven
        .watch
        .watch(Some(Watched::PressesAndMoves { opening: 2 }));
    driven.tell(tick(&[], AT));
    assert_eq!(driven.next_calls(), [Call::Veil(None), Call::Tick]);
    // The first tick after the order.
    driven.tell(tick(&[], AT));
    assert_eq!(driven.next_calls(), [Call::Tick]);
    assert_eq!(driven.told(), [PointerEvent::Move(AT)]);
}

#[test]
fn a_source_that_cant_start_tells_the_clicks_unreadable() {
    let (woken, wakes) = mpsc::channel();
    let mut watch = PointerWatch::spawn(
        || {
            Ok(ToldTicks {
                ticks: VecDeque::from([tick(&[AT], AT)]),
                starts: false,
            })
        },
        move || {
            let _ = woken.send(());
        },
    );
    watch.watch(Some(MOVES));
    wakes
        .recv_timeout(Duration::from_secs(5))
        .expect("woken up when the thread stops");

    let mut events = Vec::new();
    assert!(!watch.receive(|event| events.push(event)));
    assert_eq!(events, []);
}

#[test]
fn a_button_held_when_the_watch_starts_is_no_click() {
    assert_eq!(
        clicks(&[true, true, false, true]),
        [PointerEvent::Press(AT)]
    );
}

/// A pointer read from the test, one reading at a time.
struct ChannelPointer(mpsc::Receiver<bool>);

impl PolledPointer for ChannelPointer {
    fn read(&mut self) -> Result<(Point, bool), Box<dyn Error>> {
        let down = self.0.recv()?;
        Ok((AT, down))
    }
}

#[test]
fn a_button_held_when_the_watch_starts_again_is_no_click() {
    let (woken, wakes) = mpsc::channel();
    let (readings, pointer) = mpsc::channel::<bool>();
    let mut watch = PointerWatch::spawn(
        move || Ok(Polled::new(ChannelPointer(pointer))),
        move || {
            let _ = woken.send(());
        },
    );
    watch.watch(Some(Watched::Presses));
    readings.send(false).unwrap();
    readings.send(true).unwrap();
    wakes
        .recv_timeout(Duration::from_secs(5))
        .expect("woken up by the click");
    let mut events = Vec::new();
    assert!(watch.receive(|event| events.push(event)));
    assert_eq!(events, [PointerEvent::Press(AT)]);

    // The window closed by that click, then opened again while the button is still held:
    // the thread may take the first of these readings before or after the orders, and in
    // both orders the button is still held when the watch starts again.
    watch.watch(None);
    watch.watch(Some(Watched::Presses));
    for down in [true, true, false, true] {
        readings.send(down).unwrap();
    }
    // No more readings: the thread then tells that the pointer can't be read, after every
    // click of these readings.
    drop(readings);
    while watch.receive(|event| events.push(event)) {
        wakes
            .recv_timeout(Duration::from_secs(10))
            .expect("woken up by a click or by the end of the readings");
    }
    assert_eq!(events, [PointerEvent::Press(AT), PointerEvent::Press(AT)]);
}

#[test]
fn tells_once_the_pointer_can_no_longer_be_read() {
    let (woken, wakes) = mpsc::channel();
    let mut watch = PointerWatch::spawn(
        || Ok(Polled::new(FakePointer(VecDeque::new()))),
        move || {
            let _ = woken.send(());
        },
    );
    assert!(watch.receive(|_| {}));
    watch.watch(Some(Watched::Presses));
    wakes
        .recv_timeout(Duration::from_secs(5))
        .expect("woken up when the thread stops");

    assert!(!watch.receive(|_| {}));
    assert!(!watch.receive(|_| {}));
}

/// A source that notes what it is asked, and owes a release while the test says so.
#[derive(Default)]
struct NotedCalls {
    calls: Vec<Call>,
    owes: bool,
}

impl PointerSource for NotedCalls {
    fn start(&mut self) -> Result<(), Box<dyn Error>> {
        self.calls.push(Call::Start);
        Ok(())
    }

    fn tick(&mut self) -> Result<Tick, Box<dyn Error>> {
        Err("never read by these tests".into())
    }

    fn stop(&mut self) {
        self.calls.push(Call::Stop);
    }

    fn take_presses_on(&mut self, veil: Option<VeilZone>) {
        self.calls.push(Call::Veil(veil));
    }

    fn owes_release(&self) -> bool {
        self.owes
    }
}

#[test]
fn the_source_is_told_where_the_veil_is_each_time_what_is_watched_changes() {
    let now = Instant::now();
    let grown = VeilZone {
        window: None,
        ..VEIL
    };
    let mut source = NotedCalls::default();

    // Opened, pinned, its content grown, then opened again on another item.
    let mut mode = Mode::Idle;
    for watched in [
        MOVES,
        Watched::PressesWithVeil(VEIL),
        Watched::PressesWithVeil(grown),
        Watched::Presses,
    ] {
        mode = switch(&mut source, mode, Some(watched), now).unwrap();
        assert_eq!(mode, Mode::Watching(watched));
    }

    assert_eq!(
        source.calls,
        [
            Call::Start,
            Call::Veil(None),
            Call::Veil(Some(VEIL)),
            Call::Veil(Some(grown)),
            Call::Veil(None),
        ]
    );
}

#[test]
fn a_source_that_owes_no_release_stops_as_soon_as_the_window_closes() {
    let now = Instant::now();
    let mut source = NotedCalls::default();
    let watching = Mode::Watching(Watched::PressesWithVeil(VEIL));

    assert_eq!(
        switch(&mut source, watching, None, now).unwrap(),
        Mode::Idle
    );

    assert_eq!(source.calls, [Call::Veil(None), Call::Stop]);
}

#[test]
fn a_source_that_owes_a_release_is_read_until_it_comes_the_window_closed() {
    let now = Instant::now();
    let until = now + RELEASE_WAIT;
    let mut source = NotedCalls {
        owes: true,
        ..NotedCalls::default()
    };
    let watching = Mode::Watching(Watched::PressesWithVeil(VEIL));

    // The press on the veil closed the window: no veil any more, and the source left running.
    let owed = Mode::OwedRelease { until };
    assert_eq!(switch(&mut source, watching, None, now).unwrap(), owed);
    assert_eq!(once_released(&mut source, until, now + TICK), owed);
    assert_eq!(source.calls, [Call::Veil(None)]);

    source.owes = false;
    assert_eq!(
        once_released(&mut source, until, now + 5 * TICK),
        Mode::Idle
    );
    assert_eq!(source.calls, [Call::Veil(None), Call::Stop]);
}

#[test]
fn a_release_that_never_comes_is_waited_for_30_seconds_at_most() {
    assert_eq!(RELEASE_WAIT, Duration::from_secs(30));
    let now = Instant::now();
    let until = now + RELEASE_WAIT;
    let mut source = NotedCalls {
        owes: true,
        ..NotedCalls::default()
    };

    let just_before = now + Duration::from_millis(29_999);
    assert_eq!(
        once_released(&mut source, until, just_before),
        Mode::OwedRelease { until }
    );
    assert_eq!(source.calls, []);

    assert_eq!(once_released(&mut source, until, until), Mode::Idle);
    assert_eq!(source.calls, [Call::Stop]);
}

#[test]
fn the_window_opened_again_while_a_release_is_owed_leaves_the_source_running() {
    // Started again, the hook of Windows would forget the press it took, and leave its release
    // to the game.
    let now = Instant::now();
    let mut source = NotedCalls {
        owes: true,
        ..NotedCalls::default()
    };
    let owed = Mode::OwedRelease {
        until: now + RELEASE_WAIT,
    };

    let mode = switch(&mut source, owed, Some(MOVES), now).unwrap();

    assert_eq!(mode, Mode::Watching(MOVES));
    assert_eq!(source.calls, [Call::Veil(None)]);
}

#[test]
fn an_order_that_changes_nothing_leaves_the_source_as_it_is() {
    let now = Instant::now();
    let mut source = NotedCalls {
        owes: true,
        ..NotedCalls::default()
    };
    let owed = Mode::OwedRelease {
        until: now + RELEASE_WAIT,
    };

    assert_eq!(
        switch(&mut source, Mode::Idle, None, now).unwrap(),
        Mode::Idle
    );
    // The wait for the release isn't started again.
    let later = now + Duration::from_secs(20);
    assert_eq!(switch(&mut source, owed, None, later).unwrap(), owed);

    assert_eq!(source.calls, []);
}

#[test]
fn the_thread_reads_on_once_the_window_closed_until_the_release_owed_then_stops_the_source() {
    // The hook of Windows only hears the release while its thread reads it; and left installed
    // while the thread waits for an order, it would make the mouse of the whole system lag.
    let mut driven = Driven::start();
    driven.watch.watch(Some(Watched::PressesWithVeil(VEIL)));
    assert_eq!(
        driven.next_calls(),
        [Call::Start, Call::Veil(Some(VEIL)), Call::Tick]
    );

    // A press on the veil, which the source takes: the window closes.
    driven.set_owes_release(true);
    driven.watch.watch(None);
    driven.tell(tick(&[], AT));
    assert_eq!(driven.next_calls(), [Call::Veil(None), Call::Tick]);
    driven.tell(tick(&[], AT));
    assert_eq!(driven.next_calls(), [Call::Tick]);
    // Its release.
    driven.set_owes_release(false);
    driven.tell(tick(&[], AT));
    assert_eq!(driven.next_calls(), [Call::Stop]);

    // Never read while stopped: no tick before it starts again.
    driven.watch.watch(Some(Watched::Presses));
    assert_eq!(
        driven.next_calls(),
        [Call::Start, Call::Veil(None), Call::Tick]
    );
}

#[test]
fn every_order_sent_during_a_tick_is_carried_out_before_the_next_one() {
    // A pinned window whose content grows tells where it is at each frame, faster than the
    // ticks come: read one a tick, the orders would pile up, and the source would still take
    // the clicks on the veil several ticks after the window closed.
    let mut driven = Driven::start();
    driven.watch.watch(Some(Watched::PressesWithVeil(VEIL)));
    assert_eq!(
        driven.next_calls(),
        [Call::Start, Call::Veil(Some(VEIL)), Call::Tick]
    );

    // The thread waits for its tick: the window grows, shrinks back and closes meanwhile.
    let grown = VeilZone {
        window: VEIL.window.map(|window| ScreenRect {
            height: 600,
            ..window
        }),
        ..VEIL
    };
    driven.watch.watch(Some(Watched::PressesWithVeil(grown)));
    driven.watch.watch(Some(Watched::PressesWithVeil(VEIL)));
    driven.watch.watch(None);
    driven.tell(tick(&[], AT));

    assert_eq!(
        driven.next_calls(),
        [
            Call::Veil(Some(grown)),
            Call::Veil(Some(VEIL)),
            Call::Veil(None),
            Call::Stop
        ]
    );
}

#[test]
fn a_press_told_is_answered_even_when_what_is_watched_stays_the_same() {
    // A press may leave what is watched as it was last told (a click in the pinned window): the
    // thread is told again all the same, so that a source that took a press takes again whatever
    // that press did to the window.
    let mut driven = Driven::start();
    let pinned = Some(Watched::PressesWithVeil(VEIL));
    driven.watch.watch(pinned);
    assert_eq!(
        driven.next_calls(),
        [Call::Start, Call::Veil(Some(VEIL)), Call::Tick]
    );

    // A press, which the application takes in, the window still pinned after it.
    driven.tell(tick(&[AT], AT));
    assert_eq!(driven.told(), [PointerEvent::Press(AT)]);
    assert_eq!(driven.next_calls(), [Call::Tick]);
    driven.watch.watch(pinned);
    driven.tell(tick(&[], AT));
    assert_eq!(driven.next_calls(), [Call::Veil(Some(VEIL)), Call::Tick]);

    // Answered once: asked the same again, the thread is told nothing.
    driven.watch.watch(pinned);
    driven.tell(tick(&[], AT));
    assert_eq!(driven.next_calls(), [Call::Tick]);
}

#[test]
fn a_move_told_is_no_press_to_answer() {
    // Answered, a move would be told again, the thread telling where the pointer is at each
    // order that asks for the moves, and that one answered in its turn: an order a tick.
    let mut driven = Driven::start();
    let moves = Some(MOVES);
    driven.watch.watch(moves);
    assert_eq!(
        driven.next_calls(),
        [Call::Start, Call::Veil(None), Call::Tick]
    );

    driven.tell(tick(&[], AT));
    assert_eq!(driven.told(), [PointerEvent::Move(AT)]);
    assert_eq!(driven.next_calls(), [Call::Tick]);
    driven.watch.watch(moves);
    driven.tell(tick(&[], AT));

    assert_eq!(driven.next_calls(), [Call::Tick]);
}

#[test]
fn a_press_heard_while_the_window_is_closed_is_told_to_no_one() {
    // The source is still read for the release it owes: a click in the game meanwhile would
    // otherwise close the window that opens next.
    let mut driven = Driven::start();
    driven.watch.watch(Some(Watched::PressesWithVeil(VEIL)));
    driven.tell(tick(&[AT], AT));
    assert_eq!(
        driven.next_calls(),
        [Call::Start, Call::Veil(Some(VEIL)), Call::Tick, Call::Tick]
    );
    assert_eq!(driven.told(), [PointerEvent::Press(AT)]);

    // The window closes, its release owed, then a click in the game.
    driven.set_owes_release(true);
    driven.watch.watch(None);
    driven.tell(tick(&[], AT));
    assert_eq!(driven.next_calls(), [Call::Veil(None), Call::Tick]);
    driven.tell(tick(&[OTHER], OTHER));
    assert_eq!(driven.next_calls(), [Call::Tick]);

    // The release, then the window opened again, and a click.
    driven.set_owes_release(false);
    driven.tell(tick(&[], OTHER));
    assert_eq!(driven.next_calls(), [Call::Stop]);
    driven.watch.watch(Some(Watched::Presses));
    driven.tell(tick(&[AT], AT));
    assert_eq!(
        driven.next_calls(),
        [Call::Start, Call::Veil(None), Call::Tick, Call::Tick]
    );
    assert_eq!(driven.told(), [PointerEvent::Press(AT)]);
}
