//! The drawing of the rows of the stats: the small titles, the rows with their checkbox, text
//! and range field, the tooltips, the bars and the tiers under a line.
//!
//! The `range_field` draws the field of a filter; the `tooltips`, the tooltips of its field and
//! of the "not allowed" sign of a line the trade site can't search; the `open_tags`, the tags
//! of the open places in the title of the prefixes and suffixes.

mod open_tags;
mod range_field;
mod tooltips;

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Color32, CornerRadius, CursorIcon, Frame, Label, Layout, Margin, Rect, Response,
    RichText, Sense, Ui, UiBuilder, Vec2, ViewportId, vec2,
};

use super::Stats;
use super::model::{
    AffixFill, Filtering, Group, Limit, ModifierTier, OpenCount, Origin, Row, Stat, StatFilter,
    StatRoll, StatText, TierRow, WordTip, radius_word, rarity_words,
};
use super::open_places::OpenPlaces;
use super::rolls::ranges_text;
use crate::filters::{Filters, Window};
use crate::format;
use crate::i18n::{Message, Translator};
use crate::item::{Currency, MAX_WAYSTONE_TIER, ModifierOrigin, RadiusSkills, Range};
use crate::ui::game_colors;
use crate::ui::theme::{color, size, text};
use crate::ui::widgets;

/// The space between two rows.
const ROW_GAP: f32 = 6.0;

/// The space added above a small title, after the first.
const GROUP_GAP: f32 = 6.0;

/// The space between a small title and the fill of its prefixes or suffixes.
const TITLE_GAP: f32 = 6.0;

/// The column on the left of a filter, for its checkbox.
const CHECKBOX_COLUMN: f32 = 20.0;

/// The space between the columns of a stat, and between the parts of its roll.
const COLUMN_GAP: f32 = 8.0;

/// The space between the rows of several tiers under a line.
const TIER_ROW_GAP: f32 = 1.0;

/// The lines of the text of a stat, at most; the whole text is in its tooltip.
const MAX_LINES: usize = 4;

/// The bar of a roll.
const BAR_SIZE: Vec2 = vec2(96.0, 4.0);

/// The space above the roll of a stat.
const ROLL_GAP: f32 = 3.0;

/// The space between the range of a tier and the origin of its modifier.
const ORIGIN_GAP: f32 = 6.0;

/// The space around the tag of the radius of a line of a Time-Lost jewel, inside its block.
const RADIUS_TAG_PADDING: Vec2 = vec2(5.0, 0.0);

/// The inner margin of the band of an unrevealed modifier, around its words.
const UNREVEALED_PADDING: Margin = Margin::symmetric(6, 3);

/// The band of an unrevealed modifier reaches 6 px out of the column of the stats, so that its
/// words stay at the left edge.
const UNREVEALED_OUTSET: Margin = Margin::symmetric(-6, 0);

impl Stats<'_> {
    /// Draws the stats, in the item block, with the filters the player set.
    pub fn show(&self, ui: &mut Ui, filters: &mut Filters, i18n: &Translator) {
        // "min – max" on the right of the first title, above the range fields.
        let mut shows_range_title = self.rows.iter().any(|row| {
            matches!(
                row,
                Row::Stat(Stat {
                    filtering: Filtering::Filter(StatFilter { limit: Some(_), .. }),
                    ..
                })
            )
        });
        for (index, row) in self.rows.iter().enumerate() {
            if index > 0 {
                let group_gap = if matches!(row, Row::Group(_)) {
                    GROUP_GAP
                } else {
                    0.0
                };
                ui.add_space(ROW_GAP + group_gap);
            }
            match row {
                Row::Group(group) => {
                    let shows_range = std::mem::take(&mut shows_range_title);
                    ui.horizontal(|ui| {
                        group_title(ui, *group, filters, i18n);
                        if shows_range {
                            range_title(ui, i18n);
                        }
                    });
                }
                Row::Stat(stat) => stat_row(ui, stat, filters, i18n),
                Row::UnrevealedNote => note(ui, i18n.text(Message::UnrevealedNote)),
                Row::TradeCopyNote => note(ui, i18n.text(Message::TradeCopyNote)),
                Row::UncertainTierNote => note(ui, i18n.text(Message::UncertainTierNote)),
                Row::SanctifiedNote => note(ui, i18n.text(Message::SanctifiedNote)),
                Row::UniqueRollsNote => note(ui, i18n.text(Message::UniqueRollsNote)),
            }
        }
    }
}

/// A note under the stats, in faint text, wrapped.
fn note(ui: &mut Ui, words: String) {
    ui.label(RichText::new(words).font(text::note()).color(color::FAINT));
}

/// A small title, in a row, and what follows it: the quality the defences or the physical DPS
/// were brought to ([`compared_quality`]); the fill of the prefixes and suffixes, then their
/// open places: the tags of their filter in `filters` on an item whose search can ask for
/// them, lighter words otherwise.
fn group_title(ui: &mut Ui, group: Group, filters: &mut Filters, i18n: &Translator) {
    ui.spacing_mut().item_spacing.x = TITLE_GAP;
    widgets::small_title(ui, &i18n.text(title(group)), color::FAINT);
    let fill = match group {
        Group::Prefixes(fill) | Group::Suffixes(fill) => fill,
        Group::Weapon { raised_to_quality } | Group::Defences { raised_to_quality } => {
            if let Some(quality) = raised_to_quality {
                compared_quality(ui, quality, i18n);
            }
            return;
        }
        Group::Item
        | Group::Waystone
        | Group::Gem
        | Group::Pseudo
        | Group::Enchant
        | Group::Runes
        | Group::Implicit
        | Group::Explicit
        | Group::Unique => return,
    };
    let (count, open) = fill_words(fill, i18n);
    let separator = text::SEPARATOR;
    if let Some(filter) = OpenPlaces::of_group(group) {
        // The space after the dot is the one before the first tag.
        title_words(ui, format!("{count}{}", separator.trim_end()), color::WEAK);
        open_tags::show(ui, filter, filters, i18n);
    } else if let Some(open) = open {
        title_words(ui, format!("{count}{separator}{open}"), color::ACCENT);
    } else {
        title_words(ui, count, color::WEAK);
    }
}

/// The title of `group`.
fn title(group: Group) -> Message {
    match group {
        Group::Item => Message::GroupItem,
        Group::Weapon { .. } => Message::GroupWeapon,
        Group::Defences { .. } => Message::GroupDefences,
        Group::Waystone => Message::GroupWaystone,
        Group::Gem => Message::GroupGem,
        Group::Pseudo => Message::GroupPseudo,
        Group::Enchant => Message::GroupEnchant,
        Group::Runes => Message::GroupRunes,
        Group::Implicit => Message::GroupImplicit,
        Group::Prefixes(_) => Message::GroupPrefixes,
        Group::Suffixes(_) => Message::GroupSuffixes,
        Group::Explicit => Message::GroupExplicit,
        Group::Unique => Message::GroupUnique,
    }
}

/// After the title of a group whose numbers were brought to `quality`, in percent, the words
/// that say it, "at 20% quality", their tooltip telling why.
fn compared_quality(ui: &mut Ui, quality: u32, i18n: &Translator) {
    let words = title_words(ui, i18n.compared_quality(quality), color::WEAK);
    tooltips::wrapped(words, &i18n.compared_quality_tooltip(quality));
}

/// The `words` after the title of a group, in its row: the fill of an affix, the quality the
/// numbers of the group were brought to.
fn title_words(ui: &mut Ui, words: String, tint: Color32) -> Response {
    ui.label(RichText::new(words).font(text::label()).color(tint))
}

/// The words of `fill` in `i18n`: its count, "2 of 3", alone without most, then its open
/// places when one can be open, "1 open", or "up to 1 open" while modifiers without affix
/// known take places the count doesn't show.
fn fill_words(fill: AffixFill, i18n: &Translator) -> (String, Option<String>) {
    let count = match fill.room {
        Some(room) => i18n.affix_fill(fill.filled, room.max),
        None => fill.filled.to_string(),
    };
    (count, fill.open().map(|open| open_words(open, i18n)))
}

/// The words of the places an affix has `open`: "1 open", "up to 1 open".
fn open_words(open: OpenCount, i18n: &Translator) -> String {
    match open {
        OpenCount::Exactly(open) => i18n.open_places(open),
        OpenCount::AtMost(open) => i18n.open_places_up_to(open),
    }
}

/// "min – max" on the right of the row of a title, above the range fields of the filters.
fn range_title(ui: &mut Ui, i18n: &Translator) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        widgets::small_title(ui, &i18n.text(Message::FilterRange), color::FAINT);
    });
}

/// A stat in the color of the modifiers, on four lines at most, and its roll under it; a
/// filter between its checkbox and the column of its range field.
fn stat_row(ui: &mut Ui, stat: &Stat<'_>, filters: &mut Filters, i18n: &Translator) {
    if let StatText::Unrevealed(_) = stat.text {
        unrevealed_row(ui, &stat.text.text(i18n));
        return;
    }
    start_on_whole_pixel(ui);
    ui.horizontal_top(|ui| match stat.filtering {
        Filtering::Unsearchable => unsearchable_row(ui, stat, i18n),
        Filtering::Filter(_) | Filtering::None => filter_row(ui, stat, filters, i18n),
    });
}

/// The row starts on a whole pixel, so that its checkbox and its range field round alike on
/// every row.
fn start_on_whole_pixel(ui: &mut Ui) {
    let top = ui.cursor().top();
    let pixels = ui.pixels_per_point();
    ui.add_space((top * pixels).ceil() / pixels - top);
}

/// A line the trade site can't search: the "not allowed" sign in place of its checkbox, its
/// tooltip under the pointer, and its text over the column of a range field too, having none.
fn unsearchable_row(ui: &mut Ui, stat: &Stat<'_>, i18n: &Translator) {
    let width = ui.available_width();
    let sign = widgets::not_allowed_sign(ui, vec2(CHECKBOX_COLUMN, line_height(ui)));
    if sign.hovered() {
        tooltips::unsearchable(ui, stat.key, sign.rect, i18n);
    }
    ui.add_space(COLUMN_GAP);
    text_column(ui, text_width(width, None), |ui| {
        stat_text(ui, stat, i18n);
    });
}

/// A stat with its filter, the checkbox on the first line of its text, and its range field,
/// which the `filters` the player set fill; the item class searched in place of an unchecked
/// base type, under it. A click on its checkbox or on its text checks or unchecks it. A stat
/// without filter is its text alone, the whole row across.
fn filter_row(ui: &mut Ui, stat: &Stat<'_>, filters: &mut Filters, i18n: &Translator) {
    let width = ui.available_width();
    let Some(filter) = stat.filtering.filter() else {
        text_column(ui, width, |ui| stat_text(ui, stat, i18n));
        return;
    };
    let mut choice = filters.get(stat.key, || filter.default_choice());
    let before = choice.clone();
    let label = stat.text.label(i18n);
    let checkbox = widgets::check_box(
        ui,
        choice.checked,
        vec2(CHECKBOX_COLUMN, line_height(ui)),
        &label,
    );
    ui.add_space(COLUMN_GAP);
    let column_width = filter_text_width(width, filter.limit);
    filter_text_column(ui, column_width, |ui, text_clicked| {
        if checkbox.clicked() || text_clicked {
            choice.checked = !choice.checked;
        }
        stat_text(ui, stat, i18n);
        if let Some(note) = class_searched(stat.text, choice.checked, i18n) {
            faint_note(ui, &note, column_width);
        }
    });
    let edited = filter.limit.and_then(|limit| {
        ui.add_space(COLUMN_GAP);
        let field = range_field::show(ui, stat.key, &mut choice, limit);
        if ui.rect_contains_pointer(field.rect) {
            tooltips::field(ui, stat.key, field.rect, tooltips::field_lines(limit, i18n));
        }
        field.edited
    });
    if choice != before {
        filters.set(stat.key, choice);
    }
    // Settled if its field disappears before the player leaves it.
    if let Some(half) = edited {
        filters.edit(window_of(ui), stat.key, half);
    }
}

/// The height of a line of the text of a stat, the height of its checkbox.
fn line_height(ui: &Ui) -> f32 {
    ui.fonts_mut(|fonts| fonts.row_height(&text::body()))
}

/// The width of the text of a stat in a row `width` across, after the column of the checkbox,
/// and before the range `column` when the row has one.
fn text_width(width: f32, column: Option<f32>) -> f32 {
    let column = column.map_or(0.0, |column| COLUMN_GAP + column);
    (width - CHECKBOX_COLUMN - COLUMN_GAP - column).max(0.0)
}

/// The width of the text of a filter in a row `width` across: without range field, its
/// column too, so that the text wraps less.
fn filter_text_width(width: f32, limit: Option<Limit>) -> f32 {
    text_width(width, limit.map(range_field::column))
}

/// The window `ui` draws in.
fn window_of(ui: &Ui) -> Window {
    if ui.ctx().viewport_id() == ViewportId::ROOT {
        Window::Main
    } else {
        Window::OverTheGame
    }
}

/// A modifier not revealed yet: its words in the desecrated green, in the face of the modifier
/// lines, from the left edge, on a faint band of that green, like the row of the game.
fn unrevealed_row(ui: &mut Ui, words: &str) {
    Frame::new()
        .fill(color::UNREVEALED_BAND)
        .corner_radius(size::RADIUS)
        .inner_margin(UNREVEALED_PADDING)
        .outer_margin(UNREVEALED_OUTSET)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(words)
                    .font(text::body())
                    .color(color::DESECRATED),
            );
        });
}

/// The column of the text of a stat, `width` across, its `contents` one under the other.
fn text_column(ui: &mut Ui, width: f32, contents: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(width);
        contents(ui);
    });
}

/// The column of the text of a filter, `width` across, which `contents` draws, told whether a
/// click landed in it, on its texts or after them: that click checks or unchecks the filter, as
/// one on its checkbox does; the pointer is a hand over the whole column.
///
/// The column takes the click under what it holds: its texts can't be selected, so that none
/// takes the click from it, and keep their tooltips, which the hover of a widget drawn over them
/// would hide. Read before `contents` draws, from where the column was the frame before, the
/// click shows at once (the class searched under a base type). The column takes no keyboard:
/// its checkbox has it, one stop per filter.
fn filter_text_column(ui: &mut Ui, width: f32, contents: impl FnOnce(&mut Ui, bool)) {
    text_column(ui, width, |ui| {
        let clickable = UiBuilder::new().sense(Sense::click() - Sense::FOCUSABLE);
        ui.scope_builder(clickable, |ui| {
            // Its width, not only that of its texts, which egui would give it.
            ui.set_min_width(ui.available_width());
            ui.style_mut().interaction.selectable_labels = false;
            let column = ui.response();
            let clicked = column.clicked();
            column.on_hover_cursor(CursorIcon::PointingHand);
            contents(ui, clicked);
        });
    });
}

/// The item class searched in place of the base type `text` while it isn't `checked`, in faint
/// text under it: the offers may have any base of that class.
fn class_searched(text: StatText<'_>, checked: bool, i18n: &Translator) -> Option<String> {
    let StatText::BaseType {
        class: Some(class), ..
    } = text
    else {
        return None;
    };
    (!checked).then(|| i18n.filter_item_class(class))
}

/// The text of a stat and its roll, the tag of the passive skills of its radius after it (alone
/// under a line without roll).
fn stat_text(ui: &mut Ui, stat: &Stat, i18n: &Translator) {
    let response = ui.add(Label::new(stat_job(stat.text, i18n)).wrap());
    if let Some(tip) = stat.text.tip() {
        tooltips::wrapped(response, &i18n.text(tip));
    }
    let skills = stat.text.radius_skills();
    if let Some(roll) = &stat.roll {
        ui.add_space(ROLL_GAP);
        roll_line(ui, roll, skills, i18n);
    } else if let Some(skills) = skills {
        ui.add_space(ROLL_GAP);
        roll_row(ui, |ui| radius_tag(ui, skills, i18n));
    }
}

/// A `note` in faint text under the text of a stat, on one line `width` across, cut with "…"
/// past it and then whole under the pointer, as the other lines cut.
fn faint_note(ui: &mut Ui, note: &str, width: f32) {
    ui.add_space(ROLL_GAP);
    let galley = widgets::truncated_line(ui, note, text::roll(), width);
    let is_cut = galley.elided;
    let response = widgets::galley_label(ui, galley, color::FAINT);
    if is_cut {
        response.on_hover_text(note);
    }
}

/// The text of a `stat`, cut with "…" past its last line: the name of a rarity in its color,
/// as the name of an item.
fn stat_job(stat: StatText<'_>, i18n: &Translator) -> LayoutJob {
    match stat {
        StatText::Rarity(rarity) => {
            let (label, name) = rarity_words(rarity, i18n);
            let mut job = clamped(&label);
            widgets::append(&mut job, &name, &text::body(), game_colors::rarity(rarity));
            job
        }
        StatText::Line(_)
        | StatText::Lines(_)
        | StatText::RadiusLine { .. }
        | StatText::BaseType { .. }
        | StatText::Property(..)
        | StatText::CatalystQuality(..)
        | StatText::Pseudo(..)
        | StatText::Unrevealed(_) => clamped(&stat.text(i18n)),
    }
}

/// The text of a stat, cut with "…" past its last line; the label shows the whole text in
/// its tooltip.
fn clamped(text: &str) -> LayoutJob {
    let mut job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat::simple(text::body(), color::MODIFIER),
    );
    job.wrap.max_rows = MAX_LINES;
    job.wrap.overflow_character = Some('…');
    job
}

/// The bar of a roll and its ranges; for a line of a prefix or suffix, its bar over every
/// tier, then under the last line of its modifier its tier, the ranges of that tier and its
/// origin; or the tiers of a line that can be a prefix or a suffix, one under the other, then
/// its origin on a row of its own. Last, the tag of the passive `skills` of the radius of a line
/// of a Time-Lost jewel.
fn roll_line(ui: &mut Ui, roll: &StatRoll, skills: Option<RadiusSkills>, i18n: &Translator) {
    let ending = |origin| RollEnding { origin, skills };
    match roll {
        StatRoll::Bar {
            share,
            ranges,
            origin,
        } => roll_row(ui, |ui| {
            roll_bar(ui, *share, color::ACCENT);
            range_label(ui, ranges);
            ending(*origin).show(ui, i18n);
        }),
        StatRoll::Affix {
            share,
            tier,
            origin,
        } => roll_row(ui, |ui| {
            if let Some(share) = share {
                roll_bar(ui, *share, color::ACCENT);
            }
            if let Some(tier) = tier {
                tier_row(ui, tier, i18n);
            }
            ending(*origin).show(ui, i18n);
        }),
        StatRoll::Tiers { rows, origin } => tier_rows(ui, rows, ending(*origin), i18n),
        StatRoll::WaystoneTier(tier) => waystone_tier_roll(ui, *tier),
    }
}

/// What ends the roll of a line: the origin of its modifier, then the tag of the passive skills
/// of its radius.
#[derive(Clone, Copy)]
struct RollEnding {
    origin: Option<Origin>,
    skills: Option<RadiusSkills>,
}

impl RollEnding {
    /// Draws the origin, then the tag, those there are.
    fn show(self, ui: &mut Ui, i18n: &Translator) {
        if let Some(origin) = self.origin {
            origin_word(ui, origin, i18n);
        }
        if let Some(skills) = self.skills {
            radius_tag(ui, skills, i18n);
        }
    }
}

/// The tiers of a line that can be a prefix or a suffix, or that adds up two modifiers, one
/// under the other, then the `ending` of the line on a row of its own: the line has it
/// whichever tier it is.
fn tier_rows(ui: &mut Ui, rows: &[TierRow], ending: RollEnding, i18n: &Translator) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = TIER_ROW_GAP;
        for row in rows {
            roll_row(ui, |ui| tier_row(ui, row, i18n));
        }
        if ending.origin.is_some() || ending.skills.is_some() {
            roll_row(ui, |ui| ending.show(ui, i18n));
        }
    });
}

/// The tier of a waystone: a bar of where it falls over every tier, and "T" with its number,
/// both in its color.
fn waystone_tier_roll(ui: &mut Ui, tier: u32) {
    roll_row(ui, |ui| {
        let tint = game_colors::waystone_tier(tier);
        roll_bar(ui, waystone_tier_share(tier), tint);
        ui.label(
            RichText::new(format::tier(tier))
                .font(text::tier())
                .color(tint),
        );
    });
}

/// Where the tier of a waystone falls over every tier, from 0 for tier 1 to 1 for the highest.
fn waystone_tier_share(tier: u32) -> f32 {
    let share = f64::from(tier.saturating_sub(1)) / f64::from(MAX_WAYSTONE_TIER - 1);
    #[expect(clippy::cast_possible_truncation, reason = "a share from 0 to 1")]
    let share = share.clamp(0.0, 1.0) as f32;
    share
}

/// A tier and its ranges ([`tier_label`]), then the word after them in gray, with its
/// tooltip ([`tooltips::wrapped`]).
fn tier_row(ui: &mut Ui, row: &TierRow, i18n: &Translator) {
    if !row.is_tier_in_word() {
        tier_label(ui, &row.tier, row.better);
    }
    if let Some(words) = row.words(i18n) {
        let response = small_word(ui, words, color::WEAK);
        if let Some(tip) = &row.tip {
            let text = match tip {
                WordTip::Text(message) => i18n.text(*message),
                WordTip::HybridLines(lines) => i18n.hybrid_with(lines),
                WordTip::HybridPart { ranges, line } => {
                    i18n.hybrid_part(&ranges_text(ranges), line)
                }
            };
            tooltips::wrapped(response, &text);
        }
    }
    if let Some(currency) = row.currency {
        origin_word(ui, Origin::Currency(currency), i18n);
    }
}

/// One row of a roll, its parts `COLUMN_GAP` apart.
fn roll_row(ui: &mut Ui, parts: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = COLUMN_GAP;
        parts(ui);
    });
}

/// A tier, `T1` in its color, and its ranges (the ranges alone for a modifier of one tier only);
/// or two neighbouring tiers, the `better` and `tier`, `T1/T2` in the color of the worse, and
/// the ranges of both.
fn tier_label(ui: &mut Ui, tier: &ModifierTier, better: Option<u32>) {
    if let Some(number) = tier.number {
        let label = format::tier(number);
        let label = match better {
            Some(better) => format!("{}/{label}", format::tier(better)),
            None => label,
        };
        ui.label(
            RichText::new(label)
                .font(text::tier())
                .color(game_colors::modifier_tier(number)),
        );
    }
    if !tier.ranges.is_empty() {
        range_label(ui, &tier.ranges);
    }
}

/// The word of an origin, small, in its color: the last item of the line of a roll.
fn origin_word(ui: &mut Ui, origin: Origin, i18n: &Translator) {
    let (message, tint) = origin_label(origin);
    small_word(ui, i18n.text(message), tint);
}

/// A small word in `tint`: an origin, after the ranges of a tier or on a row of its own, or the
/// affix of a tier among several ("Prefix") in gray, after its ranges; `ORIGIN_GAP` after what
/// comes before it.
fn small_word(ui: &mut Ui, word: String, tint: Color32) -> Response {
    space_before(ui, ORIGIN_GAP);
    ui.label(RichText::new(word).font(text::origin()).color(tint))
}

/// The tag of the passive `skills` a line of a Time-Lost jewel is granted to, small, gray on a
/// block: "Small", `COLUMN_GAP` after what comes before it.
fn radius_tag(ui: &mut Ui, skills: RadiusSkills, i18n: &Translator) {
    space_before(ui, COLUMN_GAP);
    let galley = widgets::text_line(ui, i18n.text(radius_word(skills)), text::origin());
    let (rect, _) =
        ui.allocate_exact_size(galley.size() + 2.0 * RADIUS_TAG_PADDING, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(size::RADIUS), color::CONTROL);
    painter.galley(rect.min + RADIUS_TAG_PADDING, galley, color::WEAK);
}

/// Makes the space between what the row of `ui` already holds and the next item `gap`: egui puts
/// the spacing of the row after an item, so the item before set it. Nothing on an empty row.
fn space_before(ui: &mut Ui, gap: f32) {
    if ui.min_rect().width() > 0.0 {
        ui.add_space(gap - ui.spacing().item_spacing.x);
    }
}

/// The word of an origin, and its color: that of the crafted modifiers for a currency, as the
/// trade site files them.
fn origin_label(origin: Origin) -> (Message, Color32) {
    match origin {
        Origin::Written(ModifierOrigin::Desecrated) => {
            (Message::OriginDesecrated, color::DESECRATED)
        }
        Origin::Written(ModifierOrigin::Fractured) => (Message::OriginFractured, color::FRACTURED),
        Origin::Written(ModifierOrigin::Crafted) => (Message::OriginCrafted, color::CRAFTED),
        Origin::Written(ModifierOrigin::Vaal) => (Message::OriginVaal, color::VAAL),
        Origin::Currency(Currency::Essence) => (Message::OriginEssence, color::CRAFTED),
        Origin::Currency(Currency::Alloy) => (Message::OriginAlloy, color::CRAFTED),
    }
}

/// The bar of a roll, filled in `tint` up to where the roll falls in its range, `share`, also on
/// a line better lower, so that it reads with the range written next to it.
fn roll_bar(ui: &mut Ui, share: f32, tint: Color32) {
    let (rect, _) = ui.allocate_exact_size(BAR_SIZE, Sense::hover());
    let radius = BAR_SIZE.y / 2.0;
    let painter = ui.painter();
    painter.rect_filled(rect, radius, color::CONTROL_LINE);
    let fill = Rect::from_min_size(
        rect.min,
        vec2(rect.width() * share.clamp(0.0, 1.0), rect.height()),
    );
    painter.rect_filled(fill, radius, tint);
}

/// The ranges of a roll, in faint text.
fn range_label(ui: &mut Ui, ranges: &[Range]) {
    let galley = widgets::text_line(ui, ranges_text(ranges), text::roll());
    widgets::galley_label(ui, galley, color::FAINT);
}

#[cfg(test)]
mod tests;
