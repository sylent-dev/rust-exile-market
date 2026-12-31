use super::*;

const RANGE: Option<Range> = Some(Range {
    min: 40.0,
    max: 60.0,
});

fn filter(minimum: &str, maximum: &str, bounds: Option<Range>) -> Filter {
    Filter {
        checked: true,
        minimum: minimum.to_owned(),
        maximum: maximum.to_owned(),
        bounds,
    }
}

/// The texts of a filter of `RANGE` holding `minimum` and `maximum`, once the player
/// leaves `half`.
fn settled(minimum: &str, maximum: &str, half: Half) -> (String, String) {
    let mut filter = filter(minimum, maximum, RANGE);
    filter.settle(half);
    (filter.minimum, filter.maximum)
}

fn texts(minimum: &str, maximum: &str) -> (String, String) {
    (minimum.to_owned(), maximum.to_owned())
}

#[test]
fn the_choices_on_the_lines_are_forgotten_when_the_item_is_read_again() {
    let mut filters = Filters::default();
    let line = FilterKey::Stat(StatKey {
        modifier: 1,
        line: 0,
    });
    let unchecked = || Filter {
        checked: false,
        ..filter("", "", None)
    };
    filters.set(line, unchecked());
    filters.set(FilterKey::BaseType, unchecked());
    // The tag of the open prefixes, off at first, lit for one place.
    let prefixes = FilterKey::OpenPlaces(Affix::Prefix);
    filters.set(prefixes, filter("1", "", None));
    filters.toggle_state(ItemState::Corrupted);

    filters.forget_stats();

    assert!(filters.get(line, || filter("", "", None)).checked);
    assert!(
        !filters
            .get(FilterKey::BaseType, || filter("", "", None))
            .checked
    );
    assert_eq!(
        filters.get(prefixes, unchecked),
        filter("1", "", None),
        "the tag stays lit"
    );
    assert!(filters.is_lit(ItemState::Corrupted));
}

#[test]
fn a_click_lights_a_state_tag_and_another_turns_it_gray() {
    let mut filters = Filters::default();

    filters.toggle_state(ItemState::Corrupted);
    filters.toggle_state(ItemState::Fractured);
    assert!(filters.is_lit(ItemState::Corrupted));
    assert!(filters.is_lit(ItemState::Fractured));
    filters.toggle_state(ItemState::Corrupted);
    assert!(!filters.is_lit(ItemState::Corrupted));
    assert!(filters.is_lit(ItemState::Fractured));
}

#[test]
fn only_the_states_of_the_item_are_lit_for_it() {
    let ring = Item::parse(
        &crate::item::CopiedItem::from_text(
            "Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring\n--------\nCorrupted",
        )
        .expect("an item"),
    )
    .expect("read");
    let mut filters = Filters::default();

    filters.toggle_state(ItemState::Mirrored);
    filters.toggle_state(ItemState::Corrupted);
    assert_eq!(
        filters.lit_states_of(&ring).collect::<Vec<_>>(),
        [ItemState::Corrupted]
    );
}

#[test]
fn a_limit_is_searched_within_the_range_of_its_stat() {
    for half in [Half::Minimum, Half::Maximum] {
        let searched = |text: &str, bounds| {
            let mut filter = filter("", "", bounds);
            *filter.text_mut(half) = text.to_owned();
            filter.searched(half)
        };

        assert_eq!(searched("55", RANGE), Some(55.0));
        assert_eq!(searched("5", RANGE), Some(40.0));
        assert_eq!(searched("600", RANGE), Some(60.0));
        assert_eq!(searched("600", None), Some(600.0));
        // Not a number: no limit.
        for text in ["", "-", "."] {
            assert_eq!(searched(text, RANGE), None, "{text:?}");
        }
    }
}

#[test]
fn a_half_left_is_brought_back_within_the_range_of_its_stat() {
    assert_eq!(settled("5", "", Half::Minimum), texts("40", ""));
    assert_eq!(settled("", "600", Half::Maximum), texts("", "60"));
    assert_eq!(settled("45.", "", Half::Minimum), texts("45", ""));
    assert_eq!(settled("-", "50", Half::Minimum), texts("", "50"));
    // Only the half left.
    assert_eq!(settled("5", "600", Half::Maximum), texts("5", "60"));
}

#[test]
fn a_minimum_above_the_maximum_brings_the_other_half_to_it() {
    assert_eq!(settled("55", "50", Half::Minimum), texts("55", "55"));
    assert_eq!(settled("55", "50", Half::Maximum), texts("50", "50"));
    // Brought within the range first.
    assert_eq!(settled("70", "50", Half::Minimum), texts("60", "60"));
    assert_eq!(settled("45", "50", Half::Minimum), texts("45", "50"));
    assert_eq!(settled("50", "50", Half::Maximum), texts("50", "50"));
    // An empty half has no limit.
    assert_eq!(settled("55", "", Half::Minimum), texts("55", ""));
}

#[test]
fn a_minimum_above_the_maximum_is_never_searched() {
    let limits = |minimum: &str, maximum: &str| filter(minimum, maximum, RANGE).limits();

    assert_eq!(limits("45", "55"), (Some(45.0), Some(55.0)));
    assert_eq!(limits("50", "50"), (Some(50.0), Some(50.0)));
    // The player is still typing in a half: the maximum is brought to the minimum.
    assert_eq!(limits("55", "45"), (Some(55.0), Some(55.0)));
    // Brought within the range first: 70 is searched at 60, 5 at 40.
    assert_eq!(limits("70", "5"), (Some(60.0), Some(60.0)));
    assert_eq!(limits("", "45"), (None, Some(45.0)));
    assert_eq!(limits("-", ""), (None, None));
}

#[test]
fn a_half_settled_again_stays_as_it_is() {
    for (minimum, maximum) in [
        ("99", ""),
        ("12.", "7"),
        ("45.678", "50"),
        ("-", "abc"),
        ("70", "50"),
        ("", "30"),
    ] {
        for half in [Half::Minimum, Half::Maximum] {
            let mut once = filter(minimum, maximum, RANGE);
            once.settle(half);
            let mut again = once.clone();
            again.settle(half);
            assert_eq!(again, once, "{minimum}–{maximum}, {half:?}");
        }
    }
}

#[test]
fn the_field_edited_in_one_window_stays_while_the_other_forgets_its_own() {
    let key = FilterKey::Property(Property::ItemLevel);
    let mut filters = Filters::default();
    filters.set(key, filter("99", "", RANGE));
    filters.edit(Window::Main, key, Half::Minimum);

    // The window over the game, without a field edited, forgets its own at each frame.
    filters.forget_edited(Window::OverTheGame);
    filters.settle_edited(Window::OverTheGame);
    assert_eq!(filters.get(key, || filter("", "", None)).minimum, "99");

    filters.settle_edited(Window::Main);
    assert_eq!(filters.get(key, || filter("", "", None)).minimum, "60");
}

#[test]
fn a_filter_without_range_or_with_a_negative_one_is_settled_alike() {
    let settled = |minimum: &str, maximum: &str, bounds, half| {
        let mut filter = filter(minimum, maximum, bounds);
        filter.settle(half);
        (filter.minimum, filter.maximum)
    };
    let negative = Some(Range {
        min: -20.0,
        max: -10.0,
    });

    // Without range: any number, written as a number.
    assert_eq!(
        settled("600.50", "", None, Half::Minimum),
        texts("600.5", "")
    );
    assert_eq!(settled("70", "50", None, Half::Minimum), texts("70", "70"));
    assert_eq!(settled("-", "", None, Half::Minimum), texts("", ""));
    // A negative range: -5 is above it, -25 under it.
    assert_eq!(settled("-5", "", negative, Half::Minimum), texts("-10", ""));
    assert_eq!(
        settled("", "-25", negative, Half::Maximum),
        texts("", "-20")
    );
    assert_eq!(
        settled("-12", "-15", negative, Half::Maximum),
        texts("-15", "-15")
    );
}

#[test]
fn filters_reset_drop_the_choices_the_lit_tags_and_the_number_typed_in_either_window() {
    let key = FilterKey::Property(Property::ItemLevel);
    for window in [Window::Main, Window::OverTheGame] {
        let mut filters = Filters::default();
        filters.set(key, filter("99", "", RANGE));
        filters.edit(window, key, Half::Minimum);
        filters.toggle_state(ItemState::Corrupted);

        filters.reset();
        // Its field left, which settles the number typed in it.
        filters.settle_edited(window);

        let start = filter("45", "", RANGE);
        assert_eq!(filters.get(key, || start.clone()), start, "{window:?}");
        assert!(!filters.is_lit(ItemState::Corrupted));
    }
}

#[test]
fn the_half_left_unsettled_is_settled_when_its_field_disappears() {
    let mut filters = Filters::default();
    filters.set(
        FilterKey::Property(Property::ItemLevel),
        filter("99", "", RANGE),
    );
    filters.edit(
        Window::OverTheGame,
        FilterKey::Property(Property::ItemLevel),
        Half::Minimum,
    );
    // The main window edits no field.
    filters.settle_edited(Window::Main);
    let unsettled = filters.get(FilterKey::Property(Property::ItemLevel), || {
        filter("", "", None)
    });
    assert_eq!(unsettled.minimum, "99");
    filters.settle_edited(Window::OverTheGame);
    let settled = filters.get(FilterKey::Property(Property::ItemLevel), || {
        filter("", "", None)
    });
    assert_eq!(settled.minimum, "60");
    // Once only: the half is no longer remembered.
    filters.set(
        FilterKey::Property(Property::ItemLevel),
        filter("99", "", RANGE),
    );
    filters.settle_edited(Window::OverTheGame);
    let unsettled = filters.get(FilterKey::Property(Property::ItemLevel), || {
        filter("", "", None)
    });
    assert_eq!(unsettled.minimum, "99");
}

#[test]
fn a_filter_unchecked_keeps_its_numbers() {
    let mut filters = Filters::default();
    let level = FilterKey::Property(Property::ItemLevel);
    let choice = filter("1", "", None);
    filters.set(level, choice.clone());

    filters.uncheck(level, choice);

    // Not as the item starts it.
    assert_eq!(
        filters.get(level, || filter("2", "", None)),
        Filter {
            checked: false,
            ..filter("1", "", None)
        }
    );
}

#[test]
fn the_filters_written_come_back_within_the_bounds_of_today() {
    let line = FilterKey::Stat(StatKey {
        modifier: 1,
        line: 0,
    });
    let armour = FilterKey::Property(Property::Defence(Defence::Armour));
    let mut filters = Filters::default();
    filters.set(line, filter("45", "", RANGE));
    filters.set(armour, filter("", "900", None));
    filters.toggle_state(ItemState::Corrupted);
    filters.edit(Window::Main, line, Half::Minimum);

    let json = serde_json::to_string(&filters).expect("filters written");
    let read: Filters = serde_json::from_str(&json).expect("filters read");

    // A patch raised the range since.
    let raised = Some(Range {
        min: 50.0,
        max: 70.0,
    });
    // The field shows the number searched.
    let back = read.get(line, || filter("50", "", raised));
    assert_eq!(back, filter("50", "", raised));
    assert_eq!(
        read.get(armour, || filter("800", "", None)),
        filter("", "900", None)
    );
    assert!(read.is_lit(ItemState::Corrupted));
    assert_eq!(read.edited, Edited::default(), "no field is edited");
}

/// The ranges of a unique of the in-game trade come with the prices, after the player set it.
#[test]
fn a_number_out_of_the_bounds_that_came_since_is_brought_back_once_its_field_is_left() {
    let level = FilterKey::Property(Property::ItemLevel);
    let default = || filter("", "", RANGE);
    for window in [Window::Main, Window::OverTheGame] {
        let mut filters = Filters::default();
        filters.set(level, filter("999", "", None));
        filters.edit(window, level, Half::Minimum);
        assert_eq!(filters.get(level, default), filter("999", "", RANGE));

        filters.forget_edited(window);

        assert_eq!(filters.get(level, default), filter("60", "", RANGE));
    }
}
