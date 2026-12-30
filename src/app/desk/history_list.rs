//! The item history as the main window draws it: the band over the list, then a row per item
//! copied, the last one first, the blocks of the open one under its row.

use std::time::SystemTime;

use egui::{Rect, Sense, Ui, Vec2, pos2, vec2};

use super::{Desk, DeskRequest, DrawnItem, Surroundings};
use crate::app::item_view::history_row;
use crate::i18n::Translator;
use crate::ui::{self, HISTORY_GAP, HISTORY_ROW_HEIGHT, HistoryBand, RowState, UnreadableItem};

impl Desk {
    /// Draws the list of the items copied, in `around`, one at least; what the blocks of the open
    /// one ask of the application.
    pub(super) fn show_history(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        around: Surroundings,
    ) -> DrawnItem {
        HistoryBand {
            count: self.history.len(),
            i18n,
        }
        .show(ui);
        let (request, height) = ui::content(ui, around.to_top, |ui| self.rows(ui, i18n, around));
        DrawnItem { height, request }
    }

    /// Draws the rows of the items, under the message of the last copy when it can't be read.
    fn rows(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        around: Surroundings,
    ) -> Option<DeskRequest> {
        let spacing = std::mem::replace(&mut ui.spacing_mut().item_spacing, Vec2::ZERO);
        if self.history.unreadable().is_some() {
            UnreadableItem::new(i18n).show_over_list(ui);
        }
        let open = self.history.shown().map(|_| 0);
        let now = SystemTime::now();
        let mut request = None;
        for place in 0..self.history.len() {
            let mut row = allocate(ui, HISTORY_ROW_HEIGHT);
            let mut state = RowState::Folded {
                is_even: place % 2 == 0,
            };
            if open == Some(place) {
                state = RowState::Open;
                request = ui
                    .scope(|ui| {
                        ui.spacing_mut().item_spacing = spacing;
                        self.blocks(ui, i18n, around)
                    })
                    .inner;
                let gap = allocate(ui, HISTORY_GAP);
                ui::fill_gap(ui, gap);
                row = kept_in_view(row, ui.clip_rect().top(), gap.bottom());
            }
            if !ui.is_rect_visible(row) {
                continue;
            }
            if let Some(entry) = self.history.item_at(place) {
                ui.push_id(place, |ui| {
                    history_row(&self.session, entry, now, i18n).show(ui, row, state);
                });
            }
        }
        request
    }
}

/// The next `height` points of the list, across its width.
fn allocate(ui: &mut Ui, height: f32) -> Rect {
    let size = vec2(ui.available_width(), height);
    ui.allocate_exact_size(size, Sense::hover()).0
}

/// Where the open `row` is drawn: at its place, or at the `top` of the list while its blocks scroll
/// under it, until they end at `bottom`.
fn kept_in_view(row: Rect, top: f32, bottom: f32) -> Rect {
    let highest = bottom - row.height();
    let top = row.top().max(top).min(highest);
    Rect::from_min_size(pos2(row.left(), top), row.size())
}

#[cfg(test)]
mod tests;
