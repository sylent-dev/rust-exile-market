use super::*;
use crate::market::Failure;
use egui::{Context, RawInput, pos2, vec2};

/// The width of the league block in a status bar of the narrow window.
fn league_width(name: &str) -> (f32, f32) {
    let ctx = Context::default();
    crate::ui::install(&ctx);
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(420.0, 28.0))),
        ..Default::default()
    };
    let mut widths = (0.0, 0.0);
    crate::ui::fixtures::run_frame(&ctx, input, |ui| {
        widths = (
            StatusBar::league_block(ui, &League::new(name)),
            ui.max_rect().width(),
        );
    });
    widths
}

/// The line of a status bar of the sources, with the keys held by `keyboard`.
fn keyboard_line(i18n: &Translator, keyboard: KeyboardOwner) -> Line<'_> {
    StatusBar::sources(
        i18n,
        PricesState::Unavailable(Failure::Unreachable),
        TradeStatus::Idle,
    )
    .keyboard(keyboard)
    .line
}

#[test]
fn the_keyboard_held_takes_the_place_of_the_sources() {
    let i18n = Translator::new(crate::language::Language::English);
    let field = KeyboardOwner {
        window_holds_it: true,
        window_is_active: false,
        moving_away_closes: false,
    };
    let game = KeyboardOwner {
        window_holds_it: false,
        ..field
    };
    // On two screens, the pointer moving away gives no key back: the game has them.
    let not_pinned = KeyboardOwner {
        moving_away_closes: true,
        ..field
    };

    for held in [field, not_pinned] {
        assert_eq!(
            keyboard_line(&i18n, held),
            Line::Keyboard(Message::StatusKeyboard)
        );
    }
    assert_eq!(
        keyboard_line(&i18n, game),
        Line::Sources(
            PricesState::Unavailable(Failure::Unreachable),
            TradeStatus::Idle
        )
    );
}

#[test]
fn on_a_single_screen_the_line_says_esc_closes_even_while_a_field_is_edited() {
    let i18n = Translator::new(crate::language::Language::English);
    let single_screen = KeyboardOwner {
        window_holds_it: false,
        window_is_active: true,
        moving_away_closes: false,
    };
    // The frame the window becomes the active one while a field holds the keyboard, on Linux.
    let single_screen_while_held = KeyboardOwner {
        window_holds_it: true,
        ..single_screen
    };

    for keyboard in [single_screen, single_screen_while_held] {
        assert_eq!(
            keyboard_line(&i18n, keyboard),
            Line::Keyboard(Message::StatusKeyboardSingleScreen)
        );
    }
}

#[test]
fn on_a_single_screen_the_line_says_moving_away_closes_until_the_window_is_pinned() {
    let i18n = Translator::new(crate::language::Language::English);
    let opened = KeyboardOwner {
        window_holds_it: false,
        window_is_active: true,
        moving_away_closes: true,
    };
    let pinned = KeyboardOwner {
        moving_away_closes: false,
        ..opened
    };

    assert_eq!(
        keyboard_line(&i18n, opened),
        Line::Keyboard(Message::StatusKeyboardSingleScreenMoveAway)
    );
    assert_eq!(
        i18n.text(Message::StatusKeyboardSingleScreenMoveAway),
        "Keys go here · Esc or move away: back to the game"
    );
    assert_eq!(
        keyboard_line(&i18n, pinned),
        Line::Keyboard(Message::StatusKeyboardSingleScreen)
    );
}

#[test]
fn a_short_league_name_takes_its_width_and_the_padding() {
    let (block, bar) = league_width("Standard");

    assert!(block > 2.0 * LEAGUE_PADDING);
    assert!(block < bar / 2.0);
}

/// The line of the settings alone, in `language`, with `update` out, drawn frame after frame
/// in one context.
struct AuthorLine {
    ctx: Context,
    i18n: Translator,
    update: Option<Release>,
}

impl AuthorLine {
    fn new(language: crate::language::Language, update: Option<&str>) -> Self {
        let ctx = Context::default();
        crate::ui::install(&ctx);
        let update = update.map(|version| Release {
            version: crate::update::Version::parse(version).expect("a version"),
            page: RELEASE_PAGE.to_owned(),
        });
        Self {
            ctx,
            i18n: Translator::new(language),
            update,
        }
    }

    /// One frame with `events`, in a bar of `width`: the rectangle of the line, and the
    /// addresses the frame opens.
    fn frame(&self, events: Vec<egui::Event>, width: f32) -> (Rect, Vec<String>) {
        let input = RawInput {
            events,
            ..Default::default()
        };
        let update = self.update.as_ref();
        let mut line = Rect::NOTHING;
        let output = crate::ui::fixtures::run_frame(&self.ctx, input, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            // On top rather than centered as in the bar, so that the rectangle of the line is
            // as high as its text, not as the screen.
            ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                ui.set_max_width(width);
                StatusBar::author(&self.i18n, update).author_line(ui, update);
                line = ui.min_rect();
            });
        });
        let opened = output
            .platform_output
            .commands
            .into_iter()
            .filter_map(|command| match command {
                egui::OutputCommand::OpenUrl(open) => Some(open.url),
                _ => None,
            })
            .collect();
        (line, opened)
    }

    /// The addresses opened by a click at `at`, in a bar of `width`.
    fn click(&self, at: egui::Pos2, width: f32) -> Vec<String> {
        let [_, _, (_, opened)] =
            crate::ui::fixtures::click_frames(at).map(|events| self.frame(events, width));
        opened
    }

    /// The addresses opened by `key`, pressed then released.
    fn press(&self, key: egui::Key) -> Vec<String> {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let mut opened = self.frame(vec![event(true)], FIRST_WIDTH).1;
        opened.extend(self.frame(vec![event(false)], FIRST_WIDTH).1);
        opened
    }
}

/// The bar of the window at its first size, less the padding of the band on both sides.
const FIRST_WIDTH: f32 = crate::WINDOW_SIZE[0] - 2.0 * size::BAND_PADDING;
/// The bar of the narrowest window, less the padding of the band on both sides.
const NARROWEST_WIDTH: f32 = crate::MIN_WINDOW_SIZE[0] - 2.0 * size::BAND_PADDING;
/// A version of two digits, the longest of the next ones.
const LONG_VERSION: &str = "0.10.1";
/// The page of the newer version of the tests.
const RELEASE_PAGE: &str = "https://github.com/sylent-dev/rust-exile-market/releases/tag/v0.10.1";

#[test]
fn a_click_on_the_link_at_the_end_of_the_line_opens_the_donation_page() {
    let bar = AuthorLine::new(crate::language::Language::English, None);
    let (rect, _) = bar.frame(vec![], FIRST_WIDTH);

    let link = pos2(rect.right() - 4.0, rect.center().y);
    assert_eq!(
        bar.click(link, FIRST_WIDTH),
        vec![crate::DONATION_PAGE.to_owned()]
    );
    let version = pos2(rect.left() + 4.0, rect.center().y);
    assert_eq!(bar.click(version, FIRST_WIDTH), Vec::<String>::new());
}

#[test]
fn the_link_reached_with_the_keyboard_opens_the_donation_page_with_enter() {
    let bar = AuthorLine::new(crate::language::Language::English, None);
    bar.frame(vec![], FIRST_WIDTH);

    assert_eq!(bar.press(egui::Key::Tab), Vec::<String>::new());
    assert_eq!(
        bar.press(egui::Key::Enter),
        vec![crate::DONATION_PAGE.to_owned()]
    );
}

#[test]
fn the_link_of_a_newer_version_comes_before_the_donation_page_and_opens_its_page() {
    let bar = AuthorLine::new(crate::language::Language::English, Some(LONG_VERSION));
    bar.frame(vec![], FIRST_WIDTH);

    assert_eq!(bar.press(egui::Key::Tab), Vec::<String>::new());
    assert_eq!(bar.press(egui::Key::Enter), vec![RELEASE_PAGE.to_owned()]);
    assert_eq!(bar.press(egui::Key::Tab), Vec::<String>::new());
    assert_eq!(
        bar.press(egui::Key::Enter),
        vec![crate::DONATION_PAGE.to_owned()]
    );
}

#[test]
fn the_longest_line_fits_the_first_width_and_cuts_the_author_in_the_narrowest_window() {
    for language in crate::language::Language::ALL {
        let bar = AuthorLine::new(language, Some(LONG_VERSION));
        let whole = bar.frame(vec![], f32::INFINITY).0.width();

        // At the first size of the window, the whole line.
        let first = bar.frame(vec![], FIRST_WIDTH).0;
        assert!(
            (first.width() - whole).abs() < 0.5,
            "{} of {whole} in {language:?}",
            first.width()
        );
        // In the narrowest window, the author cut on one line, the link still whole at the end.
        assert!(whole > NARROWEST_WIDTH, "{whole} in {language:?}");
        let narrowest = bar.frame(vec![], NARROWEST_WIDTH).0;
        assert!(
            narrowest.width() <= NARROWEST_WIDTH + 0.5,
            "{} of {NARROWEST_WIDTH} in {language:?}",
            narrowest.width()
        );
        assert!(
            (narrowest.height() - first.height()).abs() < 0.5,
            "{} high, {} at the first width, in {language:?}",
            narrowest.height(),
            first.height()
        );
        let link = pos2(narrowest.right() - 4.0, narrowest.center().y);
        assert_eq!(
            bar.click(link, NARROWEST_WIDTH),
            vec![crate::DONATION_PAGE.to_owned()],
            "{language:?}"
        );
    }
}

#[test]
fn a_long_league_name_is_cut_at_half_of_the_bar() {
    let (block, bar) =
        league_width("Forbidden Rites of the Very Long Name of a Private League With Friends");

    assert!(
        block <= bar / 2.0 + 2.0 * LEAGUE_PADDING + 1.0,
        "{block} of {bar}"
    );
}
