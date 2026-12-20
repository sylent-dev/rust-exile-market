use super::*;
use crate::ui::fixtures::{click_frames, drawn_text, wheel};

#[test]
fn the_lines_of_the_group_game_hold_on_one_line_in_the_narrow_window() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    // The narrowest window, less the padding of the settings and the checkbox before the line.
    let width = crate::MIN_WINDOW_SIZE[0] - 2.0 * size::BAND_PADDING - widgets::CHOICE_TEXT_LEFT;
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
    let title = drawn_text(&output.shapes, |text| text == ON_HOTKEY).map(|text| text.pos);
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
        let [_, _, (change, _)] =
            click_frames(title + vec2(4.0, 4.0)).map(|events| search_group(&ctx, settings, events));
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
    drawn_text(&output.shapes, |text| text.contains("isn't affiliated"))
        .map(|text| text.pos.y + text.galley.size().y)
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
    let wheel = wheel(egui::MouseWheelUnit::Point, vec2(0.0, -400.0));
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

/// The group Hotkey of `settings`, drawn in English in `ctx` with `events`, the list of its keys
/// open or not: what the player did, and what the frame drew.
fn hotkey_group(
    ctx: &egui::Context,
    settings: &Settings,
    keys_open: bool,
    events: Vec<egui::Event>,
) -> (Option<SettingsAction>, egui::FullOutput) {
    let i18n = Translator::new(crate::language::Language::English);
    let panel = SettingsPanel::new(settings, &i18n, HotkeyState::Off).keys_open(keys_open);
    let input = egui::RawInput {
        events,
        ..Default::default()
    };
    let mut action = None;
    let output = crate::ui::fixtures::run_frame(ctx, input, |ui| {
        ui.vertical(|ui| action = panel.hotkey(ui));
    });
    (action, output)
}

#[test]
fn closing_when_the_pointer_moves_away_comes_under_the_hotkey_checked_at_first() {
    const PRICE_CHECK: &str = "Price check in the game";
    const CLOSE: &str = "Close when the pointer moves away";
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut settings = Settings::default();

    let (_, output) = hotkey_group(&ctx, &settings, false, vec![]);

    let texts = crate::ui::fixtures::drawn_texts(&output.shapes);
    let checkboxes: Vec<&str> = texts
        .iter()
        .map(String::as_str)
        .filter(|text| [PRICE_CHECK, CLOSE].contains(text))
        .collect();
    assert_eq!(checkboxes, [PRICE_CHECK, CLOSE]);
    let title = drawn_text(&output.shapes, |text| text == CLOSE)
        .expect("the title of the row")
        .pos;
    let click = |settings: &Settings, keys_open| {
        let [_, _, (action, _)] = click_frames(title + vec2(4.0, 4.0))
            .map(|events| hotkey_group(&ctx, settings, keys_open, events));
        action
    };
    let change = |closes| {
        Some(SettingsAction::Change(
            SettingChange::ClosesWhenPointerMovesAway(closes),
        ))
    };
    assert_eq!(click(&settings, false), change(false));
    settings.apply(SettingChange::ClosesWhenPointerMovesAway(false));
    assert_eq!(click(&settings, false), change(true));
    // A click outside the open list of the keys, which the change closes too: under the rows,
    // such a click only closes the list.
    let [_, _, (below, _)] = click_frames(title + vec2(4.0, 300.0))
        .map(|events| hotkey_group(&ctx, &settings, true, events));
    assert_eq!(below, Some(SettingsAction::CloseKeys));
    assert_eq!(click(&settings, true), change(true));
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
    let off = SettingChange::HotkeyOn(false);
    assert_eq!(
        hotkey_action(Some(off), false, None),
        Some(SettingsAction::Change(off))
    );
    assert_eq!(hotkey_action(None, false, None), None);
}

#[test]
fn a_checkbox_clicked_while_the_list_is_open_changes_its_setting() {
    // A change of a setting closes the list too (`OpenLists::settings`).
    for change in [
        SettingChange::HotkeyOn(false),
        SettingChange::ClosesWhenPointerMovesAway(false),
    ] {
        assert_eq!(
            hotkey_action(Some(change), false, Some(HotkeyListAction::Close)),
            Some(SettingsAction::Change(change))
        );
    }
}
