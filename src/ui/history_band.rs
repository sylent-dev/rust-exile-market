//! The band over the item history, always in view: how many items it holds.

use egui::{Align, Frame, Label, Layout, Panel, RichText, Ui, vec2};

use super::theme::{color, size, text};
use crate::i18n::Translator;

/// The height of the band.
const HEIGHT: f32 = 32.0;

/// The band over the item history.
pub struct HistoryBand<'a> {
    /// How many items the history holds.
    pub count: usize,
    pub i18n: &'a Translator,
}

impl HistoryBand<'_> {
    /// Draws the band at the top of `ui`, before the list under it.
    pub fn show(self, ui: &mut Ui) {
        Panel::top("history-band")
            .resizable(false)
            .exact_size(HEIGHT)
            .frame(
                Frame::NONE
                    .fill(color::BAND_A)
                    .inner_margin(vec2(size::BAND_PADDING, 0.0)),
            )
            .show(ui, |ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let count = RichText::new(self.i18n.history_count(self.count));
                    ui.add(Label::new(count.font(text::bubble()).color(color::WEAK)));
                });
            });
    }
}
