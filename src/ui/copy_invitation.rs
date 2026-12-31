//! The invitation to copy an item: the keys it shows, those of the empty window too, and its row at
//! the head of the item history, from the launch to the first copy.

use egui::{Rect, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use super::keys::{self, Caps};
use super::theme::{color, size, text};
use super::title_row::SPOKEN_SEPARATOR;
use crate::hotkey::{HotkeyState, Shortcut};
use crate::i18n::{Message, Translator};

/// The height of the row, a little more than that of an item; more when its words don't fit
/// beside long keys.
const HEIGHT: f32 = 56.0;
/// The least space over and under its words.
const PADDING_Y: f32 = 8.0;
/// The space between its words and its keys.
const COLUMN_GAP: f32 = 8.0;
const KEY_HEIGHT: f32 = 25.0;
const KEY_PADDING: f32 = 9.0;
const KEY_GAP: f32 = 5.0;

/// The keys that copy an item in the game, as far as the application knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyKeys {
    /// The price-check hotkey, by its keys.
    Hotkey(Shortcut),
    /// The copy of the game.
    Game,
}

impl CopyKeys {
    /// The price-check hotkey, its `keys`, while it copies (`hotkey`); otherwise the copy of the game
    /// (macOS, which has no hotkey; the hotkey turned off or its key taken), so that the invitation
    /// never shows a key that does nothing.
    #[must_use]
    pub fn invited(hotkey: HotkeyState, keys: Shortcut) -> Self {
        match hotkey {
            HotkeyState::Listening => Self::Hotkey(keys),
            HotkeyState::Off | HotkeyState::Taken | HotkeyState::Unavailable => Self::Game,
        }
    }

    /// Their names, in the words of `i18n`.
    pub(super) fn named(self, i18n: &Translator) -> Vec<String> {
        match self {
            Self::Hotkey(shortcut) => keys::named(&shortcut.keys(), i18n),
            Self::Game => keys::named(&keys::COPY, i18n),
        }
    }
}

/// The invitation at the head of the item history: its words where an item has its name and its
/// base, and its keys where it has its price.
pub struct CopyInvitation<'a> {
    pub keys: CopyKeys,
    pub i18n: &'a Translator,
}

impl CopyInvitation<'_> {
    /// Draws the row across the list, over the items, on the ground of the band over it, so that it
    /// doesn't read as one of them.
    pub fn show(&self, ui: &mut Ui) {
        let names = self.keys.named(self.i18n);
        let caps = Caps {
            font: text::row_keys(),
            height: KEY_HEIGHT,
            padding: KEY_PADDING,
            gap: KEY_GAP,
        };
        let caps = keys::caps(ui, &names, caps);
        let width = ui.available_width();
        let room = width - 2.0 * size::BAND_PADDING - COLUMN_GAP - caps.size().x;
        let copy = self.i18n.text(Message::HistoryCopy);
        let price = self.i18n.text(Message::EmptyPrice);
        let spoken = [copy.clone(), keys::joined(&names), price.clone()].join(SPOKEN_SEPARATOR);
        let copy = ui
            .painter()
            .layout(copy, text::invitation(), color::TEXT, room);
        let price = ui
            .painter()
            .layout(price, text::row_detail(), color::WEAK, room);
        let words = copy.size().y + price.size().y;

        let size = vec2(width, HEIGHT.max(words + 2.0 * PADDING_Y));
        let (row, response) = ui.allocate_exact_size(size, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
        let painter = ui.painter();
        painter.rect_filled(row, 0.0, color::BAND_A);
        let inside = row.shrink2(vec2(size::BAND_PADDING, 0.0));
        let top = pos2(inside.left(), inside.center().y - words / 2.0);
        let under = top + vec2(0.0, copy.size().y);
        painter.galley(top, copy, color::TEXT);
        painter.galley(under, price, color::WEAK);
        let place = inside.right_center() - vec2(caps.size().x, caps.size().y / 2.0);
        caps.paint(painter, Rect::from_min_size(place, caps.size()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::Language;
    use crate::ui;
    use crate::ui::fixtures::{drawn_text_shapes, run_frame};

    #[test]
    fn the_invitation_never_shows_a_key_that_does_nothing() {
        let i18n = Translator::new(Language::English);
        let alt_d = "Alt+D".parse().unwrap();
        let shown = |state, keys| CopyKeys::invited(state, keys).named(&i18n);

        assert_eq!(
            shown(HotkeyState::Listening, Shortcut::default()),
            ["Ctrl", "D"]
        );
        assert_eq!(shown(HotkeyState::Listening, alt_d), ["Alt", "D"]);
        for state in [
            HotkeyState::Off,
            HotkeyState::Taken,
            HotkeyState::Unavailable,
        ] {
            assert_eq!(shown(state, alt_d), ["Ctrl", "C"], "{state:?}");
        }
    }

    /// The narrowest window, with the longest keys the settings file takes.
    #[test]
    fn long_keys_leave_the_words_whole_beside_them() {
        let ctx = egui::Context::default();
        ui::install(&ctx);
        let width = 360.0;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 420.0))),
            ..Default::default()
        };
        let i18n = Translator::new(Language::French);
        let keys = CopyKeys::Hotkey("Ctrl+Alt+Shift+F11".parse().unwrap());
        let mut height = 0.0;
        let output = run_frame(&ctx, input, |ui| {
            CopyInvitation { keys, i18n: &i18n }.show(ui);
            height = ui.min_rect().height();
        });

        let texts = drawn_text_shapes(&output.shapes);
        let (words, caps): (Vec<_>, Vec<_>) = texts
            .into_iter()
            .partition(|shape| shape.galley.text().contains(' '));
        let bounds = |shape: &egui::epaint::TextShape| shape.visual_bounding_rect();
        let written: Vec<_> = words.iter().map(|shape| shape.galley.text()).collect();
        assert_eq!(
            written,
            [Message::HistoryCopy, Message::EmptyPrice].map(|message| i18n.text(message))
        );
        let first_cap = caps
            .iter()
            .map(|cap| bounds(cap).left())
            .fold(width, f32::min);
        for words in &words {
            assert!(!words.galley.elided);
            let bounds = bounds(words);
            assert!(bounds.right() < first_cap, "{bounds:?} under {first_cap}");
            assert!(
                bounds.top() > 0.0 && bounds.bottom() < height,
                "{bounds:?} in {height}"
            );
        }
        for cap in caps {
            assert!(bounds(cap).right() < width);
        }
    }
}
