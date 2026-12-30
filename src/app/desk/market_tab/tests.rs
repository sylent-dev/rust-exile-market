use std::time::{Duration, SystemTime};

use super::*;
use crate::app::desk::fixtures::{Player, league};
use crate::language::Language;
use crate::market::MarketEvent;
use crate::price::fixtures::price_list;
use crate::ui::fixtures::{drawn_texts, run_frame};

/// The texts the tab draws for `player`, from top to bottom, those of a row in the order they are
/// drawn: its change, its price, its name.
fn texts(player: &mut Player) -> Vec<String> {
    let ctx = egui::Context::default();
    ui::install(&ctx);
    let i18n = Translator::new(Language::English);
    let output = run_frame(&ctx, egui::RawInput::default(), |ui| {
        player.desk.show_market(ui, &i18n);
    });
    drawn_texts(&output.shapes)
}

#[test]
fn popular_holds_the_three_orbs_every_price_is_in() {
    let mut player = Player::new();
    let mut prices = price_list(&[("exalted", 1.0), ("chaos", 20.0), ("divine", 400.0)]);
    prices.league = league();
    let _ = player.desk.apply_market(MarketEvent::Prices(prices), &[]);

    assert_eq!(
        texts(&mut player),
        [
            "20",
            "Divine Orb",
            "20",
            "Chaos Orb",
            "400 = 1",
            "Exalted Orb"
        ]
    );
}

#[test]
fn the_prices_of_the_market_are_those_of_now() {
    let mut player = Player::new();
    let now = SystemTime::now();
    player.prices(10.0, now, Duration::ZERO);
    let divine = |player: &mut Player| texts(player)[0].clone();
    let before = divine(&mut player);

    let mut prices = price_list(&[("divine", 600.0)]);
    prices.league = league();
    let _ = player.desk.apply_market(MarketEvent::Prices(prices), &[]);

    assert_eq!(
        (before.as_str(), divine(&mut player).as_str()),
        ("20", "30")
    );
}
