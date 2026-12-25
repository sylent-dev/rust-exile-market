use super::*;
use crate::language::Language;
use crate::ui::fixtures::{click_frames, drawn_text, drawn_texts, wheel};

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

/// The tab Search of `settings`, drawn in English in `ctx` with `events`: the change they make,
/// and what the frame drew.
fn search_tab(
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
fn the_search_on_the_hotkey_comes_first_under_offers_where_it_works_with_the_game() {
    const ON_HOTKEY: &str = "Search the offers on the hotkey";
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut settings = Settings::default();

    let (_, output) = search_tab(&ctx, &settings, vec![]);

    let title = drawn_text(&output.shapes, |text| text == ON_HOTKEY).map(|text| text.pos);
    assert_eq!(title.is_some(), crate::WORKS_WITH_THE_GAME);
    let under_offers = drawn_texts(&output.shapes)
        .into_iter()
        .skip_while(|text| text != "OFFERS")
        .nth(1);
    let first = if crate::WORKS_WITH_THE_GAME {
        ON_HOTKEY
    } else {
        "Sellers"
    };
    assert_eq!(under_offers.as_deref(), Some(first));
    let Some(title) = title else {
        // No hotkey on this system: nothing to turn off.
        return;
    };
    let click = |settings: &Settings| {
        let [_, _, (change, _)] =
            click_frames(title + vec2(4.0, 4.0)).map(|events| search_tab(&ctx, settings, events));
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

/// The settings drawn by `panel` in `ctx` at `time` with `events`, in a window of `size` less its
/// title bar and its status bar: what the player did, and what the frame drew.
fn shown(
    ctx: &egui::Context,
    panel: SettingsPanel<'_>,
    size: [f32; 2],
    (time, events): (f64, Vec<egui::Event>),
) -> (Option<SettingsAction>, egui::FullOutput) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, room(size))),
        time: Some(time),
        events,
        ..Default::default()
    };
    let (mut panel, mut action) = (Some(panel), None);
    let output = crate::ui::fixtures::run_frame(ctx, input, |ui| {
        if let Some(panel) = panel.take() {
            action = panel.show(ui);
        }
    });
    (action, output)
}

/// The room of the settings in a window of `size`, between its title bar and its status bar.
fn room([width, height]: [f32; 2]) -> Vec2 {
    vec2(
        width,
        height - size::TITLE_BAR_HEIGHT - size::STATUS_BAR_HEIGHT,
    )
}

/// The bottom of the disclaimer drawn in `output`, in either language; none while it is below
/// the window, where egui doesn't draw a label.
fn disclaimer_bottom(output: &egui::FullOutput) -> Option<f32> {
    drawn_text(&output.shapes, |text| text.contains("Grinding Gear Games"))
        .map(|text| text.pos.y + text.galley.size().y)
}

#[test]
fn each_tab_fits_in_the_window_at_its_first_size_in_both_languages() {
    let settings = Settings::default();
    let height = room(crate::WINDOW_SIZE).y;
    for language in Language::ALL {
        let i18n = Translator::new(language);
        for tab in SettingsTab::ALL {
            let ctx = egui::Context::default();
            crate::ui::install(&ctx);
            let panel = SettingsPanel::new(&settings, &i18n, HotkeyState::Off).tab(tab);

            let (_, output) = shown(&ctx, panel, crate::WINDOW_SIZE, (0.0, vec![]));

            let bottom = disclaimer_bottom(&output).map(|bottom| bottom + PADDING_Y);
            assert!(
                bottom.is_some_and(|bottom| bottom <= height),
                "{bottom:?} of {height}: {tab:?} in {language:?}"
            );
        }
    }
}

/// The middle of the rows of General in the mock-up, under the top of the tabs, measured on
/// 2026-12-25 in its section "Settings in tabs (20e)" with the browser.
const GENERAL_IN_THE_MOCK_UP: [(&str, f32); 10] = [
    ("LANGUAGE", 56.4),
    ("System", 77.9),
    ("Français", 127.7),
    ("GAME", 164.1),
    ("Always on top", 185.6),
    ("Close with the game", 232.4),
    ("HOTKEY", 284.7),
    ("Price check in the game", 307.8),
    ("Close when the cursor moves away", 356.2),
    ("This product isn't affiliated", 426.4),
];

/// Those of Search, measured the same way.
const SEARCH_IN_THE_MOCK_UP: [(&str, f32); 9] = [
    ("OFFERS", 56.4),
    ("Search the offers on the hotkey", 77.9),
    ("Sellers", 143.7),
    ("In person", 218.3),
    ("FILTERS", 276.8),
    ("Show the pseudo totals", 298.3),
    ("Check the modifiers of a rare item", 349.1),
    ("Filters start at", 438.2),
    ("This product isn't affiliated", 547.9),
];

#[test]
fn each_row_is_within_2_px_of_its_place_in_the_mock_up() {
    // The mock-up draws the settings of a system where the application works with the game.
    if !crate::WORKS_WITH_THE_GAME {
        return;
    }
    let (settings, i18n) = (Settings::default(), Translator::new(Language::English));
    for (tab, rows) in [
        (SettingsTab::General, GENERAL_IN_THE_MOCK_UP.as_slice()),
        (SettingsTab::Search, SEARCH_IN_THE_MOCK_UP.as_slice()),
    ] {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let panel = SettingsPanel::new(&settings, &i18n, HotkeyState::Off).tab(tab);
        let (_, output) = shown(&ctx, panel, crate::WINDOW_SIZE, (0.0, vec![]));
        for (name, place) in rows {
            let text = drawn_text(&output.shapes, |text| text.starts_with(name)).expect(name);
            // The first line of a text on several.
            let middle = text.pos.y + text.galley.rows[0].rect().center().y;
            assert!(
                (middle - place).abs() <= 2.0,
                "{name}: {middle}, {place} in the mock-up"
            );
        }
    }
}

#[test]
fn the_focus_of_the_keyboard_on_a_row_doesnt_go_to_the_other_tab() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let (settings, i18n) = (Settings::default(), Translator::new(Language::English));
    let draw = |tab, time, events| {
        let panel = SettingsPanel::new(&settings, &i18n, HotkeyState::Off).tab(tab);
        shown(&ctx, panel, crate::WINDOW_SIZE, (time, events))
    };
    let tab_key = egui::Event::Key {
        key: egui::Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    // The two tabs, then the first radio of the languages.
    draw(SettingsTab::General, 0.0, vec![]);
    for press in 1..=3 {
        draw(
            SettingsTab::General,
            f64::from(press),
            vec![tab_key.clone()],
        );
        draw(SettingsTab::General, f64::from(press) + 0.5, vec![]);
    }
    assert!(ctx.memory(egui::Memory::focused).is_some());

    draw(SettingsTab::Search, 5.0, vec![]);
    draw(SettingsTab::Search, 6.0, vec![]);

    assert_eq!(ctx.memory(egui::Memory::focused), None);
}

#[test]
fn a_tab_shows_its_groups_and_not_those_of_the_other() {
    let (settings, i18n) = (Settings::default(), Translator::new(Language::English));
    let groups = |tab| {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let panel = SettingsPanel::new(&settings, &i18n, HotkeyState::Off).tab(tab);
        let (_, output) = shown(&ctx, panel, crate::WINDOW_SIZE, (0.0, vec![]));
        let mut texts = drawn_texts(&output.shapes);
        texts.retain(|text| {
            ["LANGUAGE", "GAME", "HOTKEY", "OFFERS", "FILTERS"].contains(&text.as_str())
        });
        texts
    };

    let general: &[&str] = if crate::WORKS_WITH_THE_GAME {
        &["LANGUAGE", "GAME", "HOTKEY"]
    } else {
        &["LANGUAGE", "GAME"]
    };
    assert_eq!(groups(SettingsTab::default()), general);
    assert_eq!(groups(SettingsTab::Search), ["OFFERS", "FILTERS"]);
}

#[test]
fn a_click_on_the_other_tab_asks_for_it_even_with_the_list_of_the_keys_open() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let (settings, i18n) = (Settings::default(), Translator::new(Language::English));
    let panel =
        |keys_open| SettingsPanel::new(&settings, &i18n, HotkeyState::Off).keys_open(keys_open);
    let (_, output) = shown(&ctx, panel(false), crate::WINDOW_SIZE, (0.0, vec![]));
    let name = |name| {
        drawn_text(&output.shapes, |text| text == name)
            .map(|text| text.pos + text.galley.size() / 2.0)
            .expect("the name of the tab")
    };

    for (keys_open, time) in [(false, 1.0), (true, 2.0)] {
        // The list has the time to open before the click.
        let draw =
            |time, events| shown(&ctx, panel(keys_open), crate::WINDOW_SIZE, (time, events)).0;
        draw(time, vec![]);
        let click = |at| {
            let [_, _, action] = click_frames(at).map(|events| draw(time + 0.5, events));
            action
        };
        assert_eq!(
            click(name("Search")),
            Some(SettingsAction::Show(SettingsTab::Search)),
            "the list open: {keys_open}"
        );
        // The tab shown: a click outside the list, which exists only where the hotkey does.
        let closes = keys_open && crate::WORKS_WITH_THE_GAME;
        assert_eq!(
            click(name("General")),
            closes.then_some(SettingsAction::CloseKeys)
        );
    }
}

#[test]
fn a_tab_scrolls_to_its_disclaimer_under_the_tabs_and_starts_at_its_top_when_drawn_anew() {
    let size = crate::MIN_WINDOW_SIZE;
    let height = room(size).y;
    let (settings, i18n) = (Settings::default(), Translator::new(Language::English));
    let wheel = wheel(egui::MouseWheelUnit::Point, vec2(0.0, -400.0));
    let over = egui::Event::PointerMoved(egui::pos2(100.0, 200.0));

    for (tab, other) in [
        (SettingsTab::General, SettingsTab::Search),
        (SettingsTab::Search, SettingsTab::General),
    ] {
        // Without the hotkey nor the game, General fits in the lowest window: nothing to scroll.
        if tab == SettingsTab::General && !crate::WORKS_WITH_THE_GAME {
            continue;
        }
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let draw = |tab, time, events| {
            let panel = SettingsPanel::new(&settings, &i18n, HotkeyState::Off).tab(tab);
            shown(&ctx, panel, size, (time, events)).1
        };
        let name_top = |output: &egui::FullOutput| {
            drawn_text(&output.shapes, |text| text == "General").map(|text| text.pos.y)
        };
        // Down to the bottom of the tab, from `start`; what the last frame drew.
        let scrolled = |start: f64| {
            for frame in 0..4 {
                let events = vec![over.clone(), wheel.clone()];
                draw(tab, start + f64::from(frame) * 0.05, events);
            }
            for frame in 4..40 {
                draw(tab, start + f64::from(frame) * 0.05, vec![]);
            }
            draw(tab, start + 2.0, vec![])
        };

        let first = draw(tab, 0.0, vec![over.clone()]);
        assert_eq!(disclaimer_bottom(&first), None, "{tab:?}");
        let last = scrolled(1.0);
        let bottom = disclaimer_bottom(&last);
        assert!(
            bottom.is_some_and(|bottom| bottom <= height),
            "{bottom:?} of {height}: {tab:?}"
        );
        assert_eq!(name_top(&last), name_top(&first), "the tabs stay in place");

        // The other tab, then this one again.
        draw(other, 4.0, vec![]);
        assert_eq!(disclaimer_bottom(&draw(tab, 4.1, vec![])), None);
        // The settings closed, then opened again.
        assert!(disclaimer_bottom(&scrolled(5.0)).is_some());
        SettingsPanel::forget(&ctx);
        assert_eq!(disclaimer_bottom(&draw(tab, 8.0, vec![])), None);
    }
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

    let texts = drawn_texts(&output.shapes);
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
fn the_checkbox_of_the_hotkey_and_its_keys_are_on_one_middle() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);

    let (_, output) = hotkey_group(&ctx, &Settings::default(), false, vec![]);

    let middle = |name| {
        drawn_text(&output.shapes, |text| text == name)
            .map(|text| text.pos.y + text.galley.size().y / 2.0)
            .expect("its text")
    };
    let (title, keys) = (middle("Price check in the game"), middle("Ctrl+D"));
    assert!((title - keys).abs() < 0.1, "{title} and {keys}");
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
