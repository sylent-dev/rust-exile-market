//! The item shown and what the player did with it: its filters, its offers, the items copied
//! before it, and the drawing of its blocks. Without egui state nor thread, so that a test
//! builds it.

use std::time::{Instant, SystemTime};

use egui::Ui;

use super::item_view::{ItemView, search_filters, shown_item_asks_first_search};
use crate::clipboard::ClipboardEvent;
use crate::filters::Window;
use crate::i18n::Translator;
use crate::item::CopiedItem;
use crate::item_names::ItemNames;
use crate::league::League;
use crate::market::MarketEvent;
use crate::offers_state::OffersState;
use crate::recent_items::{RecentItems, ShownSearch};
use crate::search_gate::{SearchGate, is_long_wait};
use crate::session::{LeagueChange, PricesState, Session, ShownItem};
use crate::settings::{FilterSettings, Settings};
use crate::trade::UnreadLimits;
use crate::trade::query::{SearchKind, Sellers};
use crate::trade::search::{Order, Search, SearchEvent};
use crate::ui::{self, ItemBlockAction, OffersAction, TradeStatus, UnreadableItem};

/// What a window draws the item shown with: read once a frame, for both windows and the status
/// bar, though the desk could tell some of it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Surroundings {
    pub(super) prices: PricesState,
    /// The kind of the search of its offers, when it can be searched.
    pub(super) kind: Option<SearchKind>,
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

/// The item shown and what the player did with it: the session that reads it, its filters
/// and its offers, and the items copied before it, as the player left them.
pub(super) struct Desk {
    session: Session,
    /// The item shown, the last one copied, and the items copied before it, with their filters
    /// and offers as the player left them.
    recent: RecentItems,
    /// The search of the item shown: its filters and its offers.
    search: ShownSearch,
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
            recent: RecentItems::default(),
            search: ShownSearch::default(),
            gate: SearchGate::default(),
            stats_open: false,
            scroll_to_top: false,
            copied_at: Instant::now(),
        }
    }

    /// The leagues, their prices, the names of the trade site and the item copied
    /// ([`Session`]); the filters and the offers of the item are in `search`, the items
    /// remembered in `recent`.
    pub(super) fn session(&self) -> &Session {
        &self.session
    }

    /// The last item copied, as it was copied.
    pub(super) fn copied(&self) -> Option<&CopiedItem> {
        self.recent.shown()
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
        self.take_in(event, now);
        // The copy of the hotkey proves it exists and was on at its press: only its setting is
        // left to read.
        if !by_hotkey || !settings.hotkey().searches {
            return None;
        }
        let filters = settings.filter_settings();
        if !shown_item_asks_first_search(&self.session, &self.search, filters) {
            return None;
        }
        // The search of a click, built by its function: the two can't differ.
        let first_search = self.shown_search(filters, settings.sellers())?;
        let order = self
            .gate
            .search_by_hotkey(&mut self.search.offers, first_search, now);
        if order.is_some() {
            // In the log of a bug report, it tells a search the player didn't click. Asked,
            // not sent: the thread of the searches may still hold it back, and says so.
            log::info!("Trade site: first search asked by the hotkey");
        }
        order
    }

    /// Takes in an event of the clipboard watching, received at `now`. The item shown, copied
    /// again, keeps its filters and offers; another item copied leaves them to the items
    /// remembered, and shows its own.
    fn take_in(&mut self, event: ClipboardEvent, now: Instant) {
        let mut back = None;
        if let ClipboardEvent::Copied { item, hotkey } = &event {
            self.copied_at = now;
            // The clipboard watching alone tells the copy of the hotkey.
            if copied_again(*hotkey, self.recent.shown(), item) {
                // Its filters and offers stay.
                return;
            }
            self.scroll_to_top = true;
            let shape = self
                .session
                .item()
                .map(ShownItem::shape)
                .unwrap_or_default();
            back = self.recent.show(item, shape, &mut self.search);
        }
        self.session.apply(event);
        // Read again with the names of the trade site arrived since it was left, its lines may
        // have moved, the filters set on them no longer falling on the same lines.
        let shown = self.session.item().map(ShownItem::shape);
        if lines_moved(back.as_deref(), shown.as_deref()) {
            self.search.filters.forget_stats();
        }
    }

    /// Whether an item was copied since the last call: the content then scrolls back to the
    /// top, in both windows.
    pub(super) fn take_scroll_to_top(&mut self) -> bool {
        std::mem::take(&mut self.scroll_to_top)
    }

    /// Takes in an event of the price database; the league shown, when it is another one, its
    /// offers forgotten.
    pub(super) fn apply_market(
        &mut self,
        event: MarketEvent,
        closed: &[League],
    ) -> Option<LeagueChange> {
        let change = self.session.apply_market(event, closed);
        if let Some(LeagueChange::Shown(_)) = change {
            self.forget_offers();
        }
        change
    }

    /// Takes in the names of the items given by the trade site: the item shown, read again,
    /// forgets the filters of its lines when they moved.
    pub(super) fn apply_item_names(&mut self, names: ItemNames) {
        if self.session.apply_item_names(names) {
            self.search.filters.forget_stats();
        }
    }

    /// Shows `league`, chosen by the player, its offers forgotten when it is another one.
    pub(super) fn choose_league(&mut self, league: League) {
        if self.session.league() != Some(&league) {
            self.forget_offers();
        }
        self.session.choose_league(league);
    }

    /// Closes the bubble of the new league; the league it offered.
    pub(super) fn close_new_league(&mut self) -> Option<League> {
        self.session.close_new_league()
    }

    /// Forgets the offers of the item shown and of the items remembered: they were searched in
    /// the previous league.
    fn forget_offers(&mut self) {
        for offers in every_offers(&mut self.search, &mut self.recent) {
            *offers = OffersState::Idle;
        }
    }

    /// Takes in what the thread of the searches tells, at `clock`: the waits the last launch
    /// kept, then the answer of each order, for the item that asked, shown or left since.
    pub(super) fn apply_search_event(&mut self, event: SearchEvent, clock: SystemTime) {
        match event {
            SearchEvent::Started(waits) => self.gate.apply_waits_at_launch(waits),
            SearchEvent::Answered(answer) => {
                let offers = every_offers(&mut self.search, &mut self.recent);
                self.gate.apply(answer, clock, offers);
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
        let offers = every_offers(&mut self.search, &mut self.recent);
        self.gate.thread_lost(clock, offers);
    }

    /// Settles the number typed in a field of `window`, as leaving it does.
    pub(super) fn settle_edited(&mut self, window: Window) {
        self.search.filters.settle_edited(window);
    }

    /// No field of `window` is edited any more.
    pub(super) fn forget_edited(&mut self, window: Window) {
        self.search.filters.forget_edited(window);
    }

    /// The kind of the search of the offers of the item shown, when it can be searched.
    pub(super) fn search_kind(&self) -> Option<SearchKind> {
        let item = self.session.item()?.parsed().ok()?;
        self.session.trade(item).search_kind()
    }

    /// The search of the offers of the item shown, with its filters as they are (shaped by the
    /// `settings` where the player left them), among `sellers`, when it can be searched.
    fn shown_search(&self, settings: FilterSettings, sellers: Sellers) -> Option<Search> {
        let shown = self.session.item()?;
        let item = shown.parsed().ok()?;
        let trade = self.session.trade(item);
        let filters = search_filters(&trade, shown, &self.search.filters, settings);
        trade.search(filters, sellers)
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
        let view = ItemView {
            session: &self.session,
            shown,
            item,
            offers: &self.search.offers,
            gate: &self.gate,
            filters: &mut self.search.filters,
            stats_open: self.stats_open,
            filter_settings: around.filter_settings,
            sellers: around.sellers,
            hotkey_searches: around.hotkey_searches,
            prices: around.prices,
            kind: around.kind,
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
                .and_then(|search| {
                    self.gate
                        .search(&mut self.search.offers, search, Instant::now())
                })
                .map(DeskRequest::Search),
            Some(OffersAction::More) => self
                .gate
                .more(&mut self.search.offers)
                .map(DeskRequest::Search),
            Some(OffersAction::ReportBug) => Some(DeskRequest::BugReport),
            None => None,
        };
        Some(DrawnItem { height, request })
    }
}

/// The offers of the item shown, of `search`, then those of the items left, of `recent`: one of
/// them at most awaits an answer.
fn every_offers<'a>(
    search: &'a mut ShownSearch,
    recent: &'a mut RecentItems,
) -> impl Iterator<Item = &'a mut OffersState> {
    std::iter::once(&mut search.offers).chain(recent.offers_mut())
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
