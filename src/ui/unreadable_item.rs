//! What the window shows when a copied item can't be read.

use egui::{CentralPanel, Frame, Label, RichText, Ui, vec2};

use super::theme::{color, size, text};
use crate::i18n::{Message, Translator};

/// The space above and under the messages.
const PADDING_Y: f32 = 12.0;
/// The space between the message and the hint.
const HINT_GAP: f32 = 9.0;

/// The message in place of an item whose copy can't be read, and its hint.
pub struct UnreadableItem<'a> {
    i18n: &'a Translator,
}

impl<'a> UnreadableItem<'a> {
    /// The message in the words of `i18n`.
    #[must_use]
    pub fn new(i18n: &'a Translator) -> Self {
        Self { i18n }
    }

    /// Draws the message and its hint in place of the content of the window.
    pub fn show(self, ui: &mut Ui) {
        CentralPanel::no_frame()
            .frame(frame())
            .show(ui, |ui| self.messages(ui));
    }

    /// Draws the message and its hint over the list of the items copied before it.
    pub fn show_over_list(self, ui: &mut Ui) {
        frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            self.messages(ui);
        });
    }

    /// Writes the message, then its hint.
    fn messages(&self, ui: &mut Ui) {
        ui.add(
            Label::new(
                RichText::new(self.i18n.text(Message::ItemUnreadable))
                    .font(text::message())
                    .color(color::TEXT),
            )
            .wrap(),
        );
        ui.add_space(HINT_GAP);
        ui.add(
            Label::new(
                RichText::new(self.i18n.text(Message::ItemUnreadableHint))
                    .font(text::body())
                    .color(color::WEAK),
            )
            .wrap(),
        );
    }
}

/// The band of the messages.
fn frame() -> Frame {
    Frame::NONE
        .fill(color::BAND_B)
        .inner_margin(vec2(size::BAND_PADDING, PADDING_Y))
}
