use egui::Pos2;

use super::*;
use crate::language::Language;

#[test]
fn each_column_has_its_title() {
    let i18n = Translator::new(Language::English);
    let row = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 20.0));
    for column_set in [
        ColumnSet::Exchange,
        ColumnSet::Items,
        ColumnSet::ItemsWithLevels,
    ] {
        // The first title is on the left, each other one over a right edge.
        assert_eq!(
            column_titles(&i18n, column_set).len(),
            ColumnEdges::of(row, column_set).right_edges().len() + 1,
            "{column_set:?}"
        );
    }
}

#[test]
fn the_name_of_the_bolt_shows_on_the_side_the_tooltip_of_the_item_leaves_free() {
    let bolt = Rect::from_center_size(Pos2::new(100.0, 50.0), Vec2::splat(size::BOLT));
    let on_bolt = Some(bolt.center());
    let beside = Some(Pos2::new(100.0 + size::BOLT, 50.0));

    let aligns = [
        bolt_name_align(bolt, on_bolt, true),
        bolt_name_align(bolt, on_bolt, false),
        bolt_name_align(bolt, beside, true),
        bolt_name_align(bolt, None, true),
    ];

    assert_eq!(
        aligns,
        [
            Some(RectAlign::BOTTOM_START),
            Some(RectAlign::TOP_START),
            None,
            None
        ]
    );
}
