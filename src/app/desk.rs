//! The items copied and what the player did with them: their filters, their offers, and the
//! drawing of the blocks of the one each window shows. Without egui state nor thread, so that a
//! test builds it.

use std::time::{Instant, SystemTime};

use egui::Ui;

use super::item_view::{ItemView, asks_first_search, known_price, search_filters};
use crate::clipboard::ClipboardEvent;
use crate::filters::Window;
use crate::i18n::Translator;
use crate::item::{CopiedItem, Item};
use crate::item_history::kept::KeptHistory;
use crate::item_history::{CopyPrice, HistoryItem, ItemHistory, ItemParts};
use crate::item_names::ItemNames;
use crate::league::League;
use crate::market::MarketEvent;
use crate::offers_state::OffersState;
use crate::search_gate::{SearchGate, is_long_wait};
use crate::session::{LeagueChange, PricesState, Session};
use crate::settings::{FilterSettings, Settings};
use crate::trade::UnreadLimits;
use crate::trade::query::Sellers;
use crate::trade::search::{Order, Search, SearchEvent};
use crate::ui::{
    self, CopyKeys, ItemBlockAction, OffersAction, TitlePlace, TradeStatus, UnreadableItem,
};
use market_tab::MarketTab;

mod history_list;
mod market_tab;

/// What a window draws the item it shows with: read once a frame, for both windows and the status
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
    /// The keys the invitation to copy shows.
    pub(super) copy_keys: CopyKeys,
}

/// What the desk asks of the application.
#[derive(Debug, PartialEq)]
pub(super) enum DeskRequest {
    /// The order to send to the thread of the searches.
    Search(Order),
    /// The bug report, which the hint of a failed search opens.
    BugReport,
}

/// The item a window shows, or the list of the item history, drawn.
#[derive(Debug, PartialEq)]
pub(super) struct DrawnItem {
    /// The height of what was drawn, which sizes the window over the game, in points.
    pub(super) height: f32,
    pub(super) request: Option<DeskRequest>,
}

/// The session that reads the items copied, and these items with what the player did with them.
pub(super) struct Desk {
    session: Session,
    /// The items copied, the last one first, with their filters and their offers.
    history: ItemHistory,
    /// The orders to the trade site, one at a time whatever the item, and the waits between them.
    gate: SearchGate,
    /// The stats of the item are unfolded, for every item copied until the player folds them.
    stats_open: bool,
    /// An item was copied: the content scrolls back to the top, to its name and its price.
    scroll_to_top: bool,
    /// The list of the main window scrolls there once, so that the row clicked stays under the
    /// pointer, in points from its top.
    scroll_to: Option<f32>,
    /// How far under the top of that list the row of the open item was when it was opened: a copy
    /// brings it to the top.
    open_under_top: f32,
    /// What the market keeps: what is open in it, the order of its rows and the offers searched.
    market_tab: MarketTab,
    /// When the last item was copied, the same one by the hotkey too, which the search block of the
    /// window over the game beats from.
    copied_at: Instant,
    /// When the item open in the main window was opened, by its copy or by a click on its row: the
    /// search block beats from it, and the bars of a currency rise.
    opened_at: Instant,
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
            scroll_to: None,
            open_under_top: 0.0,
            market_tab: MarketTab::default(),
            copied_at: Instant::now(),
            opened_at: Instant::now(),
        }
    }

    /// Brings back at `now` the item history `kept` by the last launch, every item folded.
    pub(super) fn restore_history(&mut self, kept: KeptHistory, now: SystemTime) {
        self.history = ItemHistory::restore(kept, &self.session, now);
    }

    /// The item history to keep for the next launch.
    pub(super) fn history_to_keep(&self) -> KeptHistory {
        self.history.to_keep()
    }

    /// The leagues, their prices, the names of the trade site and the clipboard ([`Session`]).
    pub(super) fn session(&self) -> &Session {
        &self.session
    }

    /// The item a bug report joins: the one open in the main window, or else the last one copied
    /// since the launch. None before the first one, nor when the last copy can't be read.
    pub(super) fn reported_item(&self) -> Option<&Item> {
        self.reported().map(HistoryItem::item)
    }

    /// The same as it was copied, or the last copy when it can't be read.
    pub(super) fn reported_copy(&self) -> Option<&CopiedItem> {
        let reported = self.reported().map(HistoryItem::copied);
        reported.or_else(|| self.history.unreadable())
    }

    fn reported(&self) -> Option<&HistoryItem> {
        let open = self.history.shown_in(Window::Main);
        open.or_else(|| {
            let last = self.history.shown_in(Window::OverTheGame);
            last.filter(|_| !self.history.awaits_first_copy())
        })
    }

    /// Takes in an event of the clipboard watching, received at `now` ([`Self::take_in`]). The
    /// order of the first search of the item it copied, when the price-check hotkey copied it
    /// and the `settings` let the hotkey search (`specs.md`, The first search started by the
    /// hotkey): only where its search block would beat ([`asks_first_search`]), and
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
        let copied = Window::OverTheGame;
        if !asks_first_search(&self.session, self.history.shown_in(copied)?, filters) {
            return None;
        }
        // The search of a click, built by its function: the two can't differ.
        let first_search = self.shown_search(copied, filters, settings.sellers())?;
        let offers = &mut self.history.shown_in_mut(copied)?.offers;
        let order = self.gate.search_by_hotkey(offers, first_search, now);
        if order.is_some() {
            // In the log of a bug report, it tells a search the player didn't click. Asked,
            // not sent: the thread of the searches may still hold it back, and says so.
            log::info!("Trade site: first search asked by the hotkey");
        }
        order
    }

    /// Takes in an event of the clipboard watching, received at `now`, or at `clock` as the item
    /// history keeps it: both windows show the item copied, with its own filters and offers, and it
    /// is priced again.
    fn take_in(&mut self, event: ClipboardEvent, now: Instant, clock: SystemTime) {
        let (item, hotkey) = match event {
            ClipboardEvent::Copied { item, hotkey } => (item, hotkey),
            ClipboardEvent::Unreadable => return self.session.set_clipboard_readable(false),
            ClipboardEvent::Readable => return self.session.set_clipboard_readable(true),
        };
        self.copied_at = now;
        self.opened_at = now;
        // The clipboard watching alone tells the copy of the hotkey. The main window may show
        // another item than the last one copied.
        let shows_last_copy =
            self.history.place_in(Window::Main) == self.history.place_in(Window::OverTheGame);
        let stays = shows_last_copy && copied_again(hotkey, self.history.last_copy(), &item);
        let read = self.history.show(&item, clock, &self.session);
        if !stays {
            self.scroll_to_top = true;
            self.open_under_top = 0.0;
            if let Err(error) = read {
                log::warn!("A copied item couldn't be read: {error}");
            }
            if let Some(copied) = self.history.shown_in(Window::OverTheGame) {
                self.session.log_copy(copied.read());
            }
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
            let Some(price) = known_price(&self.session, entry.item(), &entry.offers) else {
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

    /// Reads the uniques copied from the in-game trade again, whose ranges come from the prices of
    /// the league shown; they keep those they have until some are known.
    fn read_ranges_again(&mut self) {
        if !self.session.has_prices() {
            return;
        }
        for entry in self.history.items_mut() {
            if entry.item().has_rolls_from_prices() {
                entry.read_again(&self.session);
            }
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
            self.leave_league();
        }
        self.read_ranges_again();
        self.price_items();
        change
    }

    /// Takes in the names of the items given by the trade site, which every item is read again
    /// with, and which may price them.
    pub(super) fn apply_item_names(&mut self, names: ItemNames) {
        self.session.apply_item_names(names);
        for entry in self.history.items_mut() {
            entry.read_again(&self.session);
        }
        self.price_items();
    }

    /// Shows `league`, chosen by the player.
    pub(super) fn choose_league(&mut self, league: League) {
        if self.session.league() != Some(&league) {
            self.leave_league();
        }
        self.session.choose_league(league);
    }

    /// Another league is shown ([`ItemHistory::change_league`]): the offers of the market are
    /// forgotten too.
    fn leave_league(&mut self) {
        self.history.change_league();
        self.market_tab.leave_league();
    }

    /// Closes the bubble of the new league; the league it offered.
    pub(super) fn close_new_league(&mut self) -> Option<League> {
        self.session.close_new_league()
    }

    /// Takes in what the thread of the searches tells, at `clock`: the waits the last launch
    /// kept, then the answer of each order, for the item or the currency of the market that asked,
    /// shown or left since.
    pub(super) fn apply_search_event(&mut self, event: SearchEvent, clock: SystemTime) {
        match event {
            SearchEvent::Started(waits) => self.gate.apply_waits_at_launch(waits),
            SearchEvent::Answered(answer) => {
                let offers = every_offers(&mut self.history, &mut self.market_tab);
                self.gate.apply(answer, clock, offers);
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
        let offers = every_offers(&mut self.history, &mut self.market_tab);
        self.gate.thread_lost(clock, offers);
    }

    /// Settles the number typed in a field of `window`, as leaving it does.
    pub(super) fn settle_edited(&mut self, window: Window) {
        self.history.settle_edited(window);
    }

    /// No field of `window` is edited any more.
    pub(super) fn forget_edited(&mut self, window: Window) {
        self.history.forget_edited(window);
    }

    /// The search of the offers of the item shown in `window`, with its filters as they are (shaped
    /// by the `settings` where the player left them), among `sellers`, when it can be searched.
    fn shown_search(
        &self,
        window: Window,
        settings: FilterSettings,
        sellers: Sellers,
    ) -> Option<Search> {
        let shown = self.history.shown_in(window)?;
        let trade = self.session.trade(shown.item());
        let filters = search_filters(&trade, shown.read(), &shown.filters, settings);
        trade.search(filters, sellers)
    }

    /// Asks `search` at `now` for the item shown in `window`, on a click; the order to send, when it
    /// is allowed.
    fn search(&mut self, window: Window, search: Search, now: Instant) -> Option<Order> {
        let shown = self.history.shown_in_mut(window)?;
        let order = self.gate.search(&mut shown.offers, search, now)?;
        shown.forget_estimate();
        Some(order)
    }

    /// Asks the next offers of the item shown in `window`, on a click; the order to send, when it
    /// is allowed.
    fn more(&mut self, window: Window) -> Option<Order> {
        self.gate
            .more(&mut self.history.shown_in_mut(window)?.offers)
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

    /// Draws in `around` what the window shows of the items copied: the list of the item history in
    /// the main window, the last item alone over the game. None before the first item copied, or
    /// once they are cleared: the window then draws its empty state.
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        around: Surroundings,
    ) -> Option<DrawnItem> {
        if around.window == Window::Main {
            if self.history.len() > 0 {
                return Some(self.show_history(ui, i18n, around));
            }
            self.show_cleared(ui.ctx(), i18n);
        }
        if self.history.unreadable().is_some() {
            UnreadableItem::new(i18n).show(ui);
            return Some(DrawnItem {
                height: EMPTY_HEIGHT,
                request: None,
            });
        }
        self.history.shown_in(around.window)?;
        let top = around.to_top.then_some(0.0);
        let (request, height) = ui::content(ui, top, |ui| self.blocks(ui, i18n, around));
        Some(DrawnItem { height, request })
    }

    /// Draws the blocks of the item shown in `around`, and takes in what the player did in them;
    /// what they ask of the application.
    fn blocks(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        around: Surroundings,
    ) -> Option<DeskRequest> {
        let ItemParts {
            read,
            price,
            offers,
            filters,
        } = self.history.shown_in_mut(around.window)?.parts();
        let (shown_at, title_place) = match around.window {
            Window::Main => (self.opened_at, TitlePlace::Row),
            Window::OverTheGame => (self.copied_at, TitlePlace::Block),
        };
        let view = ItemView {
            session: &self.session,
            read,
            kept_price: price.cloned(),
            offers,
            gate: &self.gate,
            filters,
            stats_open: self.stats_open,
            filter_settings: around.filter_settings,
            sellers: around.sellers,
            hotkey_searches: around.hotkey_searches,
            prices: around.prices,
            has_bug_report: around.window == Window::Main,
            since_shown: shown_at.elapsed(),
            title_place,
            i18n,
        };
        let (action, offers_action) = view.show(ui);
        if action == Some(ItemBlockAction::ToggleStats) {
            self.stats_open = !self.stats_open;
        }
        match offers_action? {
            // Built at the click, with the filters as the player just left them.
            OffersAction::Search => self
                .shown_search(around.window, around.filter_settings, around.sellers)
                .and_then(|search| self.search(around.window, search, Instant::now()))
                .map(DeskRequest::Search),
            OffersAction::More => self.more(around.window).map(DeskRequest::Search),
            OffersAction::ReportBug => Some(DeskRequest::BugReport),
        }
    }
}

/// The height of the window over the game for the empty state and for an item that can't be
/// read, in points.
pub(super) const EMPTY_HEIGHT: f32 = 160.0;

/// The offers of every item of the `history`, then of every currency searched in the `market_tab`: one of
/// them at most awaits an answer.
fn every_offers<'a>(
    history: &'a mut ItemHistory,
    market_tab: &'a mut MarketTab,
) -> impl Iterator<Item = &'a mut OffersState> {
    history.offers_mut().chain(market_tab.offers_mut())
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
