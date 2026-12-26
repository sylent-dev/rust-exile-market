//! The tooltips of the rows of the stats: the rolls the range field of a filter accepts, under
//! it, and why the trade site can't search a line, under its "not allowed" sign, painted in an
//! area of their own; and the tooltip of egui under the pointer over a text of a row, wrapped.

use egui::{Align2, Area, Color32, Id, Label, Margin, Order, Rect, Response, Ui, Vec2, pos2};

use crate::filters::{FilterKey, Half};
use crate::format;
use crate::i18n::{Message, Translator};
use crate::ui::item_stats::model::{Filled, Limit};
use crate::ui::theme::{self, color, text};
use crate::ui::widgets;

/// The space between a range field or a "not allowed" sign and its tooltip, under it.
const TOOLTIP_GAP: f32 = 8.0;

/// The space around the text of a tooltip, and between its lines.
const TOOLTIP_PADDING: Margin = Margin::symmetric(8, 5);
const TOOLTIP_LINE_GAP: f32 = 3.0;

/// The space above a small line of a tooltip, the tiers of the rolls right under them.
const TOOLTIP_SMALL_LINE_GAP: f32 = 1.0;

/// How far the tooltip of the "not allowed" sign starts left of the sign.
const UNSEARCHABLE_TOOLTIP_SHIFT: f32 = 4.0;

/// The widest tooltip of egui under a text of a row ([`wrapped`]), wrapped past it: the tooltip
/// of "Hybrid" after the ranges of a tier names a line of the item, which can be long.
const WRAPPED_TOOLTIP_WIDTH: f32 = 230.0;

/// A line of a tooltip: its text, its color, and whether it is small, like the ranges under
/// the stats.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct TooltipLine {
    text: String,
    tint: Color32,
    is_small: bool,
}

impl TooltipLine {
    /// A line of `text` in `tint`, not small.
    fn new(text: String, tint: Color32) -> Self {
        Self {
            text,
            tint,
            is_small: false,
        }
    }
}

/// The lines of the tooltip of the range field of `limit`: where its number starts from, for a
/// limit at a share of a value of the item ("90 % of 76", "The value of the item" at 100 %);
/// the rolls it accepts, for a prefix or suffix their tiers right under them, small and faint
/// ("T13–T1"); then "Lower is better" in gray for a line better lower. The first line tells
/// the limit at first, also once the player changed the number.
pub(super) fn field_lines(limit: Limit, i18n: &Translator) -> Vec<TooltipLine> {
    let share = limit.share_of.map(|share_of| {
        let text = if share_of.start.is_exact() {
            i18n.text(Message::FilterExactValue)
        } else {
            let value = format::number(share_of.value);
            i18n.filter_share(share_of.percent(limit.filled), &value)
        };
        TooltipLine::new(text, color::TEXT)
    });
    let rolls = limit.rolls.map(|rolls| {
        TooltipLine::new(
            i18n.filter_rolls(&format::number(rolls.min), &format::number(rolls.max)),
            color::TEXT,
        )
    });
    let tiers = limit.rolls.and(limit.tiers).map(|tiers| TooltipLine {
        text: format!(
            "{}–{}",
            format::tier(tiers.lowest),
            format::tier(tiers.highest)
        ),
        tint: color::FAINT,
        is_small: true,
    });
    let lower = (limit.filled == Filled::Half(Half::Maximum))
        .then(|| TooltipLine::new(i18n.text(Message::FilterLowerBetter), color::WEAK));
    [share, rolls, tiers, lower].into_iter().flatten().collect()
}

/// The tooltip of the range field of the filter `key` in `field`, its `lines` ([`field_lines`]);
/// none when it has nothing to say. Under the field, their right edges together, so that it
/// stays in the window.
pub(super) fn field(ui: &Ui, key: FilterKey, field: Rect, lines: Vec<TooltipLine>) {
    if lines.is_empty() {
        return;
    }
    let place = Area::new(Id::NULL.with(("stat-range-tooltip", key)))
        .pivot(Align2::RIGHT_TOP)
        .fixed_pos(pos2(field.right(), field.bottom() + TOOLTIP_GAP));
    tooltip(ui, place, lines);
}

/// The tooltip of the "not allowed" sign of a line the trade site can't search, in `sign`:
/// two sentences, one per line. Under the sign, opening to the right since the sign is on the
/// left edge.
pub(super) fn unsearchable(ui: &Ui, key: FilterKey, sign: Rect, i18n: &Translator) {
    let lines = [Message::FilterUnsearchable, Message::FilterUnsearchableHint]
        .map(|message| TooltipLine::new(i18n.text(message), color::TEXT));
    let place = Area::new(Id::NULL.with(("unsearchable-tooltip", key)))
        .pivot(Align2::LEFT_TOP)
        .fixed_pos(pos2(
            sign.left() - UNSEARCHABLE_TOOLTIP_SHIFT,
            sign.bottom() + TOOLTIP_GAP,
        ));
    tooltip(ui, place, lines.into());
}

/// `text` under the pointer over `response`, wrapped past [`WRAPPED_TOOLTIP_WIDTH`]: the tooltip
/// of the text of a stat (the quality of a catalyst) and that of the word after the ranges of a
/// tier.
pub(super) fn wrapped(response: Response, text: &str) {
    response.on_hover_ui(|ui| {
        ui.set_max_width(WRAPPED_TOOLTIP_WIDTH);
        ui.add(Label::new(text).wrap());
    });
}

/// A tooltip of `lines` in their colors, in the area `place`, which sets its id and where it
/// is.
fn tooltip(ui: &Ui, place: Area, lines: Vec<TooltipLine>) {
    place
        .order(Order::Tooltip)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            theme::bubble_frame()
                .inner_margin(TOOLTIP_PADDING)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    for (index, line) in lines.into_iter().enumerate() {
                        if index > 0 {
                            let gap = if line.is_small {
                                TOOLTIP_SMALL_LINE_GAP
                            } else {
                                TOOLTIP_LINE_GAP
                            };
                            ui.add_space(gap);
                        }
                        let font = if line.is_small {
                            text::roll()
                        } else {
                            text::note()
                        };
                        let galley = widgets::text_line(ui, line.text, font);
                        widgets::galley_label(ui, galley, line.tint);
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::Range;
    use crate::language::Language;
    use crate::settings::FilterStart;
    use crate::tier_rolls::TierSpan;
    use crate::ui::item_stats::model::ShareOf;

    /// The first line of the tooltip of a limit filling `half` at the share `percent` of `value`,
    /// in `language`.
    fn share_line(language: Language, half: Half, percent: u8, value: f64) -> TooltipLine {
        let limit = Limit {
            share_of: Some(ShareOf {
                start: FilterStart::try_from(percent).expect("a share"),
                value,
            }),
            ..Limit::minimum(0.0)
        };
        let limit = Limit {
            filled: Filled::Half(half),
            ..limit
        };
        field_lines(limit, &Translator::new(language))
            .into_iter()
            .next()
            .expect("a line")
    }

    #[test]
    fn the_tooltip_of_a_field_at_a_share_of_the_item_says_where_its_number_starts_from() {
        let line = |half, percent, value| share_line(Language::English, half, percent, value).text;

        assert_eq!(line(Half::Minimum, 90, 76.0), "90 % of 76");
        // A line better lower, as far above its value.
        assert_eq!(line(Half::Maximum, 90, 18.0), "110 % of 18");
        assert_eq!(line(Half::Maximum, 70, 18.0), "130 % of 18");
        // A negative value: its minimum further from zero (-15 gets -17), its maximum nearer.
        assert_eq!(line(Half::Minimum, 90, -15.0), "110 % of -15");
        assert_eq!(line(Half::Maximum, 90, -15.0), "90 % of -15");
        // The average of the numbers of a line.
        assert_eq!(line(Half::Minimum, 75, 37.5), "75 % of 37.5");
        assert_eq!(line(Half::Minimum, 100, 76.0), "The value of the item");
        assert_eq!(line(Half::Maximum, 100, 18.0), "The value of the item");
        assert_eq!(
            share_line(Language::French, Half::Minimum, 90, 76.0),
            TooltipLine::new("90\u{a0}% de 76".to_owned(), color::TEXT)
        );
        assert_eq!(
            share_line(Language::French, Half::Minimum, 100, 76.0).text,
            "La valeur de l'objet"
        );
    }

    #[test]
    fn the_share_comes_first_in_the_tooltip_of_a_field_before_its_rolls() {
        let range = Some(Range {
            min: 15.0,
            max: 25.0,
        });
        let limit = Limit {
            value: 20.0,
            filled: Filled::Half(Half::Maximum),
            bounds: range,
            rolls: range,
            tiers: None,
            share_of: Some(ShareOf {
                start: FilterStart::default(),
                value: 18.0,
            }),
        };

        assert_eq!(
            field_lines(limit, &Translator::new(Language::English)),
            [
                TooltipLine::new("110 % of 18".to_owned(), color::TEXT),
                TooltipLine::new("Rolls 15 to 25".to_owned(), color::TEXT),
                TooltipLine::new("Lower is better".to_owned(), color::WEAK),
            ]
        );
    }

    #[test]
    fn the_tooltip_of_a_range_field_tells_its_rolls_and_its_better_side() {
        let i18n = Translator::new(crate::language::Language::English);
        let range = Some(Range {
            min: 15.0,
            max: 25.0,
        });
        let tooltip = |half, rolls, tiers| {
            let limit = Limit {
                value: 18.0,
                filled: Filled::Half(half),
                bounds: range,
                rolls,
                tiers,
                share_of: None,
            };
            field_lines(limit, &i18n)
        };
        let rolls = TooltipLine::new("Rolls 15 to 25".to_owned(), color::TEXT);
        let lower = TooltipLine::new("Lower is better".to_owned(), color::WEAK);

        assert_eq!(
            tooltip(Half::Minimum, range, None),
            std::slice::from_ref(&rolls)
        );
        assert_eq!(
            tooltip(Half::Maximum, range, None),
            [rolls.clone(), lower.clone()]
        );
        // A line of several numbers.
        assert_eq!(
            tooltip(Half::Maximum, None, None),
            std::slice::from_ref(&lower)
        );
        assert_eq!(tooltip(Half::Minimum, None, None), []);
        // The required level of a rare for leveling, searched with a maximum: lower is better.
        assert_eq!(
            field_lines(Limit::maximum(40.0), &i18n),
            std::slice::from_ref(&lower)
        );
        // A prefix or suffix: the tiers of its rolls right under them, small and faint.
        let tiers = TooltipLine {
            text: "T5–T1".to_owned(),
            tint: color::FAINT,
            is_small: true,
        };
        assert_eq!(
            tooltip(
                Half::Maximum,
                range,
                Some(TierSpan {
                    lowest: 5,
                    highest: 1,
                })
            ),
            [rolls, tiers, lower]
        );
    }
}
