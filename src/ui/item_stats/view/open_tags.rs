//! The tags of the open places of an affix, after its fill in the title of its group: a filter
//! of the search the player lights with a click (`specs.md`, The open prefixes and suffixes).

use egui::accesskit::Role;
use egui::{CornerRadius, CursorIcon, Rect, Response, Sense, Ui, WidgetInfo, vec2};

use super::open_words;
use crate::filters::Filters;
use crate::i18n::{Message, Translator};
use crate::item::Affix;
use crate::ui::item_stats::open_places::{OpenPlaces, OpenTag};
use crate::ui::theme::{color, size, text};
use crate::ui::widgets;

/// The space between two tags, and between the fill and the first (the mock-up, section "Open
/// affixes searched (22ae)", as the two constants after it: `.oa-tag` in its
/// `css/open-affixes.css`).
const TAG_GAP: f32 = 4.0;

/// The space on the left and on the right of the words of a tag.
const TAG_PADDING: f32 = 6.0;

/// The height of the block of a tag, its line height in the mock-up: it reaches out of the
/// row of its title, which stays as high as a title without tag.
const TAG_HEIGHT: f32 = 17.0;

/// What a tag says.
#[derive(Debug, PartialEq, Eq)]
struct TagWords {
    /// Its words: "2 open", "1 or more".
    label: String,
    /// What it searches once lit, which a screen reader says: "2 open prefixes or more".
    searched: String,
    /// Its tooltip: what it searches, once the filter is on; "With an open prefix or not"
    /// while it is off.
    tooltip: String,
}

/// Draws the tags of the filter `open` as the player set it in `filters`, after the fill of
/// its affix; a click lights a tag, or turns the filter off on the one lit.
pub(super) fn show(ui: &mut Ui, open: OpenPlaces, filters: &mut Filters, i18n: &Translator) {
    // As close to the fill, drawn before them, as to each other.
    ui.add_space(TAG_GAP - ui.spacing().item_spacing.x);
    ui.spacing_mut().item_spacing.x = TAG_GAP;
    let mut clicked = None;
    let mut first = None;
    for (tag, words) in tags(open, filters, i18n) {
        let response = tag_button(ui, &words, tag.is_lit);
        let first = *first.get_or_insert(response.id);
        if response.clicked() {
            clicked = Some(tag);
            // Turned off, the filter keeps its first tag alone: the keyboard goes to it.
            if tag.is_lit && response.has_focus() {
                ui.memory_mut(|memory| memory.request_focus(first));
            }
        }
    }
    if let Some(tag) = clicked {
        open.click(tag, filters);
    }
}

/// The tags of `open` as the player set its filter in `filters`, each with what it says: the
/// open places of the item on the first ("2 open"), "1 or more" on those of fewer places.
fn tags(open: OpenPlaces, filters: &Filters, i18n: &Translator) -> Vec<(OpenTag, TagWords)> {
    let tags = open.tags(filters);
    let is_on = tags.iter().any(|tag| tag.is_lit);
    let or_not = match open.affix() {
        Affix::Prefix => Message::OpenPrefixOrNot,
        Affix::Suffix => Message::OpenSuffixOrNot,
    };
    let words = |index, tag: OpenTag| {
        let searched = i18n.open_affixes_or_more(open.affix(), tag.least);
        TagWords {
            label: if index == 0 {
                open_words(open.open_count(), i18n)
            } else {
                i18n.open_places_or_more(tag.least)
            },
            tooltip: if is_on {
                searched.clone()
            } else {
                i18n.text(or_not)
            },
            searched,
        }
    };
    tags.into_iter()
        .enumerate()
        .map(|(index, tag)| (tag, words(index, tag)))
        .collect()
}

/// A tag the player clicks: its words in the accent on a small block, or `lit`, white, a
/// shade lighter under the pointer or the focus of the keyboard; a checkbox to the screen
/// readers, as a state tag.
fn tag_button(ui: &mut Ui, words: &TagWords, lit: bool) -> Response {
    let galley = widgets::text_line(ui, words.label.as_str(), text::label());
    let (id, rect) = ui.allocate_space(galley.size() + vec2(2.0 * TAG_PADDING, 0.0));
    let block = Rect::from_center_size(rect.center(), vec2(rect.width(), TAG_HEIGHT));
    let response = ui.interact(block, id, Sense::click());
    let (fill, tint) = match (lit, response.hovered() || response.has_focus()) {
        (false, false) => (color::CONTROL, color::ACCENT),
        (false, true) => (color::CONTROL_LINE, color::ACCENT),
        (true, false) => (color::ACCENT, color::ON_ACCENT),
        (true, true) => (color::ACCENT_BRIGHT, color::ON_ACCENT),
    };
    let painter = ui.painter();
    painter.rect_filled(block, CornerRadius::same(size::RADIUS), fill);
    painter.galley(rect.min + vec2(TAG_PADDING, 0.0), galley, tint);
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, lit, &words.searched));
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(&words.tooltip)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::Language;
    use crate::ui::item_stats::model::{AffixFill, AffixRoom, Group};

    /// The filter of an affix with `filled` of three places, `open_at_most` in doubt.
    fn open_places(
        group: fn(AffixFill) -> Group,
        filled: u32,
        open_at_most: Option<u32>,
    ) -> OpenPlaces {
        let fill = AffixFill {
            filled,
            room: Some(AffixRoom {
                max: 3,
                open_at_most,
            }),
            can_search_open: true,
        };
        OpenPlaces::of_group(group(fill)).expect("an open place to search")
    }

    /// The label of each tag, whether it is lit, and its tooltip.
    fn said(
        open: OpenPlaces,
        filters: &Filters,
        language: Language,
    ) -> Vec<(String, bool, String)> {
        tags(open, filters, &Translator::new(language))
            .into_iter()
            .map(|(tag, words)| (words.label, tag.is_lit, words.tooltip))
            .collect()
    }

    fn tag(label: &str, is_lit: bool, tooltip: &str) -> (String, bool, String) {
        (label.to_owned(), is_lit, tooltip.to_owned())
    }

    #[test]
    fn a_tag_lit_brings_one_more_for_each_smaller_number_of_open_places() {
        let open = open_places(Group::Prefixes, 1, None);
        let mut filters = Filters::default();
        let said = |filters: &Filters| said(open, filters, Language::English);

        // Off: the open places of the item alone.
        assert_eq!(
            said(&filters),
            [tag("2 open", false, "With an open prefix or not")]
        );

        // "2 open" lit: each tag tells what it searches.
        open.click(open.tags(&filters)[0], &mut filters);
        assert_eq!(
            said(&filters),
            [
                tag("2 open", true, "2 open prefixes or more"),
                tag("1 or more", false, "1 open prefix or more"),
            ]
        );

        // "1 or more" lit in its place.
        open.click(open.tags(&filters)[1], &mut filters);
        assert_eq!(
            said(&filters),
            [
                tag("2 open", false, "2 open prefixes or more"),
                tag("1 or more", true, "1 open prefix or more"),
            ]
        );

        // A click on the tag lit: off, as the item started.
        open.click(open.tags(&filters)[1], &mut filters);
        assert_eq!(
            said(&filters),
            [tag("2 open", false, "With an open prefix or not")]
        );
    }

    #[test]
    fn in_doubt_one_tag_alone_searches_one_open_place_or_more_in_each_language() {
        // Two suffixes at most may be open: the application can't tell more than one.
        let open = open_places(Group::Suffixes, 1, Some(2));
        let mut filters = Filters::default();
        let said = |filters: &Filters| said(open, filters, Language::French);

        assert_eq!(
            said(&filters),
            [tag(
                "jusqu'à 2 libres",
                false,
                "Avec un suffixe libre ou non"
            )]
        );
        open.click(open.tags(&filters)[0], &mut filters);
        assert_eq!(
            said(&filters),
            [tag("jusqu'à 2 libres", true, "1 suffixe libre ou plus")]
        );
    }

    #[test]
    fn a_screen_reader_says_what_a_tag_searches_once_lit() {
        let open = open_places(Group::Prefixes, 0, None);
        let english = Translator::new(Language::English);
        let spoken: Vec<String> = tags(open, &Filters::default(), &english)
            .into_iter()
            .map(|(_, words)| words.searched)
            .collect();

        assert_eq!(spoken, ["3 open prefixes or more"]);
    }
}
