//! What the drawing computes before it draws: the width of the text of a stat, the fill of
//! the prefixes and suffixes, the bar of the tier of a waystone.

use super::*;

#[test]
fn the_text_of_a_filter_without_range_field_runs_over_its_column() {
    let without = filter_text_width(300.0, None);
    assert_eq!(without, 300.0 - CHECKBOX_COLUMN - COLUMN_GAP);
    let narrow = Limit::minimum(52.0);
    assert!(!narrow.is_wide());
    assert_eq!(
        without - filter_text_width(300.0, Some(narrow)),
        COLUMN_GAP + range_field::column(narrow)
    );
    let wide = Limit::minimum(2250.0);
    assert!(wide.is_wide());
    assert_eq!(
        without - filter_text_width(300.0, Some(wide)),
        COLUMN_GAP + range_field::column(wide)
    );
    // Never below zero in a row too narrow.
    assert_eq!(filter_text_width(10.0, Some(narrow)), 0.0);
}

#[test]
fn the_name_of_the_rarity_is_drawn_in_its_color_after_its_label() {
    use crate::item::Rarity;
    use crate::language::Language;
    // Each part of the text of the stat, with its color.
    let parts = |rarity, language| {
        let job = stat_job(StatText::Rarity(rarity), &Translator::new(language));
        job.sections
            .iter()
            .map(|section| {
                let range = section.byte_range.start.0..section.byte_range.end.0;
                (job.text[range].to_owned(), section.format.color)
            })
            .collect::<Vec<_>>()
    };

    assert_eq!(
        parts(Rarity::Magic, Language::English),
        [
            ("Rarity: ".to_owned(), color::MODIFIER),
            ("Magic".to_owned(), color::MAGIC),
        ]
    );
    assert_eq!(
        parts(Rarity::Rare, Language::French),
        [
            ("Rareté\u{a0}: ".to_owned(), color::MODIFIER),
            ("Rare".to_owned(), color::RARE),
        ]
    );
    assert_eq!(
        parts(Rarity::Normal, Language::French)[1],
        ("Normal".to_owned(), color::NORMAL)
    );
    // A screen reader reads it whole.
    let english = Translator::new(Language::English);
    assert_eq!(
        StatText::Rarity(Rarity::Magic).label(&english),
        "Rarity: Magic"
    );
}

#[test]
fn the_bar_of_the_tier_of_a_waystone_goes_from_tier_1_to_tier_16() {
    assert!(waystone_tier_share(1).abs() < f32::EPSILON);
    assert!((waystone_tier_share(16) - 1.0).abs() < f32::EPSILON);
    assert!((waystone_tier_share(12) - 11.0 / 15.0).abs() < 1e-6);
    // Never out of the bar.
    assert!(waystone_tier_share(0).abs() < f32::EPSILON);
    assert!((waystone_tier_share(17) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn the_fill_of_an_affix_is_followed_by_its_open_places_while_one_can_be_open() {
    use crate::ui::item_stats::model::AffixRoom;
    let i18n = Translator::new(crate::language::Language::English);
    let words = |room| {
        let fill = AffixFill {
            filled: 2,
            room,
            can_search_open: false,
        };
        fill_words(fill, &i18n)
    };
    let room = |max, open_at_most| Some(AffixRoom { max, open_at_most });
    let said = |count: &str, open: Option<&str>| (count.to_owned(), open.map(str::to_owned));

    assert_eq!(words(room(3, None)), said("2 of 3", Some("1 open")));
    assert_eq!(words(room(2, None)), said("2 of 2", None));
    // Modifiers without affix take places the fill doesn't count: one open at most, or none.
    assert_eq!(
        words(room(3, Some(1))),
        said("2 of 3", Some("up to 1 open"))
    );
    assert_eq!(words(room(3, Some(0))), said("2 of 3", None));
    // A corrupted waystone: its count alone.
    assert_eq!(words(None), said("2", None));
}
