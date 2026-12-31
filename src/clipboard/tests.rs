use super::*;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::RecvTimeoutError;

/// A clipboard that gives prepared readings, one per poll.
struct FakeClipboard(VecDeque<Reading>);

impl ClipboardSource for FakeClipboard {
    fn read(&mut self) -> Reading {
        self.0.pop_front().unwrap_or(Reading::NoText)
    }
}

const RING: &str = "Item Class: Rings\nRarity: Rare";
const AMULET: &str = "Item Class: Amulets\nRarity: Unique";
const STAFF: &str = "Classe d'objet: Bâtons\nRareté: Rare";

fn text(text: &str) -> Reading {
    Reading::Text(text.to_owned())
}

fn failed() -> Reading {
    Reading::Failed("test".to_owned())
}

fn copied(text: &str) -> ClipboardEvent {
    ClipboardEvent::Copied {
        item: CopiedItem::from_text(text).expect("an item"),
        hotkey: None,
    }
}

/// The events with, for each copy, whether the hotkey copied it, without its instant.
fn by_hotkey(events: Vec<ClipboardEvent>) -> Vec<(ClipboardEvent, bool)> {
    events
        .into_iter()
        .map(|event| match event {
            ClipboardEvent::Copied { item, hotkey } => (
                ClipboardEvent::Copied { item, hotkey: None },
                hotkey.is_some(),
            ),
            event => (event, false),
        })
        .collect()
}

fn watcher(readings: impl IntoIterator<Item = Reading>) -> ClipboardWatcher<FakeClipboard> {
    watcher_knowing(None, readings)
}

/// The same watcher, once the application read the item `last_copy` from its last launch.
fn watcher_knowing(
    last_copy: Option<&str>,
    readings: impl IntoIterator<Item = Reading>,
) -> ClipboardWatcher<FakeClipboard> {
    ClipboardWatcher::new(
        FakeClipboard(readings.into_iter().collect()),
        last_copy,
        CopyExpected::default(),
    )
}

/// The events of readings that each took no time, that many milliseconds after the first instant.
fn events_at(readings: impl IntoIterator<Item = (u64, Reading)>) -> Vec<ClipboardEvent> {
    let first = Instant::now();
    let mut watcher = watcher([]);
    let mut events = Vec::new();
    for (milliseconds, reading) in readings {
        let at = first + Duration::from_millis(milliseconds);
        let span = ReadingSpan {
            started: at,
            ended: at,
        };
        watcher.take_in(reading, span, |event| events.push(event));
    }
    events
}

/// The events of one poll per reading.
fn events(readings: impl IntoIterator<Item = Reading>) -> Vec<ClipboardEvent> {
    events_knowing(None, readings)
}

/// The same events, once the application read the item `last_copy` from its last launch.
fn events_knowing(
    last_copy: Option<&str>,
    readings: impl IntoIterator<Item = Reading>,
) -> Vec<ClipboardEvent> {
    let readings: Vec<_> = readings.into_iter().collect();
    let polls = readings.len();
    let mut watcher = watcher_knowing(last_copy, readings);
    let mut events = Vec::new();
    for _ in 0..polls {
        watcher.poll(|event| events.push(event));
    }
    events
}

#[test]
fn sends_each_copied_item_once() {
    assert_eq!(
        events([text(RING), text(RING), text(AMULET)]),
        [copied(RING), copied(AMULET)]
    );
}

#[test]
fn an_item_known_from_the_last_launch_is_no_new_copy_until_another_text() {
    let windows = RING.replace('\n', "\r\n") + "\r\n";
    for ring in [RING, windows.as_str()] {
        assert_eq!(events_knowing(Some(RING), [text(ring), text(ring)]), []);
        assert_eq!(
            events_knowing(Some(RING), [text(ring), text("a whisper"), text(ring)]),
            [copied(RING)]
        );
    }
    // Copied while the application was closed.
    assert_eq!(events_knowing(Some(RING), [text(AMULET)]), [copied(AMULET)]);
}

/// The computer started again since: its clipboard is empty, or holds something else.
#[test]
fn an_item_known_from_the_last_launch_is_a_new_copy_once_the_clipboard_no_longer_held_it() {
    let empty = Reading::NoText;
    assert_eq!(
        events_knowing(Some(RING), [empty.clone(), empty.clone(), text(RING)]),
        [copied(RING)]
    );
    // The hotkey on an empty cell leaves its marker.
    assert_eq!(
        events_knowing(Some(RING), [text(COPY_MARKER), text(RING)]),
        [copied(RING)]
    );
    // One alone may be a late answer.
    assert_eq!(events_knowing(Some(RING), [empty.clone(), text(RING)]), []);
    // Read once, it is the last text of this session, as any other.
    assert_eq!(
        events_knowing(Some(RING), [text(RING), empty.clone(), empty, text(RING)]),
        []
    );
}

#[test]
fn reads_the_french_items_and_the_windows_line_ends() {
    assert_eq!(
        events([text(&STAFF.replace('\n', "\r\n"))]),
        [copied(STAFF)]
    );
}

#[test]
fn ignores_the_texts_that_are_not_items() {
    assert_eq!(events([text("hello"), Reading::NoText]), []);
}

#[test]
fn sends_an_item_copied_again_after_another_text() {
    assert_eq!(
        events([text(RING), text("@seller Hi"), text(RING)]),
        [copied(RING), copied(RING)]
    );
}

#[test]
fn an_empty_or_late_reading_is_not_a_new_copy() {
    assert_eq!(
        events([text(RING), Reading::NoText, text(RING)]),
        [copied(RING)]
    );
}

#[test]
fn tells_when_the_clipboard_stays_unreadable_then_becomes_readable() {
    assert_eq!(
        events_at([
            (0, failed()),
            (250, failed()),
            (500, failed()),
            (750, failed()),
            (1_000, failed()),
            (1_250, text(RING)),
        ]),
        [
            ClipboardEvent::Unreadable,
            ClipboardEvent::Readable,
            copied(RING)
        ]
    );
}

#[test]
fn a_few_failures_or_busy_readings_change_nothing() {
    assert_eq!(
        events_at([
            (0, text(RING)),
            (250, failed()),
            (500, Reading::Busy),
            (750, failed()),
            // Readable again: the failure that follows is the first of its own.
            (1_000, text(RING)),
            (1_250, failed()),
        ]),
        [copied(RING)]
    );
}

#[test]
fn the_clipboard_is_unreadable_once_its_readings_failed_for_three_quarters_of_a_second() {
    assert_eq!(events_at([(0, failed()), (749, failed())]), []);
    assert_eq!(
        events_at([(0, failed()), (750, failed())]),
        [ClipboardEvent::Unreadable]
    );
}

#[test]
fn failures_close_together_make_the_clipboard_unreadable_no_sooner() {
    // As when the hotkey is pressed again and again, each press reading at once.
    assert_eq!(
        events_at([
            (0, failed()),
            (100, failed()),
            (200, Reading::Busy),
            (300, failed())
        ]),
        []
    );
}

#[test]
fn a_clipboard_busy_for_too_long_is_unreadable() {
    assert_eq!(
        events_at([
            (0, Reading::Busy),
            (250, Reading::Busy),
            (500, Reading::Busy),
            (750, Reading::Busy)
        ]),
        [ClipboardEvent::Unreadable]
    );
}

#[test]
fn a_copy_of_the_hotkey_sends_the_same_item_again() {
    let mut watcher = watcher([text(RING), text(RING), text(RING), text(RING)]);
    let mut events = Vec::new();
    watcher.poll(|event| events.push(event));
    watcher.poll(|event| events.push(event));
    expect_copy(&watcher, Instant::now());
    watcher.poll(|event| events.push(event));
    watcher.poll(|event| events.push(event));

    assert_eq!(
        by_hotkey(events),
        [(copied(RING), false), (copied(RING), true)]
    );
    assert_eq!(*watcher.copy_expected.lock().unwrap(), None);
}

#[test]
fn the_copy_of_the_hotkey_carries_the_instant_it_was_prepared() {
    let mut watcher = watcher([text(RING), text(AMULET)]);
    let mut events = Vec::new();
    watcher.poll(|event| events.push(event));
    let prepared = Instant::now();
    expect_copy(&watcher, prepared);
    watcher.poll(|event| events.push(event));

    assert_eq!(
        events.last(),
        Some(&ClipboardEvent::Copied {
            item: CopiedItem::from_text(AMULET).unwrap(),
            hotkey: Some(prepared),
        })
    );
}

#[test]
fn the_marker_then_the_same_item_is_a_new_copy() {
    let mut watcher = watcher([text(RING), text(COPY_MARKER), text(RING)]);
    let mut events = Vec::new();
    watcher.poll(|event| events.push(event));
    expect_copy(&watcher, Instant::now());
    watcher.poll(|event| events.push(event));
    watcher.poll(|event| events.push(event));

    assert_eq!(
        by_hotkey(events),
        [(copied(RING), false), (copied(RING), true)]
    );
}

/// The hotkey prepared a copy at `at`.
fn expect_copy(watcher: &ClipboardWatcher<FakeClipboard>, at: Instant) {
    *watcher.copy_expected.lock().unwrap() = Some(at);
}

/// The events of one poll per reading, the hotkey preparing a copy at `at` before the
/// reading of index `before`.
fn events_with_copy(
    readings: impl IntoIterator<Item = Reading>,
    before: usize,
    at: Instant,
) -> Vec<ClipboardEvent> {
    let readings: Vec<_> = readings.into_iter().collect();
    let polls = readings.len();
    let mut watcher = watcher(readings);
    let mut events = Vec::new();
    for poll in 0..polls {
        if poll == before {
            expect_copy(&watcher, at);
        }
        watcher.poll(|event| events.push(event));
    }
    events
}

#[test]
fn the_same_item_around_the_marker_is_no_new_copy() {
    // The hotkey on an empty cell, then Ctrl+C on the item shown: its filters stay.
    assert_eq!(
        events([text(RING), text(COPY_MARKER), text(RING)]),
        [copied(RING)]
    );
}

#[test]
fn a_copy_expected_at_most_copy_wait_ago_is_taken() {
    let watcher = watcher([]);
    let prepared = Instant::now();
    expect_copy(&watcher, prepared);

    assert_eq!(
        watcher.copy_expected(prepared, prepared + COPY_WAIT, true),
        Some(prepared)
    );
    expect_copy(&watcher, prepared);
    assert_eq!(
        watcher.copy_expected(
            prepared,
            prepared + COPY_WAIT + Duration::from_millis(1),
            true
        ),
        None
    );
}

#[test]
fn a_copy_expected_too_long_ago_is_forgotten() {
    let long_ago = Instant::now()
        .checked_sub(COPY_WAIT + Duration::from_secs(1))
        .expect("an earlier instant");

    assert_eq!(
        events_with_copy([text(RING), text(COPY_MARKER), text(RING)], 1, long_ago),
        [copied(RING)]
    );
}

#[test]
fn the_hotkey_on_an_empty_cell_leaves_the_next_ctrl_c_alone() {
    let long_ago = Instant::now()
        .checked_sub(COPY_WAIT + Duration::from_secs(1))
        .expect("an earlier instant");
    let mut watcher = watcher([text(RING), text(COPY_MARKER), text(COPY_MARKER), text(RING)]);
    let mut events = Vec::new();
    watcher.poll(|event| events.push(event));
    expect_copy(&watcher, Instant::now());
    watcher.poll(|event| events.push(event));
    // Nothing copied in time: the expectation gets old.
    expect_copy(&watcher, long_ago);
    watcher.poll(|event| events.push(event));
    watcher.poll(|event| events.push(event));

    assert_eq!(events, [copied(RING)]);
    assert_eq!(*watcher.copy_expected.lock().unwrap(), None);
}

#[test]
fn a_copy_expected_outlives_busy_and_empty_readings() {
    assert_eq!(
        by_hotkey(events_with_copy(
            [text(RING), Reading::Busy, Reading::NoText, text(RING)],
            1,
            Instant::now()
        )),
        [(copied(RING), false), (copied(RING), true)]
    );
}

/// A clipboard whose reading of index `during` lasts while the hotkey prepares a copy: the
/// text it gives was in the clipboard before the marker.
struct HotkeyDuringReading {
    readings: VecDeque<Reading>,
    during: usize,
    polls: usize,
    expected: CopyExpected,
}

impl ClipboardSource for HotkeyDuringReading {
    fn read(&mut self) -> Reading {
        if self.polls == self.during {
            // Strictly after the start of the reading.
            std::thread::sleep(Duration::from_millis(1));
            *self.expected.lock().unwrap() = Some(Instant::now());
        }
        self.polls += 1;
        self.readings.pop_front().unwrap_or(Reading::NoText)
    }
}

/// The events of one poll per reading, the hotkey preparing a copy during the reading of
/// index `during`.
fn events_with_copy_during(
    readings: impl IntoIterator<Item = Reading>,
    during: usize,
) -> Vec<ClipboardEvent> {
    let readings: VecDeque<_> = readings.into_iter().collect();
    let polls = readings.len();
    let expected = CopyExpected::default();
    let source = HotkeyDuringReading {
        readings,
        during,
        polls: 0,
        expected: Arc::clone(&expected),
    };
    let mut watcher = ClipboardWatcher::new(source, None, expected);
    let mut events = Vec::new();
    for _ in 0..polls {
        watcher.poll(|event| events.push(event));
    }
    events
}

#[test]
fn the_item_read_while_the_hotkey_marks_an_empty_cell_is_no_copy() {
    assert_eq!(
        events_with_copy_during(
            [text(RING), text(RING), text(COPY_MARKER), text(COPY_MARKER)],
            1
        ),
        [copied(RING)]
    );
}

#[test]
fn the_item_read_while_the_hotkey_marks_another_item_is_no_copy() {
    assert_eq!(
        by_hotkey(events_with_copy_during(
            [text(RING), text(RING), text(COPY_MARKER), text(AMULET)],
            1
        )),
        [(copied(RING), false), (copied(AMULET), true)]
    );
}

#[test]
fn the_same_item_after_a_marker_written_during_a_reading_is_a_copy() {
    assert_eq!(
        by_hotkey(events_with_copy_during(
            [text(RING), text(RING), text(COPY_MARKER), text(RING)],
            1
        )),
        [(copied(RING), false), (copied(RING), true)]
    );
}

#[test]
fn the_clipboard_counts_as_prepared_once_marked_in_time() {
    let started = Instant::now();
    let soon = started + Duration::from_millis(5);
    let late = started + COPY_WAIT + Duration::from_millis(1);

    assert_eq!(copy_prepared(Ok(()), started, soon), Some(soon));
    assert_eq!(copy_prepared(Ok(()), started, late), None);
    let at_the_limit = started + COPY_WAIT;
    assert_eq!(
        copy_prepared(Ok(()), started, at_the_limit),
        Some(at_the_limit)
    );
    assert_eq!(
        copy_prepared(Err(arboard::Error::ClipboardOccupied), started, soon),
        None
    );
}

#[test]
fn a_text_that_isnt_an_item_keeps_the_copy_expected() {
    let prepared = Instant::now();
    assert_eq!(
        by_hotkey(events_with_copy(
            [text(RING), text("a whisper"), text(AMULET)],
            1,
            prepared
        )),
        [(copied(RING), false), (copied(AMULET), true)]
    );
}

#[test]
fn another_item_after_a_copy_expected_too_long_ago_is_a_copy_of_the_player() {
    let long_ago = Instant::now()
        .checked_sub(COPY_WAIT + Duration::from_secs(1))
        .expect("an earlier instant");

    assert_eq!(
        by_hotkey(events_with_copy([text(RING), text(AMULET)], 1, long_ago)),
        [(copied(RING), false), (copied(AMULET), false)]
    );
}

#[test]
fn the_marker_is_not_an_item() {
    assert!(CopiedItem::from_text(COPY_MARKER).is_none());
}

#[test]
fn only_an_item_in_the_clipboard_gets_the_marker() {
    assert!(needs_marker(Ok(RING.to_owned())).unwrap());
    assert!(!needs_marker(Ok("a whisper to keep".to_owned())).unwrap());
    assert!(!needs_marker(Ok(COPY_MARKER.to_owned())).unwrap());
    assert!(!needs_marker(Err(arboard::Error::ContentNotAvailable)).unwrap());
    assert!(needs_marker(Err(arboard::Error::ClipboardOccupied)).is_err());
}

#[test]
fn the_thread_sends_the_events_and_wakes_up_the_application() {
    let (woken, wakes) = std::sync::mpsc::channel();
    let mut watch = ClipboardWatch::spawn(
        || FakeClipboard([text(RING)].into()),
        None,
        Pace::new(),
        move || {
            let _ = woken.send(());
        },
    );
    wakes
        .recv_timeout(Duration::from_secs(5))
        .expect("the application is woken up");

    let mut received = Vec::new();
    watch.receive(|event| received.push(event));

    assert_eq!(received, [copied(RING)]);
}

#[test]
fn a_panic_of_the_thread_makes_the_clipboard_unreadable_at_once() {
    struct PanickingClipboard;

    impl ClipboardSource for PanickingClipboard {
        fn read(&mut self) -> Reading {
            panic!("a test panic of the clipboard thread");
        }
    }

    let (woken, wakes) = std::sync::mpsc::channel();
    let (handled, handled_receiver) = std::sync::mpsc::channel::<()>();
    let mut watch = ClipboardWatch::spawn(
        || PanickingClipboard,
        None,
        Pace::new(),
        move || {
            let _ = woken.send(());
            // Holds the thread in its exit guard until the events are received: the test
            // then sees what the application sees when it is woken up at the earliest.
            let _ = handled_receiver.recv_timeout(Duration::from_secs(5));
        },
    );
    wakes
        .recv_timeout(Duration::from_secs(5))
        .expect("the application is woken up");

    let mut received = Vec::new();
    watch.receive(|event| received.push(event));
    // Before the assertion: if it fails, the join of `Drop` doesn't wait for the time-out.
    drop(handled);
    assert_eq!(received, [ClipboardEvent::Unreadable]);
}

/// A pace of readings a quarter of a second apart, 50 ms apart for half a second after the keys
/// of a copy of the hotkey.
fn pace() -> Pace {
    Pace {
        usual: Duration::from_millis(250),
        hastened: Duration::from_millis(50),
        hastened_for: Duration::from_millis(500),
        hastened_since: None,
    }
}

#[test]
fn the_clipboard_is_read_at_the_usual_pace_until_the_keys_of_a_copy_are_sent() {
    let pace = pace();

    assert_eq!(pace.next_reading_in(Instant::now()), pace.usual);
}

#[test]
fn the_clipboard_is_read_more_often_for_a_moment_after_the_keys_of_a_copy() {
    let mut pace = pace();
    let keys = Instant::now();

    pace.hasten(keys);

    let after = |milliseconds| pace.next_reading_in(keys + Duration::from_millis(milliseconds));
    assert_eq!(after(0), pace.hastened);
    assert_eq!(after(499), pace.hastened);
    // An empty cell: no item comes, and the usual pace is back.
    assert_eq!(after(500), pace.usual);
    assert_eq!(after(60_000), pace.usual);
}

#[test]
fn an_item_read_brings_the_usual_pace_back_and_tells_when_its_keys_were_sent() {
    let mut pace = pace();
    let keys = Instant::now();
    pace.hasten(keys);

    assert_eq!(pace.item_read(), Some(keys));

    assert_eq!(
        pace.next_reading_in(keys + Duration::from_millis(37)),
        pace.usual
    );
    // The next item, copied by the player, is the copy of no hotkey.
    assert_eq!(pace.item_read(), None);
}

#[test]
fn the_keys_of_another_copy_start_the_moment_again() {
    let mut pace = pace();
    let first = Instant::now();
    let second = first + Duration::from_millis(400);
    pace.hasten(first);

    pace.hasten(second);

    // Past the moment of the first copy, within that of the second.
    let later = first + Duration::from_millis(600);
    assert_eq!(pace.next_reading_in(later), pace.hastened);
    assert_eq!(pace.item_read(), Some(second));
}

#[test]
fn the_item_of_the_hotkey_is_timed_from_the_keys_of_its_own_copy() {
    let earlier_keys = Instant::now();
    let prepared = earlier_keys + Duration::from_millis(300);
    let keys = prepared + Duration::from_millis(20);
    let read = keys + Duration::from_millis(37);

    assert_eq!(
        time_after_keys(prepared, Some(keys), read),
        Some(Duration::from_millis(37))
    );
    // Read before the hotkey told its keys sent: the readings are hastened for no copy, or
    // still for the one before.
    assert_eq!(time_after_keys(prepared, None, read), None);
    assert_eq!(time_after_keys(prepared, Some(earlier_keys), read), None);
}

#[test]
fn only_an_item_read_ends_the_hastened_readings() {
    let mut pace = pace();
    let keys = Instant::now();
    pace.hasten(keys);
    let told = keys + Duration::from_millis(100);

    end_hastened_readings(&mut pace, &ClipboardEvent::Readable, told);
    assert_eq!(pace.next_reading_in(told), pace.hastened);

    end_hastened_readings(&mut pace, &copied(RING), told);
    assert_eq!(pace.next_reading_in(told), pace.usual);
}

/// A clipboard that gives prepared readings, and counts those it gave.
struct CountedClipboard {
    readings: VecDeque<Reading>,
    given: Arc<AtomicUsize>,
}

impl ClipboardSource for CountedClipboard {
    fn read(&mut self) -> Reading {
        self.given.fetch_add(1, Ordering::SeqCst);
        self.readings.pop_front().unwrap_or(Reading::NoText)
    }
}

/// The thread of a watch of `readings` at `pace`, with the wakes of the application and the
/// count of the readings given.
fn counted_watch(
    readings: impl IntoIterator<Item = Reading>,
    pace: Pace,
) -> (
    ClipboardWatch,
    std::sync::mpsc::Receiver<()>,
    Arc<AtomicUsize>,
) {
    let (woken, wakes) = std::sync::mpsc::channel();
    let given = Arc::new(AtomicUsize::new(0));
    let clipboard = CountedClipboard {
        readings: readings.into_iter().collect(),
        given: Arc::clone(&given),
    };
    let watch = ClipboardWatch::spawn(
        move || clipboard,
        None,
        pace,
        move || {
            let _ = woken.send(());
        },
    );
    (watch, wakes, given)
}

/// Waits until the clipboard gave `count` readings.
fn wait_for_readings(given: &AtomicUsize, count: usize) {
    let gives_up = Instant::now() + Duration::from_secs(5);
    while given.load(Ordering::SeqCst) < count {
        assert!(Instant::now() < gives_up, "the clipboard is read");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// What the application receives once the thread of `watch` woke it up.
fn received_once_woken(
    watch: &mut ClipboardWatch,
    wakes: &std::sync::mpsc::Receiver<()>,
) -> Vec<ClipboardEvent> {
    wakes
        .recv_timeout(Duration::from_secs(5))
        .expect("the application is woken up");
    let mut received = Vec::new();
    watch.receive(|event| received.push(event));
    received
}

#[test]
fn the_thread_reads_at_once_when_the_keys_of_a_copy_are_sent() {
    // Neither at its usual pace nor at the hastened one would the thread read the item before
    // the test gives up.
    let slow = Pace {
        usual: Duration::from_secs(60),
        hastened: Duration::from_secs(60),
        ..pace()
    };
    let (mut watch, wakes, _) = counted_watch([Reading::NoText, text(RING)], slow);

    watch.worker.order(CopyComing { at: Instant::now() });

    assert_eq!(received_once_woken(&mut watch, &wakes), [copied(RING)]);
}

#[test]
fn the_thread_reads_every_50_ms_until_the_item_of_a_copy_is_read() {
    // At its usual pace, the thread would read the item minutes after the empty clipboard.
    let unhurried = Pace {
        usual: Duration::from_secs(60),
        hastened_for: Duration::from_secs(60),
        ..pace()
    };
    // As in the game: the marker at the reading at once, the clipboard held by the game at the
    // next one, then the item.
    let (mut watch, wakes, _) = counted_watch(
        [
            Reading::NoText,
            text(COPY_MARKER),
            Reading::Busy,
            text(RING),
        ],
        unhurried,
    );

    watch.worker.order(CopyComing { at: Instant::now() });

    assert_eq!(received_once_woken(&mut watch, &wakes), [copied(RING)]);
}

#[test]
fn an_item_read_ends_the_hastened_readings_of_the_thread() {
    let unhurried = Pace {
        usual: Duration::from_secs(60),
        hastened_for: Duration::from_secs(60),
        ..pace()
    };
    let (mut watch, wakes, given) =
        counted_watch([Reading::NoText, text(RING), text(AMULET)], unhurried);

    watch.worker.order(CopyComing { at: Instant::now() });

    assert_eq!(received_once_woken(&mut watch, &wakes), [copied(RING)]);
    // Still hastened, the thread would read the amulet 50 ms later.
    assert_eq!(
        wakes.recv_timeout(Duration::from_millis(300)),
        Err(RecvTimeoutError::Timeout),
        "the amulet waits for the usual pace"
    );
    assert_eq!(given.load(Ordering::SeqCst), 2);
}

#[test]
fn the_readings_are_hastened_from_the_instant_the_keys_were_sent() {
    let unhurried = Pace {
        usual: Duration::from_secs(60),
        ..pace()
    };
    let (watch, wakes, given) =
        counted_watch([Reading::NoText, Reading::NoText, text(RING)], unhurried);
    // An order that waited for a reading under way, longer than the readings are hastened for.
    let a_second_ago = Instant::now()
        .checked_sub(Duration::from_secs(1))
        .expect("an earlier instant");

    watch.worker.order(CopyComing { at: a_second_ago });

    // The empty clipboard of the launch, then the reading at once of the order.
    wait_for_readings(&given, 2);
    // Hastened from the instant the thread takes the order, it would read the item 50 ms later.
    assert_eq!(
        wakes.recv_timeout(Duration::from_millis(300)),
        Err(RecvTimeoutError::Timeout),
        "the item waits for the usual pace"
    );
    assert_eq!(given.load(Ordering::SeqCst), 2);
}
