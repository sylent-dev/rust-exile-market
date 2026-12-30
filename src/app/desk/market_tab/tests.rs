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
use crate::ui::{CATEGORY_TITLE_HEIGHT, MARKET_ROW_HEIGHT};

mod motion;
mod offers;

/// The height of the search field, over the list.
const FIELD: f32 = 50.0;

/// The tab drawn frame after frame without a screen.
struct Tab {
    ctx: egui::Context,
    i18n: Translator,
    /// The height of its list.
    height: f32,
    time: f64,
    /// The time between two frames, in seconds.
    step: f64,
    /// Why the prices of the league aren't known, if they aren't.
    missing: Option<String>,
    /// What the last frame that asked something asked of the application.
    request: Option<DeskRequest>,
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
            // Short of the longest click, long enough for the motions to end.
            step: 0.5,
            missing: None,
            request: None,
        }
    }

    /// The texts of the list in view in the frame after `events`, each with its middle in the list,
    /// from top to bottom, those of a row in the order they are drawn: its change, its price, its
    /// name.
    fn frame(&mut self, desk: &mut Desk, events: Vec<Event>) -> Vec<(String, f32)> {
        self.time += self.step;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                vec2(420.0, FIELD + self.height),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let output = run_frame(&self.ctx, input, |ui| {
            let missing = self.missing.clone().map(MissingPrices::Why);
            if let Some(request) = desk.show_market(ui, &self.i18n, missing) {
                self.request = Some(request);
            }
        });
        let mut texts: Vec<(String, f32)> = drawn_text_shapes(&output.shapes)
            .into_iter()
            .map(|shape| {
                let middle = shape.visual_bounding_rect().center().y - FIELD;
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
        self.click_at(desk, pos2(60.0, FIELD + place));
        place
    }

    /// Clicks at `at` in the window.
    fn click_at(&mut self, desk: &mut Desk, at: Pos2) {
        for events in click_frames(at) {
            let _ = self.frame(desk, events);
        }
    }

    /// The texts in view once the pointer stayed at `at` in the window.
    fn hover(&mut self, desk: &mut Desk, at: Pos2) -> Vec<String> {
        let _ = self.frame(desk, vec![Event::PointerMoved(at)]);
        for _ in 0..3 {
            let _ = self.frame(desk, Vec::new());
        }
        self.texts(desk)
    }

    /// Edits the search and types `text` after what it holds.
    fn type_text(&mut self, desk: &mut Desk, text: &str) {
        self.click_at(desk, pos2(300.0, FIELD / 2.0));
        let _ = self.frame(desk, vec![Event::Text(text.to_owned())]);
    }

    /// Empties the search with its cross.
    fn clear_search(&mut self, desk: &mut Desk) {
        self.click_at(desk, pos2(400.0, FIELD / 2.0));
    }

    /// Turns the wheel down by `points` over the list, until it stops.
    fn scroll(&mut self, desk: &mut Desk, points: f32) {
        let turn = wheel(MouseWheelUnit::Point, vec2(0.0, -points));
        let _ = self.frame(
            desk,
            vec![Event::PointerMoved(pos2(200.0, FIELD + 150.0)), turn],
        );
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

/// Its place is under the end of the list all folded.
#[test]
fn one_of_the_last_categories_opened_goes_up_to_the_top_of_a_low_window() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(300.0);
    let _ = tab.click(desk, "Popular");
    tab.scroll(desk, 5000.0);

    let _ = tab.click(desk, "Uncut Gems");

    for _ in 0..5 {
        assert_close(tab.place(desk, "Uncut Gems"), AT_THE_TOP);
    }
}

/// The categories go from A to Z in the language of the player: each has another place.
#[test]
fn the_list_comes_back_on_its_open_category_in_another_language() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(300.0);
    let _ = tab.click(desk, "Popular");
    tab.scroll(desk, 5000.0);
    let _ = tab.click(desk, "Uncut Gems");
    let gems = desk
        .market_tab
        .currencies(MarketSection::Of(Category::UncutGems));
    let under_the_title = CATEGORY_TITLE_HEIGHT + MARKET_ROW_HEIGHT / 2.0;
    let first = gems[0].name(Language::English);
    assert_close(tab.place(desk, first), under_the_title);

    tab.i18n = Translator::new(Language::French);

    let first = gems[0].name(Language::French);
    for _ in 0..2 {
        assert_close(tab.place(desk, first), under_the_title);
    }
    // Once: the player scrolls it again.
    tab.scroll(desk, 64.0);
    assert!(!tab.texts(desk).contains(&first.to_owned()));
}

#[test]
fn opening_a_category_folds_the_one_that_was_open() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(300.0);

    let _ = tab.click(desk, "Currency");

    assert_eq!(
        desk.market_tab.open_section,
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
    assert_eq!(desk.market_tab.open_section, None);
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
    // The search stays over it, and finds its currencies once they are known.
    tab.type_text(&mut player.desk, "divine");
    assert_eq!(
        tab.texts(&mut player.desk),
        ["Prices unavailable, retrying…"]
    );
    give(&mut player, &[("divine", 400.0)]);
    tab.missing = None;
    assert!(
        tab.texts(&mut player.desk)
            .contains(&"Divine Orb".to_owned())
    );
}

/// The names of currencies among `texts`, with those of the categories.
fn names(texts: Vec<String>) -> Vec<String> {
    let is_name = |text: &String| text.chars().any(char::is_lowercase) && text != "No price yet";
    texts.into_iter().filter(is_name).collect()
}

#[test]
fn a_search_shows_the_names_it_finds_then_the_others_of_a_category_under_its_name() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(900.0);

    tab.type_text(desk, "ritu");

    let found = names(tab.texts(desk));
    let category = found.iter().position(|name| name == "Ritual").unwrap();
    assert!(category > 0, "{found:?}");
    assert!(found[..category].contains(&"Ritualistic Reliquary Key".to_owned()));
    assert!(
        found[category..]
            .iter()
            .any(|name| name.starts_with("Omen"))
    );
    assert!(!found.contains(&"Popular".to_owned()));
}

#[test]
fn a_search_that_finds_nothing_says_it_with_the_text_typed() {
    let mut player = player();
    let mut tab = Tab::new(300.0);

    tab.type_text(&mut player.desk, " xyzzy ");

    assert_eq!(
        tab.texts(&mut player.desk),
        ["No currency found for “xyzzy”"]
    );
}

#[test]
fn the_list_comes_back_on_its_open_category_once_the_search_is_empty() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(300.0);
    let _ = tab.click(desk, "Abyss");
    let list = tab.texts(desk);
    tab.type_text(desk, "rune");
    let results = tab.texts(desk);
    tab.scroll(desk, 400.0);
    assert_ne!(tab.texts(desk), results);

    // Another text starts from its first result.
    tab.type_text(desk, "s");
    let shown = tab.texts(desk);
    tab.scroll(desk, -5000.0);
    assert_eq!(tab.texts(desk), shown);

    tab.clear_search(desk);
    assert_eq!(tab.texts(desk), list);
    assert_close(tab.place(desk, "Abyss"), AT_THE_TOP);
    // The field is still edited.
    let _ = tab.frame(desk, vec![Event::Text("divine".to_owned())]);
    assert_eq!(names(tab.texts(desk))[0], "Divine Orb");
}

/// A space alone searches nothing.
#[test]
fn a_text_that_searches_the_same_thing_moves_nothing() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(300.0);
    tab.scroll(desk, 100.0);
    let list = tab.texts(desk);
    tab.type_text(desk, " ");
    assert_eq!(tab.texts(desk), list);

    tab.type_text(desk, "omen");
    tab.scroll(desk, 100.0);
    let results = tab.texts(desk);
    tab.type_text(desk, " ");
    assert_eq!(tab.texts(desk), results);
}

#[test]
fn the_results_keep_their_place_when_the_prices_refresh_until_the_text_changes() {
    let mut player = Player::new();
    give(&mut player, &[("annul", 400.0), ("alch", 20.0)]);
    let mut tab = Tab::new(300.0);
    tab.type_text(&mut player.desk, "orb of");
    let first = |tab: &mut Tab, desk: &mut Desk| names(tab.texts(desk))[0].clone();
    assert_eq!(first(&mut tab, &mut player.desk), "Orb of Annulment");

    give(&mut player, &[("annul", 400.0), ("alch", 2000.0)]);
    let desk = &mut player.desk;
    assert_eq!(first(&mut tab, desk), "Orb of Annulment");

    tab.clear_search(desk);
    tab.type_text(desk, "orb of");
    assert_eq!(first(&mut tab, desk), "Orb of Alchemy");
}

#[test]
fn the_results_follow_the_language_of_the_interface() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(300.0);
    tab.type_text(desk, "divine");
    assert_eq!(names(tab.texts(desk))[0], "Divine Orb");

    tab.i18n = Translator::new(Language::French);
    let found = names(tab.texts(desk));
    assert!(found[0].contains("divin"), "{found:?}");
}

/// The name of the currency unfolded.
fn open_name(desk: &Desk) -> Option<&'static str> {
    let open = desk.market_tab.open_currency?;
    Some(open.currency.name(Language::English))
}

/// What the open currency unfolds, right under its row: where its first line is.
fn unfolded_at(tab: &mut Tab, desk: &mut Desk) -> Option<f32> {
    let texts = tab.frame(desk, Vec::new());
    let mut unfolded = texts.iter().filter(|(text, _)| text == "EXCHANGED");
    let place = unfolded.next().map(|(_, middle)| *middle);
    assert!(unfolded.next().is_none(), "one at a time: {texts:?}");
    place
}

#[test]
fn a_click_on_a_row_unfolds_its_currency_in_place_of_the_other_and_another_one_folds_it() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(600.0);
    let folded = tab.texts(desk);
    assert_eq!(unfolded_at(&mut tab, desk), None);

    let _ = tab.click(desk, "Divine Orb");
    let days = unfolded_at(&mut tab, desk).expect("the days of the Divine Orb");
    assert!(tab.place(desk, "Divine Orb") < days);
    assert!(days < tab.place(desk, "Chaos Orb"));
    // Its price stays on its row, and is told in the other orbs beside the bars.
    assert_eq!(
        tab.texts(desk)[2..9],
        [
            "20",
            "Divine Orb",
            "ALSO WORTH",
            "400",
            "EXCHANGED",
            "10/h",
            "Jan 1"
        ]
    );

    let _ = tab.click(desk, "Chaos Orb");
    let days = unfolded_at(&mut tab, desk).expect("the days of the Chaos Orb");
    assert!(tab.place(desk, "Chaos Orb") < days);

    let _ = tab.click(desk, "Chaos Orb");
    assert_eq!(tab.texts(desk), folded);
}

/// In place of that of the row, whose price is on too few units.
#[test]
fn the_orb_of_the_price_of_the_open_currency_has_its_tooltip() {
    let mut player = Player::new();
    let mut prices = price_list(&[("chaos", 20.0), ("divine", 400.0)]);
    prices.league = league();
    for currency in &mut prices.currencies {
        currency.price.quantity = 3;
    }
    let _ = player.desk.apply_market(MarketEvent::Prices(prices), &[]);
    let desk = &mut player.desk;
    let mut tab = Tab::new(600.0);
    let row = FIELD + tab.place(desk, "Divine Orb");
    let of_the_row = "Low reliability: 3 exchanged in an hour".to_owned();
    let of_the_orb = "1 = 20 Exalted Orbs".to_owned();

    let texts = tab.hover(desk, pos2(340.0, row));
    assert!(texts.contains(&of_the_row) && !texts.contains(&of_the_orb));

    let _ = tab.click(desk, "Divine Orb");
    let texts = tab.hover(desk, pos2(340.0, row));
    assert!(
        !texts.contains(&of_the_row) && texts.contains(&of_the_orb),
        "{texts:?}"
    );
}

#[test]
fn a_currency_without_a_price_unfolds_why() {
    let mut player = player();
    let mut tab = Tab::new(600.0);
    tab.type_text(&mut player.desk, "vaal orb");

    let _ = tab.click(&mut player.desk, "Vaal Orb");

    assert!(
        tab.texts(&mut player.desk)
            .contains(&"No price found for this item in Standard.".to_owned())
    );
}

/// Whatever was unfolded over it, and once folded at the end of the list, which goes down with it.
#[test]
fn the_row_clicked_stays_under_the_pointer() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(400.0);
    let _ = tab.click(desk, "Currency");
    tab.scroll(desk, 60.0);
    let shown = names(tab.texts(desk));
    // Under the title of the category: a row, one under it, one over it, then the same one again.
    for row in [&shown[4], &shown[6], &shown[5]] {
        let clicked = tab.click(desk, row);
        assert_eq!(open_name(desk), Some(row.as_str()));
        assert_close(tab.place(desk, row), clicked);
    }
    let clicked = tab.click(desk, &shown[5]);
    assert_eq!(open_name(desk), None);
    assert_close(tab.place(desk, &shown[5]), clicked);

    // At the end of the results.
    tab.type_text(desk, "omen");
    tab.scroll(desk, 50_000.0);
    let end = names(tab.texts(desk));
    let last = end.last().expect("an Omen");
    let at_the_end = tab.place(desk, last);
    let _ = tab.click(desk, last);
    tab.scroll(desk, 50_000.0);
    assert!(tab.place(desk, last) < at_the_end);
    let _ = tab.click(desk, last);
    assert_close(tab.place(desk, last), at_the_end);
}

/// Its days go under it, and a click there folds it rather than reach what is under.
#[test]
fn the_title_of_the_open_currency_stays_under_that_of_its_category_while_its_days_scroll() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(300.0);
    let _ = tab.click(desk, "Currency");
    let _ = tab.click(desk, "Divine Orb");
    let under_the_title = CATEGORY_TITLE_HEIGHT + MARKET_ROW_HEIGHT / 2.0;

    tab.scroll(desk, 100.0);

    assert_close(tab.place(desk, "Currency"), AT_THE_TOP);
    assert_close(tab.place(desk, "Divine Orb"), under_the_title);
    let _ = tab.click(desk, "Divine Orb");
    assert_eq!(unfolded_at(&mut tab, desk), None);
    assert_close(tab.place(desk, "Divine Orb"), under_the_title);

    // Among the results of a search, at the top.
    tab.type_text(desk, "orb");
    let first = names(tab.texts(desk))[0].clone();
    let _ = tab.click(desk, &first);
    tab.scroll(desk, 30.0);
    assert_close(tab.place(desk, &first), MARKET_ROW_HEIGHT / 2.0);
}

#[test]
fn another_category_or_another_text_folds_the_open_currency() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(600.0);
    let is_open = |desk: &Desk| desk.market_tab.open_currency.is_some();

    let _ = tab.click(desk, "Divine Orb");
    assert!(is_open(desk));
    let _ = tab.click(desk, "Currency");
    assert!(!is_open(desk));

    let _ = tab.click(desk, "Divine Orb");
    tab.type_text(desk, "divine");
    assert!(!is_open(desk));

    let _ = tab.click(desk, "Divine Orb");
    // A space alone searches the same thing.
    tab.type_text(desk, " ");
    assert!(is_open(desk));
    tab.clear_search(desk);
    assert!(!is_open(desk));
}
