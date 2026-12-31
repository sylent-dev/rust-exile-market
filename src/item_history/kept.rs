//! The item history kept in a file from one launch to the next (`item-history.json`): the text of
//! each item, the time and the price of its copy, and its filters as the player set them. Not its
//! offers, out of date by then, but for the age of the search that gave its estimate.

use std::path::PathBuf;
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
        if history.len() < count {
            log::warn!(
                "Item history: {} of the {count} items kept couldn't be read again",
                count - history.len()
            );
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
        }
    }

    /// The history the last launch kept; an empty one without a file, or for one that can't be
    /// read.
    #[must_use]
    pub fn load(&mut self) -> KeptHistory {
        let Some(directory) = &self.directory else {
            return KeptHistory::default();
        };
        let path = directory.join(KEPT_FILE);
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

    /// Keeps `history` for the next launch, when it changed. A failure is logged, and the file
    /// written again at the next change: the history still shows in this session.
    pub fn save(&mut self, mut history: KeptHistory) {
        let Some(directory) = &self.directory else {
            return;
        };
        // Cleared before the launch, and nothing copied since: the clipboard may still hold it.
        if history.last_copy.is_none() {
            history.last_copy.clone_from(&self.written.last_copy);
        }
        if history == self.written {
            return;
        }
        if let Err(error) = files::write_versioned_json(directory, KEPT_FILE, VERSION, &history) {
            log::warn!(
                "The item history couldn't be saved in {}: {error}",
                logging::without_home(directory).display()
            );
        }
        self.written = history;
    }
}

#[cfg(test)]
mod tests;
