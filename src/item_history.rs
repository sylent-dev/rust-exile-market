//! The last items copied, remembered with the price of their copy, the filters the player set and
//! their last offers, so that an item copied again comes back as the player left it; and, but for
//! the offers, kept from one launch to the next ([`kept`]).

use std::collections::VecDeque;
use std::time::SystemTime;

use crate::filters::{Filters, Window};
use crate::item::{CopiedItem, Item, ParseError};
use crate::offers_state::OffersState;
use crate::price::item_price::ItemPrice;
use crate::session::{ReadItem, Session};

pub mod kept;

/// The items remembered, those shown among them: one item more makes the oldest one forgotten.
pub const REMEMBERED: usize = 50;

/// What an item was worth at its copy.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum CopyPrice {
    /// Not known yet: the first price known will be the one.
    #[default]
    Unknown,
    /// Read from prices still downloading, or already due for new ones at the copy (the first
    /// ones of a launch, or offline): the next ones give the price.
    Provisional(ItemPrice),
    /// Kept until the item is copied again, or searched again for an estimate.
    Kept(ItemPrice),
}

impl CopyPrice {
    /// The price, settled or not.
    fn known(&self) -> Option<&ItemPrice> {
        match self {
            Self::Unknown => None,
            Self::Provisional(price) | Self::Kept(price) => Some(price),
        }
    }
}

/// An item copied, known by its exact copied text, as the player left it.
#[derive(Debug)]
pub struct HistoryItem {
    copied: CopiedItem,
    /// The item read from its copy, with what the services gave since.
    read: ReadItem,
    /// When it was copied last.
    copied_at: SystemTime,
    price: CopyPrice,
    /// The filters of its search as the player set them.
    pub filters: Filters,
    /// Its last offers, which an answer awaited when it was left still comes to.
    pub offers: OffersState,
}

/// What the blocks of an item are drawn from, its filters to change.
pub struct ItemParts<'a> {
    pub read: &'a ReadItem,
    pub price: Option<&'a ItemPrice>,
    pub offers: &'a OffersState,
    pub filters: &'a mut Filters,
}

impl HistoryItem {
    /// The item `copied` for the first time, at `now`, and `read`: its filters by default, no
    /// offers.
    fn new(copied: CopiedItem, read: ReadItem, now: SystemTime) -> Self {
        Self {
            copied,
            read,
            copied_at: now,
            price: CopyPrice::default(),
            filters: Filters::default(),
            offers: OffersState::default(),
        }
    }

    /// The item as it was copied.
    #[must_use]
    pub fn copied(&self) -> &CopiedItem {
        &self.copied
    }

    /// The item read from its copy, with what its lines search.
    #[must_use]
    pub fn read(&self) -> &ReadItem {
        &self.read
    }

    /// The item read from its copy.
    #[must_use]
    pub fn item(&self) -> &Item {
        self.read.item()
    }

    /// Reads its lines again with what `session` knows now ([`Self::forget_lines`]).
    pub fn read_again(&mut self, session: &Session) {
        if session.read_again(&mut self.read) {
            self.forget_lines();
        }
    }

    /// Its lines are cut otherwise: the filters the player set on them, which would fall on others,
    /// are forgotten, and its estimate with them, which the offers still shown, if any, give again.
    fn forget_lines(&mut self) {
        self.filters.forget_stats();
        self.forget_estimate();
        self.forget_search_time();
    }

    /// When it was copied last.
    #[must_use]
    pub fn copied_at(&self) -> SystemTime {
        self.copied_at
    }

    /// Its price at its copy; none while it isn't known.
    #[must_use]
    pub fn price(&self) -> Option<&ItemPrice> {
        self.price.known()
    }

    /// What its blocks are drawn from.
    pub fn parts(&mut self) -> ItemParts<'_> {
        ItemParts {
            read: &self.read,
            price: self.price.known(),
            offers: &self.offers,
            filters: &mut self.filters,
        }
    }

    /// Its price isn't settled: the prices that come may give it.
    #[must_use]
    pub fn awaits_its_price(&self) -> bool {
        match self.price {
            CopyPrice::Unknown | CopyPrice::Provisional(_) => true,
            CopyPrice::Kept(_) => false,
        }
    }

    /// Its price at its copy is `price`.
    pub fn set_price(&mut self, price: CopyPrice) {
        self.price = price;
    }

    /// Forgets its estimate, which its search under way will give again; another price stays.
    pub fn forget_estimate(&mut self) {
        if self.price().is_some_and(ItemPrice::comes_from_offers) {
            self.price = CopyPrice::Unknown;
        }
    }

    /// When the search that gave its estimate was sent; none for another price.
    fn estimate_searched(&self) -> Option<SystemTime> {
        let estimate = self.price().filter(|price| price.comes_from_offers());
        estimate.and_then(|_| self.offers.searched())
    }

    /// Forgets the time of a search whose offers aren't kept, its estimate gone: they can't give it
    /// again.
    fn forget_search_time(&mut self) {
        self.offers = match std::mem::take(&mut self.offers) {
            OffersState::Forgotten(_) => OffersState::Idle,
            offers @ (OffersState::Idle
            | OffersState::Searching(_)
            | OffersState::Found(_)
            | OffersState::Failed(_)
            | OffersState::Limited(_)) => offers,
        };
    }

    /// The item is copied again, at `now`: its price is read again.
    fn copy_again(&mut self, now: SystemTime) {
        self.copied_at = now;
        self.price = CopyPrice::Unknown;
        self.forget_search_time();
    }

    /// Another league is shown, and the item isn't the one open in the main window (the window over
    /// the game may still show it): its price, if any, is settled, the prices that come being those
    /// of that league, and its offers are forgotten, but for the age of the search that gave an
    /// estimate.
    fn leave_league(&mut self) {
        self.price = match std::mem::take(&mut self.price) {
            CopyPrice::Unknown => CopyPrice::Unknown,
            CopyPrice::Provisional(price) | CopyPrice::Kept(price) => CopyPrice::Kept(price),
        };
        self.offers = OffersState::without_offers(self.estimate_searched());
    }

    /// Another league is shown with the item open in the main window: it is priced and searched
    /// again.
    fn start_again(&mut self) {
        self.price = CopyPrice::Unknown;
        self.offers = OffersState::Idle;
    }

    /// The item comes back.
    fn come_back(&mut self) {
        self.offers = std::mem::take(&mut self.offers).back();
    }
}

/// The items copied, the last one first. The window over the game shows the last one, and the main
/// window the one open in its list, which may be an older one.
#[derive(Debug, Default)]
pub struct ItemHistory {
    items: VecDeque<HistoryItem>,
    /// The place of the item open in the main window; none once all are folded.
    open: Option<usize>,
    /// The player cleared the list: its items aren't shown any more, and wait for an Undo until the
    /// next copy read, the answers and the prices still coming to them.
    is_cleared: bool,
    /// The last copy, when it can't be read, until the next one: neither kept nor counted among the
    /// items, so that a change of the game never fills them with it (owner, 2026-12-30).
    unreadable: Option<CopiedItem>,
    /// One that can't be read counts too.
    has_copied_since_launch: bool,
}

impl ItemHistory {
    /// The place of the item `window` shows: none before the first one, over the game while the
    /// last copy can't be read, nor in the main window while all are folded; nor once cleared.
    #[must_use]
    pub fn place_in(&self, window: Window) -> Option<usize> {
        match window {
            _ if self.is_cleared => None,
            Window::Main => self.open,
            Window::OverTheGame => {
                (self.unreadable.is_none() && !self.items.is_empty()).then_some(0)
            }
        }
    }

    /// The item `window` shows ([`Self::place_in`]).
    #[must_use]
    pub fn shown_in(&self, window: Window) -> Option<&HistoryItem> {
        self.items.get(self.place_in(window)?)
    }

    /// The item `window` shows, to change its filters or its offers.
    pub fn shown_in_mut(&mut self, window: Window) -> Option<&mut HistoryItem> {
        let place = self.place_in(window)?;
        self.items.get_mut(place)
    }

    /// Nothing was copied since the launch: its items, if any, are those the last one kept.
    #[must_use]
    pub fn awaits_first_copy(&self) -> bool {
        !self.has_copied_since_launch
    }

    /// The last copy, when it can't be read.
    #[must_use]
    pub fn unreadable(&self) -> Option<&CopiedItem> {
        self.unreadable.as_ref()
    }

    /// The last copy, one that can't be read too.
    #[must_use]
    pub fn last_copy(&self) -> Option<&CopiedItem> {
        let last_read = || self.item_at(0).map(HistoryItem::copied);
        self.unreadable().or_else(last_read)
    }

    /// Shows `item`, copied at `now`, in both windows, at the first place, as the player left it
    /// when it is remembered, but for its price, read again; otherwise read by `session`. The items
    /// shown until then are left as they are; copied again, the last one stays; those cleared are
    /// forgotten. Why `item` can't be read, when it can't ([`Self::unreadable`]): all the others are
    /// then folded, or stay cleared.
    pub fn show(
        &mut self,
        item: &CopiedItem,
        now: SystemTime,
        session: &Session,
    ) -> Result<(), ParseError> {
        self.has_copied_since_launch = true;
        if let Some(last) = self.shown_in_mut(Window::OverTheGame)
            && last.copied == *item
        {
            last.copy_again(now);
            self.open_at(Some(0));
            return Ok(());
        }
        self.settle_edited(Window::OverTheGame);
        self.open_at(None);
        self.unreadable = None;
        // None among those cleared: a copy starts another list.
        let mut listed = self.items.iter().take(self.len());
        let place = listed.position(|left| left.copied == *item);
        if let Some(mut back) = place.and_then(|place| self.items.remove(place)) {
            back.copy_again(now);
            self.items.push_front(back);
        } else {
            let read = session
                .read(item)
                .inspect_err(|_| self.unreadable = Some(item.clone()))?;
            if std::mem::take(&mut self.is_cleared) {
                self.items.clear();
            }
            self.items
                .push_front(HistoryItem::new(item.clone(), read, now));
            self.items.truncate(REMEMBERED);
        }
        self.open_at(Some(0));
        Ok(())
    }

    /// Opens the item at `place` in the main window, as the player left it, and folds the one that
    /// was; or folds it when it is the one open. It keeps its place.
    pub fn toggle(&mut self, place: usize) {
        let is_open = self.open == Some(place);
        self.open_at((!is_open).then_some(place));
    }

    /// The item at `place`, or none, is the one open in the main window: the one that was is left,
    /// and the other comes back.
    fn open_at(&mut self, place: Option<usize>) {
        if self.open == place {
            return;
        }
        self.settle_edited(Window::Main);
        self.open = place;
        if let Some(opened) = self.shown_in_mut(Window::Main) {
            opened.come_back();
        }
    }

    /// Clears the list, as before the first copy, until [`Self::undo_clear`] or the next copy read,
    /// which forgets its items for good. The message of a copy that can't be read goes too.
    pub fn clear(&mut self) {
        self.settle_edited(Window::OverTheGame);
        self.settle_edited(Window::Main);
        self.unreadable = None;
        self.is_cleared = !self.items.is_empty();
    }

    /// Brings back the items cleared, as they were; all folded after a copy that can't be read.
    pub fn undo_clear(&mut self) {
        self.is_cleared = false;
    }

    /// How many items were cleared, which [`Self::undo_clear`] brings back; none when there is
    /// nothing to undo.
    #[must_use]
    pub fn cleared(&self) -> Option<usize> {
        self.is_cleared.then_some(self.items.len())
    }

    /// Settles the number typed in a field of `window`, as leaving it does.
    pub fn settle_edited(&mut self, window: Window) {
        if let Some(shown) = self.shown_in_mut(window) {
            shown.filters.settle_edited(window);
        }
    }

    /// No field of `window` is edited any more.
    pub fn forget_edited(&mut self, window: Window) {
        if let Some(shown) = self.shown_in_mut(window) {
            shown.filters.forget_edited(window);
        }
    }

    /// Another league is shown: the offers of every item, searched in the previous one, are
    /// forgotten; the item open is priced again, and the others keep the price of their copy.
    pub fn change_league(&mut self) {
        for (place, item) in self.items.iter_mut().enumerate() {
            if self.open == Some(place) {
                item.start_again();
            } else {
                item.leave_league();
            }
        }
    }

    /// How many items the list shows.
    #[must_use]
    pub fn len(&self) -> usize {
        if self.is_cleared { 0 } else { self.items.len() }
    }

    /// The item at `place`, the last one copied at the first one, 0.
    #[must_use]
    pub fn item_at(&self, place: usize) -> Option<&HistoryItem> {
        self.items.get(place).filter(|_| !self.is_cleared)
    }

    /// Every item, the last one copied first, those cleared too until the next copy read.
    pub fn items_mut(&mut self) -> impl Iterator<Item = &mut HistoryItem> {
        self.items.iter_mut()
    }

    /// The offers of the same items ([`Self::items_mut`]), one of which at most awaits an answer.
    pub fn offers_mut(&mut self) -> impl Iterator<Item = &mut OffersState> {
        self.items.iter_mut().map(|item| &mut item.offers)
    }
}

#[cfg(test)]
mod tests;
