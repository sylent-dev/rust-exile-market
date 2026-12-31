//! The item history kept in a file from one launch to the next (`item-history.json`): the text of
//! each item, the time and the price of its copy, and its filters as the player set them. Not its
//! offers, out of date by then, but for the age of the search that gave its estimate.
//!
//! An item that a new version can't read without a crash would crash every launch. The file has
//! another name from the moment a launch reads it until the first save of that launch, a few seconds
//! later: a launch that finds it under that name knows that the last one failed, and starts without
//! it. The application saves by itself ([`HistoryFile::save_when_due`]): eframe waits for a frame
//! drawn, and a launch minimized all along would pass for a failed one.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};

use super::{CopyPrice, HistoryItem, ItemHistory, REMEMBERED};
use crate::files;
use crate::filters::Filters;
use crate::item::CopiedItem;
use crate::logging;
use crate::offers_state::OffersState;
use crate::price::item_price::ItemPrice;
use crate::session::Session;

/// Changed with the shape of [`KeptHistory`], the names of what the filters and the prices hold
/// included; and when the parser orders the modifiers or their lines otherwise, the filters of the
/// lines being kept by their places. A file of another version is dropped whole, never converted
/// (owner, 2026-12-29).
const VERSION: u32 = 1;
/// The file of the history in the state folder.
const KEPT_FILE: &str = "item-history.json";
/// The same file while a launch reads it ([`HistoryFile::load`]).
const LOADING_FILE: &str = "item-history.loading.json";
/// The same file once a launch that read it failed, or when it can't be read, for a bug report.
const INVALID_FILE: &str = "item-history.invalid.json";
/// The longest file read: 50 items of the longest text read (16 KB) weigh under 2 MB.
const MAX_BYTES: u64 = 8 * 1024 * 1024;
/// The time from the first frame to the first save, which tells the next launch that this one didn't
/// fail with the history: past the names and the prices of the cache, which the items are read again
/// with, 58 ms after the start at most in the two last logs of the owner (v0.6.2, 2026-12-31). A slow
/// machine has a wide margin.
const FIRST_SAVE_AFTER: Duration = Duration::from_secs(5);
/// The time between two saves.
const SAVE_INTERVAL: Duration = Duration::from_secs(30);

/// The history as the file keeps it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct KeptHistory {
    /// The text of the last item copied, cleared since or not: still in the clipboard at the next
    /// launch, it is no new copy. None before the first one.
    last_copy: Option<String>,
    /// The items, the last one copied first; none once they are cleared, though an Undo may still
    /// bring them back.
    items: Vec<KeptItem>,
}

impl KeptHistory {
    /// The text of the last item copied before the launch.
    #[must_use]
    pub fn last_copy(&self) -> Option<&str> {
        self.last_copy.as_deref()
    }
}

/// An item of the history as the file keeps it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct KeptItem {
    /// Its exact copied text.
    text: String,
    copied_at: SystemTime,
    /// The price of its copy as last known, settled or not: the next prices may come days later.
    price: Option<ItemPrice>,
    /// When the search that gave its estimate was sent; none for another price.
    searched: Option<SystemTime>,
    filters: Filters,
    /// The number of lines of each of its modifiers, which the filters of its lines are kept by.
    shape: Vec<usize>,
}

impl KeptItem {
    /// What the file keeps of `item`.
    fn of(item: &HistoryItem) -> Self {
        Self {
            text: item.copied.text().to_owned(),
            copied_at: item.copied_at,
            price: item.price().cloned(),
            searched: item.estimate_searched(),
            filters: item.filters.not_edited(),
            shape: item.read.shape(),
        }
    }

    /// The item as the player left it, read again by `session` at `now`; none when it can't be read
    /// any more. Its lines cut otherwise than when it was left are forgotten
    /// ([`HistoryItem::forget_lines`]), and so is a price that isn't one, of a file changed by hand
    /// or damaged. A copy or a search dated later than `now`, the clock set back since, is of `now`.
    fn restore(self, session: &Session, now: SystemTime) -> Option<HistoryItem> {
        let copied = CopiedItem::from_text(&self.text)?;
        let read = session.read(&copied).ok()?;
        let price = self.price.filter(ItemPrice::is_sound);
        let is_estimate = price.as_ref().is_some_and(ItemPrice::comes_from_offers);
        let searched = self.searched.filter(|_| is_estimate);
        let mut item = HistoryItem {
            copied,
            read,
            copied_at: self.copied_at.min(now),
            price: price.map_or(CopyPrice::Unknown, CopyPrice::Kept),
            filters: self.filters,
            offers: OffersState::without_offers(searched.map(|searched| searched.min(now))),
        };
        if item.read.shape() != self.shape {
            item.forget_lines();
        }
        Some(item)
    }
}

impl ItemHistory {
    /// What the file keeps of the history.
    #[must_use]
    pub fn to_keep(&self) -> KeptHistory {
        let last = self.items.front();
        KeptHistory {
            last_copy: last.map(|item| item.copied.text().to_owned()),
            items: self
                .items
                .iter()
                .take(self.len())
                .map(KeptItem::of)
                .collect(),
        }
    }

    /// The history `kept`, its items read again by `session` at `now`, all folded. Those that can't
    /// be read any more are left out.
    #[must_use]
    pub fn restore(kept: KeptHistory, session: &Session, now: SystemTime) -> Self {
        let count = kept.items.len();
        let restored = kept
            .items
            .into_iter()
            .filter_map(|item| item.restore(session, now));
        let history = Self {
            items: restored.take(REMEMBERED).collect(),
            ..Self::default()
        };
        if count > 0 {
            // Fewer when some can't be read any more.
            log::info!("Item history: {} of {count} items kept", history.len());
        }
        history
    }
}

/// What the file under its own name, [`KEPT_FILE`], holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileState {
    /// The last history read or written; no file for an empty one.
    UpToDate,
    /// Nothing until the first save: a launch read it, and it is [`LOADING_FILE`].
    Loading,
    /// Something else than the last history: the next save writes it, changed or not.
    OutOfDate,
    /// The same, once a write failed, as the log said: it isn't told again at each save.
    Failing,
}

/// The file of the item history.
#[derive(Debug)]
pub struct HistoryFile {
    /// `None` without a state folder: each launch then starts without a history.
    directory: Option<PathBuf>,
    /// The last history read or written, so that the file is written only when it changed.
    last: KeptHistory,
    state: FileState,
    /// When the next save is due; none before the first frame.
    next_save: Option<Instant>,
}

impl HistoryFile {
    /// The file in the state folder of the user.
    #[must_use]
    pub fn in_state_directory() -> Self {
        let directory = files::state_directory();
        if directory.is_none() {
            log::warn!("No state folder: the item history won't be kept");
        }
        Self::in_directory(directory)
    }

    /// The file in `directory`.
    fn in_directory(directory: Option<PathBuf>) -> Self {
        Self {
            directory,
            last: KeptHistory::default(),
            state: FileState::UpToDate,
            next_save: None,
        }
    }

    /// The history the last launch kept; an empty one without a file, or for one that can't be read,
    /// set aside; its last copy alone when the last launch failed with it. Its file has another name
    /// until the first save.
    #[must_use]
    pub fn load(&mut self) -> KeptHistory {
        if let Some(directory) = &self.directory {
            (self.last, self.state) = load_from(directory);
        }
        self.last.clone()
    }

    /// Saves `history` when a save is due at `now`: a first time [`FIRST_SAVE_AFTER`] after the first
    /// call, then every [`SAVE_INTERVAL`]. The time left before the next one.
    pub fn save_when_due(
        &mut self,
        now: Instant,
        history: impl FnOnce() -> KeptHistory,
    ) -> Duration {
        let mut due = *self.next_save.get_or_insert(now + FIRST_SAVE_AFTER);
        if now >= due {
            self.save(history());
            due = now + SAVE_INTERVAL;
            self.next_save = Some(due);
        }
        due.duration_since(now)
    }

    /// Keeps `history` for the next launch, when it changed; the first time since the launch, which
    /// didn't fail with it, the file takes its name back. After a failure, which is logged, the next
    /// save writes it, changed or not.
    pub fn save(&mut self, mut history: KeptHistory) {
        let Some(directory) = &self.directory else {
            return;
        };
        let kept = directory.join(KEPT_FILE);
        if self.state == FileState::Loading {
            self.state = match fs::rename(directory.join(LOADING_FILE), &kept) {
                Ok(()) => FileState::UpToDate,
                Err(error) => {
                    log::warn!("The item history couldn't take its name back: {error}");
                    FileState::OutOfDate
                }
            };
        }
        // Cleared before the launch, and nothing copied since: the clipboard may still hold it.
        if history.last_copy.is_none() {
            history.last_copy.clone_from(&self.last.last_copy);
        }
        if self.state == FileState::UpToDate && history == self.last {
            return;
        }
        self.state = match files::write_versioned_json(directory, KEPT_FILE, VERSION, &history) {
            Ok(()) => FileState::UpToDate,
            Err(error) => {
                if self.state != FileState::Failing {
                    log::warn!(
                        "{} couldn't be saved: {error}",
                        logging::without_home(&kept).display()
                    );
                }
                FileState::Failing
            }
        };
        self.last = history;
    }
}

/// The history of the file of `directory` for a launch, and what the file holds from then on.
fn load_from(directory: &Path) -> (KeptHistory, FileState) {
    let (kept, loading) = (directory.join(KEPT_FILE), directory.join(LOADING_FILE));
    let (path, state) = match fs::rename(&kept, &loading) {
        Ok(()) => (loading, FileState::Loading),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return after_a_failed_launch(directory);
        }
        // Read where it is, without that guard.
        Err(error) => {
            log::warn!("The item history couldn't be renamed: {error}");
            (kept, FileState::UpToDate)
        }
    };
    match read(&path) {
        Ok(history) => (history, state),
        Err(error) => {
            log::warn!(
                "{} can't be read, the item history starts again: {error}",
                logging::without_home(&path).display()
            );
            // The next copy would write over the items it may still hold.
            if let Err(error) = set_aside(&path, directory) {
                log::warn!("It couldn't be set aside as {INVALID_FILE}: {error}");
            }
            (KeptHistory::default(), FileState::UpToDate)
        }
    }
}

/// The history of a launch that finds none under its name in `directory`: when the last launch read
/// it and never saved it again, it is set aside. Its last copy alone is kept, so that the clipboard,
/// which may still hold it, doesn't have the item that failed read again.
fn after_a_failed_launch(directory: &Path) -> (KeptHistory, FileState) {
    let nothing = (KeptHistory::default(), FileState::UpToDate);
    if set_aside(&directory.join(LOADING_FILE), directory).is_err() {
        return nothing;
    }
    log::warn!(
        "The last launch ended just after it read the item history: this one starts without it, \
         set aside as {INVALID_FILE}"
    );
    let Ok(failed) = read(&directory.join(INVALID_FILE)) else {
        return nothing;
    };
    let last_copy_alone = KeptHistory {
        last_copy: failed.last_copy,
        items: Vec::new(),
    };
    (last_copy_alone, FileState::OutOfDate)
}

/// The history of the file at `path`; an empty one without a file, or for one of another version.
fn read(path: &Path) -> io::Result<KeptHistory> {
    let history = files::read_versioned_json(path, VERSION, MAX_BYTES)?;
    Ok(history.unwrap_or_default())
}

/// Gives the file at `path` the name [`INVALID_FILE`], in `directory`.
fn set_aside(path: &Path, directory: &Path) -> io::Result<()> {
    fs::rename(path, directory.join(INVALID_FILE))
}

#[cfg(test)]
mod tests;
