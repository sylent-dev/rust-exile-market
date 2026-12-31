use super::*;
use crate::item::CopiedItem;
use crate::language::Language;
use crate::market::Failure;
use crate::price::PriceList;
use crate::price::fixtures::price_list_with_days;
use crate::session::PricesState;
use crate::ui::{fixtures, install};

/// Greater Exalted Orbs at 5 ex: 7.5 on the oldest day, 22 December, then no price for a day. A
/// Divine Orb is worth 400 ex and a Chaos Orb 20.
const DAYS: [Option<f64>; 7] = [
    Some(5.5),
    Some(6.0),
    Some(4.0),
    Some(5.0),
    Some(6.5),
    None,
    Some(7.5),
];

/// The prices with that of `id`, worth `exalted`.
fn prices(id: &str, exalted: f64) -> PriceList {
    price_list_with_days(&[(id, exalted, &DAYS)])
}

/// The snapshot of the only currency of `prices`.
fn snapshot(prices: &PriceList) -> CurrencySnapshot {
    CurrencySnapshot::of(&prices.currencies[0], prices)
}

/// `count` units of the currency `name`, copied.
fn copied(name: &str, count: u32) -> Item {
    let text = format!(
        "Item Class: Stackable Currency\nRarity: Currency\n{name}\n--------\nStack Size: {count}/20"
    );
    Item::parse(&CopiedItem::from_text(&text).expect("an item")).expect("a currency")
}

/// The block of `item`, the currency `id`, at `price`, some time after its bars rose.
fn block<'a>(
    item: &'a Item,
    id: &'a str,
    price: Result<CurrencySnapshot, NoFixedPrice>,
    i18n: &'a Translator,
) -> CurrencyBlock<'a> {
    CurrencyBlock {
        item,
        id,
        price,
        league: ShownLeague {
            name: Some("Standard"),
            prices: PricesState::Unavailable(Failure::Unreachable),
        },
        since_shown: Duration::from_secs(5),
        title_place: TitlePlace::Block,
        i18n,
    }
}

/// What the block of `item`, the currency `id` worth `exalted`, decides: its title
/// and what is beside its bars, with the day `hovered` days after the oldest.
fn written((item, id): (&Item, &str), exalted: f64, hovered: Option<usize>) -> (TitleRow, Side) {
    let i18n = Translator::new(Language::English);
    let snapshot = snapshot(&prices(id, exalted));
    let day = hovered.and_then(|place| snapshot.past_days()[place]);
    let priced = Priced::of(item, &snapshot, &i18n);
    let title = block(item, id, Ok(snapshot.clone()), &i18n).title(Some(&priced));
    (title, Side::of(&priced, day))
}

/// A price on enough units: `amount` of `orb`, or so many units for one when it is
/// `turned_around`.
fn price(amount: &str, turned_around: bool, orb: Orb) -> TitleWorth {
    TitleWorth::Price(TitlePrice {
        amount: amount.to_owned(),
        is_turned_around: turned_around,
        orb,
        is_thin: false,
    })
}

#[test]
fn one_unit_shows_its_category_and_its_price_in_the_orb_it_reads_best_in() {
    let item = copied("Greater Exalted Orb", 1);
    let (title, side) = written((&item, "greater-exalted-orb"), 5.0, None);

    assert_eq!(title.detail, "Currency");
    assert_eq!(title.worth, price("5", false, Orb::Exalted));
    assert_eq!(title.end.text, "−33%");
    assert_eq!(
        side.also_worth,
        [
            (Orb::Divine, "0.01".to_owned()),
            (Orb::Chaos, "0.25".to_owned())
        ]
    );
}

#[test]
fn a_stack_is_worth_the_whole_of_it_with_the_price_of_one_under_its_name() {
    let item = copied("Greater Exalted Orb", 7);
    let (title, side) = written((&item, "greater-exalted-orb"), 5.0, None);

    assert_eq!(title.detail, "Stack of 7 · 5 ex each");
    // 35 Exalted Orbs.
    assert_eq!(title.worth, price("1.75", false, Orb::Chaos));
    // The change of one, as its bars, in Exalted Orbs.
    assert_eq!(title.end.text, "−33%");
    assert_eq!(
        side.also_worth,
        [
            (Orb::Divine, "0.09".to_owned()),
            (Orb::Exalted, "35".to_owned())
        ]
    );
}

#[test]
fn a_price_is_turned_around_for_one_unit_but_not_for_a_stack() {
    let one = copied("Orb of Transmutation", 1);
    let (title, _) = written((&one, "transmute"), 0.25, None);
    assert_eq!(title.worth, price("4", true, Orb::Exalted));

    let stack = copied("Orb of Transmutation", 12);
    let (title, _) = written((&stack, "transmute"), 0.25, None);
    assert_eq!(title.detail, "Stack of 12 · 4 = 1 ex");
    assert_eq!(title.worth, price("3", false, Orb::Exalted));
}

#[test]
fn a_currency_the_application_doesnt_know_shows_its_class() {
    let i18n = Translator::new(Language::French);
    let item = copied("New Orb", 1);
    let detail = |id| super::detail(&item, Some(id), None, &i18n);

    assert_eq!(detail("new-orb"), "Stackable Currency");
    // In the language of the interface.
    assert_eq!(detail("greater-exalted-orb"), "Monnaie");
    // The size of a stack without a price, alone.
    let stack = copied("New Orb", 12);
    assert_eq!(
        super::detail(&stack, Some("new-orb"), None, &i18n),
        "Pile de 12"
    );
}

#[test]
fn a_price_on_too_few_units_is_gray_and_its_units_are_told_too_few() {
    let i18n = Translator::new(Language::English);
    let units = |quantity, hovered: Option<PastDay>| {
        let mut market = prices("greater-exalted-orb", 5.0);
        market.currencies[0].price.quantity = quantity;
        let snapshot = snapshot(&market);
        let item = copied("Greater Exalted Orb", 1);
        let priced = Priced::of(&item, &snapshot, &i18n);
        let side = Side::of(&priced, hovered);
        let is_thin = priced.title_price().is_thin;
        (is_thin, side.units, side.low_reliability)
    };
    let few = Some("Low reliability: 9 exchanged in an hour".to_owned());
    let past_day = |units| PastDay {
        day: crate::dates::Day::parse("2026-12-22").expect("a day"),
        orbs: 7.5,
        units,
    };

    assert_eq!(units(9, None), (true, "9/h".to_owned(), few.clone()));
    assert_eq!(units(10, None), (false, "10/h".to_owned(), None));
    // Those of a day tell nothing of the price of now.
    assert_eq!(
        units(9, Some(past_day(4400))),
        (true, "4.4K".to_owned(), None)
    );
    // A day whose units the price database doesn't give.
    assert_eq!(units(9, Some(past_day(0))), (true, "9/h".to_owned(), few));
}

#[test]
fn a_screen_reader_reads_the_units_exchanged_or_that_they_are_too_few() {
    let side = |low_reliability: Option<&str>| Side {
        also_worth: vec![(Orb::Chaos, "0.25".to_owned())],
        units: "9/h".to_owned(),
        low_reliability: low_reliability.map(str::to_owned),
    };
    let i18n = Translator::new(Language::English);

    assert_eq!(
        side(None).spoken(&i18n),
        "Also worth, 0.25 Chaos Orb, Exchanged, 9/h"
    );
    assert_eq!(
        side(Some("Low reliability: 9 exchanged in an hour")).spoken(&i18n),
        "Also worth, 0.25 Chaos Orb, Low reliability: 9 exchanged in an hour"
    );
}

#[test]
fn a_change_is_green_or_red_unless_the_price_is_stable_or_thin() {
    let change = |change| Some(Trend { change, days: 7 });

    assert_eq!(change_tint(change(0.2), false), color::RISE);
    assert_eq!(change_tint(change(-0.2), false), color::FALL);
    assert_eq!(change_tint(change(0.002), false), color::WEAK);
    assert_eq!(change_tint(None, false), color::WEAK);
    assert_eq!(change_tint(change(0.2), true), color::WEAK);
    assert_eq!(change_tint(change(-0.2), true), color::WEAK);
}

/// The texts `block` draws in a window `width` across, with the pointer at `pointer`, each with
/// the room it takes.
fn drawn_in_place(
    block: &CurrencyBlock,
    width: f32,
    pointer: Option<egui::Pos2>,
) -> Vec<(String, Rect)> {
    let ctx = egui::Context::default();
    install(&ctx);
    let mut texts = Vec::new();
    // The pointer is over a widget from the frame after the one that drew it, and a tooltip opens
    // once it stayed still for a while.
    for frame in 0..4_u8 {
        let moved = pointer
            .filter(|_| frame == 0)
            .map(egui::Event::PointerMoved);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 400.0))),
            time: Some(f64::from(frame)),
            events: moved.into_iter().collect(),
            ..Default::default()
        };
        let output = fixtures::run_frame(&ctx, input, |ui| block.show(ui));
        texts = fixtures::drawn_text_shapes(&output.shapes)
            .into_iter()
            // A price without a day before has an empty change, without room.
            .filter(|shape| !shape.galley.is_empty())
            .map(|shape| (shape.galley.text().to_owned(), shape.visual_bounding_rect()))
            .collect();
    }
    texts
}

/// The texts of [`drawn_in_place`] alone.
fn drawn(block: &CurrencyBlock, width: f32, pointer: Option<egui::Pos2>) -> Vec<String> {
    let texts = drawn_in_place(block, width, pointer);
    texts.into_iter().map(|(text, _)| text).collect()
}

#[test]
fn the_day_under_the_pointer_takes_the_place_of_the_first_day_and_of_the_last_hour() {
    let i18n = Translator::new(Language::English);
    let item = copied("Greater Exalted Orb", 7);
    let price = snapshot(&prices("greater-exalted-orb", 5.0));
    let block = block(&item, "greater-exalted-orb", Ok(price), &i18n);
    // The graph is from 14 to 310 in a window of 420: seven columns of 43.
    let over = |column: f32| {
        let x = 14.0 + 43.0 * (column + 0.5);
        let texts = drawn(&block, 420.0, Some(pos2(x, 100.0)));
        let dated = texts.iter().find(|text| text.contains(": ")).cloned();
        (dated, texts.last().cloned())
    };
    let first = Some("Dec 22: 7.5 ex".to_owned());
    let hour = Some("10/h".to_owned());

    let texts = drawn(&block, 420.0, None);
    assert_eq!(
        texts,
        [
            "−33%",
            "1.75",
            "Greater Exalted Orb",
            "Stack of 7 · 5 ex each",
            "Dec 22: 7.5 ex",
            "Dec 28",
            "ALSO WORTH",
            "0.09",
            "35",
            "EXCHANGED",
            "10/h",
        ]
    );
    assert_eq!(over(0.0), (first.clone(), Some("16".to_owned())));
    assert_eq!(
        over(4.0),
        (Some("Dec 26: 4 ex".to_owned()), Some("12".to_owned()))
    );
    // A day without a price, then the day under way: nothing of theirs.
    assert_eq!(over(1.0), (first.clone(), hour.clone()));
    assert_eq!(over(6.0), (first, hour));
}

#[test]
fn a_currency_without_a_price_says_why_under_its_title() {
    let i18n = Translator::new(Language::English);
    let item = copied("Greater Exalted Orb", 7);
    let block = block(
        &item,
        "greater-exalted-orb",
        Err(NoFixedPrice::PricesUnknown),
        &i18n,
    );

    assert_eq!(
        drawn(&block, 420.0, None),
        [
            "Greater Exalted Orb",
            "Stack of 7",
            "Prices unavailable, retrying…"
        ]
    );
}

#[test]
fn a_line_cut_in_the_title_shows_whole_under_the_pointer() {
    let i18n = Translator::new(Language::English);
    let name = "Greater Jeweller's Orb of the Longest Name";
    let item = copied(name, 7);
    let price = snapshot(&prices("greater-exalted-orb", 5.0));
    let block = block(&item, "greater-exalted-orb", Ok(price), &i18n);
    // The galley of a line keeps its whole text, cut or not: a second one is the tooltip.
    let times = |written: &str, width, height| {
        let texts = drawn(&block, width, Some(pos2(30.0, height)));
        texts.iter().filter(|text| *text == written).count()
    };
    let detail = "Stack of 7 · 5 ex each";

    assert_eq!(times(name, 700.0, 15.0), 1);
    assert_eq!(times(name, 260.0, 15.0), 2);
    assert_eq!(times(detail, 700.0, 32.0), 1);
    assert_eq!(times(detail, 220.0, 32.0), 2);
    // Each line for itself.
    assert_eq!(times(detail, 220.0, 15.0), 1);
}

/// The narrowest main window, with the longest texts: nothing written over another text.
#[test]
fn no_text_covers_another_in_the_narrowest_window() {
    let i18n = Translator::new(Language::French);
    let item = copied("Orbe de joaillier supérieur au nom le plus long", 5000);
    for exalted in [0.0123, 12.34, 98_765.4] {
        // From a thirteenth of its price: "+1200%".
        let days = [Some(exalted / 13.0); 7];
        let market = price_list_with_days(&[
            ("greater-exalted-orb", exalted, &days),
            ("divine", 400.0, &[Some(400.0); 7]),
            ("chaos", 20.0, &[Some(20.0); 7]),
        ]);
        let block = block(&item, "greater-exalted-orb", Ok(snapshot(&market)), &i18n);

        let texts = drawn_in_place(&block, 360.0, None);

        assert!(texts.iter().any(|(text, _)| text == "+1200%"), "{texts:?}");
        for (index, (text, room)) in texts.iter().enumerate() {
            assert!(
                room.left() >= 0.0 && room.right() <= 360.0,
                "{text}: {room}"
            );
            for (other, other_room) in &texts[..index] {
                // Two lines may touch, not two texts of one line.
                let shared = room.shrink(1.0).intersect(other_room.shrink(1.0));
                assert!(!shared.is_positive(), "{text} over {other}: {shared}");
            }
        }
    }
}
