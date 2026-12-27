//! The tags of the item: its states, each a filter of its search but Unidentified, then its
//! numbers.

use egui::{Color32, CornerRadius, CursorIcon, Response, Role, Sense, Ui, Vec2, WidgetInfo, vec2};

use super::ItemBlock;
use crate::i18n::{Message, NumberTag};
use crate::item::{Item, ItemState, MAX_GEM_SOCKETS, TOP_GEM_QUALITY};
use crate::ui::theme::{color, size, text};
use crate::ui::widgets;

/// The space between the tags, across and down when they wrap.
const TAG_SPACING: Vec2 = vec2(6.0, 5.0);
/// The space around the text of a tag.
const TAG_PADDING: Vec2 = vec2(7.0, 1.0);

/// What a tag is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TagKind {
    Plain,
    /// A number of a gem at its top, in the color of its level there.
    Top(Color32),
    /// A state of the item, a filter of the search: gray, the offers with or without that
    /// state; lit by a click, the offers of that state only.
    State(ItemState, StateTag),
}

/// A state tag: its tooltips, and its colors once lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct StateTag {
    /// Gray: the offers with or without that state.
    or_not: Message,
    /// Lit: the offers of that state only.
    only: Message,
    /// Lit: its text, its background, and its background under the pointer.
    text: Color32,
    fill: Color32,
    hovered: Color32,
}

impl StateTag {
    /// Its tooltip, gray or `lit`: what it searches now.
    fn tooltip(self, lit: bool) -> Message {
        if lit { self.only } else { self.or_not }
    }
}

/// The state tags, in the order of the specifications.
const STATE_TAGS: [(ItemState, Message); 6] = [
    (ItemState::Corrupted, Message::TagCorrupted),
    (ItemState::TwiceCorrupted, Message::TagTwiceCorrupted),
    (ItemState::Sanctified, Message::TagSanctified),
    (ItemState::Fractured, Message::TagFractured),
    (ItemState::Mirrored, Message::TagMirrored),
    (ItemState::Unidentified, Message::TagUnidentified),
];

/// The tag of `state`, when it is a filter of the search: every state but Unidentified.
fn state_tag(state: ItemState) -> Option<StateTag> {
    let corrupted = |only| StateTag {
        or_not: Message::StateCorruptedOrNot,
        only,
        text: color::CORRUPTED_STATE,
        fill: color::CORRUPTED_STATE_BG,
        hovered: color::CORRUPTED_STATE_HOVER,
    };
    match state {
        ItemState::Corrupted => Some(corrupted(Message::StateCorruptedOnly)),
        ItemState::TwiceCorrupted => Some(corrupted(Message::StateTwiceCorruptedOnly)),
        ItemState::Sanctified => Some(StateTag {
            or_not: Message::StateSanctifiedOrNot,
            only: Message::StateSanctifiedOnly,
            text: color::SANCTIFIED_STATE,
            fill: color::SANCTIFIED_STATE_BG,
            hovered: color::SANCTIFIED_STATE_HOVER,
        }),
        ItemState::Fractured => Some(StateTag {
            or_not: Message::StateFracturedOrNot,
            only: Message::StateFracturedOnly,
            text: color::FRACTURED_STATE,
            fill: color::FRACTURED_STATE_BG,
            hovered: color::FRACTURED_STATE_HOVER,
        }),
        ItemState::Mirrored => Some(StateTag {
            or_not: Message::StateMirroredOrNot,
            only: Message::StateMirroredOnly,
            text: color::MIRRORED_STATE,
            fill: color::MIRRORED_STATE_BG,
            hovered: color::MIRRORED_STATE_HOVER,
        }),
        ItemState::Unidentified => None,
    }
}

impl ItemBlock<'_> {
    /// The tags, wrapped when needed; the state whose tag the player clicked.
    pub(super) fn tags_line(&self, ui: &mut Ui, tags: &[(String, TagKind)]) -> Option<ItemState> {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = TAG_SPACING;
            let mut clicked = None;
            for (label, kind) in tags {
                match *kind {
                    TagKind::Plain => {
                        tag(ui, label, Sense::hover(), |_| (color::CONTROL, color::TEXT));
                    }
                    TagKind::Top(tint) => {
                        tag(ui, label, Sense::hover(), |_| (color::CONTROL, tint));
                    }
                    TagKind::State(state, state_tag) => {
                        let lit = self.filters.is_lit(state);
                        if state_tag_button(ui, label, lit, state_tag)
                            .on_hover_text(self.i18n.text(state_tag.tooltip(lit)))
                            .clicked()
                        {
                            clicked = Some(state);
                        }
                    }
                }
            }
            clicked
        })
        .inner
    }

    /// The tags, in the order of the specifications: the states, then the numbers.
    pub(super) fn tags(&self) -> Vec<(String, TagKind)> {
        let item = self.item();
        let i18n = self.i18n;
        let mut tags: Vec<(String, TagKind)> = STATE_TAGS
            .into_iter()
            .filter(|&(state, _)| item.has_state(state))
            .map(|(state, message)| {
                let kind =
                    state_tag(state).map_or(TagKind::Plain, |tag| TagKind::State(state, tag));
                (i18n.text(message), kind)
            })
            .collect();
        let numbers = [
            (NumberTag::Quality, item.quality()),
            (NumberTag::Sockets, item.sockets()),
            (NumberTag::ItemLevel, item.item_level()),
        ];
        for (number, value) in numbers {
            if let Some(value) = value {
                let kind = match top_color(item, number, value) {
                    Some(tint) => TagKind::Top(tint),
                    None => TagKind::Plain,
                };
                tags.push((i18n.tag(number, value), kind));
            }
        }
        if let Some(stack) = item.stack() {
            tags.push((i18n.stack_tag(stack.size, stack.max), TagKind::Plain));
        }
        tags
    }
}

/// A tag: its label on a small block, sensing `sense`, its background and its text in the
/// `colors` chosen from its response (under the pointer or not).
fn tag(
    ui: &mut Ui,
    label: &str,
    sense: Sense,
    colors: impl FnOnce(&Response) -> (Color32, Color32),
) -> Response {
    let galley = widgets::text_line(ui, label, text::tag());
    let (rect, response) = ui.allocate_exact_size(galley.size() + 2.0 * TAG_PADDING, sense);
    let (fill, tint) = colors(&response);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(size::RADIUS), fill);
    painter.galley(rect.min + TAG_PADDING, galley, tint);
    response
}

/// The tag of a state the player clicks to search it or not: gray, or `lit` in the colors of
/// `state_tag`, a shade lighter under the pointer or the focus of the keyboard; a checkbox to the
/// screen readers.
fn state_tag_button(ui: &mut Ui, label: &str, lit: bool, state_tag: StateTag) -> Response {
    let response = tag(ui, label, Sense::click(), |response| {
        match (lit, widgets::is_hovered_or_focused(response)) {
            (false, false) => (color::CONTROL, color::WEAK),
            (false, true) => (color::CONTROL_LINE, color::TEXT),
            (true, false) => (state_tag.fill, state_tag.text),
            (true, true) => (state_tag.hovered, state_tag.text),
        }
    });
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, lit, label));
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// The color of the tag of `number` of `item` at its top, in the colors of the level of a gem:
/// for a gem only, its quality of 20 % the orange of tier 1, above it (corrupted) the corrupted
/// red; its 5 sockets, the most, the orange. None for the other items, where a quality of 20 %
/// is usual.
fn top_color(item: &Item, number: NumberTag, value: u32) -> Option<Color32> {
    if !item.is_skill_gem() {
        return None;
    }
    match number {
        NumberTag::Quality if value > TOP_GEM_QUALITY => Some(color::VAAL),
        NumberTag::Quality if value == TOP_GEM_QUALITY => Some(color::TIER_1),
        NumberTag::Sockets if value >= MAX_GEM_SOCKETS => Some(color::TIER_1),
        NumberTag::Quality | NumberTag::Sockets | NumberTag::ItemLevel => None,
    }
}

#[cfg(test)]
mod tests;
