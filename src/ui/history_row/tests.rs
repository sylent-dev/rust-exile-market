use super::*;
use crate::item::CopiedItem;
use crate::language::Language;
use crate::price::currency_snapshot::CurrencySnapshot;
use crate::price::estimate::Estimate;
use crate::price::fixtures::price_list;
use crate::price::item_price::UniqueSnapshot;
use crate::price::{Orb, Rates};

const RATES: Rates = Rates {
    chaos: 20.0,
    divine: 400.0,
};

const FOLDED: RowState = RowState::Folded { is_even: true };

/// The item copied as the lines `text`.
fn item(text: &str) -> Item {
    Item::parse(&CopiedItem::from_text(text).expect("an item")).expect("read")
}

/// The title of the row of `item`, at `price`, copied 14 minutes ago.
fn title(item: &Item, price: RowPrice, state: RowState) -> TitleRow {
    HistoryRow {
        item,
        exchange_id: None,
        price,
        age: Duration::from_mins(14),
        i18n: &Translator::new(Language::English),
    }
    .title(state)
}

/// A price of a unique worth `exalted` on `offers` offers.
fn unique(exalted: f64, offers: u32) -> ItemPrice {
    ItemPrice::Unique(UniqueSnapshot {
        exalted,
        offers,
        trend: None,
        rates: RATES,
    })
}

/// A price as a row writes it.
fn written(amount: &str, orb: Orb, is_thin: bool) -> TitleWorth {
    TitleWorth::Price(TitlePrice {
        amount: amount.to_owned(),
        is_turned_around: false,
        orb,
        is_thin,
    })
}

const BELT: &str = "Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt";

#[test]
fn the_line_under_the_name_tells_the_base_the_class_or_that_it_is_unidentified() {
    for (text, name, detail) in [
        (BELT, "Headhunter", "Heavy Belt"),
        (
            "Item Class: Rings\nRarity: Magic\nGlimmering Sapphire Ring of the Lynx",
            "Glimmering Sapphire Ring of the Lynx",
            "Rings",
        ),
        (
            "Item Class: Belts\nRarity: Unique\nHeavy Belt\n--------\nUnidentified",
            "Heavy Belt",
            "Unidentified",
        ),
        // Its level, which its blocks leave to the row.
        (
            "Item Class: Skill Gems\nRarity: Gem\nFireball\n--------\nLevel: 19",
            "Fireball",
            "Skill Gems · Level\u{a0}19",
        ),
    ] {
        let title = title(&item(text), RowPrice::NoPriceYet, FOLDED);
        assert_eq!((title.name.as_str(), title.detail.as_str()), (name, detail));
        assert_eq!(title.end.text, "14m");
    }
}

#[test]
fn a_price_is_in_divine_orbs_from_one_then_in_exalted_orbs() {
    let belt = item(BELT);
    let worth = |price: &ItemPrice| title(&belt, RowPrice::Known(price), FOLDED).worth;

    assert_eq!(worth(&unique(400.0, 30)), written("1", Orb::Divine, false));
    assert_eq!(
        worth(&unique(399.0, 30)),
        written("399", Orb::Exalted, false)
    );
    // On too few offers to be sure of it: in weak text.
    assert_eq!(worth(&unique(400.0, 1)), written("1", Orb::Divine, true));
    let estimate = |counted| {
        ItemPrice::Estimated(Estimate {
            exalted: 38.0,
            counted,
            cheapest: 30.0,
            dearest: 40.0,
            total: 18,
            rates: RATES,
            page_median: 38.0,
            searched_catalyst: None,
        })
    };
    assert_eq!(worth(&estimate(5)), written("38", Orb::Exalted, false));
    assert_eq!(worth(&estimate(4)), written("38", Orb::Exalted, true));
}

#[test]
fn without_a_price_a_row_says_why() {
    let belt = item(BELT);
    let worth = |price| title(&belt, price, FOLDED).worth;

    for (price, reason) in [
        (RowPrice::OneOf(3), "3 possible"),
        (RowPrice::NotSearched, "Not searched"),
        (RowPrice::Searching, "Searching…"),
        (RowPrice::NoEstimate, "No estimate"),
        (RowPrice::NoPriceYet, "No price yet"),
    ] {
        assert_eq!(worth(price), TitleWorth::Reason(reason.to_owned()));
    }
}

/// The blocks under it write the price, but for a currency, whose block has no title there.
#[test]
fn an_open_row_leaves_its_price_to_its_blocks_but_for_a_currency() {
    let belt = item(BELT);
    let known = unique(400.0, 30);
    for price in [RowPrice::Known(&known), RowPrice::NotSearched] {
        let open = title(&belt, price, RowState::Open);
        assert_eq!(open.worth, TitleWorth::InItsBlock);
    }

    let orbs = item(
        "Item Class: Stackable Currency\nRarity: Currency\nGreater Exalted Orb\n--------\n\
         Stack Size: 7/20",
    );
    let prices = price_list(&[
        ("greater-exalted-orb", 5.0),
        ("divine", 400.0),
        ("chaos", 20.0),
    ]);
    let price = ItemPrice::Currency {
        id: "greater-exalted-orb".to_owned(),
        snapshot: Box::new(CurrencySnapshot::of(&prices.currencies[0], &prices)),
    };
    for state in [FOLDED, RowState::Open] {
        let title = HistoryRow {
            item: &orbs,
            exchange_id: Some("greater-exalted-orb"),
            price: RowPrice::Known(&price),
            age: Duration::from_mins(14),
            i18n: &Translator::new(Language::English),
        }
        .title(state);
        assert_eq!(title.detail, "Stack of 7 · 5 ex each");
        let TitleWorth::Price(price) = title.worth else {
            panic!("a price in {title:?}");
        };
        // The whole of the stack, in the orb it reads best in.
        assert_eq!((price.amount.as_str(), price.orb), ("1.75", Orb::Chaos));
    }
}

#[test]
fn a_screen_reader_reads_the_row_from_left_to_right() {
    let i18n = Translator::new(Language::English);
    let belt = item(BELT);

    let priced = title(&belt, RowPrice::Known(&unique(400.0, 30)), FOLDED);
    assert_eq!(
        priced.spoken(&i18n),
        "Headhunter, Heavy Belt, 1 Divine Orb, 14m"
    );
    let open = title(&belt, RowPrice::NoPriceYet, RowState::Open);
    assert_eq!(open.spoken(&i18n), "Headhunter, Heavy Belt, 14m");
}

#[test]
fn the_tooltip_tells_what_the_row_doesnt() {
    let i18n = Translator::new(Language::English);
    let belt = item(BELT);
    let untold = |price: &ItemPrice, state, cut: &[&str]| {
        let row = HistoryRow {
            item: &belt,
            exchange_id: None,
            price: RowPrice::Known(price),
            age: Duration::ZERO,
            i18n: &i18n,
        };
        let cut_lines = cut.iter().map(|line| (Rect::ZERO, (*line).to_owned()));
        row.untold(state, cut_lines.collect())
    };
    let currency = |quantity: u32| {
        let mut prices = price_list(&[("vaal", 5.0)]);
        prices.currencies[0].price.quantity = quantity;
        ItemPrice::Currency {
            id: "vaal".to_owned(),
            snapshot: Box::new(CurrencySnapshot::of(&prices.currencies[0], &prices)),
        }
    };

    // A reliable price, its name whole: nothing.
    assert_eq!(untold(&unique(400.0, 30), FOLDED, &[]), [""; 0]);
    let cut = "Glimmering Sapphire Ring of the Lynx";
    for (price, why) in [
        (unique(400.0, 1), "Low reliability: 1 offer"),
        (currency(3), "Low reliability: 3 exchanged in an hour"),
        (currency(0), "Low reliability: none exchanged in an hour"),
    ] {
        assert_eq!(untold(&price, FOLDED, &[cut]), [cut, why]);
        // Open, its blocks say why.
        assert_eq!(untold(&price, RowState::Open, &[cut]), [cut]);
    }
}
