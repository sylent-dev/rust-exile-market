use super::*;
use crate::language::Language;
use crate::ui::fixtures::{click_frames, drawn_text, wheel};

#[test]
fn the_lines_of_the_group_game_hold_on_one_line_in_the_narrow_window() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    // The narrowest window, less the padding of the settings and the checkbox before the line.
    let width = crate::MIN_WINDOW_SIZE[0] - 2.0 * size::BAND_PADDING - widgets::CHOICE_TEXT_LEFT;
    for language in Language::ALL {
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
    let i18n = Translator::new(Language::English);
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

/// A row of pills of the settings, drawn by `draw` frame after frame in one context with the
/// interface in `language`: its rect, and the choice each frame's `events` click.
struct PillRow<T> {
    ctx: egui::Context,
    settings: Settings,
    i18n: Translator,
    draw: fn(&SettingsPanel<'_>, &mut Ui) -> Option<T>,
}

impl<T> PillRow<T> {
    fn new(language: Language, draw: fn(&SettingsPanel<'_>, &mut Ui) -> Option<T>) -> Self {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        Self {
            ctx,
            settings: Settings::default(),
            i18n: Translator::new(language),
            draw,
        }
    }

    /// A frame drawn with `events`: the rect of the row, the choice clicked, and what it drew.
    fn drawn(&self, events: Vec<egui::Event>) -> (egui::Rect, Option<T>, egui::FullOutput) {
        let panel = SettingsPanel::new(&self.settings, &self.i18n, HotkeyState::Off);
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let (mut row, mut clicked) = (egui::Rect::NOTHING, None);
        let output = crate::ui::fixtures::run_frame(&self.ctx, input, |ui| {
            ui.vertical(|ui| {
                clicked = (self.draw)(&panel, ui);
                row = ui.min_rect();
            });
        });
        (row, clicked, output)
    }

    fn frame(&self, events: Vec<egui::Event>) -> (egui::Rect, Option<T>) {
        let (row, clicked, _) = self.drawn(events);
        (row, clicked)
    }

    /// The choice a click at `at` makes.
    fn click(&self, at: egui::Pos2) -> Option<T> {
        let [_, _, (_, clicked)] = click_frames(at).map(|events| self.frame(events));
        clicked
    }
}

impl PillRow<FilterStart> {
    /// The pills of the share the filters start at.
    #[expect(
        clippy::redundant_closure_for_method_calls,
        reason = "the method itself is of one lifetime of the panel, not of any"
    )]
    fn of_filter_start(language: Language) -> Self {
        Self::new(language, |panel, ui| panel.filter_start_pills(ui))
    }
}

impl PillRow<CheckedTiers> {
    /// The pills of the tiers of a rare checked at first.
    #[expect(
        clippy::redundant_closure_for_method_calls,
        reason = "the method itself is of one lifetime of the panel, not of any"
    )]
    fn of_checked_tiers(language: Language) -> Self {
        Self::new(language, |panel, ui| panel.checked_tiers_pills(ui))
    }
}

#[test]
fn a_click_on_a_pill_chooses_its_share_and_the_share_chosen_changes_nothing() {
    let mut pills = PillRow::of_filter_start(Language::English);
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
    for language in Language::ALL {
        let (row, _) = PillRow::of_filter_start(language).frame(vec![]);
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

#[test]
fn a_click_on_a_pill_chooses_its_tiers_and_the_pill_chosen_changes_nothing() {
    let mut pills = PillRow::of_checked_tiers(Language::English);
    let (row, _) = pills.frame(vec![]);
    let y = row.center().y;
    let (first, last) = (
        egui::pos2(row.left() + 6.0, y),
        egui::pos2(row.right() - 6.0, y),
    );

    // None at first, the first pill; the last one checks the tiers 1 to 3.
    assert_eq!(pills.click(first), None);
    assert_eq!(pills.click(last), Some(CheckedTiers::Tiers1To3));
    pills
        .settings
        .apply(SettingChange::CheckedTiers(CheckedTiers::Tiers1To3));
    assert_eq!(pills.click(last), None);
    assert_eq!(pills.click(first), Some(CheckedTiers::None));
}

/// The lines of an arrow drawn in `shapes`: its shaft, a segment, and its head, a path.
fn arrow_lines(shapes: &[egui::epaint::ClippedShape]) -> Vec<egui::Rect> {
    shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::LineSegment { points, .. } => {
                Some(egui::Rect::from_two_pos(points[0], points[1]))
            }
            egui::Shape::Path(path) if !path.closed => Some(egui::Rect::from_points(&path.points)),
            _ => None,
        })
        .collect()
}

/// The owner's choice of 2026-12-24 (mock-up section "Rare lines checked from a tier (20d)",
/// 11): "T1", an arrow, "T3", the arrow 11 px wide, 3 px from each tier, on the capitals.
#[test]
fn a_pill_of_several_tiers_joins_its_two_tiers_with_an_arrow_drawn() {
    let pills = PillRow::of_checked_tiers(Language::English);
    let (_, _, output) = pills.drawn(vec![]);

    let texts = crate::ui::fixtures::drawn_text_shapes(&output.shapes);
    let labels: Vec<&str> = texts.iter().map(|text| text.galley.text()).collect();
    assert_eq!(labels, ["None", "T1", "T1", "T2", "T1", "T3"]);
    // A shaft and a head for each of the two pills of several tiers, none for the others.
    let arrows = arrow_lines(&output.shapes);
    assert_eq!(arrows.len(), 4, "{arrows:?}");
    for (from, to, shaft) in [(2, 3, arrows[0]), (4, 5, arrows[2])] {
        // What is drawn of "T1", capitals and digits as high as them: its middle is theirs.
        let capitals = texts[from].visual_bounding_rect();
        let from = egui::Rect::from_min_size(texts[from].pos, texts[from].galley.size());
        let to = texts[to].pos;
        // The shaft starts and ends 1 px inside the arrow, itself 3 px from each tier.
        let gaps = [shaft.left() - from.right(), to.x - shaft.right()];
        assert!(gaps.iter().all(|gap| (gap - 4.0).abs() < 0.01), "{gaps:?}");
        assert!((shaft.width() - 9.0).abs() < 0.01, "{shaft:?}");
        // The ink is bounded by whole pixels: the middle of the capitals is within half a
        // pixel of the middle of that box, and under the middle of the row, where an arrow
        // centred on the row would be.
        let off_middle = shaft.center().y - capitals.center().y;
        assert!(off_middle.abs() < 0.5, "{off_middle} px off the capitals");
        let under_row_middle = shaft.center().y - from.center().y;
        assert!(
            under_row_middle > 0.5,
            "{under_row_middle} px under the row"
        );
    }
}

#[test]
fn a_screen_reader_says_the_setting_then_the_pill_in_words() {
    let spoken = |language| {
        let i18n = Translator::new(language);
        CheckedTiers::ALL.map(|tiers| checked_tiers_spoken(tiers, &i18n))
    };

    assert_eq!(
        spoken(Language::English),
        [
            "Check the modifiers of a rare item: None",
            "Check the modifiers of a rare item: T1",
            "Check the modifiers of a rare item: T1 and T2",
            "Check the modifiers of a rare item: T1 to T3",
        ]
    );
    assert_eq!(
        spoken(Language::French),
        [
            "Cocher les modificateurs d'un objet rare\u{a0}: Aucun",
            "Cocher les modificateurs d'un objet rare\u{a0}: T1",
            "Cocher les modificateurs d'un objet rare\u{a0}: T1 et T2",
            "Cocher les modificateurs d'un objet rare\u{a0}: T1 à T3",
        ]
    );
}

#[test]
fn the_line_under_the_pills_of_the_tiers_says_what_the_pill_chosen_does_on_one_line() {
    assert_eq!(
        CheckedTiers::ALL.map(checked_tiers_help),
        [
            Message::SettingsCheckedTiersNoneHelp,
            Message::SettingsCheckedTiers1Help,
            Message::SettingsCheckedTiers1And2Help,
            Message::SettingsCheckedTiers1To3Help,
        ]
    );
    // The window at its first size, less the padding of the settings on both sides.
    let width = crate::WINDOW_SIZE[0] - 2.0 * size::BAND_PADDING;
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    for language in Language::ALL {
        let i18n = Translator::new(language);
        for message in CheckedTiers::ALL.map(checked_tiers_help) {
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
    let (settings, i18n) = (Settings::default(), Translator::new(Language::English));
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
    let i18n = Translator::new(Language::English);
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
    const CLOSE: &str = "Close when the cursor moves away";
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
            SettingChange::ClosesWhenCursorMovesAway(closes),
        ))
    };
    assert_eq!(click(&settings, false), change(false));
    settings.apply(SettingChange::ClosesWhenCursorMovesAway(false));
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
        SettingChange::ClosesWhenCursorMovesAway(false),
    ] {
        assert_eq!(
            hotkey_action(Some(change), false, Some(HotkeyListAction::Close)),
            Some(SettingsAction::Change(change))
        );
    }
}
