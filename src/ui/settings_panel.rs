//! The settings, in place of the content of the window, in two tabs by topic. General: the
//! language; under Game, always on top and close with the game; the price-check hotkey. Search:
//! under Offers, their search on the hotkey and the sellers searched; under Filters, the pseudo
//! totals, the tiers of the modifiers of a rare item that start checked and the share of the
//! values of an item its filters start at. A setting goes to General only when it has no topic of
//! its own (`specs.md`, Settings). At the bottom of each tab, the disclaimer. Close with the game,
//! the hotkey and its search show only where the application works with the game
//! ([`crate::WORKS_WITH_THE_GAME`]).

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, CentralPanel, Frame, Label, Layout, RichText, ScrollArea, Sense, Ui, UiBuilder, Vec2,
    vec2,
};

use super::hotkey_list::{self, HotkeyList, HotkeyListAction, KEYS_BUTTON_HEIGHT, KeysButton};
use super::keys::{self, Emphasis};
use super::scroll;
use super::theme::{color, size, text};
use super::widgets::{self, Mark, Pill, PillLabel};
use crate::hotkey::{HotkeyState, Shortcut};
use crate::i18n::{Message, Translator};
use crate::settings::{
    CheckedTiers, FilterStart, LanguageSetting, PseudoTotals, SettingChange, Settings,
};
use crate::trade::query::Sellers;

/// The space above and under the settings of a tab.
const PADDING_Y: f32 = 12.0;
/// The space above the first group of a tab, besides [`PADDING_Y`].
const FIRST_GROUP_GAP: f32 = 4.0;
// The spaces below give each row the place it has in the mock-up, whose lines of text aren't as
// high as those of egui: the places measured there on 2026-12-25 are in the tests.
/// The space above the title of a setting whose choices are under it (the sellers, the tiers
/// checked, the share the filters start at), under the line of the setting before it (mock-up
/// section "Seller status (22s)", S1).
const TITLED_SETTING_GAP: f32 = 17.0;
/// The space above the line over each group but the first (mock-up section "Seller status
/// (22s)", the labels D).
const GROUP_LINE_GAP: f32 = 7.0;
/// The space between the line over a group and its label (the same mock-up section).
const LINE_TO_LABEL: f32 = 14.0;
/// The thickness of the line over each group but the first.
const GROUP_LINE_THICKNESS: f32 = 1.0;
/// The height of the label of a group: that of its font, without the room egui keeps above and
/// under the letters.
const GROUP_LABEL_HEIGHT: f32 = 12.0;
/// The space under the label of a group, and between the title of a setting, its choices and the
/// line under them.
const CHOICE_GAP: f32 = 6.0;
/// The space between two radios.
const RADIO_GAP: f32 = 7.0;
/// The space above the second row of a checkbox of a group, closer than the groups (mock-up
/// section "Close with the game (20a1)").
const CHECK_ROW_GAP: f32 = 13.0;
/// The space between the title of a checkbox and its line under it (the same mock-up section).
const LINE_GAP: f32 = 1.0;
/// The height of each line of the text under the title of a checkbox (the same mock-up section).
const LINE_HEIGHT: f32 = 15.0;
/// The space above the disclaimer, at the bottom of the settings (the mock-up, `.disclaimer`).
const DISCLAIMER_GAP: f32 = 22.0;

/// The texts of a row of a checkbox: its title, and the line under it that says what it does.
struct CheckRow {
    title: Message,
    line: Message,
}

const ALWAYS_ON_TOP: CheckRow = CheckRow {
    title: Message::SettingsAlwaysOnTop,
    line: Message::SettingsAlwaysOnTopHelp,
};

const CLOSE_WITH_GAME: CheckRow = CheckRow {
    title: Message::SettingsCloseWithGame,
    line: Message::SettingsCloseWithGameHelp,
};

const CLOSE_WHEN_CURSOR_MOVES_AWAY: CheckRow = CheckRow {
    title: Message::SettingsCloseWhenCursorMovesAway,
    line: Message::SettingsCloseWhenCursorMovesAwayHelp,
};

const SEARCH_ON_HOTKEY: CheckRow = CheckRow {
    title: Message::SettingsSearchOnHotkey,
    line: Message::SettingsSearchOnHotkeyHelp,
};

const PSEUDO_TOTALS: CheckRow = CheckRow {
    title: Message::SettingsPseudoTotals,
    line: Message::SettingsPseudoTotalsHelp,
};

/// A tab of the settings.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsTab {
    /// The language, the game and the hotkey, which have no topic of their own.
    #[default]
    General,
    /// The offers searched and the filters an item starts with.
    Search,
}

impl SettingsTab {
    /// The tabs, in their order.
    const ALL: [Self; 2] = [Self::General, Self::Search];

    /// Its place in [`Self::ALL`], from 0.
    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|&tab| tab == self)
            .expect("every tab is in `ALL`")
    }

    /// The name of the tab.
    fn name(self) -> Message {
        match self {
            Self::General => Message::SettingsGeneral,
            Self::Search => Message::SettingsSearch,
        }
    }
}

/// What the player did in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
    /// Clicked another tab.
    Show(SettingsTab),
    Change(SettingChange),
    /// Opened or closed the list of the keys of the hotkey, with its button.
    ToggleKeys,
    /// Clicked outside the open list of the keys.
    CloseKeys,
}

/// The settings, in place of the item: their tabs, and the groups of the one shown.
pub struct SettingsPanel<'a> {
    settings: &'a Settings,
    tab: SettingsTab,
    i18n: &'a Translator,
    hotkey: HotkeyState,
    /// The keys the hotkey holds, which the line of the key taken names: those of the settings,
    /// unless the previous ones couldn't be released (until another choice of keys or the next
    /// launch).
    held: Shortcut,
    keys_open: bool,
}

impl<'a> SettingsPanel<'a> {
    /// The settings, on their first tab, with what the price-check `hotkey` does now; its group,
    /// Close with the game and the search on the hotkey are drawn only on a system where the
    /// application works with the game.
    #[must_use]
    pub fn new(settings: &'a Settings, i18n: &'a Translator, hotkey: HotkeyState) -> Self {
        Self {
            settings,
            tab: SettingsTab::default(),
            i18n,
            hotkey,
            held: settings.hotkey().keys,
            keys_open: false,
        }
    }

    /// The tab shown.
    #[must_use]
    pub fn tab(mut self, tab: SettingsTab) -> Self {
        self.tab = tab;
        self
    }

    /// The keys the hotkey holds, when they aren't those of the settings.
    #[must_use]
    pub fn held_keys(mut self, keys: Shortcut) -> Self {
        self.held = keys;
        self
    }

    /// Opens the list of the keys of the hotkey under its button.
    #[must_use]
    pub fn keys_open(mut self, open: bool) -> Self {
        self.keys_open = open;
        self
    }

    /// The settings no longer drawn: they open again as a tab just clicked, at its top.
    pub fn forget(ctx: &egui::Context) {
        ctx.data_mut(|data| data.remove::<SettingsTab>(drawn_tab_id()));
    }

    /// Draws the tabs, then the settings of the one shown; what the player did, if anything. In
    /// a window too low for them, the settings scroll under their tabs, like the bug report,
    /// from the top at each opening and at each change of tab.
    pub fn show(self, ui: &mut Ui) -> Option<SettingsAction> {
        let is_new = ui.data_mut(|data| {
            let drawn_before = data.get_temp(drawn_tab_id());
            data.insert_temp(drawn_tab_id(), self.tab);
            drawn_before != Some(self.tab)
        });
        if is_new {
            // Left while its list was open or closing: it doesn't fade out when it is drawn again.
            hotkey_list::forget(ui.ctx());
        }
        CentralPanel::no_frame()
            .frame(Frame::NONE.fill(color::BAND_B))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let tab = self.tabs(ui).map(SettingsAction::Show);
                let mut area = ScrollArea::vertical()
                    .id_salt("settings")
                    .auto_shrink(false);
                if is_new {
                    area = area.vertical_scroll_offset(0.0);
                }
                let action = scroll(ui, area, |ui| {
                    Frame::NONE
                        .inner_margin(vec2(size::BAND_PADDING, PADDING_Y))
                        .show(ui, |ui| {
                            // The ids of a tab are its own: the focus of the keyboard on a row
                            // doesn't go to the row of the same rank in the other tab.
                            ui.push_id(self.tab, |ui| self.content(ui)).inner
                        })
                        .inner
                })
                .inner;
                // The click on a tab wins over the click outside the list of the keys, which it
                // closes too.
                tab.or(action)
            })
            .inner
    }

    /// The tabs, by name; the one clicked, if another one.
    fn tabs(&self, ui: &mut Ui) -> Option<SettingsTab> {
        let names = SettingsTab::ALL.map(|tab| self.i18n.text(tab.name()));
        widgets::tabs(
            ui,
            ui.make_persistent_id("settings-tabs"),
            &names.each_ref().map(String::as_str),
            self.tab.index(),
        )
        .map(|index| SettingsTab::ALL[index])
    }

    /// The settings of the tab shown, over the disclaimer; what the player did, if anything.
    fn content(&self, ui: &mut Ui) -> Option<SettingsAction> {
        let action = match self.tab {
            SettingsTab::General => self.general(ui),
            SettingsTab::Search => self.search(ui).map(SettingsAction::Change),
        };
        self.disclaimer(ui);
        action
    }

    /// The tab General: the language, then what the application does with the game.
    fn general(&self, ui: &mut Ui) -> Option<SettingsAction> {
        let language = self.language(ui);
        let game = self.game(ui);
        let hotkey = crate::WORKS_WITH_THE_GAME
            .then(|| self.hotkey(ui))
            .flatten();
        // A change wins over the click outside the list of the keys, which it closes too.
        language.or(game).map(SettingsAction::Change).or(hotkey)
    }

    /// The tab Search: the offers searched, then the filters an item starts with.
    fn search(&self, ui: &mut Ui) -> Option<SettingChange> {
        let offers = self.offers(ui);
        let filters = self.filters(ui);
        offers.or(filters)
    }

    /// The label of the first group of a tab.
    fn first_group_label(&self, ui: &mut Ui, message: Message) {
        ui.add_space(FIRST_GROUP_GAP);
        self.group_title(ui, message);
    }

    /// The label of a group after another, under a line that sets the groups apart.
    fn group_label(&self, ui: &mut Ui, message: Message) {
        ui.add_space(GROUP_LINE_GAP);
        let (line, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), GROUP_LINE_THICKNESS),
            Sense::hover(),
        );
        ui.painter().rect_filled(line, 0.0, color::CONTROL_LINE);
        ui.add_space(LINE_TO_LABEL);
        self.group_title(ui, message);
    }

    /// The label of a group, in capitals in the color of the text, so that the groups stand
    /// out, and the space under it.
    fn group_title(&self, ui: &mut Ui, message: Message) {
        let galley = widgets::spaced_line(
            ui,
            self.i18n.text(message).to_uppercase(),
            text::group_label(),
            text::LABEL_LETTER_SPACING,
        );
        let size = vec2(galley.size().x, GROUP_LABEL_HEIGHT);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let top_left = rect.center() - galley.size() / 2.0;
        ui.painter().galley(top_left, galley, color::TEXT);
        ui.add_space(CHOICE_GAP);
    }

    /// The group of the language, a radio for each language; the one clicked, if any.
    fn language(&self, ui: &mut Ui) -> Option<SettingChange> {
        self.first_group_label(ui, Message::SettingsLanguage);
        let name = |setting| match setting {
            LanguageSetting::System => Message::LanguageSystem,
            LanguageSetting::English => Message::LanguageEnglish,
            LanguageSetting::French => Message::LanguageFrench,
        };
        let choices = LanguageSetting::ALL.map(|setting| (setting, name(setting)));
        self.radios(ui, choices, self.settings.language())
            .map(SettingChange::Language)
    }

    /// A radio for each of the `choices`, with its name, the one `chosen` selected; the choice
    /// clicked, if any.
    fn radios<T: Copy + PartialEq>(
        &self,
        ui: &mut Ui,
        choices: impl IntoIterator<Item = (T, Message)>,
        chosen: T,
    ) -> Option<T> {
        let mut clicked = None;
        for (index, (choice, name)) in choices.into_iter().enumerate() {
            if index > 0 {
                ui.add_space(RADIO_GAP);
            }
            let mark = Mark::Radio {
                selected: choice == chosen,
            };
            if widgets::choice(ui, mark, &self.i18n.text(name)).clicked() {
                clicked = Some(choice);
            }
        }
        clicked
    }

    /// The group Game: Always on top, then Close with the game on a system where the application
    /// works with the game.
    fn game(&self, ui: &mut Ui) -> Option<SettingChange> {
        self.group_label(ui, Message::SettingsGame);
        let on_top = self.settings.always_on_top();
        let always_on_top = self
            .check_row(ui, on_top, &ALWAYS_ON_TOP)
            .then_some(SettingChange::AlwaysOnTop(!on_top));
        let close_with_game = crate::WORKS_WITH_THE_GAME
            .then(|| {
                ui.add_space(CHECK_ROW_GAP);
                let close = self.settings.close_with_game();
                self.check_row(ui, close, &CLOSE_WITH_GAME)
                    .then_some(SettingChange::CloseWithGame(!close))
            })
            .flatten();
        always_on_top.or(close_with_game)
    }

    /// The group Offers: their search on the hotkey, on a system where the application works
    /// with the game, then the sellers searched.
    fn offers(&self, ui: &mut Ui) -> Option<SettingChange> {
        self.first_group_label(ui, Message::SettingsOffers);
        let on_hotkey = crate::WORKS_WITH_THE_GAME
            .then(|| {
                let searches = self.settings.hotkey().searches;
                let clicked = self.check_row(ui, searches, &SEARCH_ON_HOTKEY);
                ui.add_space(TITLED_SETTING_GAP);
                clicked.then_some(SettingChange::HotkeySearches(!searches))
            })
            .flatten();
        let sellers = self.sellers(ui).map(SettingChange::Sellers);
        on_hotkey.or(sellers)
    }

    /// The group Filters, those an item starts with: the pseudo totals shown or hidden, the
    /// tiers of a rare checked, then the share the filters start at.
    fn filters(&self, ui: &mut Ui) -> Option<SettingChange> {
        self.group_label(ui, Message::SettingsFilters);
        let shown = self.settings.pseudo_totals() == PseudoTotals::Shown;
        let toggled = if shown {
            PseudoTotals::Hidden
        } else {
            PseudoTotals::Shown
        };
        let pseudo_totals = self
            .check_row(ui, shown, &PSEUDO_TOTALS)
            .then_some(SettingChange::PseudoTotals(toggled));
        ui.add_space(TITLED_SETTING_GAP);
        let checked_tiers = self.checked_tiers(ui).map(SettingChange::CheckedTiers);
        ui.add_space(TITLED_SETTING_GAP);
        let filter_start = self.filter_start(ui).map(SettingChange::FilterStart);
        pseudo_totals.or(checked_tiers).or(filter_start)
    }

    /// The title of a setting whose choices are under it, and the space under it.
    fn setting_title(&self, ui: &mut Ui, title: Message) {
        ui.label(
            RichText::new(self.i18n.text(title))
                .font(text::body())
                .color(color::TEXT),
        );
        ui.add_space(CHOICE_GAP);
    }

    /// The line under the choices of a setting, `line`, in faint text.
    fn line_under_choices(&self, ui: &mut Ui, line: Message) {
        ui.add_space(CHOICE_GAP);
        ui.add(Label::new(faint_line(self.i18n.text(line))).wrap());
    }

    /// The tiers of the modifiers of a rare item that start checked: its title, a pill for each
    /// choice on one row, then the line under them, which says what the pill chosen does
    /// (mock-up section "Rare lines checked from a tier (20d)", 1); the choice clicked, if
    /// another one.
    fn checked_tiers(&self, ui: &mut Ui) -> Option<CheckedTiers> {
        self.setting_title(ui, Message::SettingsCheckedTiers);
        let clicked = self.checked_tiers_pills(ui);
        let chosen = self.settings.filter_settings().checked_tiers;
        self.line_under_choices(ui, checked_tiers_help(chosen));
        clicked
    }

    /// The pills of the tiers of a rare checked at first, on one row, the one of the settings
    /// white; the choice clicked, if another one.
    fn checked_tiers_pills(&self, ui: &mut Ui) -> Option<CheckedTiers> {
        let chosen = self.settings.filter_settings().checked_tiers;
        let none = self.i18n.text(Message::SettingsCheckedTiersNone);
        let spoken = CheckedTiers::ALL.map(|tiers| checked_tiers_spoken(tiers, self.i18n));
        let pills: [Pill<'_>; 4] = std::array::from_fn(|index| Pill {
            label: checked_tiers_label(CheckedTiers::ALL[index], &none),
            spoken: &spoken[index],
        });
        let clicked = widgets::pill_row(
            ui,
            ui.make_persistent_id("checked-tiers"),
            &pills,
            chosen.index(),
        );
        clicked.map(|index| CheckedTiers::ALL[index])
    }

    /// The share of the values of an item its filters start at: its title, a pill for each
    /// share on one row, then the line under them, which says what the share chosen costs
    /// (mock-up section "Filter start values (22y)", F2); the share clicked, if another one.
    fn filter_start(&self, ui: &mut Ui) -> Option<FilterStart> {
        self.setting_title(ui, Message::SettingsFilterStart);
        let clicked = self.filter_start_pills(ui);
        let chosen = self.settings.filter_settings().start;
        self.line_under_choices(ui, filter_start_help(chosen));
        clicked
    }

    /// The pills of the share the filters start at, on one row, the one of the settings white;
    /// the share clicked, if another one.
    fn filter_start_pills(&self, ui: &mut Ui) -> Option<FilterStart> {
        let chosen = self.settings.filter_settings().start;
        let labels = FilterStart::ALL.map(|start| {
            let share = start.percent();
            (
                self.i18n.filter_start_share(share),
                self.i18n.filter_start_spoken(share),
            )
        });
        let pills = labels.each_ref().map(|(label, spoken)| Pill {
            label: PillLabel::Text(label),
            spoken,
        });
        let clicked = widgets::pill_row(
            ui,
            ui.make_persistent_id("filter-start"),
            &pills,
            chosen.index(),
        );
        clicked.map(|index| FilterStart::ALL[index])
    }

    /// The sellers searched: their title, a radio for each choice, then the line under them,
    /// from the left edge of the settings (mock-up section "Seller status (22s)", S1).
    fn sellers(&self, ui: &mut Ui) -> Option<Sellers> {
        self.setting_title(ui, Message::SettingsSellers);
        let name = |sellers| match sellers {
            Sellers::InstantBuyoutAndInPerson => Message::SettingsSellersBoth,
            Sellers::InstantBuyout => Message::SettingsSellersInstantBuyout,
            Sellers::InPerson => Message::SettingsSellersInPerson,
        };
        let choices = Sellers::ALL.map(|sellers| (sellers, name(sellers)));
        let clicked = self.radios(ui, choices, self.settings.sellers());
        self.line_under_choices(ui, Message::SettingsSellersHelp);
        clicked
    }

    /// A row of a checkbox: the checkbox and the title of `row`, then its line under the title;
    /// whether it was clicked.
    fn check_row(&self, ui: &mut Ui, checked: bool, row: &CheckRow) -> bool {
        let title = self.i18n.text(row.title);
        let clicked = widgets::choice(ui, Mark::Check { checked }, &title).clicked();
        line_under_title(ui, faint_line(self.i18n.text(row.line)));
        clicked
    }

    /// The price-check hotkey: its checkbox, the button of its keys on the right of the row and
    /// their list under it, then a line under its title, what it does, or in the color of the
    /// warnings that its key is taken; under it, whether its window closes when the pointer
    /// moves away.
    fn hotkey(&self, ui: &mut Ui) -> Option<SettingsAction> {
        self.group_label(ui, Message::SettingsHotkey);
        let on = self.settings.hotkey().on;
        let shortcut = self.settings.hotkey().keys;
        let hotkey = keys::joined(&keys::named(&shortcut.keys(), self.i18n));
        let label = self.i18n.text(Message::SettingsHotkeyPriceCheck);
        let (checked, button) = ui
            .horizontal(|ui| {
                // The checkbox and the button, higher, on one middle.
                ui.set_min_height(KEYS_BUTTON_HEIGHT);
                let checked = widgets::choice(ui, Mark::Check { checked: on }, &label).clicked();
                let button = ui
                    .with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let tooltip = self.i18n.text(Message::SettingsHotkeyChange);
                        KeysButton {
                            keys: &hotkey,
                            is_on: on,
                            is_open: self.keys_open,
                            tooltip: &tooltip,
                        }
                        .show(ui)
                    })
                    .inner;
                (checked, button)
            })
            .inner;
        let list = HotkeyList::new(shortcut, self.i18n).show(ui.ctx(), &button, self.keys_open);
        let line = if self.hotkey == HotkeyState::Taken {
            let held = keys::joined(&keys::named(&self.held.keys(), self.i18n));
            let copy = keys::joined(&keys::COPY);
            keys::two_lines(
                &self.i18n.hotkey_taken(&held),
                &self.i18n.hotkey_taken_settings(&copy),
                &Emphasis {
                    strong: &[&held, &copy],
                    regular: TextFormat::simple(text::small(), color::WARNING),
                    bold: TextFormat::simple(text::small_strong(), color::WARNING),
                },
            )
        } else {
            faint_line(self.i18n.text(Message::SettingsHotkeyHelp))
        };
        line_under_title(ui, line);
        ui.add_space(CHECK_ROW_GAP);
        let closes = self.settings.hotkey().closes_when_cursor_moves_away;
        let closing = self
            .check_row(ui, closes, &CLOSE_WHEN_CURSOR_MOVES_AWAY)
            .then_some(SettingChange::ClosesWhenCursorMovesAway(!closes));
        let turned = checked.then_some(SettingChange::HotkeyOn(!on));
        hotkey_action(turned.or(closing), button.clicked(), list)
    }

    /// The disclaimer at the bottom of the settings, small and faint.
    fn disclaimer(&self, ui: &mut Ui) {
        ui.add_space(DISCLAIMER_GAP);
        ui.add(
            Label::new(
                RichText::new(self.i18n.text(Message::Disclaimer))
                    .font(text::small())
                    .color(color::FAINT),
            )
            .wrap(),
        );
    }
}

/// The line under the title of a checkbox, from the start of the title to the right edge of the
/// settings, under the keys of the hotkey too.
fn line_under_title(ui: &mut Ui, mut line: LayoutJob) {
    for section in &mut line.sections {
        section.format.line_height = Some(LINE_HEIGHT);
    }
    ui.add_space(LINE_GAP);
    let mut rect = ui.available_rect_before_wrap();
    rect.min.x += widgets::CHOICE_TEXT_LEFT;
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        ui.add(Label::new(line).wrap());
    });
}

/// Where the settings remember the tab of the last frame, none once they are closed: a tab drawn
/// anew starts at its top.
fn drawn_tab_id() -> egui::Id {
    egui::Id::NULL.with("settings-drawn-tab")
}

/// The best tier as the interface writes it under a line, the same in every language.
const TIER_1: &str = "T1";

/// What the pill of `tiers` writes: `none` for no tier, the best tier alone, or the best tier and
/// the worst one checked on each side of an arrow.
fn checked_tiers_label(tiers: CheckedTiers, none: &str) -> PillLabel<'_> {
    match tiers {
        CheckedTiers::None => PillLabel::Text(none),
        CheckedTiers::Tier1 => PillLabel::Text(TIER_1),
        CheckedTiers::Tiers1And2 => PillLabel::Span {
            from: TIER_1,
            to: "T2",
        },
        CheckedTiers::Tiers1To3 => PillLabel::Span {
            from: TIER_1,
            to: "T3",
        },
    }
}

/// What a screen reader says of the pill of `tiers`: the setting, then the pill in words, an
/// arrow drawn saying nothing.
fn checked_tiers_spoken(tiers: CheckedTiers, i18n: &Translator) -> String {
    let words = match tiers {
        CheckedTiers::None => i18n.text(Message::SettingsCheckedTiersNone),
        CheckedTiers::Tier1 => TIER_1.to_owned(),
        CheckedTiers::Tiers1And2 => i18n.text(Message::SettingsCheckedTiers1And2),
        CheckedTiers::Tiers1To3 => i18n.text(Message::SettingsCheckedTiers1To3),
    };
    i18n.checked_tiers_spoken(&words)
}

/// The line under the pills of the tiers of a rare checked at first, `tiers`: what the choice
/// does.
fn checked_tiers_help(tiers: CheckedTiers) -> Message {
    match tiers {
        CheckedTiers::None => Message::SettingsCheckedTiersNoneHelp,
        CheckedTiers::Tier1 => Message::SettingsCheckedTiers1Help,
        CheckedTiers::Tiers1And2 => Message::SettingsCheckedTiers1And2Help,
        CheckedTiers::Tiers1To3 => Message::SettingsCheckedTiers1To3Help,
    }
}

/// The line under the pills of the share the filters start at, `start`: what it costs.
fn filter_start_help(start: FilterStart) -> Message {
    if start.is_exact() {
        Message::SettingsFilterStartExactHelp
    } else {
        Message::SettingsFilterStartHelp
    }
}

/// The line under a setting, in faint text.
fn faint_line(text: String) -> LayoutJob {
    LayoutJob::simple_format(text, TextFormat::simple(text::small(), color::FAINT))
}

/// What the player did with the hotkey in a frame: the setting a checkbox `changed`, the button
/// of the keys `toggled`, and what they did with the `list`. The click on the button that closes
/// the list is outside it too: the button wins, so that the list doesn't close then open again. A
/// checkbox wins over the click outside the list, which its change closes too.
fn hotkey_action(
    changed: Option<SettingChange>,
    toggled: bool,
    list: Option<HotkeyListAction>,
) -> Option<SettingsAction> {
    if let Some(change) = changed {
        return Some(SettingsAction::Change(change));
    }
    if toggled {
        return Some(SettingsAction::ToggleKeys);
    }
    list.map(|action| match action {
        HotkeyListAction::Choose(keys) => SettingsAction::Change(SettingChange::HotkeyKeys(keys)),
        HotkeyListAction::Close => SettingsAction::CloseKeys,
    })
}

#[cfg(test)]
mod tests;
