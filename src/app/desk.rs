//! The items copied and what the player did with them: their filters, their offers, and the
//! drawing of the blocks of the item shown. Without egui state nor thread, so that a test
//! builds it.

use std::time::{Instant, SystemTime};

use egui::Ui;

use super::item_view::{ItemView, known_price, search_filters, shown_item_asks_first_search};
use crate::clipboard::ClipboardEvent;
use crate::filters::Window;
use crate::i18n::Translator;
use crate::item::CopiedItem;
use crate::item_history::{CopyPrice, HistoryItem, ItemHistory};
use crate::item_names::ItemNames;
use crate::league::League;
use crate::market::MarketEvent;
use crate::search_gate::{SearchGate, is_long_wait};
use crate::session::{LeagueChange, PricesState, Session, ShownItem};
use crate::settings::{FilterSettings, Settings};
use crate::trade::UnreadLimits;
use crate::trade::query::Sellers;
use crate::trade::search::{Order, Search, SearchEvent};
use crate::ui::{self, ItemBlockAction, OffersAction, TradeStatus, UnreadableItem};

/// What a window draws the item shown with: read once a frame, for both windows and the status
/// bar, though the desk could tell some of it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Surroundings {
    pub(super) prices: PricesState,
    /// An item was copied: the content scrolls back to the top, to its name and its price.
    pub(super) to_top: bool,
    pub(super) window: Window,
    /// The settings that shape the filters the item starts with.
    pub(super) filter_settings: FilterSettings,
    /// The sellers whose offers the search and the link of Check on trade ask for.
    pub(super) sellers: Sellers,
    /// The price-check hotkey starts by itself the first search of the items it copies: the
    /// offers block says when it leaves the searches to a click instead.
    pub(super) hotkey_searches: bool,
}

/// What the desk asks of the application.
#[derive(Debug, PartialEq)]
pub(super) enum DeskRequest {
    /// The order to send to the thread of the searches.
    Search(Order),
    /// The bug report, which the hint of a failed search opens.
    BugReport,
}

/// The item shown, drawn.
#[derive(Debug, PartialEq)]
pub(super) struct DrawnItem {
    /// The height of its blocks, which sizes the window over the game, in points.
    pub(super) height: f32,
    pub(super) request: Option<DeskRequest>,
}

/// The session that reads the item shown, and the items copied with what the player did with
/// them.
pub(super) struct Desk {
    session: Session,
    /// The items copied, the item shown first, with their filters and their offers.
    history: ItemHistory,
    /// The orders to the trade site, one at a time whatever the item, and the waits between them.
    gate: SearchGate,
    /// The stats of the item are unfolded, for every item copied until the player folds them.
    stats_open: bool,
    /// An item was copied: the content scrolls back to the top, to its name and its price.
    scroll_to_top: bool,
    /// When the last item was copied, the same one by the hotkey too, which the search block
    /// beats from.
    copied_at: Instant,
}

impl Desk {
    /// A desk without an item, showing `league`, the one of the last session, until the
    /// leagues arrive.
    pub(super) fn new(league: Option<League>) -> Self {
        Self {
            session: Session::new(league),
            history: ItemHistory::default(),
            gate: SearchGate::default(),
            stats_open: false,
            scroll_to_top: false,
            copied_at: Instant::now(),
        }
    }

    /// The leagues, their prices, the names of the trade site and the item copied
    /// ([`Session`]); the filters and the offers of the item are in `history`.
    pub(super) fn session(&self) -> &Session {
        &self.session
    }

    /// The last item copied, as it was copied.
    pub(super) fn copied(&self) -> Option<&CopiedItem> {
        self.history.shown().map(HistoryItem::copied)
    }

    /// Takes in an event of the clipboard watching, received at `now` ([`Self::take_in`]). The
    /// order of the first search of the item it copied, when the price-check hotkey copied it
    /// and the `settings` let the hotkey search (`specs.md`, The first search started by the
    /// hotkey): only where its search block would beat ([`shown_item_asks_first_search`]), and
    /// through the gate of the searches no click asked ([`SearchGate::search_by_hotkey`]), so that
    /// a wait left or an answer awaited leaves it to a click or to the hotkey pressed again,
    /// and a failure or a refusal of the trade site to a click alone. Never for a Ctrl+C,
    /// which may be no request at all.
    #[must_use = "the order is awaited from now on: unsent, it holds every later search back"]
    pub(super) fn apply_clipboard_event(
        &mut self,
        event: ClipboardEvent,
        now: Instant,
        settings: &Settings,
    ) -> Option<Order> {
        let by_hotkey = match &event {
            ClipboardEvent::Copied { hotkey, .. } => hotkey.is_some(),
            ClipboardEvent::Unreadable | ClipboardEvent::Readable => false,
        };
        self.take_in(event, now, SystemTime::now());
        // The copy of the hotkey proves it exists and was on at its press: only its setting is
        // left to read.
        if !by_hotkey || !settings.hotkey().searches {
            return None;
        }
        let filters = settings.filter_settings();
        if !shown_item_asks_first_search(&self.session, self.history.shown()?, filters) {
            return None;
        }
        // The search of a click, built by its function: the two can't differ.
        let first_search = self.shown_search(filters, settings.sellers())?;
        let offers = &mut self.history.shown_mut()?.offers;
        let order = self.gate.search_by_hotkey(offers, first_search, now);
        if order.is_some() {
            // In the log of a bug report, it tells a search the player didn't click. Asked,
            // not sent: the thread of the searches may still hold it back, and says so.
            log::info!("Trade site: first search asked by the hotkey");
        }
        order
    }

    /// Takes in an event of the clipboard watching, received at `now`, or at `clock` as the item
    /// history keeps it. The item shown, copied again, keeps its filters and offers; another item
    /// copied leaves them to the items remembered, and shows its own. Either is priced again.
    fn take_in(&mut self, event: ClipboardEvent, now: Instant, clock: SystemTime) {
        let mut back = None;
        if let ClipboardEvent::Copied { item, hotkey } = &event {
            self.copied_at = now;
            // The clipboard watching alone tells the copy of the hotkey.
            let stays = copied_again(*hotkey, self.copied(), item);
            let shape = self
                .session
                .item()
                .map(ShownItem::shape)
                .unwrap_or_default();
            back = self.history.show(item, shape, clock);
            if stays {
                // Its filters and offers stay.
                self.price_items();
                return;
            }
            self.scroll_to_top = true;
        }
        self.session.apply(event);
        // Read again with the names of the trade site arrived since it was left, its lines may
        // have moved, the filters set on them no longer falling on the same lines.
        let shown = self.session.item().map(ShownItem::shape);
        if lines_moved(back.as_deref(), shown.as_deref()) {
            self.forget_stats();
        }
        self.price_items();
    }

    /// Prices every item whose price at its copy isn't settled, with what is known now: after each
    /// event that may give one, a copy, the prices, the names or the answer of a search.
    fn price_items(&mut self) {
        for entry in self.history.items_mut() {
            if !entry.awaits_its_price() {
                continue;
            }
            let known = |item| known_price(&self.session, item, &entry.offers);
            let Some(price) = entry.item().and_then(known) else {
                continue;
            };
            let is_of_the_copy = self.session.has_prices_of_a_copy(entry.copied_at());
            entry.set_price(if is_of_the_copy {
                CopyPrice::Kept(price)
            } else {
                CopyPrice::Provisional(price)
            });
        }
    }

    /// Forgets the filters the player set on the lines of the item shown: they no longer fall on
    /// the same lines.
    fn forget_stats(&mut self) {
        if let Some(shown) = self.history.shown_mut() {
            shown.filters.forget_stats();
        }
    }

    /// Whether an item was copied since the last call: the content then scrolls back to the
    /// top, in both windows.
    pub(super) fn take_scroll_to_top(&mut self) -> bool {
        std::mem::take(&mut self.scroll_to_top)
    }

    /// Takes in an event of the price database, which may price the items; the league shown, when
    /// it is another one.
    pub(super) fn apply_market(
        &mut self,
        event: MarketEvent,
        closed: &[League],
    ) -> Option<LeagueChange> {
        let change = self.session.apply_market(event, closed);
        if let Some(LeagueChange::Shown(_)) = change {
            self.history.change_league();
        }
        self.price_items();
        change
    }

    /// Takes in the names of the items given by the trade site, which may price the items: the item
    /// shown, read again, forgets the filters of its lines when they moved.
    pub(super) fn apply_item_names(&mut self, names: ItemNames) {
        if self.session.apply_item_names(names) {
            self.forget_stats();
        }
        self.price_items();
    }

    /// Shows `league`, chosen by the player ([`ItemHistory::change_league`]).
    pub(super) fn choose_league(&mut self, league: League) {
        if self.session.league() != Some(&league) {
            self.history.change_league();
        }
        self.session.choose_league(league);
    }

    /// Closes the bubble of the new league; the league it offered.
    pub(super) fn close_new_league(&mut self) -> Option<League> {
        self.session.close_new_league()
    }

    /// Takes in what the thread of the searches tells, at `clock`: the waits the last launch
    /// kept, then the answer of each order, for the item that asked, shown or left since.
    pub(super) fn apply_search_event(&mut self, event: SearchEvent, clock: SystemTime) {
        match event {
            SearchEvent::Started(waits) => self.gate.apply_waits_at_launch(waits),
            SearchEvent::Answered(answer) => {
                self.gate.apply(answer, clock, self.history.offers_mut());
                self.price_items();
            }
        }
    }

    /// What the trade site told of its limits that the searches couldn't read, since the
    /// launch.
    pub(super) fn unread_limits(&self) -> &UnreadLimits {
        self.gate.unread_limits()
    }

    /// The thread of the searches ended, known at `clock`: a search waiting for its answer never
    /// gets it.
    pub(super) fn search_thread_lost(&mut self, clock: SystemTime) {
        self.gate.thread_lost(clock, self.history.offers_mut());
    }

    /// Settles the number typed in a field of `window`, as leaving it does.
    pub(super) fn settle_edited(&mut self, window: Window) {
        if let Some(shown) = self.history.shown_mut() {
            shown.filters.settle_edited(window);
        }
    }

    /// No field of `window` is edited any more.
    pub(super) fn forget_edited(&mut self, window: Window) {
        if let Some(shown) = self.history.shown_mut() {
            shown.filters.forget_edited(window);
        }
    }

    /// The search of the offers of the item shown, with its filters as they are (shaped by the
    /// `settings` where the player left them), among `sellers`, when it can be searched.
    fn shown_search(&self, settings: FilterSettings, sellers: Sellers) -> Option<Search> {
        let shown = self.session.item()?;
        let item = shown.parsed().ok()?;
        let trade = self.session.trade(item);
        let filters = &self.history.shown()?.filters;
        let filters = search_filters(&trade, shown, filters, settings);
        trade.search(filters, sellers)
    }

    /// Asks `search` at `now` for the item shown, on a click; the order to send, when it is
    /// allowed.
    fn search(&mut self, search: Search, now: Instant) -> Option<Order> {
        let shown = self.history.shown_mut()?;
        let order = self.gate.search(&mut shown.offers, search, now)?;
        shown.forget_estimate();
        Some(order)
    }

    /// Asks the next offers of the item shown, on a click; the order to send, when it is allowed.
    fn more(&mut self) -> Option<Order> {
        self.gate.more(&mut self.history.shown_mut()?.offers)
    }

    /// The state of the trade site in the status bar, at `now`: the long wait before the next
    /// search, or else the age of the last search.
    pub(super) fn trade_status(&self, now: Instant, clock: SystemTime) -> TradeStatus {
        match (self.gate.wait(now), self.gate.last_search()) {
            (wait, _) if is_long_wait(wait) => TradeStatus::Waiting(wait),
            (_, Some(searched)) => {
                TradeStatus::Searched(clock.duration_since(searched).unwrap_or_default())
            }
            (_, None) => TradeStatus::Idle,
        }
    }

    /// Draws the blocks of the item shown, in `around`, and takes in what the player did in
    /// them; none before the first item copied, the window then drawing its empty state.
    pub(super) fn show_item(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        around: Surroundings,
    ) -> Option<DrawnItem> {
        let shown = self.session.item()?;
        let Ok(item) = shown.parsed() else {
            UnreadableItem::new(i18n).show(ui);
            return Some(DrawnItem {
                height: EMPTY_HEIGHT,
                request: None,
            });
        };
        let entry = self.history.shown_mut()?;
        let view = ItemView {
            session: &self.session,
            shown,
            item,
            kept_price: entry.price().cloned(),
            offers: &entry.offers,
            gate: &self.gate,
            filters: &mut entry.filters,
            stats_open: self.stats_open,
            filter_settings: around.filter_settings,
            sellers: around.sellers,
            hotkey_searches: around.hotkey_searches,
            prices: around.prices,
            has_bug_report: around.window == Window::Main,
            since_copy: self.copied_at.elapsed(),
            i18n,
        };
        let ((action, offers_action), height) = ui::content(ui, around.to_top, |ui| view.show(ui));
        if action == Some(ItemBlockAction::ToggleStats) {
            self.stats_open = !self.stats_open;
        }
        let request = match offers_action {
            // Built at the click, with the filters as the player just left them.
            Some(OffersAction::Search) => self
                .shown_search(around.filter_settings, around.sellers)
                .and_then(|search| self.search(search, Instant::now()))
                .map(DeskRequest::Search),
            Some(OffersAction::More) => self.more().map(DeskRequest::Search),
            Some(OffersAction::ReportBug) => Some(DeskRequest::BugReport),
            None => None,
        };
        Some(DrawnItem { height, request })
    }
}

/// The height of the window over the game for the empty state and for an item that can't be
/// read, in points.
pub(super) const EMPTY_HEIGHT: f32 = 160.0;

/// The item shown came back with the shape `back` of its modifiers when it was left, and has the
/// shape `shown` now: read again with the names of the trade site arrived since, its lines moved.
fn lines_moved(back: Option<&[usize]>, shown: Option<&[usize]>) -> bool {
    back.is_some_and(|back| shown != Some(back))
}

/// `item` copied by the `hotkey` again: the item already shown, which stays as it is. Copied
/// with Ctrl+C after another text, it is read again with the latest known price, its filters
/// and offers kept.
fn copied_again(hotkey: Option<Instant>, last: Option<&CopiedItem>, item: &CopiedItem) -> bool {
    hotkey.is_some() && last == Some(item)
}

#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod smoke_tests;

#[cfg(test)]
mod tests;
