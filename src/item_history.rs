//! The last items copied, remembered with the filters the player set and their last offers, so
//! that an item copied again comes back as the player left it. They are kept while the
//! application runs, not from one launch to the next.

use std::collections::VecDeque;

use crate::filters::{Filters, Window};
use crate::item::CopiedItem;
use crate::offers_state::OffersState;

/// The items remembered, the item shown among them: one item more makes the oldest one forgotten.
pub const REMEMBERED: usize = 50;

/// An item copied, known by its exact copied text, as the player left it.
#[derive(Debug)]
pub struct HistoryItem {
    copied: CopiedItem,
    /// The filters of its search as the player set them.
    pub filters: Filters,
    /// Its last offers, which an answer awaited when it was left still comes to.
    pub offers: OffersState,
    /// The number of lines of each of its modifiers when it was left: the filters of its lines
    /// are kept by their places, which hold while the item read again keeps this shape. Empty
    /// until it is left.
    shape: Vec<usize>,
}

impl HistoryItem {
    /// The item `copied` for the first time: its filters by default, no offers.
    fn new(copied: CopiedItem) -> Self {
        Self {
            copied,
            filters: Filters::default(),
            offers: OffersState::default(),
            shape: Vec::new(),
        }
    }

    /// The item as it was copied.
    #[must_use]
    pub fn copied(&self) -> &CopiedItem {
        &self.copied
    }

    /// The item is left for another one, its modifiers of `shape`.
    fn leave(&mut self, shape: Vec<usize>) {
        // A number being typed is settled, as leaving its field does.
        self.filters.settle_edited(Window::Main);
        self.filters.settle_edited(Window::OverTheGame);
        self.shape = shape;
    }

    /// The item comes back.
    fn come_back(&mut self) {
        self.offers = std::mem::take(&mut self.offers).back();
    }
}

/// The items copied, the last one, the item shown, first.
#[derive(Debug, Default)]
pub struct ItemHistory {
    items: VecDeque<HistoryItem>,
}

impl ItemHistory {
    /// The item shown, the last one copied; none before the first one.
    #[must_use]
    pub fn shown(&self) -> Option<&HistoryItem> {
        self.items.front()
    }

    /// The item shown, to change its filters or its offers.
    pub fn shown_mut(&mut self) -> Option<&mut HistoryItem> {
        self.items.front_mut()
    }

    /// Shows `item`, copied, at the first place, as the player left it when it is remembered: the
    /// item shown, whose modifiers have `shape`, is left as it is. The item shown copied again
    /// stays.
    ///
    /// Returns the shape of the modifiers of `item` when it was left, when it comes back: read
    /// again with another shape, the filters of its lines no longer fall on the same lines.
    /// `None` for an item not remembered, and for the item shown copied again.
    pub fn show(&mut self, item: &CopiedItem, shape: Vec<usize>) -> Option<Vec<usize>> {
        if let Some(shown) = self.items.front_mut() {
            if shown.copied == *item {
                return None;
            }
            shown.leave(shape);
        }
        let place = self.items.iter().position(|left| left.copied == *item);
        if let Some(mut back) = place.and_then(|place| self.items.remove(place)) {
            back.come_back();
            let shape = std::mem::take(&mut back.shape);
            self.items.push_front(back);
            return Some(shape);
        }
        self.items.push_front(HistoryItem::new(item.clone()));
        self.items.truncate(REMEMBERED);
        None
    }

    /// The offers of every item, one of which at most awaits an answer.
    pub fn offers_mut(&mut self) -> impl Iterator<Item = &mut OffersState> {
        self.items.iter_mut().map(|item| &mut item.offers)
    }
}

#[cfg(test)]
mod tests;
