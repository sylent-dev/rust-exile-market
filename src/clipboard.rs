//! Clipboard watching: the items copied in the game.
//!
//! A thread reads the clipboard every [`POLL_INTERVAL`], whatever the active window (of a text
//! that isn't an item, only a hash is kept, see below), and sends what changed to the
//! application through a channel, so that the interface never waits for a slow reading
//! (under X11, the application that owns the clipboard has to answer) and only redraws
//! when something happened. Once the keys of a copy of the hotkey are sent, it reads at once,
//! then more often for a moment ([`Pace`]): the price shows as soon as the game copied the item.

use std::hash::{BuildHasher, RandomState};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::hotkey::COPY_WAIT;
use crate::item::CopiedItem;
use crate::logging;
use crate::worker::{OnDrop, Orders, Outbox, Waited, Worker};

/// How often the clipboard is read: fast enough to react before the player looks at the
/// window, after a Ctrl+C. The copy of the hotkey counts it in the second its item has to
/// arrive ([`COPY_WAIT`]): an item that comes after [`HASTENED_FOR`] waits for a reading at
/// this pace.
pub const POLL_INTERVAL: Duration = Duration::from_millis(250);
/// How often the clipboard is read once the keys of a copy of the hotkey are sent, until its
/// item is read: at the usual pace, the item waited for the next reading, 6 to 254 ms after the
/// keys in 39 copies of the owner (their logs of 2026-12-28 to 2026-12-31), the game answering
/// within a few milliseconds. The pace of Exiled Exchange 2, on Windows too, where each reading
/// holds the clipboard for a moment (`POLL_DELAY` of 48 ms in
/// `main/src/shortcuts/HostClipboard.ts`, read on 2026-12-31), but for the reading at once,
/// which it doesn't make.
const HASTENED_POLL_INTERVAL: Duration = Duration::from_millis(50);
/// How long the clipboard is read that often for a copy of the hotkey whose item doesn't come
/// (an empty cell): as long as Exiled Exchange 2 waits for an item (`POLL_LIMIT`, in the same
/// file).
const HASTENED_FOR: Duration = Duration::from_millis(500);
/// How long the readings fail, or find the clipboard busy, before it counts as unreadable: three
/// more readings at the usual pace, so that a single failure doesn't make the warning blink. A
/// time rather than a count of readings, which come more often after a copy of the hotkey.
const UNREADABLE_AFTER: Duration = Duration::from_millis(750);
/// Empty readings before the clipboard counts as empty at the launch: under X11, one alone may be
/// the late answer of the application that owns it. A count, whatever the pace of the readings:
/// each waits for that answer on its own (up to 4 s, `LONG_TIMEOUT_DUR` of arboard 3.7.0).
const EMPTY_READINGS_BEFORE_EMPTY: u32 = 2;
/// Written in place of an item just before the hotkey copies one, so that the copy of the same
/// item changes the clipboard, and a copy of nothing (an empty cell) leaves no item in it. Not
/// empty: KDE may put the previous text back in an emptied clipboard.
const COPY_MARKER: &str = "Exile Market: copying an item from the game";

/// What the watcher tells the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardEvent {
    /// An item was copied, or copied again after another text; by the hotkey, which prepared
    /// the clipboard at that instant ([`crate::hotkey::Press::copy`]), when it was read within
    /// [`COPY_WAIT`] of it.
    Copied {
        item: CopiedItem,
        hotkey: Option<Instant>,
    },
    Unreadable,
    /// Readable again, after [`ClipboardEvent::Unreadable`].
    Readable,
}

/// The order the hotkey gives the thread: the keys of a copy were sent `at` that instant
/// ([`CopyReading`]).
struct CopyComing {
    at: Instant,
}

/// How often the clipboard is read: more often for a moment once the keys of a copy of the
/// hotkey are sent, until its item is read.
#[derive(Debug)]
struct Pace {
    /// Between two readings.
    usual: Duration,
    /// Between two readings hastened for a copy of the hotkey.
    hastened: Duration,
    /// How long the readings are hastened for when no item is read.
    hastened_for: Duration,
    /// When the keys of the last copy of the hotkey were sent, until an item is read.
    hastened_since: Option<Instant>,
}

impl Pace {
    /// The pace of the watching: every [`POLL_INTERVAL`], and every [`HASTENED_POLL_INTERVAL`]
    /// for [`HASTENED_FOR`] after the keys of a copy of the hotkey.
    fn new() -> Self {
        Self {
            usual: POLL_INTERVAL,
            hastened: HASTENED_POLL_INTERVAL,
            hastened_for: HASTENED_FOR,
            hastened_since: None,
        }
    }

    /// Hastens the readings for a copy of the hotkey whose keys were sent at `since`.
    fn hasten(&mut self, since: Instant) {
        self.hastened_since = Some(since);
    }

    /// An item was read, which ends the hastened readings: when the keys they were hastened for
    /// were sent, if any.
    fn item_read(&mut self) -> Option<Instant> {
        self.hastened_since.take()
    }

    /// How long after `now` the clipboard is read again.
    fn next_reading_in(&self, now: Instant) -> Duration {
        let is_hastened = self
            .hastened_since
            .is_some_and(|since| now.saturating_duration_since(since) < self.hastened_for);
        if is_hastened {
            self.hastened
        } else {
            self.usual
        }
    }
}

/// One reading of the clipboard.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Reading {
    Text(String),
    /// Empty, something else than text (an image…), or no answer in time.
    NoText,
    /// Another application holds the clipboard for a moment.
    Busy,
    /// The reason, for the log.
    Failed(String),
}

/// When a reading was made: `started` before the clipboard was asked, `ended` once it answered.
#[derive(Debug, Clone, Copy)]
struct ReadingSpan {
    started: Instant,
    ended: Instant,
}

/// Where the watcher reads the copied texts: the system clipboard, or a fake one in the tests.
trait ClipboardSource {
    /// The text it holds now, or why it can't be read.
    fn read(&mut self) -> Reading;
}

/// The clipboard of the system, opened at the first reading, and again until it opens.
#[derive(Default)]
struct SystemClipboard {
    clipboard: Option<arboard::Clipboard>,
}

impl ClipboardSource for SystemClipboard {
    fn read(&mut self) -> Reading {
        let clipboard = match &mut self.clipboard {
            Some(clipboard) => clipboard,
            None => match arboard::Clipboard::new() {
                Ok(clipboard) => self.clipboard.insert(clipboard),
                Err(error) => return Reading::Failed(error.to_string()),
            },
        };
        match clipboard.get_text() {
            Ok(text) => Reading::Text(text),
            Err(arboard::Error::ContentNotAvailable | arboard::Error::ConversionFailure) => {
                Reading::NoText
            }
            Err(arboard::Error::ClipboardOccupied) => Reading::Busy,
            Err(error) => Reading::Failed(error.to_string()),
        }
    }
}

/// An item copied before the launch, which is no new copy.
struct KnownCopy {
    text_hash: u64,
    /// The readings without a text since the launch.
    empty_readings: u32,
}

/// Turns the readings of a clipboard into events: a new item, or a change of readability.
struct ClipboardWatcher<S> {
    source: S,
    /// Hashes the texts with a key of its own, so that the watcher can see when the text
    /// changes without keeping a copy of what the player copied outside the game.
    hasher: RandomState,
    /// The last text read in this session.
    last_text_hash: Option<u64>,
    /// The item the application knows from its last launch, as long as the clipboard may hold it
    /// since then: until a first text is read, or the clipboard counts as empty.
    known_copy: Option<KnownCopy>,
    /// When the readings started to fail, or to find the clipboard busy, until one succeeds.
    failing_since: Option<Instant>,
    /// The clipboard counts as readable: the last event told wasn't
    /// [`ClipboardEvent::Unreadable`].
    is_readable: bool,
    /// When the hotkey prepared its copy: the item read within [`COPY_WAIT`] is a new copy, even
    /// the same.
    copy_expected: CopyExpected,
}

/// When the hotkey last prepared a copy, shared by the hotkey and the watcher.
type CopyExpected = Arc<Mutex<Option<Instant>>>;

impl<S: ClipboardSource> ClipboardWatcher<S> {
    /// The text in the clipboard when the watcher starts counts as new, but for that of the item
    /// `last_copy`: an item copied before the application started is shown, unless the application
    /// knows it from its last launch; copied again later, it is shown as any other.
    fn new(source: S, last_copy: Option<&str>, copy_expected: CopyExpected) -> Self {
        let hasher = RandomState::new();
        Self {
            source,
            last_text_hash: None,
            known_copy: last_copy.map(|text| KnownCopy {
                text_hash: hasher.hash_one(text),
                empty_readings: 0,
            }),
            hasher,
            failing_since: None,
            is_readable: true,
            copy_expected,
        }
    }

    /// Reads the clipboard once, and gives each event to `emit`.
    fn poll(&mut self, emit: impl FnMut(ClipboardEvent)) {
        // A copy prepared during the reading is for the next one: the text read may be from
        // before the marker (a reading under X11 waits for the owner of the clipboard).
        let started = Instant::now();
        let reading = self.source.read();
        let ended = Instant::now();
        self.take_in(reading, ReadingSpan { started, ended }, emit);
    }

    /// Gives each event of `reading`, made during `span`, to `emit`.
    fn take_in(
        &mut self,
        reading: Reading,
        span: ReadingSpan,
        mut emit: impl FnMut(ClipboardEvent),
    ) {
        match reading {
            Reading::Text(text) => {
                self.succeeded(&mut emit);
                let known_hash = self.known_copy.take().map(|known| known.text_hash);
                // The marker of the hotkey is no copy of the player: the item before it and
                // after it is the same copy, unless the hotkey copied it.
                if text == COPY_MARKER {
                    return;
                }
                let item = CopiedItem::from_text(&text);
                // An item is known by its text as it is read, whatever the ends of its lines.
                let known_text = item.as_ref().map_or(text.as_str(), CopiedItem::text);
                let text_hash = self.hasher.hash_one(known_text);
                let hotkey = self.copy_expected(span.started, span.ended, item.is_some());
                // Only a different text is a new copy: the same item read again after an
                // empty or late reading is not, unless the hotkey copied it again.
                let last_hash = self.last_text_hash.replace(text_hash).or(known_hash);
                if last_hash != Some(text_hash) || (hotkey.is_some() && item.is_some()) {
                    if let Some(item) = item {
                        log::info!("Item copied: {}", logging::plain(item.first_line()));
                        emit(ClipboardEvent::Copied { item, hotkey });
                    } else if CopiedItem::is_too_long_item(&text) {
                        log::warn!(
                            "A copied text of {} bytes starts as an item but is too long to \
                             be one: ignored",
                            text.len()
                        );
                    }
                }
            }
            Reading::NoText => {
                self.succeeded(&mut emit);
                self.known_copy.take_if(|known| {
                    known.empty_readings += 1;
                    known.empty_readings >= EMPTY_READINGS_BEFORE_EMPTY
                });
            }
            Reading::Busy => self.failed("held by another application", span.ended, &mut emit),
            Reading::Failed(reason) => self.failed(&reason, span.ended, &mut emit),
        }
    }

    /// When the hotkey prepared a copy before the reading `started`, at most [`COPY_WAIT`]
    /// before `now`; forgotten once an item is `read`, or once too old. A copy prepared during
    /// the reading is kept for the next one.
    fn copy_expected(&self, started: Instant, now: Instant, read: bool) -> Option<Instant> {
        let mut prepared = self
            .copy_expected
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let at = (*prepared)?;
        if at > started {
            return None;
        }
        let expected = now.saturating_duration_since(at) <= COPY_WAIT;
        if read || !expected {
            *prepared = None;
        }
        expected.then_some(at)
    }

    /// A reading succeeded: tells `emit` when the clipboard is readable again.
    fn succeeded(&mut self, emit: &mut impl FnMut(ClipboardEvent)) {
        self.failing_since = None;
        if !self.is_readable {
            self.is_readable = true;
            log::info!("The clipboard can be read again");
            emit(ClipboardEvent::Readable);
        }
    }

    /// A reading failed at `now` for `reason`: tells `emit` once the readings have failed for too
    /// long ([`UNREADABLE_AFTER`]) for the clipboard to count as readable.
    fn failed(&mut self, reason: &str, now: Instant, emit: &mut impl FnMut(ClipboardEvent)) {
        let since = *self.failing_since.get_or_insert(now);
        if self.is_readable && now.saturating_duration_since(since) >= UNREADABLE_AFTER {
            self.is_readable = false;
            log::warn!("The clipboard can't be read: {reason}");
            emit(ClipboardEvent::Unreadable);
        }
    }
}

/// The clipboard watched on its own thread, for as long as this value lives.
pub struct ClipboardWatch {
    worker: Worker<ClipboardEvent, CopyComing>,
    copy_expected: CopyExpected,
    /// Never read: under X11, it keeps alive what answers the other applications for the texts
    /// of [`write_text`], as long as the application runs. Closed after the thread of the
    /// watching (the order of the fields). None in the tests, or when it couldn't open.
    _keeps_written_text: Option<arboard::Clipboard>,
}

impl ClipboardWatch {
    /// Starts watching the system clipboard, where the item of the text `last_copy`, known from the
    /// last launch, is no new copy; `wake` is called from the thread after each event, and when the
    /// thread ends, so that the application handles it at once.
    ///
    /// # Panics
    ///
    /// If the system can't start a thread.
    #[must_use]
    pub fn start(last_copy: Option<&str>, wake: impl Fn() + Send + 'static) -> Self {
        let keeps_written_text = arboard::Clipboard::new()
            .inspect_err(|error| log::warn!("The clipboard couldn't be opened: {error}"))
            .ok();
        Self {
            _keeps_written_text: keeps_written_text,
            ..Self::spawn(SystemClipboard::default, last_copy, Pace::new(), wake)
        }
    }

    /// Watches the clipboard that `open` gives, on the thread, where it is opened, at `pace`;
    /// the text `last_copy` in it is no new copy.
    fn spawn<S: ClipboardSource>(
        open: impl FnOnce() -> S + Send + 'static,
        last_copy: Option<&str>,
        pace: Pace,
        wake: impl Fn() + Send + 'static,
    ) -> Self {
        let copy_expected = CopyExpected::default();
        let expected = Arc::clone(&copy_expected);
        let last_copy = last_copy.map(str::to_owned);
        // Waited for, so that the handle of the thread closes before the one that keeps the
        // written texts: under X11 the last handle hands a text the player copied from the
        // window over to the clipboard manager, which a thread cut by the end of the program
        // wouldn't. The closing waits at most for a reading under way: up to 4 s under X11 when
        // another application holds the clipboard and doesn't answer (`LONG_TIMEOUT_DUR` of
        // arboard 3.7.0), the window still shown; nothing of ours is to hand over then.
        let worker = Worker::spawn("clipboard", OnDrop::Join, wake, move |outbox, wake| {
            let watcher = ClipboardWatcher::new(open(), last_copy.as_deref(), expected);
            watch(watcher, pace, outbox, wake);
        });
        log::info!("Clipboard watching started");
        Self {
            worker,
            copy_expected,
            _keeps_written_text: None,
        }
    }

    /// What prepares the clipboard before each copy of the hotkey.
    #[must_use]
    pub fn copy_marker(&self) -> CopyMarker {
        CopyMarker {
            clipboard: None,
            copy_expected: Arc::clone(&self.copy_expected),
            reading: CopyReading(self.worker.orders()),
        }
    }

    /// Gives each event received since the last call to `handle`, without waiting. If the
    /// thread is found gone without being asked to stop (a panic), the clipboard counts as
    /// unreadable.
    pub fn receive(&mut self, mut handle: impl FnMut(ClipboardEvent)) {
        if self.worker.receive(&mut handle) {
            handle(ClipboardEvent::Unreadable);
        }
    }
}

/// Prepares the clipboard just before the hotkey copies an item, as Exiled Exchange 2 does
/// (`readItemText` in `main/src/shortcuts/HostClipboard.ts`): every copy of the hotkey then
/// reaches the application, even of the item already shown, and the hotkey on an empty cell
/// shows nothing.
#[cfg_attr(
    not(any(target_os = "linux", target_os = "windows")),
    expect(dead_code, reason = "no hotkey prepares the clipboard on this system")
)]
pub struct CopyMarker {
    /// Opened at the first copy, and again until it opens.
    clipboard: Option<arboard::Clipboard>,
    copy_expected: CopyExpected,
    reading: CopyReading,
}

/// Has the clipboard read at once, then more often for a moment ([`Pace`]): asked by the hotkey
/// once the keys of its copy are sent, so that its item shows as soon as the game copied it.
#[cfg_attr(
    not(any(target_os = "linux", target_os = "windows")),
    expect(dead_code, reason = "no hotkey copies on this system")
)]
#[derive(Clone)]
pub struct CopyReading(Orders<CopyComing>);

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl CopyReading {
    /// The keys of a copy of the hotkey are sent: the clipboard is read from now on for its
    /// item.
    pub fn hasten(&self) {
        self.0.give(CopyComing { at: Instant::now() });
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl CopyMarker {
    /// What hastens the reading of the clipboard once the keys of the copy are sent.
    #[must_use]
    pub fn reading(&self) -> CopyReading {
        self.reading.clone()
    }

    /// Replaces an item in the clipboard with [`COPY_MARKER`] (any other text, that the player
    /// may need, is kept), then tells the watcher that a copy comes; when, which the watcher
    /// gives back with the item. None when the clipboard couldn't be prepared, or only after
    /// [`COPY_WAIT`] (arboard waits for an owner that doesn't answer): an item left in it would
    /// then be taken for the copy of an empty cell.
    pub fn before_copy(&mut self) -> Option<Instant> {
        let started = Instant::now();
        let marked = self.mark();
        let copy = copy_prepared(marked, started, Instant::now());
        // Replaces the copy a previous hotkey expected, even with none: its item would
        // otherwise be taken for the copy of this one.
        *self
            .copy_expected
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = copy;
        copy
    }

    /// Writes the marker into the clipboard if it holds an item ([`needs_marker`]), opening it
    /// first if it isn't open yet.
    fn mark(&mut self) -> Result<(), arboard::Error> {
        let clipboard = match &mut self.clipboard {
            Some(clipboard) => clipboard,
            None => self.clipboard.insert(arboard::Clipboard::new()?),
        };
        if needs_marker(clipboard.get_text())? {
            set_marker(clipboard)?;
        }
        Ok(())
    }
}

/// When the clipboard counts as prepared for the copy of the hotkey: `now`, once `marked` from
/// `started` on within [`COPY_WAIT`]; none, written to the log, when it failed or took longer
/// (arboard waits for an owner that doesn't answer), since an item left in it would then be
/// taken for the copy of an empty cell.
#[cfg_attr(
    all(not(any(target_os = "linux", target_os = "windows")), not(test)),
    expect(dead_code, reason = "no hotkey prepares the clipboard on this system")
)]
fn copy_prepared(
    marked: Result<(), arboard::Error>,
    started: Instant,
    now: Instant,
) -> Option<Instant> {
    let took = now.saturating_duration_since(started);
    if let Err(error) = marked {
        log::warn!("The clipboard can't be prepared for the copy: {error}");
        None
    } else if took > COPY_WAIT {
        log::warn!(
            "The clipboard took {took:?} to be prepared for the copy: its item only shows in the main window"
        );
        None
    } else {
        Some(now)
    }
}

/// Whether the clipboard, which holds `text`, needs the marker: when it holds an item.
#[cfg_attr(
    all(not(any(target_os = "linux", target_os = "windows")), not(test)),
    expect(dead_code, reason = "no hotkey prepares the clipboard on this system")
)]
fn needs_marker(text: Result<String, arboard::Error>) -> Result<bool, arboard::Error> {
    match text {
        Ok(text) => Ok(CopiedItem::from_text(&text).is_some()),
        Err(arboard::Error::ContentNotAvailable | arboard::Error::ConversionFailure) => Ok(false),
        Err(error) => Err(error),
    }
}

/// Writes `text` to the clipboard of the system, for the player to paste it elsewhere; whether
/// the system took it (the reason of a failure goes to the log, never the text). Rather than
/// `egui::Context::copy_text`, which keeps its result to itself.
///
/// Opened for each copy: under X11 every handle of the application shares one connection and
/// one thread that answers the other applications, kept alive by [`ClipboardWatch`], so that
/// this one closing doesn't end the ownership of the text. Were it the last (the handle of
/// the watch couldn't open), closing it would wait up to 100 ms for the clipboard manager, and
/// without one the text would be lost, though this returned true. Under X11 a success only
/// means that the request was sent. On Windows, arboard tries for about 25 ms when another
/// application holds the clipboard.
#[must_use = "the pill tells the player whether the text was copied"]
pub fn write_text(text: &str) -> bool {
    let written = arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(text));
    if let Err(error) = &written {
        log::warn!("The clipboard couldn't be written: {error}");
    }
    written.is_ok()
}

/// Writes the marker, out of the history of the clipboard manager (Klipper).
#[cfg(target_os = "linux")]
fn set_marker(clipboard: &mut arboard::Clipboard) -> Result<(), arboard::Error> {
    use arboard::SetExtLinux as _;
    clipboard.set().exclude_from_history().text(COPY_MARKER)
}

/// Writes the marker, out of the history of the clipboard (Windows+V), of its copy to the other
/// devices of the player and of the clipboard managers that honour the format of Windows for it
/// (`ExcludeClipboardContentFromMonitorProcessing`): `exclude_from_monitoring`, which arboard
/// advises against combining with the other two, covers them all.
#[cfg(target_os = "windows")]
fn set_marker(clipboard: &mut arboard::Clipboard) -> Result<(), arboard::Error> {
    use arboard::SetExtWindows as _;
    clipboard.set().exclude_from_monitoring().text(COPY_MARKER)
}

/// Ends the readings hastened for a copy of the hotkey once `event`, told at `now`, is an item
/// read, whoever copied it. For the item of the hotkey, the log tells how long it took after its
/// keys: the wait of what opens when the hotkey copied nothing is chosen from these times.
fn end_hastened_readings(pace: &mut Pace, event: &ClipboardEvent, now: Instant) {
    let ClipboardEvent::Copied { hotkey, .. } = event else {
        return;
    };
    let keys_sent = pace.item_read();
    let Some(prepared) = *hotkey else {
        return;
    };
    match time_after_keys(prepared, keys_sent, now) {
        Some(took) => log::info!(
            "The item of the price-check hotkey came {} ms after its keys",
            took.as_millis()
        ),
        None => {
            log::info!("The item of the price-check hotkey came before its keys were told sent");
        }
    }
}

/// How long after its keys the item of the hotkey was read at `now`: the clipboard was
/// `prepared` then for its copy, and the readings are hastened since `keys_sent`. None when
/// they aren't for this copy, but for none or for an earlier one: a reading found the item
/// before the hotkey told its keys sent.
fn time_after_keys(
    prepared: Instant,
    keys_sent: Option<Instant>,
    now: Instant,
) -> Option<Duration> {
    let sent = keys_sent.filter(|&sent| sent >= prepared)?;
    Some(now.saturating_duration_since(sent))
}

/// Reads the clipboard at `pace` until the application stops the thread or stops listening, and
/// at once when the hotkey tells that the keys of a copy are sent.
fn watch<S: ClipboardSource>(
    mut watcher: ClipboardWatcher<S>,
    mut pace: Pace,
    outbox: &Outbox<ClipboardEvent, CopyComing>,
    wake: &dyn Fn(),
) {
    loop {
        let mut sent = false;
        let mut listened = true;
        watcher.poll(|event| {
            end_hastened_readings(&mut pace, &event, Instant::now());
            listened &= outbox.send(event);
            sent = true;
        });
        if !listened {
            return;
        }
        if sent {
            wake();
        }
        match outbox.wait_for_order(pace.next_reading_in(Instant::now())) {
            Waited::Elapsed => {}
            // From the instant of its keys, not from this one: the order may have waited for a
            // reading under way.
            Waited::Order(CopyComing { at }) => pace.hasten(at),
            Waited::Stop => return,
        }
    }
}

#[cfg(test)]
mod tests;
