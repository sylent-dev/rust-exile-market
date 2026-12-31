//! The application: the session, the settings, the clipboard watching, the price-check
//! hotkey and the price database, and the window built from the components of [`crate::ui`].

mod desk;
mod item_view;
mod leagues;
mod open_lists;
mod overlay_window;

use std::hash::{BuildHasher, RandomState};
use std::time::{Duration, Instant, SystemTime};

use eframe::{App, CreationContext, Frame, Storage};
use egui::{Context, Key, OpenUrl, Ui, ViewportCommand};

use self::desk::{Desk, DeskRequest, DrawnItem, EMPTY_HEIGHT, Surroundings};
use self::open_lists::{OpenList, OpenLists};
use self::overlay_window::OverlayWindow;
use crate::bug_report::{Facts, GameOnlySettings, LogSession, Report, ReportedItem};
use crate::clipboard::{self, ClipboardEvent, ClipboardWatch};
use crate::files;
use crate::filters::Window;
use crate::game_window::{self, GameWindowWatch};
use crate::hotkey::PriceCheckHotkey;
use crate::i18n::{DOWNLOAD_QUOTE_COUNT, Message, Translator};
use crate::item::CopiedItem;
use crate::item_history::kept::HistoryFile;
use crate::league::League;
use crate::market::MarketWatch;
use crate::session::{LeagueChange, PricesState};
use crate::settings::{SettingChange, Settings, SettingsFile};
use crate::trade::Refusal;
use crate::trade::names_watch::ItemNamesWatch;
use crate::trade::search::OfferSearch;
use crate::ui::{
    self, BugReportAction, BugReportPanel, EmptyState, MainTab, MainTabs, MissingPrices,
    PriceDownload, ResizeEdges, SettingsAction, SettingsPanel, SettingsTab, StatusBar, TitleBar,
    TitleBarAction, TradeStatus, WarningBand,
};
use crate::update::{Release, UpdateCheck};

/// The time between two saves of the item history and of the place of the window, that of eframe by
/// default.
const SAVE_INTERVAL: Duration = Duration::from_secs(30);
/// The time from the launch to the first save, which tells the next launch that this one didn't fail
/// with the history: past the names and the prices of the cache, which the items are read again with
/// in the first second.
const FIRST_SAVE_AFTER: Duration = Duration::from_secs(5);

/// What the window shows under the title bar.
#[derive(Debug)]
enum View {
    /// The tabs of the item history and of the market.
    Tabs,
    Settings,
    /// The preview of the bug report, built when it opens.
    BugReport(Box<Report>),
}

impl View {
    /// Opens the settings in place of what the window shows, or closes them: a click on the gear.
    fn toggle_settings(&mut self) {
        *self = match self {
            Self::Settings => Self::Tabs,
            Self::Tabs | Self::BugReport(_) => Self::Settings,
        };
    }

    /// Takes in `event`: a copied item closes the settings and the bug report, and brings its tab
    /// back in place of `tab`, so that the player sees it.
    fn take_in(&mut self, event: &ClipboardEvent, tab: &mut MainTab) {
        match event {
            ClipboardEvent::Copied { .. } => {
                *self = Self::Tabs;
                *tab = MainTab::ItemHistory;
            }
            ClipboardEvent::Unreadable | ClipboardEvent::Readable => {}
        }
    }
}

/// The application between two frames: what the window shows, the settings, and the threads it
/// reads at each frame.
pub struct ExileMarketApp {
    i18n: Translator,
    /// The items copied and what the player did with them.
    desk: Desk,
    /// Where the items copied are kept for the next launch.
    history_file: HistoryFile,
    settings: Settings,
    settings_file: SettingsFile,
    view: View,
    /// The tab of the main window, kept while the settings or the bug report are open.
    main_tab: MainTab,
    /// The tab of the settings, kept while they are closed until the next launch.
    settings_tab: SettingsTab,
    /// The list open over the view, if any.
    lists: OpenLists,
    clipboard: ClipboardWatch,
    /// Ctrl+D copies the item in the game: the copy then arrives through the clipboard, and
    /// opens the window over the game.
    hotkey: PriceCheckHotkey,
    /// Whether Path of Exile 2 is open.
    game_window: GameWindowWatch,
    overlay_window: OverlayWindow,
    market: MarketWatch,
    item_names: ItemNamesWatch,
    /// The searches of the trade site, asked by the player.
    search: OfferSearch,
    /// The sentence shown during the download of the prices of a league, drawn at its start.
    download_quote: Option<(League, usize)>,
    /// The latest release, asked once at launch.
    update_check: UpdateCheck,
    /// A release newer than the running version, once GitHub told it.
    release: Option<Release>,
    /// Its page was opened from the bubble: the bubble is hidden until the next launch.
    release_opened: bool,
}

impl ExileMarketApp {
    /// The application with the settings read from `settings_file`, which the window
    /// already applies.
    #[must_use]
    pub fn new(
        creation: &CreationContext<'_>,
        settings: Settings,
        settings_file: SettingsFile,
    ) -> Self {
        ui::install(&creation.egui_ctx);
        // Each thread wakes the window this way when it has news: the next frame reads them.
        let repaint = || {
            let ctx = creation.egui_ctx.clone();
            move || ctx.request_repaint()
        };
        let mut history_file = HistoryFile::in_state_directory();
        let kept_history = history_file.load();
        let clipboard = ClipboardWatch::start(kept_history.last_copy(), repaint());
        let hotkey = PriceCheckHotkey::start(
            clipboard.copy_marker(),
            settings.hotkey().on,
            settings.hotkey().keys,
            repaint(),
        );
        // The prices of the league of the last session, until the leagues arrive.
        let market = MarketWatch::start(settings.league(), repaint());

        // A refusal of the trade site makes its two threads wait, at the next launch too,
        // which also counts the requests of this one.
        let cache_directory = files::cache_directory();
        let refusal = Refusal::kept_in(cache_directory.clone());
        let mut desk = Desk::new(settings.league());
        desk.restore_history(kept_history);
        Self {
            // The language of the copied items never changes the interface: it only chooses
            // the item names and the trade site.
            i18n: Translator::new(settings.language().language()),
            desk,
            history_file,
            settings,
            settings_file,
            view: View::Tabs,
            main_tab: MainTab::default(),
            settings_tab: SettingsTab::default(),
            lists: OpenLists::default(),
            clipboard,
            hotkey,
            game_window: GameWindowWatch::start(repaint()),
            overlay_window: OverlayWindow::start(repaint()),
            market,
            item_names: ItemNamesWatch::start(refusal.clone(), repaint()),
            search: OfferSearch::start(refusal, cache_directory, repaint()),
            download_quote: None,
            update_check: UpdateCheck::start(repaint()),
            release: None,
            release_opened: false,
        }
    }

    /// Acts on a click of the title bar: moves, minimizes or closes the window, or opens and
    /// closes a view or the list of the leagues.
    fn act_on_title_bar(&mut self, ctx: &Context, action: TitleBarAction) {
        match action {
            TitleBarAction::Move => ctx.send_viewport_cmd(ViewportCommand::StartDrag),
            TitleBarAction::Home => {
                self.view = View::Tabs;
                self.lists.close_all();
            }
            TitleBarAction::Leagues if self.desk.session().leagues().is_some() => {
                self.lists.toggle(OpenList::Leagues);
            }
            // Still a click outside the list of the keys.
            TitleBarAction::Leagues => self.lists.close_all(),
            TitleBarAction::BugReport => {
                if matches!(self.view, View::BugReport(_)) {
                    self.view = View::Tabs;
                    self.lists.close_all();
                } else {
                    self.open_bug_report();
                }
            }
            TitleBarAction::Settings => {
                self.view.toggle_settings();
                self.lists.close_all();
            }
            TitleBarAction::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
            TitleBarAction::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    /// Opens the bug report of what the main window shows now, in place of its content.
    fn open_bug_report(&mut self) {
        self.view = View::BugReport(Box::new(self.new_bug_report()));
        self.lists.close_all();
    }

    /// The bug report of what the main window shows now: the summary, the log of this session or of
    /// the previous one after a crash, and the item it is most likely about.
    fn new_bug_report(&self) -> Report {
        let copied = self.desk.reported_copy();
        let session = self.desk.session();
        let facts = Facts {
            interface: self.i18n.language(),
            items: copied.map(CopiedItem::language),
            league: session.league(),
            always_on_top: self.settings.always_on_top(),
            game: crate::WORKS_WITH_THE_GAME.then(|| GameOnlySettings {
                close_with_game: self.settings.close_with_game(),
                hotkey: self.settings.hotkey(),
            }),
            filter_settings: self.settings.filter_settings(),
            sellers: self.settings.sellers(),
            unread_limits: self.desk.unread_limits(),
        };
        let item = copied.map(|copied| ReportedItem {
            text: copied.text().to_owned(),
            name: self
                .desk
                .reported_item()
                .map(|item| item.name().unwrap_or(item.base_type()).to_owned()),
            is_joined: joins_item(self.main_tab),
        });
        Report::read(&facts, item)
    }

    /// What the player did in the bug report.
    fn act_on_bug_report(&mut self, ctx: &Context, action: BugReportAction) {
        let View::BugReport(report) = &mut self.view else {
            return;
        };
        match action {
            BugReportAction::JoinItem(join) => report.join_item(join),
            BugReportAction::Choose(session) => report.choose(session),
            BugReportAction::Open => {
                log::info!(
                    "Bug report opened on GitHub: {} characters, the item {}, the log of {}",
                    report.address().len(),
                    if report.sends_item() {
                        "joined"
                    } else {
                        "left out"
                    },
                    match report.session() {
                        LogSession::This => "this session",
                        LogSession::Previous => "the previous session",
                    }
                );
                ctx.open_url(OpenUrl::new_tab(report.address()));
            }
            BugReportAction::CopyLog => {
                if let Some(log) = report.whole_log() {
                    report.copy_result(clipboard::write_text(&log));
                }
            }
        }
    }

    /// Applies a change of the settings at once, and saves them.
    fn change_setting(&mut self, ctx: &Context, change: SettingChange) {
        if !self.settings.apply(change) {
            return;
        }
        match change {
            SettingChange::Language(language) => {
                self.i18n = Translator::new(language.language());
            }
            SettingChange::AlwaysOnTop(_) => {
                ctx.send_viewport_cmd(ViewportCommand::WindowLevel(self.settings.window_level()));
            }
            // Read when the game closes, at the next copy of the hotkey, when the window over
            // the game next opens, at each frame by the filters of the item shown, and by the
            // next search.
            SettingChange::CloseWithGame(_)
            | SettingChange::HotkeySearches(_)
            | SettingChange::ClosesWhenCursorMovesAway(_)
            | SettingChange::PseudoTotals(_)
            | SettingChange::CheckedTiers(_)
            | SettingChange::FilterStart(_)
            | SettingChange::Sellers(_) => {}
            SettingChange::HotkeyOn(on) => self.hotkey.turn(on),
            SettingChange::HotkeyKeys(keys) => self.hotkey.change_keys(keys),
        }
        self.settings_file.save(&self.settings);
        // The bands above the settings were drawn with the previous values.
        ctx.request_repaint();
    }

    /// The warnings of the band under the title bar, given the state of the prices.
    fn warnings(&self, prices: PricesState) -> Vec<String> {
        let mut warnings = Vec::new();
        if !self.desk.session().is_clipboard_readable() {
            warnings.push(self.i18n.text(Message::ClipboardUnreadable));
        }
        match prices {
            PricesState::Unavailable(failure) => {
                warnings.push(self.i18n.prices_unavailable(failure));
            }
            PricesState::Known {
                age,
                failure: Some(failure),
            } => warnings.push(self.i18n.prices_failed(failure, &self.i18n.age(age))),
            PricesState::Downloading { .. } | PricesState::Known { failure: None, .. } => {}
        }
        warnings
    }

    /// Acts on what a tab or the window over the game asks of the application: a search to send, or
    /// the bug report, which the hint of a failed search opens, in the main window alone.
    fn act_on_request(&mut self, request: Option<DeskRequest>) {
        match request {
            Some(DeskRequest::Search(order)) => self.search.order(order),
            Some(DeskRequest::BugReport) => self.open_bug_report(),
            None => {}
        }
    }

    /// The window over the game: its status bar, with the league of the item, and the item.
    fn show_overlay(&mut self, ctx: &Context, around: Surroundings, trade: TradeStatus) {
        let page = ItemPage::of(&self.i18n, &self.hotkey, self.download_quote.as_ref());
        let request = self
            .overlay_window
            .show(ctx, &mut self.desk, |ui, desk, keyboard| {
                StatusBar::sources(page.i18n, around.prices, trade)
                    .league(desk.session().league())
                    .keyboard(keyboard)
                    .show(ui);
                page.show(ui, desk, around)
            });
        self.act_on_request(request);
    }

    /// Draws the edges that resize the window and the title bar, acts on a click of the title
    /// bar, and gives it.
    fn show_title_bar(&mut self, ui: &mut Ui) -> Option<TitleBarAction> {
        if let Some(direction) = ResizeEdges::show(ui.ctx()) {
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
        let action = TitleBar::new(self.desk.session().league(), &self.i18n)
            .leagues_known(self.desk.session().leagues().is_some())
            .settings_open(matches!(self.view, View::Settings))
            .bug_report_open(matches!(self.view, View::BugReport(_)))
            .leagues_open(self.lists.is_open(OpenList::Leagues))
            .show(ui);
        if let Some(action) = action {
            self.act_on_title_bar(ui.ctx(), action);
        }
        action
    }

    /// Draws the view of the main window, `main` around it: the tab shown, the settings or the bug
    /// report.
    fn show_view(&mut self, ui: &mut Ui, main: Surroundings) {
        match &self.view {
            View::Tabs => {
                let tabs = MainTabs {
                    shown: self.main_tab,
                    i18n: &self.i18n,
                };
                self.main_tab = tabs.show(ui).unwrap_or(self.main_tab);
                // Each tab keeps its own scroll.
                let request = ui
                    .push_id(self.main_tab, |ui| self.show_main_tab(ui, main))
                    .inner;
                self.act_on_request(request);
            }
            View::Settings => {
                let action = SettingsPanel::new(&self.settings, &self.i18n, self.hotkey.state())
                    .tab(self.settings_tab)
                    .held_keys(self.hotkey.shortcut())
                    .keys_open(self.lists.is_open(OpenList::Keys))
                    .show(ui);
                if let Some(SettingsAction::Show(tab)) = action {
                    self.settings_tab = tab;
                }
                if let Some(change) = action.and_then(|action| self.lists.settings(action)) {
                    self.change_setting(ui.ctx(), change);
                }
            }
            View::BugReport(report) => {
                if let Some(action) = BugReportPanel::new(report, &self.i18n).show(ui) {
                    self.act_on_bug_report(ui.ctx(), action);
                }
            }
        }
    }

    /// Draws the content of the tab shown; what it asks of the application.
    fn show_main_tab(&mut self, ui: &mut Ui, main: Surroundings) -> Option<DeskRequest> {
        let quote = self.download_quote.as_ref();
        match self.main_tab {
            MainTab::ItemHistory => {
                let page = ItemPage::of(&self.i18n, &self.hotkey, quote);
                page.show(ui, &mut self.desk, main).request
            }
            MainTab::Market => {
                let missing = missing_prices(main.prices, quote, &self.i18n);
                self.desk.show_market(ui, &self.i18n, missing)
            }
        }
    }

    /// Lets go of what the views no longer shown kept: the list of the keys and the scroll of
    /// the settings, and the number of a field of the main window no longer edited, settled.
    fn forget_hidden_views(&mut self, ctx: &Context) {
        if !matches!(self.view, View::Settings) {
            self.lists.settings_closed();
            SettingsPanel::forget(ctx);
        }
        // No field of the main window edited, or its field no longer drawn (the settings
        // opened): its number settled, again when leaving it settled it already.
        if !ctx.text_edit_focused() {
            self.desk.settle_edited(Window::Main);
        }
    }

    /// Takes in an event of the clipboard watching, received at `now`: an item copied opens the
    /// window over the game when the hotkey copied it, closes the settings and the bug report,
    /// and has its first search sent when the desk starts it.
    fn apply_clipboard_event(&mut self, event: ClipboardEvent, now: Instant) {
        if let ClipboardEvent::Copied { hotkey, .. } = &event {
            self.overlay_window
                .copied(*hotkey, self.settings.overlay_closing());
        }
        self.view.take_in(&event, &mut self.main_tab);
        let order = self.desk.apply_clipboard_event(event, now, &self.settings);
        if let Some(order) = order {
            self.search.order(order);
        }
    }

    /// Takes in what the player copied and did in the game since the last frame, read at `now`:
    /// the items, the presses of the hotkey, the pointer, the windows of the game; opens and
    /// closes the window over the game with them, and quits with the game when asked.
    fn follow_the_game(&mut self, ctx: &Context, now: Instant) {
        // In this order, so that each comes after what happened before it: the events of the
        // clipboard read so far; then the foreground window of Windows, so that the game left
        // it tells is read in this frame, after the presses told before it; then these
        // presses and the clicks, and only then the items; last the windows of the game gone,
        // which close the window over the game these items opened: a game takes far longer
        // than a frame to open again.
        let mut events = Vec::new();
        self.clipboard.receive(|event| events.push(event));
        let main_focused = ctx.input(|input| input.viewport().focused.unwrap_or(false));
        self.hotkey.follow_game(main_focused);
        self.overlay_window.receive(&mut self.hotkey, now);
        for event in events {
            self.apply_clipboard_event(event, now);
        }
        let game_changes = self.game_window.follow(now);
        if closes_the_window_over_the_game(&game_changes) {
            self.overlay_window.game_left();
        }
        self.overlay_window.follow(ctx, &mut self.hotkey, now);
        if quits_with_the_game(&game_changes, &self.settings) {
            log::info!("Closing with the game");
            // As the Close of the title bar: eframe saves the window on the way out.
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if let Some(wait) = self.game_window.next_check(now) {
            ctx.request_repaint_after(wait);
        }
    }
}

impl App for ExileMarketApp {
    /// Takes in what happened since the last frame; `ui` draws the session, and takes in the
    /// clicks of the components it draws.
    fn logic(&mut self, ctx: &Context, _frame: &mut Frame) {
        let now = Instant::now();
        if self.history_file.is_loading() {
            // eframe saves at a frame only.
            ctx.request_repaint_after(FIRST_SAVE_AFTER);
        }
        self.follow_the_game(ctx, now);
        if self
            .search
            .receive(|event| self.desk.apply_search_event(event, SystemTime::now()))
        {
            self.desk.search_thread_lost(SystemTime::now());
        }
        let mut shown = None;
        self.market.receive(|event| {
            let closed = self.settings.closed_new_leagues();
            if let Some(LeagueChange::Shown(league)) = self.desk.apply_market(event, closed) {
                shown = Some(league);
            }
        });
        if let Some(league) = shown
            && self.settings.set_league(&league)
        {
            self.settings_file.save(&self.settings);
        }
        // The league shown at the first launch, or after the end of a league.
        self.market.price(self.desk.session().league());
        self.update_check
            .receive(|release| self.release = Some(release));
        self.settle_closed_update();
        self.item_names
            .receive(|names| self.desk.apply_item_names(names));
        // Escape closes what is on top: a list, then the settings or the bug report.
        if ctx.input(|input| input.key_pressed(Key::Escape))
            && !self.lists.escape()
            && !matches!(self.view, View::Tabs)
        {
            self.view = View::Tabs;
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        let ctx = ui.ctx().clone();
        // The panels on the edges come first, so that the central one takes what remains.
        let title_bar_action = self.show_title_bar(ui);
        self.league_overlays(&ctx, title_bar_action);
        let session = self.desk.session();
        let prices = session.prices_state(SystemTime::now());
        self.download_quote = next_quote(
            self.download_quote.take(),
            prices,
            session.league(),
            random_quote,
        );
        WarningBand::new(self.warnings(prices)).show(ui);
        let trade = self.desk.trade_status(Instant::now(), SystemTime::now());
        request_repaints(&ctx, prices, trade);
        match self.view {
            View::Tabs | View::BugReport(_) => {
                StatusBar::sources(&self.i18n, prices, trade).show(ui);
            }
            View::Settings => StatusBar::author(&self.i18n, self.release.as_ref()).show(ui),
        }
        let main = Surroundings {
            prices,
            // Taken once for both windows.
            to_top: self.desk.take_scroll_to_top(),
            window: Window::Main,
            filter_settings: self.settings.filter_settings(),
            sellers: self.settings.sellers(),
            hotkey_searches: self.settings.hotkey_searches(),
        };
        self.show_overlay(
            &ctx,
            Surroundings {
                window: Window::OverTheGame,
                ..main
            },
            trade,
        );
        // Another item copied leaves the field the player was in, its number already settled,
        // so that the caret doesn't go on in the same field of that item.
        if main.to_top && ctx.text_edit_focused() {
            ctx.memory_mut(egui::Memory::stop_text_input);
        }
        self.show_view(ui, main);
        // Once the view is drawn: it may have changed (the hint of a failed search opens the bug
        // report), and the focus of its field is known.
        self.forget_hidden_views(&ctx);
    }

    /// Keeps the item history, when eframe keeps the place of the window: at the first frame after
    /// [`Self::auto_save_interval`], and at the end.
    fn save(&mut self, _storage: &mut dyn Storage) {
        self.history_file.save(self.desk.history_to_keep());
    }

    fn auto_save_interval(&self) -> Duration {
        if self.history_file.is_loading() {
            FIRST_SAVE_AFTER
        } else {
            SAVE_INTERVAL
        }
    }

    /// eframe only keeps the size and the position of the window: the state of the widgets
    /// starts again at each launch.
    fn persist_egui_memory(&self) -> bool {
        false
    }
}

/// What the drawing of the item reads of the application, beside the desk.
#[derive(Clone, Copy)]
struct ItemPage<'a> {
    i18n: &'a Translator,
    /// For the empty state, which tells the hotkey.
    hotkey: &'a PriceCheckHotkey,
    /// The sentence shown during the download of the prices of a league.
    download_quote: Option<&'a (League, usize)>,
}

impl<'a> ItemPage<'a> {
    /// What the drawing of the item reads, from the translator, the `hotkey` and the sentence of
    /// the download, if one is under way.
    fn of(
        i18n: &'a Translator,
        hotkey: &'a PriceCheckHotkey,
        download_quote: Option<&'a (League, usize)>,
    ) -> Self {
        Self {
            i18n,
            hotkey,
            download_quote,
        }
    }

    /// Draws what the window shows of the items of `desk`, or the empty state before the first one:
    /// its height, which sizes the window over the game, and what the item asks of the application.
    fn show(self, ui: &mut Ui, desk: &mut Desk, around: Surroundings) -> DrawnItem {
        if let Some(drawn) = desk.show(ui, self.i18n, around) {
            return drawn;
        }
        // The invitation to copy an item would be wrong while no price is known.
        if let Some(download) = download(around.prices, self.download_quote) {
            download.show(ui, self.i18n);
        } else {
            EmptyState::new(self.i18n, self.hotkey.state(), self.hotkey.shortcut()).show(ui);
        }
        DrawnItem {
            height: EMPTY_HEIGHT,
            request: None,
        }
    }
}

/// The download of the `prices` of a league, while it is under way, with its `quote`.
fn download(prices: PricesState, quote: Option<&(League, usize)>) -> Option<PriceDownload<'_>> {
    let PricesState::Downloading { progress } = prices else {
        return None;
    };
    let (league, quote) = quote?;
    Some(PriceDownload {
        league: league.name(),
        progress,
        quote: *quote,
    })
}

/// What takes the place of the market until the `prices` of the league are known: their download,
/// with its `quote`, or why they aren't, in the words of `i18n`.
fn missing_prices<'a>(
    prices: PricesState,
    quote: Option<&'a (League, usize)>,
    i18n: &Translator,
) -> Option<MissingPrices<'a>> {
    if let Some(download) = download(prices, quote) {
        return Some(MissingPrices::Downloading(download));
    }
    let why = match prices {
        PricesState::Known { .. } => return None,
        PricesState::Unavailable(failure) => i18n.prices_unavailable(failure),
        // Before the league is known, at the first launch.
        PricesState::Downloading { .. } => i18n.text(Message::PricesDownloadingNoLeague),
    };
    Some(MissingPrices::Why(why))
}

/// Asks for the window to be drawn again when what it shows changes with the time, without an
/// event: the age of the prices, the age of the last search, or the countdown of the long wait.
fn request_repaints(ctx: &Context, prices: PricesState, trade: TradeStatus) {
    if let PricesState::Known { age, .. } = prices {
        ctx.request_repaint_after(ui::until_next_minute(age));
    }
    match trade {
        TradeStatus::Searched(age) => ctx.request_repaint_after(ui::until_next_minute(age)),
        // The countdown of the long wait changes every second.
        TradeStatus::Waiting(_) => ctx.request_repaint_after(Duration::from_secs(1)),
        TradeStatus::Idle => {}
    }
}

/// The sentence shown while the prices of `league` download, given the `previous` one: one per
/// download, kept for the same league and drawn by `draw` for another; none once the prices are
/// known or can't be read, nor without a league.
fn next_quote(
    previous: Option<(League, usize)>,
    prices: PricesState,
    league: Option<&League>,
    draw: impl FnOnce() -> usize,
) -> Option<(League, usize)> {
    let (PricesState::Downloading { .. }, Some(league)) = (prices, league) else {
        return None;
    };
    Some(
        previous
            .filter(|(drawn, _)| drawn == league)
            .unwrap_or_else(|| (league.clone(), draw())),
    )
}

/// A sentence of the download of the prices, drawn at random.
fn random_quote() -> usize {
    // Each `RandomState` has its own keys: enough to draw a sentence.
    let [byte, ..] = RandomState::new().hash_one(()).to_le_bytes();
    usize::from(byte) % DOWNLOAD_QUOTE_COUNT
}

/// Whether a bug report opened on `tab` joins the item at once: the market doesn't show it, and what
/// goes wrong there has nothing to do with it.
fn joins_item(tab: MainTab) -> bool {
    match tab {
        MainTab::ItemHistory => true,
        MainTab::Market => false,
    }
}

/// Whether the `changes` of the game close the window over the game: once its windows are gone,
/// even for a moment, whatever the changes around it.
fn closes_the_window_over_the_game(changes: &[game_window::Change]) -> bool {
    changes.contains(&game_window::Change::Gone)
}

/// Whether the application quits after the `changes` of the game: when the last one is its
/// closing, and the player checked Close with the game.
fn quits_with_the_game(changes: &[game_window::Change], settings: &Settings) -> bool {
    settings.close_with_game() && changes.last() == Some(&game_window::Change::Closed)
}

#[cfg(test)]
mod tests;
