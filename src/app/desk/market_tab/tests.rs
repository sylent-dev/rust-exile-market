use std::time::{Duration, SystemTime};

use egui::{Event, MouseWheelUnit, Pos2, Rect, pos2, vec2};

use super::*;
use crate::app::desk::fixtures::{Player, league};
use crate::exchange_currencies::Category;
use crate::language::Language;
use crate::market::MarketEvent;
use crate::price::PriceList;
use crate::price::fixtures::price_list;
use crate::ui::fixtures::{click_frames, drawn_text_shapes, run_frame, wheel};

/// The tab drawn frame after frame without a screen, `height` points high.
struct Tab {
    ctx: egui::Context,
    i18n: Translator,
    height: f32,
    time: f64,
    /// Why the prices of the league aren't known, if they aren't.
    missing: Option<String>,
}

impl Tab {
    fn new(height: f32) -> Self {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        Self {
            ctx,
            i18n: Translator::new(Language::English),
            height,
            time: 0.0,
            missing: None,
        }
    }

    /// The texts of the frame after `events` that are in view, each with its middle, from top to
    /// bottom, those of a row in the order they are drawn: its change, its price, its name.
    fn frame(&mut self, desk: &mut Desk, events: Vec<Event>) -> Vec<(String, f32)> {
        // Short of the longest click, long enough for the motions to end.
        self.time += 0.3;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(420.0, self.height))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let output = run_frame(&self.ctx, input, |ui| {
            let missing = self.missing.clone().map(MissingPrices::Why);
            desk.show_market(ui, &self.i18n, missing);
        });
        let mut texts: Vec<(String, f32)> = drawn_text_shapes(&output.shapes)
            .into_iter()
            .map(|shape| {
                let middle = shape.visual_bounding_rect().center().y;
                (shape.galley.text().to_owned(), middle)
            })
            .filter(|(_, middle)| (0.0..self.height).contains(middle))
            .collect();
        texts.sort_by(|(_, one), (_, other)| (one / 8.0).round().total_cmp(&(other / 8.0).round()));
        texts
    }

    /// The texts in view.
    fn texts(&mut self, desk: &mut Desk) -> Vec<String> {
        let texts = self.frame(desk, Vec::new()).into_iter();
        texts.map(|(text, _)| text).collect()
    }

    /// Where the title `name` is in view.
    fn place(&mut self, desk: &mut Desk, name: &str) -> f32 {
        let texts = self.frame(desk, Vec::new());
        let found = texts.iter().find(|(text, _)| text == name);
        found.unwrap_or_else(|| panic!("{name} in {texts:?}")).1
    }

    /// Clicks the title `name`; where it was.
    fn click(&mut self, desk: &mut Desk, name: &str) -> f32 {
        let place = self.place(desk, name);
        for events in click_frames(pos2(60.0, place)) {
            let _ = self.frame(desk, events);
        }
        place
    }

    /// Turns the wheel down by `points` over the list, until it stops.
    fn scroll(&mut self, desk: &mut Desk, points: f32) {
        let turn = wheel(MouseWheelUnit::Point, vec2(0.0, -points));
        let _ = self.frame(desk, vec![Event::PointerMoved(pos2(200.0, 150.0)), turn]);
        for _ in 0..20 {
            let _ = self.frame(desk, Vec::new());
        }
    }
}

/// The middle of the title at the top of the list.
const AT_THE_TOP: f32 = CATEGORY_TITLE_HEIGHT / 2.0;

/// The prices of `currencies` in the league of the tests, given to `player`.
fn give(player: &mut Player, currencies: &[(&str, f64)]) {
    let mut prices: PriceList = price_list(currencies);
    prices.league = league();
    let _ = player.desk.apply_market(MarketEvent::Prices(prices), &[]);
}

/// A player with the prices of a few orbs.
fn player() -> Player {
    let mut player = Player::new();
    give(
        &mut player,
        &[("exalted", 1.0), ("chaos", 20.0), ("divine", 400.0)],
    );
    player
}

/// The same place, whatever the letters of a name that go under its line.
fn assert_close(one: f32, other: f32) {
    assert!((one - other).abs() < 3.0, "{one} and {other}");
}

#[test]
fn popular_alone_is_open_at_the_launch_with_the_three_orbs_every_price_is_in() {
    let texts = Tab::new(300.0).texts(&mut player().desk);

    assert_eq!(
        texts[..8],
        [
            "Popular",
            "3",
            "20",
            "Divine Orb",
            "20",
            "Chaos Orb",
            "400 = 1",
            "Exalted Orb"
        ]
    );
    // Then the titles of the categories.
    assert_eq!([&texts[8], &texts[10]], ["Currency", "Abyss"]);
}

#[test]
fn the_prices_of_the_market_are_those_of_now() {
    let mut player = Player::new();
    player.prices(10.0, SystemTime::now(), Duration::ZERO);
    let mut tab = Tab::new(300.0);
    let before = tab.texts(&mut player.desk)[2].clone();

    give(&mut player, &[("divine", 600.0)]);

    let now = tab.texts(&mut player.desk)[2].clone();
    assert_eq!((before.as_str(), now.as_str()), ("20", "30"));
}

/// Wherever it is in the list, the last one too, though nothing is under it.
#[test]
fn a_category_opened_goes_up_to_the_top_and_back_once_folded() {
    for (height, name, before) in [
        (300.0, "Abyss", "Currency"),
        (900.0, "Essences", "Delirium"),
        (900.0, "Uncut Gems", "Soul Cores"),
    ] {
        let mut player = player();
        let desk = &mut player.desk;
        let mut tab = Tab::new(height);
        // Folded, so that every title is where it goes back to.
        let _ = tab.click(desk, "Popular");
        assert_close(tab.place(desk, "Popular"), AT_THE_TOP);

        let clicked = tab.click(desk, name);
        assert!(clicked > AT_THE_TOP * 2.0, "{name}");
        assert_close(tab.place(desk, name), AT_THE_TOP);
        assert!(!tab.texts(desk).contains(&before.to_owned()), "{name}");

        let _ = tab.click(desk, name);
        assert_close(tab.place(desk, name), clicked);
        assert!(tab.texts(desk).contains(&before.to_owned()), "{name}");
    }
}

#[test]
fn opening_a_category_folds_the_one_that_was_open() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(300.0);

    let _ = tab.click(desk, "Currency");

    assert_eq!(
        desk.market.open,
        Some(MarketSection::Of(Category::Currency))
    );
    tab.scroll(desk, -5000.0);
    // The first row of Currency is right under its title, itself right under that of Popular.
    let texts = tab.texts(desk);
    assert_eq!([&texts[0], &texts[2]], ["Popular", "Currency"]);
}

/// Its rows go under it, and a click there folds it rather than reach the row.
#[test]
fn the_title_of_the_open_category_stays_at_the_top_while_its_rows_scroll() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(300.0);
    let _ = tab.click(desk, "Currency");
    let rows = tab.texts(desk);

    tab.scroll(desk, 200.0);

    assert_ne!(tab.texts(desk), rows);
    assert_close(tab.place(desk, "Currency"), AT_THE_TOP);
    let _ = tab.click(desk, "Currency");
    assert_eq!(desk.market.open, None);
}

#[test]
fn the_rows_of_an_open_category_move_only_once_it_is_opened_again() {
    let mut player = Player::new();
    give(&mut player, &[("divine", 400.0), ("chaos", 20.0)]);
    let mut tab = Tab::new(300.0);
    let _ = tab.click(&mut player.desk, "Currency");
    let first = |tab: &mut Tab, desk: &mut Desk| {
        let orbs = ["Divine Orb", "Chaos Orb"];
        let mut texts = tab.texts(desk).into_iter();
        texts.find(|text| orbs.contains(&text.as_str()))
    };
    assert_eq!(
        first(&mut tab, &mut player.desk).as_deref(),
        Some("Divine Orb")
    );

    give(&mut player, &[("divine", 400.0), ("chaos", 2000.0)]);
    let desk = &mut player.desk;
    assert_eq!(first(&mut tab, desk).as_deref(), Some("Divine Orb"));

    let _ = tab.click(desk, "Currency");
    let _ = tab.click(desk, "Currency");
    assert_eq!(first(&mut tab, desk).as_deref(), Some("Chaos Orb"));
}

#[test]
fn without_the_prices_of_the_league_what_becomes_of_them_takes_the_place_of_the_list() {
    let mut player = Player::new();
    let mut tab = Tab::new(300.0);
    tab.missing = Some("Prices unavailable, retrying…".to_owned());

    assert_eq!(
        tab.texts(&mut player.desk),
        ["Prices unavailable, retrying…"]
    );
}
