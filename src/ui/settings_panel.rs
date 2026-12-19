//! The settings, in place of the content of the window: the language; under Game, always on top
//! and close with the game; the price-check hotkey; under Search, the pseudo totals, the sellers
//! searched and the share of the values of an item its filters start at; and at the bottom the
//! disclaimer.

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, CentralPanel, Frame, Label, Layout, RichText, ScrollArea, Sense, Ui, UiBuilder, Vec2,
    vec2,
};

use super::hotkey_list::{self, HotkeyList, HotkeyListAction, KeysButton};
use super::keys::{self, Emphasis};
use super::scroll;
use super::theme::{color, size, text};
use super::widgets::{self, Mark, Pill};
use crate::hotkey::{HotkeyState, Shortcut};
use crate::i18n::{Message, Translator};
use crate::settings::{FilterStart, LanguageSetting, PseudoTotals, SettingChange, Settings};
use crate::trade::query::Sellers;

/// The space above and under the settings.
const PADDING_Y: f32 = 12.0;
/// The space above the first group of choices, under the title.
const FIRST_GROUP_GAP: f32 = 16.0;
/// The space above the title of a setting whose choices are under it, the sellers and the share
/// the filters start at, under the line of the setting before it (mock-up section "Seller status
/// (22s)", S1).
const TITLED_SETTING_GAP: f32 = 16.0;
/// The space above the line over each group but the first (mock-up section "Seller status
/// (22s)", the labels D).
const GROUP_LINE_GAP: f32 = 6.0;
/// The space between the line over a group and its label (the same mock-up section).
const LINE_TO_LABEL: f32 = 14.0;
/// The thickness of the line over each group but the first.
const GROUP_LINE_THICKNESS: f32 = 1.0;
/// The space between the choices of a group, and under its label.
const CHOICE_GAP: f32 = 6.0;
/// The space above the second row of a checkbox of a group, closer than the groups (mock-up
/// section "Close with the game (20a1)").
const CHECK_ROW_GAP: f32 = 12.0;
/// The space between the title of a checkbox and its line under it (the same mock-up section).
const LINE_GAP: f32 = 1.0;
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

const SEARCH_ON_HOTKEY: CheckRow = CheckRow {
    title: Message::SettingsSearchOnHotkey,
    line: Message::SettingsSearchOnHotkeyHelp,
};

const PSEUDO_TOTALS: CheckRow = CheckRow {
    title: Message::SettingsPseudoTotals,
    line: Message::SettingsPseudoTotalsHelp,
};

/// What the player did in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
    Change(SettingChange),
    /// Opened or closed the list of the keys of the hotkey, with its button.
    ToggleKeys,
    /// Clicked outside the open list of the keys.
    CloseKeys,
}

/// The settings, in place of the item: each group of settings, and the disclaimer.
pub struct SettingsPanel<'a> {
    settings: &'a Settings,
    i18n: &'a Translator,
    hotkey: HotkeyState,
    /// The keys the hotkey holds, which the line of the key taken names: those of the settings,
    /// unless the previous ones couldn't be released (until another choice of keys or the next
    /// launch).
    held: Shortcut,
    keys_open: bool,
}

impl<'a> SettingsPanel<'a> {
    /// The settings, with what the price-check `hotkey` does now; its group, Close with the
    /// game and the search on the hotkey are drawn only on a system where the application works
    /// with the game.
    #[must_use]
    pub fn new(settings: &'a Settings, i18n: &'a Translator, hotkey: HotkeyState) -> Self {
        Self {
            settings,
            i18n,
            hotkey,
            held: settings.hotkey().keys,
            keys_open: false,
        }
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

    /// The settings no longer drawn: the list of the keys forgets its animation, so that it
    /// doesn't fade out when they open again, and they open again at the top.
    pub fn forget(ctx: &egui::Context) {
        hotkey_list::forget(ctx);
        ctx.data_mut(|data| data.insert_temp(closed_id(), true));
    }

    /// Draws the settings; what the player did, if anything. They scroll in a window too low for
    /// them, like the bug report, from the top at each opening.
    pub fn show(self, ui: &mut Ui) -> Option<SettingsAction> {
        let opening = ui.data_mut(|data| data.remove_temp::<bool>(closed_id()).is_some());
        CentralPanel::no_frame()
            .frame(Frame::NONE.fill(color::BAND_B))
            .show(ui, |ui| {
                let mut area = ScrollArea::vertical()
                    .id_salt("settings")
                    .auto_shrink(false);
                if opening {
                    area = area.vertical_scroll_offset(0.0);
                }
                scroll(ui, area, |ui| {
                    Frame::NONE
                        .inner_margin(vec2(size::BAND_PADDING, PADDING_Y))
                        .show(ui, |ui| self.content(ui))
                        .inner
                })
                .inner
            })
            .inner
    }

    /// The settings, under their title; what the player did, if anything.
    fn content(&self, ui: &mut Ui) -> Option<SettingsAction> {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        ui.label(
            RichText::new(self.i18n.text(Message::SettingsTitle))
                .font(text::title())
                .color(color::TEXT),
        );
        let language = self.language(ui);
        let game = self.game(ui);
        let hotkey = crate::WORKS_WITH_THE_GAME
            .then(|| self.hotkey(ui))
            .flatten();
        let search = self.search(ui);
        self.disclaimer(ui);
        // A change wins over the click outside the list of the keys, which it closes too.
        language
            .or(game)
            .or(search)
            .map(SettingsAction::Change)
            .or(hotkey)
    }

    /// The label of the first group, under the title of the settings.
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
    /// out.
    fn group_title(&self, ui: &mut Ui, message: Message) {
        let galley = widgets::spaced_line(
            ui,
            self.i18n.text(message).to_uppercase(),
            text::group_label(),
            text::LABEL_LETTER_SPACING,
        );
        widgets::galley_label(ui, galley, color::TEXT);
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

    /// A radio for each of the `choices`, with its name, the one `chosen` selected, each after
    /// the space between the choices; the choice clicked, if any.
    fn radios<T: Copy + PartialEq>(
        &self,
        ui: &mut Ui,
        choices: impl IntoIterator<Item = (T, Message)>,
        chosen: T,
    ) -> Option<T> {
        let mut clicked = None;
        for (choice, name) in choices {
            ui.add_space(CHOICE_GAP);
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
        ui.add_space(CHOICE_GAP);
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

    /// The group Search: the search on the hotkey on a system where the application works with
    /// the game, the pseudo totals shown or hidden, the sellers searched, then the share the
    /// filters start at.
    fn search(&self, ui: &mut Ui) -> Option<SettingChange> {
        self.group_label(ui, Message::SettingsSearch);
        ui.add_space(CHOICE_GAP);
        let on_hotkey = crate::WORKS_WITH_THE_GAME
            .then(|| {
                let searches = self.settings.hotkey().searches;
                let clicked = self.check_row(ui, searches, &SEARCH_ON_HOTKEY);
                ui.add_space(CHECK_ROW_GAP);
                clicked.then_some(SettingChange::HotkeySearches(!searches))
            })
            .flatten();
        let shown = self.settings.pseudo_totals() == PseudoTotals::Shown;
        let toggled = if shown {
            PseudoTotals::Hidden
        } else {
            PseudoTotals::Shown
        };
        let pseudo_totals = self
            .check_row(ui, shown, &PSEUDO_TOTALS)
            .then_some(SettingChange::PseudoTotals(toggled));
        let sellers = self.sellers(ui).map(SettingChange::Sellers);
        let filter_start = self.filter_start(ui).map(SettingChange::FilterStart);
        on_hotkey.or(pseudo_totals).or(sellers).or(filter_start)
    }

    /// The share of the values of an item its filters start at: its title, a pill for each
    /// share on one row, then the line under them, which says what the share chosen costs
    /// (mock-up section "Filter start values (22y)", F2); the share clicked, if another one.
    fn filter_start(&self, ui: &mut Ui) -> Option<FilterStart> {
        ui.add_space(TITLED_SETTING_GAP);
        ui.label(
            RichText::new(self.i18n.text(Message::SettingsFilterStart))
                .font(text::body())
                .color(color::TEXT),
        );
        ui.add_space(CHOICE_GAP);
        let clicked = self.filter_start_pills(ui);
        ui.add_space(CHOICE_GAP);
        let help = filter_start_help(self.settings.filter_settings().start);
        ui.add(Label::new(faint_line(self.i18n.text(help))).wrap());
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
        let pills = labels
            .each_ref()
            .map(|(label, spoken)| Pill { label, spoken });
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
        ui.add_space(TITLED_SETTING_GAP);
        ui.label(
            RichText::new(self.i18n.text(Message::SettingsSellers))
                .font(text::body())
                .color(color::TEXT),
        );
        let name = |sellers| match sellers {
            Sellers::InstantBuyoutAndInPerson => Message::SettingsSellersBoth,
            Sellers::InstantBuyout => Message::SettingsSellersInstantBuyout,
            Sellers::InPerson => Message::SettingsSellersInPerson,
        };
        let choices = Sellers::ALL.map(|sellers| (sellers, name(sellers)));
        let clicked = self.radios(ui, choices, self.settings.sellers());
        ui.add_space(CHOICE_GAP);
        ui.add(Label::new(faint_line(self.i18n.text(Message::SettingsSellersHelp))).wrap());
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
    /// warnings that its key is taken.
    fn hotkey(&self, ui: &mut Ui) -> Option<SettingsAction> {
        self.group_label(ui, Message::SettingsHotkey);
        ui.add_space(CHOICE_GAP);
        let on = self.settings.hotkey().on;
        let shortcut = self.settings.hotkey().keys;
        let hotkey = keys::joined(&keys::named(&shortcut.keys(), self.i18n));
        let label = self.i18n.text(Message::SettingsHotkeyPriceCheck);
        let (checked, button) = ui
            .horizontal(|ui| {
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
        hotkey_action(checked.then_some(!on), button.clicked(), list)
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
fn line_under_title(ui: &mut Ui, line: LayoutJob) {
    ui.add_space(LINE_GAP);
    let mut rect = ui.available_rect_before_wrap();
    rect.min.x += widgets::CHOICE_TEXT_LEFT;
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        ui.add(Label::new(line).wrap());
    });
}

/// Where the settings remember that they were closed, to open again at the top.
fn closed_id() -> egui::Id {
    egui::Id::NULL.with("settings-closed")
}

/// The line under the pills of the share the filters start at, `start`: what it costs.
fn filter_start_help(start: FilterStart) -> Message {
    if start.is_exact() {
        Message::SettingsFilterStartExactHelp
    } else {
        Message::SettingsFilterStartHelp
    }
}

/// What a checkbox does, in faint text.
fn faint_line(text: String) -> LayoutJob {
    LayoutJob::simple_format(text, TextFormat::simple(text::small(), color::FAINT))
}

/// What the player did with the hotkey in a frame: the checkbox `turned` on or off, the button of
/// the keys `toggled`, and what they did with the `list`. The click on the button that closes the
/// list is outside it too: the button wins, so that the list doesn't close then open again. The
/// checkbox wins over the click outside the list, which its change closes too.
fn hotkey_action(
    turned: Option<bool>,
    toggled: bool,
    list: Option<HotkeyListAction>,
) -> Option<SettingsAction> {
    if let Some(on) = turned {
        return Some(SettingsAction::Change(SettingChange::HotkeyOn(on)));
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
mod tests {
    use super::*;

    #[test]
    fn the_lines_of_the_checkboxes_hold_on_one_line_in_the_narrow_window() {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        // The narrowest window, less the padding of the settings and the checkbox before the line.
        let width =
            crate::MIN_WINDOW_SIZE[0] - 2.0 * size::BAND_PADDING - widgets::CHOICE_TEXT_LEFT;
        for language in crate::language::Language::ALL {
            let i18n = Translator::new(language);
            for message in [ALWAYS_ON_TOP.line, CLOSE_WITH_GAME.line] {
                let mut line = 0.0;
                crate::ui::fixtures::run_frame(&ctx, egui::RawInput::default(), |ui| {
                    line = ui
                        .painter()
                        .layout_no_wrap(i18n.text(message), text::small(), color::FAINT)
                        .size()
                        .x;
                });
                assert!(
                    line <= width,
                    "{line} of {width}: {message:?} in {language:?}"
                );
            }
        }
    }

    /// The events of a click at `at`, a frame each: the pointer there, pressed, then released.
    fn click_frames(at: egui::Pos2) -> [Vec<egui::Event>; 3] {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        [
            vec![egui::Event::PointerMoved(at)],
            vec![button(true)],
            vec![button(false)],
        ]
    }

    /// The group Search of `settings`, drawn in English in `ctx` with `events`: the change they
    /// make, and what the frame drew.
    fn search_group(
        ctx: &egui::Context,
        settings: &Settings,
        events: Vec<egui::Event>,
    ) -> (Option<SettingChange>, egui::FullOutput) {
        let i18n = Translator::new(crate::language::Language::English);
        let panel = SettingsPanel::new(settings, &i18n, HotkeyState::Off);
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut change = None;
        let output = crate::ui::fixtures::run_frame(ctx, input, |ui| {
            ui.vertical(|ui| change = panel.search(ui));
        });
        (change, output)
    }

    #[test]
    fn the_search_on_the_hotkey_comes_first_under_search_where_it_works_with_the_game() {
        const ON_HOTKEY: &str = "Search the offers on the hotkey";
        const PSEUDO_TOTALS: &str = "Show the pseudo totals";
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let mut settings = Settings::default();

        let (_, output) = search_group(&ctx, &settings, vec![]);

        let texts = crate::ui::fixtures::drawn_texts(&output.shapes);
        let checkboxes: Vec<&str> = texts
            .iter()
            .map(String::as_str)
            .filter(|text| [ON_HOTKEY, PSEUDO_TOTALS].contains(text))
            .collect();
        let title = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == ON_HOTKEY => Some(text.pos),
                _ => None,
            });
        let expected: &[&str] = if crate::WORKS_WITH_THE_GAME {
            &[ON_HOTKEY, PSEUDO_TOTALS]
        } else {
            &[PSEUDO_TOTALS]
        };
        assert_eq!(checkboxes, expected);
        let Some(title) = title else {
            // No hotkey on this system: nothing to turn off.
            return;
        };
        let click = |settings: &Settings| {
            let [_, _, (change, _)] = click_frames(title + vec2(4.0, 4.0))
                .map(|events| search_group(&ctx, settings, events));
            change
        };
        // Checked at first.
        assert_eq!(click(&settings), Some(SettingChange::HotkeySearches(false)));
        settings.apply(SettingChange::HotkeySearches(false));
        assert_eq!(click(&settings), Some(SettingChange::HotkeySearches(true)));
    }

    /// The pills of the share the filters start at, drawn frame after frame in one context with
    /// the interface in `language`: their row, and the share each frame's `events` click.
    struct FilterStartPills {
        ctx: egui::Context,
        settings: Settings,
        i18n: Translator,
    }

    impl FilterStartPills {
        fn new(language: crate::language::Language) -> Self {
            let ctx = egui::Context::default();
            crate::ui::install(&ctx);
            Self {
                ctx,
                settings: Settings::default(),
                i18n: Translator::new(language),
            }
        }

        fn frame(&self, events: Vec<egui::Event>) -> (egui::Rect, Option<FilterStart>) {
            let panel = SettingsPanel::new(&self.settings, &self.i18n, HotkeyState::Off);
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let (mut row, mut clicked) = (egui::Rect::NOTHING, None);
            crate::ui::fixtures::run_frame(&self.ctx, input, |ui| {
                ui.vertical(|ui| {
                    clicked = panel.filter_start_pills(ui);
                    row = ui.min_rect();
                });
            });
            (row, clicked)
        }

        /// The share a click at `at` chooses.
        fn click(&self, at: egui::Pos2) -> Option<FilterStart> {
            let [_, _, (_, clicked)] = click_frames(at).map(|events| self.frame(events));
            clicked
        }
    }

    #[test]
    fn a_click_on_a_pill_chooses_its_share_and_the_share_chosen_changes_nothing() {
        let mut pills = FilterStartPills::new(crate::language::Language::English);
        let (row, _) = pills.frame(vec![]);
        let y = row.center().y;

        // The first pill, 70 %, then the last, 100 %.
        let first = egui::pos2(row.left() + 6.0, y);
        assert_eq!(pills.click(first), FilterStart::try_from(70).ok());
        let last = egui::pos2(row.right() - 6.0, y);
        assert_eq!(pills.click(last), FilterStart::try_from(100).ok());
        // 90 %, the share of the settings: past the middle of the row, the last pill being wider.
        let middle = egui::pos2(row.left() + row.width() * 0.62, y);
        assert_eq!(pills.click(middle), None);
        // The same pill, another share chosen.
        let seventy = FilterStart::try_from(70).expect("a share");
        pills.settings.apply(SettingChange::FilterStart(seventy));
        assert_eq!(pills.click(middle), FilterStart::try_from(90).ok());
    }

    #[test]
    fn the_pills_of_the_share_hold_on_one_row_in_the_narrow_window() {
        // The narrowest window, less the padding of the settings on both sides.
        let width = crate::MIN_WINDOW_SIZE[0] - 2.0 * size::BAND_PADDING;
        for language in crate::language::Language::ALL {
            let (row, _) = FilterStartPills::new(language).frame(vec![]);
            assert!(
                row.width() <= width,
                "{} of {width} in {language:?}",
                row.width()
            );
        }
    }

    #[test]
    fn the_line_under_the_pills_says_what_the_exact_values_cost_at_100_percent() {
        let help = |percent| filter_start_help(FilterStart::try_from(percent).expect("a share"));

        for percent in [70, 75, 80, 85, 90, 95] {
            assert_eq!(
                help(percent),
                Message::SettingsFilterStartHelp,
                "{percent} %"
            );
        }
        assert_eq!(help(100), Message::SettingsFilterStartExactHelp);
    }

    /// The bottom of the disclaimer in the window of the lowest height, drawn at `time` with
    /// `events`; none while it is below the window, where egui doesn't draw a label.
    fn disclaimer_bottom(
        ctx: &egui::Context,
        panel: SettingsPanel<'_>,
        time: f64,
        events: Vec<egui::Event>,
    ) -> Option<f32> {
        let [width, height] = crate::MIN_WINDOW_SIZE;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(width, height),
            )),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut panel = Some(panel);
        let output = crate::ui::fixtures::run_frame(ctx, input, |ui| {
            if let Some(panel) = panel.take() {
                panel.show(ui);
            }
        });
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text().contains("isn't affiliated") => {
                    Some(text.pos.y + text.galley.size().y)
                }
                _ => None,
            })
    }

    #[test]
    fn the_settings_scroll_to_their_disclaimer_and_open_again_at_the_top() {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let (settings, i18n) = (
            Settings::default(),
            Translator::new(crate::language::Language::English),
        );
        let panel = || SettingsPanel::new(&settings, &i18n, HotkeyState::Off);
        let height = crate::MIN_WINDOW_SIZE[1];
        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -400.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        };
        let over = egui::Event::PointerMoved(egui::pos2(100.0, 200.0));

        assert_eq!(
            disclaimer_bottom(&ctx, panel(), 0.0, vec![over.clone()]),
            None
        );
        let mut bottom = None;
        for frame in 1..=40 {
            let events = if frame <= 4 {
                vec![over.clone(), wheel.clone()]
            } else {
                vec![]
            };
            bottom = disclaimer_bottom(&ctx, panel(), f64::from(frame) * 0.05, events);
        }
        assert!(
            bottom.is_some_and(|bottom| bottom <= height),
            "{bottom:?} of {height}"
        );

        SettingsPanel::forget(&ctx);
        assert_eq!(disclaimer_bottom(&ctx, panel(), 3.0, vec![]), None);
    }

    #[test]
    fn keys_chosen_in_the_list_change_the_setting() {
        let keys = Shortcut::CHOICES[1];
        assert_eq!(
            hotkey_action(None, false, Some(HotkeyListAction::Choose(keys))),
            Some(SettingsAction::Change(SettingChange::HotkeyKeys(keys)))
        );
    }

    #[test]
    fn the_button_that_closes_the_list_isnt_a_click_outside_it() {
        assert_eq!(
            hotkey_action(None, true, Some(HotkeyListAction::Close)),
            Some(SettingsAction::ToggleKeys)
        );
        assert_eq!(
            hotkey_action(None, false, Some(HotkeyListAction::Close)),
            Some(SettingsAction::CloseKeys)
        );
    }

    #[test]
    fn the_checkbox_turns_the_hotkey_on_or_off() {
        assert_eq!(
            hotkey_action(Some(false), false, None),
            Some(SettingsAction::Change(SettingChange::HotkeyOn(false)))
        );
        assert_eq!(hotkey_action(None, false, None), None);
    }

    #[test]
    fn the_checkbox_clicked_while_the_list_is_open_changes_the_setting() {
        // A change of a setting closes the list too (`OpenLists::settings`).
        assert_eq!(
            hotkey_action(Some(false), false, Some(HotkeyListAction::Close)),
            Some(SettingsAction::Change(SettingChange::HotkeyOn(false)))
        );
    }
}
