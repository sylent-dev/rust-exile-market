use super::*;
use crate::overlay::{ScreenRect, VeilZone};
use std::collections::VecDeque;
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

/// A source that sends each call it gets, and tells nothing of the pointer.
struct RecordedCalls(mpsc::Sender<&'static str>);

impl PointerSource for RecordedCalls {
    fn start(&mut self) -> Result<(), Box<dyn Error>> {
        let _ = self.0.send("start");
        Ok(())
    }

    fn tick(&mut self) -> Result<Tick, Box<dyn Error>> {
        std::thread::sleep(TICK);
        let _ = self.0.send("tick");
        Ok(Tick {
            presses: Vec::new(),
            pointer: None,
        })
    }

    fn stop(&mut self) {
        let _ = self.0.send("stop");
    }
}

/// Adds the calls of `recorded` to `seen`, the ticks that follow each other as one, until the
/// source is read after its start number `starts`.
fn record_until_read(
    recorded: &mpsc::Receiver<&'static str>,
    seen: &mut Vec<&'static str>,
    starts: usize,
) {
    loop {
        let call = recorded
            .recv_timeout(Duration::from_secs(5))
            .expect("a call of the source");
        if !(call == "tick" && seen.last() == Some(&"tick")) {
            seen.push(call);
        }
        let started = seen.iter().filter(|&&call| call == "start").count();
        if call == "tick" && started == starts {
            return;
        }
    }
}

#[test]
fn the_source_is_stopped_when_the_window_closes_and_never_read_while_stopped() {
    // A hook left installed while the thread waits outside of `GetMessage` would make the
    // mouse of the whole system lag.
    let (calls, recorded) = mpsc::channel();
    let mut watch = PointerWatch::spawn(move || Ok(RecordedCalls(calls)), || {});
    let mut seen = Vec::new();
    watch.watch(Some(Watched::Presses));
    record_until_read(&recorded, &mut seen, 1);
    watch.watch(None);
    watch.watch(Some(Watched::Presses));
    record_until_read(&recorded, &mut seen, 2);
    assert_eq!(seen, ["start", "tick", "stop", "start", "tick"]);
}

#[test]
fn the_source_keeps_running_while_what_is_watched_changes() {
    // Started again, it would take a button still held for no press, and on Windows install its
    // hook again: only the window closed stops it.
    let (calls, recorded) = mpsc::channel();
    let mut watch = PointerWatch::spawn(move || Ok(RecordedCalls(calls)), || {});
    let mut seen = Vec::new();
    watch.watch(Some(Watched::Presses));
    record_until_read(&recorded, &mut seen, 1);
    watch.watch(Some(Watched::PressesAndMoves));
    watch.watch(Some(Watched::Presses));
    watch.watch(None);
    watch.watch(Some(Watched::PressesAndMoves));
    record_until_read(&recorded, &mut seen, 2);
    assert_eq!(seen, ["start", "tick", "stop", "start", "tick"]);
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
        events_of(ToldTicks::of(ticks), Watched::PressesAndMoves),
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

    let events = events(tick(&[AT], OTHER), Watched::PressesAndMoves, &mut told);

    assert_eq!(events, [PointerEvent::Press(AT), PointerEvent::Move(OTHER)]);
    assert_eq!(told, Some(OTHER));
}

#[test]
fn a_pointer_that_stays_where_it_was_told_is_no_move() {
    let mut told = Some(AT);

    assert_eq!(
        events(tick(&[], AT), Watched::PressesAndMoves, &mut told),
        []
    );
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
        events(unread, Watched::PressesAndMoves, &mut told),
        [PointerEvent::Press(OTHER)]
    );
    assert_eq!(told, Some(AT));
}

#[test]
fn no_move_is_told_while_only_the_presses_are_watched() {
    // Each move told wakes the interface up, for nothing while the window stays until a click.
    // Nor while it is pinned, with its veil.
    let with_veil = Watched::PressesWithVeil(VeilZone {
        game: ScreenRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        },
        window: None,
    });
    for watched in [Watched::Presses, with_veil] {
        let mut told = None;

        assert_eq!(
            events(tick(&[AT], OTHER), watched, &mut told),
            [PointerEvent::Press(AT)]
        );
        assert_eq!(told, None);
    }
}

/// A source whose ticks come from the test, one at a time.
struct ChannelTicks(mpsc::Receiver<Tick>);

impl PointerSource for ChannelTicks {
    fn start(&mut self) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    fn tick(&mut self) -> Result<Tick, Box<dyn Error>> {
        Ok(self.0.recv()?)
    }

    fn stop(&mut self) {}
}

#[test]
fn the_place_of_the_pointer_is_told_again_each_time_its_moves_are_asked_for() {
    // The window pinned, then opened on another item: a pointer that didn't move since the last
    // move told is told where it is, which may be away from the new item already.
    let (woken, wakes) = mpsc::channel();
    let (ticks, source) = mpsc::channel();
    let mut watch = PointerWatch::spawn(
        move || Ok(ChannelTicks(source)),
        move || {
            let _ = woken.send(());
        },
    );
    watch.watch(Some(Watched::PressesAndMoves));
    ticks.send(tick(&[], AT)).unwrap();
    wakes
        .recv_timeout(Duration::from_secs(5))
        .expect("woken up by the first move");
    let mut events = Vec::new();
    assert!(watch.receive(|event| events.push(event)));
    assert_eq!(events, [PointerEvent::Move(AT)]);

    // The thread reads one order before each tick, and may take a tick before the order sent
    // just before it: the pointer staying at the same place, one move is told whichever tick
    // comes after the order that asks for the moves again.
    watch.watch(Some(Watched::Presses));
    ticks.send(tick(&[], AT)).unwrap();
    watch.watch(Some(Watched::PressesAndMoves));
    ticks.send(tick(&[], AT)).unwrap();
    ticks.send(tick(&[], AT)).unwrap();
    // No more ticks: the thread then tells that the pointer can't be read, after every event
    // of these ticks.
    drop(ticks);
    while watch.receive(|event| events.push(event)) {
        wakes
            .recv_timeout(Duration::from_secs(10))
            .expect("woken up by a move or by the end of the ticks");
    }
    assert_eq!(events, [PointerEvent::Move(AT), PointerEvent::Move(AT)]);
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
    watch.watch(Some(Watched::PressesAndMoves));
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
