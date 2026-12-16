//! The status bar: the age of each data source, or, while the settings are open, the version,
//! the author and the link to the donation page (with a link to a newer version, when one is
//! out).
//! In the window over the game, the league on its right, and while it has the keyboard (one of
//! its fields edited, or the active window on a single screen), a line that says so in place of
//! the ages.

use egui::{Align, Frame, Label, Layout, Panel, Rect, RichText, Ui, pos2};

use std::time::Duration;

use super::theme::{LeagueModeColors, color, size, text};
use super::widgets;
use crate::i18n::{Message, Translator};
use crate::league::League;
use crate::session::PricesState;
use crate::update::Release;

/// The state of the trade site in the status bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeStatus {
    /// No search yet in this session.
    Idle,
    /// The age of the last search.
    Searched(Duration),
    /// A long wait before the next search.
    Waiting(Duration),
}

/// Who has the keys while the window over the game shows, which its status bar says: the game,
/// unless the window has them.
#[derive(Debug, Clone, Copy)]
pub struct KeyboardOwner {
    /// The window took the keyboard, while one of its fields is edited.
    pub window_holds_it: bool,
    /// The window is the active window, on a single screen.
    pub window_is_active: bool,
}

/// What the status bar shows.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Line<'a> {
    Sources(PricesState, TradeStatus),
    /// The version, the author and the link to the donation page, with the newer version, if one
    /// is out.
    Author(Option<&'a Release>),
    /// The keys go to the window over the game, not to the game.
    Keyboard,
    /// The window over the game is the active window on a single screen: the keys go to it.
    KeyboardSingleScreen,
}

/// The space on each side of the league name.
const LEAGUE_PADDING: f32 = 10.0;

/// The status bar, at the bottom of the window: one line, and the league in the window over the
/// game.
pub struct StatusBar<'a> {
    i18n: &'a Translator,
    line: Line<'a>,
    league: Option<&'a League>,
}

impl<'a> StatusBar<'a> {
    /// The age of each data source.
    #[must_use]
    pub fn sources(i18n: &'a Translator, prices: PricesState, trade: TradeStatus) -> Self {
        Self {
            i18n,
            line: Line::Sources(prices, trade),
            league: None,
        }
    }

    /// With `league` on the right, on the color of its trade and the whole height of the bar,
    /// not clickable: in the window over the game, which has no title bar.
    #[must_use]
    pub fn league(mut self, league: Option<&'a League>) -> Self {
        self.league = league;
        self
    }

    /// In place of the ages of the sources while the window over the game has the keys, as
    /// `keyboard` says, so that the game gets none: the active window on a single screen, where
    /// Esc or a click outside gives them back, even while one of its fields is edited, since it
    /// says more; otherwise a field edited, where Enter or Esc gives the keyboard back.
    #[must_use]
    pub fn keyboard(mut self, keyboard: KeyboardOwner) -> Self {
        if keyboard.window_is_active {
            self.line = Line::KeyboardSingleScreen;
        } else if keyboard.window_holds_it {
            self.line = Line::Keyboard;
        }
        self
    }

    /// The version, the author and the link to the donation page, while the settings are open,
    /// and `update`, a newer version out, as a link after the running one.
    #[must_use]
    pub fn author(i18n: &'a Translator, update: Option<&'a Release>) -> Self {
        Self {
            i18n,
            line: Line::Author(update),
            league: None,
        }
    }

    /// Draws the bar at the bottom of the window: its line, and the league on the right when it has
    /// one.
    pub fn show(self, ui: &mut Ui) {
        Panel::bottom("status-bar")
            .exact_size(size::STATUS_BAR_HEIGHT)
            .frame(Frame::NONE.fill(color::BAND_A))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let league_width = self
                    .league
                    .map_or(0.0, |league| Self::league_block(ui, league));
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    // The padding of the band on both sides, or before the league.
                    let right = if self.league.is_some() {
                        league_width + LEAGUE_PADDING
                    } else {
                        size::BAND_PADDING
                    };
                    ui.set_max_width(ui.available_width() - right);
                    ui.add_space(size::BAND_PADDING);
                    match self.line {
                        Line::Sources(prices, trade) => self.sources_line(ui, prices, trade),
                        Line::Author(update) => self.author_line(ui, update),
                        Line::Keyboard => self.keyboard_line(ui, Message::StatusKeyboard),
                        Line::KeyboardSingleScreen => {
                            self.keyboard_line(ui, Message::StatusKeyboardSingleScreen);
                        }
                    }
                });
            });
    }

    /// Where the keys go, in the text color: the game no longer gets the keys the player types.
    fn keyboard_line(&self, ui: &mut Ui, message: Message) {
        let line = self.i18n.text(message);
        ui.add(Label::new(small(line).color(color::TEXT)).truncate());
    }

    /// The league name in the text color on the color of its trade, at the right of the bar and
    /// its whole height, cut past half of it; its width.
    fn league_block(ui: &Ui, league: &League) -> f32 {
        let bar = ui.max_rect();
        // At most half of the bar, cut with "…": the ages of the sources keep the rest.
        let galley = widgets::truncated_line(ui, league.name(), text::small(), bar.width() / 2.0);
        let width = galley.size().x + 2.0 * LEAGUE_PADDING;
        let block = Rect::from_min_max(pos2(bar.right() - width, bar.top()), bar.right_bottom());
        let painter = ui.painter();
        painter.rect_filled(block, 0.0, LeagueModeColors::of(league.mode()).background);
        let top = block.center().y - galley.size().y / 2.0;
        painter.galley(
            pos2(block.left() + LEAGUE_PADDING, top),
            galley,
            color::TEXT,
        );
        width
    }

    /// The age of the prices and of the last trade site search, or the long wait before the
    /// next one.
    fn sources_line(&self, ui: &mut Ui, prices: PricesState, trade: TradeStatus) {
        let i18n = self.i18n;
        let prices = match prices {
            PricesState::Downloading { .. } => i18n.text(Message::StatusPricesDownloading),
            PricesState::Unavailable(_) => i18n.text(Message::StatusPricesUnavailable),
            PricesState::Known { age, failure: None } => i18n.status_prices(&i18n.age(age)),
            PricesState::Known {
                age,
                failure: Some(failure),
            } => i18n.status_prices_failed(failure, &i18n.age(age)),
        };
        let trade = match trade {
            TradeStatus::Idle => i18n.text(Message::StatusTradeIdle),
            TradeStatus::Searched(age) => i18n.status_trade(&i18n.age(age)),
            TradeStatus::Waiting(wait) => i18n.status_trade_wait(wait),
        };
        let line = i18n.status_bar(&prices, &trade);
        // Cut with "…" in a narrow window, and shown whole under the pointer.
        ui.add(Label::new(faint(line)).truncate());
    }

    /// The version, `update`, a newer version, as a link after it, the author, then the link to
    /// the donation page: in a narrow window, the author is cut with "…", the links kept whole
    /// (the mock-up, section "Ko-fi in the status bar (22ac)").
    fn author_line(&self, ui: &mut Ui, update: Option<&Release>) {
        ui.add(Label::new(faint(format!(
            "{} {}",
            crate::APP_NAME,
            crate::VERSION
        ))));
        if let Some(release) = update {
            ui.add(Label::new(faint(text::SEPARATOR)));
            let label = self.i18n.status_update(&release.version.to_string());
            widgets::link(ui, &label, &release.page);
        }
        let donation = self.i18n.text(Message::DonationLink);
        // The separator and the link drawn after the author, measured as one text: the bar puts
        // no space between its items (`show`), so that the author is cut before them.
        let donation_width =
            widgets::text_line(ui, format!("{}{donation}", text::SEPARATOR), text::small())
                .size()
                .x;
        let author = format!("{}{}", text::SEPARATOR, self.i18n.made_by());
        ui.scope(|ui| {
            ui.set_max_width((ui.available_width() - donation_width).max(0.0));
            ui.add(Label::new(faint(author)).truncate());
        });
        ui.add(Label::new(faint(text::SEPARATOR)));
        widgets::link(ui, &donation, crate::DONATION_PAGE);
    }
}

/// A line of the bar in its small face.
fn small(line: impl Into<String>) -> RichText {
    RichText::new(line).font(text::small())
}

/// A line of the bar in its small face, faint.
fn faint(line: impl Into<String>) -> RichText {
    small(line).color(color::FAINT)
}

#[cfg(test)]
mod tests {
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
        };
        let game = KeyboardOwner {
            window_holds_it: false,
            window_is_active: false,
        };

        assert_eq!(keyboard_line(&i18n, field), Line::Keyboard);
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
        };
        // The frame the window becomes the active one while a field holds the keyboard, on Linux.
        let single_screen_while_held = KeyboardOwner {
            window_holds_it: true,
            ..single_screen
        };

        assert_eq!(
            keyboard_line(&i18n, single_screen),
            Line::KeyboardSingleScreen
        );
        assert_eq!(
            keyboard_line(&i18n, single_screen_while_held),
            Line::KeyboardSingleScreen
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
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(vec![egui::Event::PointerMoved(at)], width);
            self.frame(vec![button(true)], width);
            self.frame(vec![button(false)], width).1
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
    const RELEASE_PAGE: &str =
        "https://github.com/sylent-dev/rust-exile-market/releases/tag/v0.10.1";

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
}
