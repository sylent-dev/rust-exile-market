//! The item history kept in a file from one launch to the next (`item-history.json`): the text of
//! each item, the time and the price of its copy, and its filters as the player set them. Not its
//! offers, out of date by then, but for the age of the search that gave its estimate.
//!
//! An item that a new version can't read without a crash would crash every launch. The file has
//! another name from the moment a launch reads it until the first save of that launch, a few seconds
//! later: a launch that finds it under that name knows that the last one failed, and starts without
//! it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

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
/// included: a file of another version is dropped whole, never converted (owner, 2026-12-29).
const VERSION: u32 = 1;
/// The file of the history in the state folder.
const KEPT_FILE: &str = "item-history.json";
/// The same file while a launch reads it ([`HistoryFile::load`]).
const LOADING_FILE: &str = "item-history.loading.json";
/// The same file once a launch that read it failed, for a bug report.
const INVALID_FILE: &str = "item-history.invalid.json";
/// The longest file read: 50 items of the longest text read (16 KB) weigh under 2 MB.
const MAX_BYTES: u64 = 8 * 1024 * 1024;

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
        let price = item.price().cloned();
        let searched = match price {
            Some(ItemPrice::Estimated(_)) => item.offers.searched(),
            Some(ItemPrice::Currency { .. } | ItemPrice::Unique(_)) | None => None,
        };
        Self {
            text: item.copied.text().to_owned(),
            copied_at: item.copied_at,
            price,
            searched,
            filters: item.filters.not_edited(),
            shape: item.read.shape(),
        }
    }

    /// The item as the player left it, read again by `session`; none when it can't be read any
    /// more. Its lines cut otherwise than when it was left, their filters are forgotten, and its
    /// estimate, never shown without them; and so is a price that isn't one, of a file changed by
    /// hand or damaged.
    fn restore(self, session: &Session) -> Option<HistoryItem> {
        let copied = CopiedItem::from_text(&self.text)?;
        let read = session.read(&copied).ok()?;
        let mut filters = self.filters;
        // Written while the player was typing in one.
        filters.settle_all();
        let mut price = self.price.filter(ItemPrice::is_sound);
        if read.shape() != self.shape {
            filters.forget_stats();
            price = price.filter(|price| !matches!(price, ItemPrice::Estimated(_)));
        }
        let offers = match (&price, self.searched) {
            (Some(ItemPrice::Estimated(_)), Some(searched)) => OffersState::Forgotten(searched),
            _ => OffersState::Idle,
        };
        Some(HistoryItem {
            copied,
            read,
            copied_at: self.copied_at,
            price: price.map_or(CopyPrice::Unknown, CopyPrice::Kept),
            filters,
            offers,
        })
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

    /// The history `kept`, its items read again by `session`, all folded. Those that can't be read
    /// any more are left out.
    #[must_use]
    pub fn restore(kept: KeptHistory, session: &Session) -> Self {
        let count = kept.items.len();
        let restored = kept
            .items
            .into_iter()
            .filter_map(|item| item.restore(session));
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

/// The file of the item history.
#[derive(Debug)]
pub struct HistoryFile {
    /// `None` without a state folder: each launch then starts without a history.
    directory: Option<PathBuf>,
    /// What the file holds, so that it is written only when the history changed.
    written: KeptHistory,
    /// No save yet since the launch read the history: its file is [`LOADING_FILE`].
    is_loading: bool,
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
            written: KeptHistory::default(),
            is_loading: false,
        }
    }

    /// The history the last launch kept; an empty one without a file, for one that can't be read,
    /// or when the last launch failed with it. Its file has another name until [`Self::save`].
    #[must_use]
    pub fn load(&mut self) -> KeptHistory {
        let Some(directory) = &self.directory else {
            return KeptHistory::default();
        };
        let (kept, loading) = (directory.join(KEPT_FILE), directory.join(LOADING_FILE));
        let path = match fs::rename(&kept, &loading) {
            Ok(()) => {
                self.is_loading = true;
                loading
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                set_failed_aside(directory);
                return KeptHistory::default();
            }
            // Read where it is, without that guard.
            Err(error) => {
                log::warn!("The item history couldn't be renamed: {error}");
                kept
            }
        };
        self.written = match files::read_versioned_json(&path, VERSION, MAX_BYTES) {
            Ok(kept) => kept.unwrap_or_default(),
            Err(error) => {
                log::warn!(
                    "{} can't be read, the item history starts again: {error}",
                    logging::without_home(&path).display()
                );
                KeptHistory::default()
            }
        };
        self.written.clone()
    }

    /// No save yet since the launch read the history: it may still fail with it.
    #[must_use]
    pub fn is_loading(&self) -> bool {
        self.is_loading
    }

    /// Keeps `history` for the next launch, when it changed; the first time since the launch, which
    /// didn't fail with it, the file takes its name back. A failure is logged, and the file written
    /// again at the next change: the history still shows in this session.
    pub fn save(&mut self, mut history: KeptHistory) {
        let Some(directory) = &self.directory else {
            return;
        };
        let kept = directory.join(KEPT_FILE);
        if std::mem::take(&mut self.is_loading)
            && let Err(error) = fs::rename(directory.join(LOADING_FILE), &kept)
        {
            log::warn!("The item history couldn't take its name back: {error}");
        }
        // Cleared before the launch, and nothing copied since: the clipboard may still hold it.
        if history.last_copy.is_none() {
            history.last_copy.clone_from(&self.written.last_copy);
        }
        if history == self.written {
            return;
        }
        if let Err(error) = files::write_versioned_json(directory, KEPT_FILE, VERSION, &history) {
            log::warn!(
                "{} couldn't be saved: {error}",
                logging::without_home(&kept).display()
            );
        }
        self.written = history;
    }
}

/// Sets aside the file of `directory` that the last launch read without saving it again, if any.
fn set_failed_aside(directory: &Path) {
    if fs::rename(directory.join(LOADING_FILE), directory.join(INVALID_FILE)).is_ok() {
        log::warn!(
            "The last launch ended just after it read the item history: this one starts without \
             it, set aside as {INVALID_FILE}"
        );
    }
}

#[cfg(test)]
mod tests;
