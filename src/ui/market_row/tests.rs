use super::*;
use crate::exchange_currencies;
use crate::language::Language;
use crate::price::fixtures::price_list_with_days;
use crate::ui::{fixtures, install};

const FOLDED: RowState = RowState::Folded { is_even: true };

/// The row of the currency `id` worth `exalted`, 25 % more than the day before, on `quantity` units
/// exchanged. A Divine Orb is worth 400 ex and a Chaos Orb 20.
fn row<'a>(id: &str, exalted: f64, quantity: u32, i18n: &'a Translator) -> MarketRow<'a> {
    let days = [Some(exalted), Some(exalted / 1.25)];
    let mut prices = price_list_with_days(&[
        (id, exalted, &days),
        ("divine", 400.0, &[Some(400.0); 2]),
        ("chaos", 20.0, &[Some(20.0); 2]),
    ]);
    prices.currencies[0].price.quantity = quantity;
    MarketRow {
        currency: exchange_currencies::currency(id).expect("a currency"),
        snapshot: Some(CurrencySnapshot::of(&prices.currencies[0], &prices)),
        i18n,
    }
}

/// The row of a currency nobody exchanged lately.
fn unpriced(i18n: &Translator) -> MarketRow<'_> {
    MarketRow {
        currency: exchange_currencies::currency("vaal").expect("the Vaal Orb"),
        snapshot: None,
        i18n,
    }
}

#[test]
fn a_row_writes_its_price_in_the_orb_it_reads_best_in_with_its_change() {
    let i18n = Translator::new(Language::English);
    let spoken = |id, exalted| row(id, exalted, 10, &i18n).spoken();

    assert_eq!(spoken("annul", 60.0), "Orb of Annulment, 3 Chaos Orb, +25%");
    assert_eq!(
        spoken("annul", 800.0),
        "Orb of Annulment, 2 Divine Orb, +25%"
    );
    // Turned around.
    assert_eq!(
        spoken("transmute", 0.25),
        "Orb of Transmutation, 4 = 1 Exalted Orb, +25%"
    );
    assert_eq!(unpriced(&i18n).spoken(), "Vaal Orb, No price yet");
}

#[test]
fn a_row_has_the_name_of_the_currency_in_the_language_of_the_interface() {
    let i18n = Translator::new(Language::French);

    assert_eq!(unpriced(&i18n).spoken(), "Orbe vaal, Pas encore de prix");
}

#[test]
fn a_price_on_too_few_units_is_gray_with_its_change() {
    let i18n = Translator::new(Language::English);
    let gray = |quantity| {
        let row = row("annul", 60.0, quantity, &i18n);
        let TitleWorth::Price(price) = row.worth() else {
            panic!("a price");
        };
        (price.is_thin, row.change().tint)
    };

    assert_eq!(gray(10), (false, color::RISE));
    assert_eq!(gray(9), (true, color::WEAK));
}

/// "No price yet" goes to the edge of the window, over the column of the changes.
#[test]
fn a_row_keeps_room_for_a_change_with_a_price_alone() {
    let i18n = Translator::new(Language::English);
    let mut without_days = row("annul", 60.0, 10, &i18n);
    let prices = crate::price::fixtures::price_list(&[("annul", 60.0)]);
    without_days.snapshot = Some(CurrencySnapshot::of(&prices.currencies[0], &prices));

    let room = |row: &MarketRow| (row.change().text, row.change().width);

    assert_eq!(room(&without_days), (String::new(), CHANGE_WIDTH));
    assert_eq!(room(&unpriced(&i18n)), (String::new(), 0.0));
}

#[test]
fn the_tooltip_tells_the_whole_name_and_why_the_price_is_gray() {
    let i18n = Translator::new(Language::English);
    let why = "Low reliability: 3 exchanged in an hour";
    let thin = row("annul", 60.0, 3, &i18n);

    assert_eq!(row("annul", 60.0, 10, &i18n).untold(FOLDED, false), [""; 0]);
    assert_eq!(unpriced(&i18n).untold(FOLDED, false), [""; 0]);
    assert_eq!(thin.untold(FOLDED, false), [why]);
    assert_eq!(thin.untold(FOLDED, true), ["Orb of Annulment", why]);
    // Unfolded, its units exchanged say why.
    assert_eq!(thin.untold(RowState::Open, true), ["Orb of Annulment"]);
}

/// The longest names in the narrowest main window, beside the widest prices: each text in its
/// room, the name cut short of the price.
#[test]
fn no_text_covers_another_in_the_narrowest_window() {
    let i18n = Translator::new(Language::French);
    let longest = exchange_currencies::all()
        .filter(|currency| currency.category.is_some())
        .max_by_key(|currency| currency.name(Language::French).chars().count())
        .expect("a currency");
    for exalted in [0.0123, 12.34, 98_765.4] {
        let row = row(&longest.id, exalted, 10, &i18n);
        let ctx = egui::Context::default();
        install(&ctx);
        let output = fixtures::run_frame(&ctx, egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(360.0, HEIGHT));
            row.show(ui, rect, FOLDED);
        });
        let mut rooms: Vec<Rect> = fixtures::drawn_text_shapes(&output.shapes)
            .into_iter()
            .map(egui::epaint::TextShape::visual_bounding_rect)
            .collect();
        rooms.sort_by(|one, other| one.left().total_cmp(&other.left()));

        assert_eq!(rooms.len(), 3, "{exalted}");
        assert!(rooms[0].left() >= size::BAND_PADDING + ICON + ICON_GAP - 1.0);
        for pair in rooms.windows(2) {
            assert!(pair[0].right() <= pair[1].left(), "{exalted}: {rooms:?}");
        }
        assert!(rooms[2].right() <= 360.0 - size::BAND_PADDING + 1.0);
    }
}
