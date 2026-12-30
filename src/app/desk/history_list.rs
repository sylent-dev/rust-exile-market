//! The item history as the main window draws it: the band over the list, then a row per item
//! copied, the last one first, the blocks of the open one under its row; or the bubble that brings
//! it back once cleared.

use std::time::{Instant, SystemTime};

use egui::{Context, Memory, Rect, Sense, Ui, Vec2, pos2, vec2};

use super::{Desk, DeskRequest, DrawnItem, Surroundings};
use crate::app::item_view::history_row;
use crate::filters::Window;
use crate::i18n::Translator;
use crate::ui::{
    self, ClearedNotice, HISTORY_GAP, HISTORY_ROW_HEIGHT, HistoryBand, RowState, UnreadableItem,
};

impl Desk {
    /// Draws the list of the items copied, in `around`, one at least; what the blocks of the open
    /// one ask of the application.
    pub(super) fn show_history(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        around: Surroundings,
    ) -> DrawnItem {
        let count = self.history.len();
        let is_cleared = HistoryBand { count, i18n }.show(ui);
        let scroll_to = self.scroll_to.take();
        let scroll_to = if around.to_top { Some(0.0) } else { scroll_to };
        // egui would shade the title held at the top of the list, as the rows that go under it.
        let shade = std::mem::take(&mut ui.spacing_mut().scroll.fade.strength);
        let (request, height) = ui::content(ui, scroll_to, |ui| self.rows(ui, i18n, around));
        ui.spacing_mut().scroll.fade.strength = shade;
        if is_cleared {
            self.history.clear();
            ui.ctx().request_repaint();
        }
        DrawnItem { height, request }
    }

    /// Draws the bubble of the history just cleared, whose **Undo** brings it back; nothing before
    /// it is cleared, nor after the next copy read.
    pub(super) fn show_cleared(&mut self, ctx: &Context, i18n: &Translator) {
        if let Some(count) = self.history.cleared()
            && (ClearedNotice { count, i18n }).show(ctx)
        {
            self.history.undo_clear();
            ctx.request_repaint();
        }
    }

    /// Draws the rows of the items, under the message of the last copy when it can't be read, and
    /// opens or folds the one clicked.
    fn rows(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        around: Surroundings,
    ) -> Option<DeskRequest> {
        let spacing = std::mem::replace(&mut ui.spacing_mut().item_spacing, Vec2::ZERO);
        let content_top = ui.cursor().top();
        if self.history.unreadable().is_some() {
            UnreadableItem::new(i18n).show_over_list(ui);
        }
        let over_the_rows = ui.cursor().top() - content_top;
        let view = ui.clip_rect();
        let open = self.history.place_in(Window::Main);
        let now = SystemTime::now();
        let mut request = None;
        let mut clicked = None;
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
                        // What goes under the title held at the top leaves it the pointer.
                        let mut under_title = ui.clip_rect();
                        under_title.min.y += HISTORY_ROW_HEIGHT;
                        ui.set_clip_rect(under_title);
                        self.blocks(ui, i18n, around)
                    })
                    .inner;
                let gap = allocate(ui, HISTORY_GAP);
                ui::fill_gap(ui, gap);
                row = kept_in_view(row, view.top(), gap.bottom());
            }
            if !ui.is_rect_visible(row) {
                continue;
            }
            if let Some(entry) = self.history.item_at(place) {
                let history_row = history_row(&self.session, entry, now, i18n);
                let show = |ui: &mut Ui| history_row.show(ui, row, state);
                if ui.push_id(place, show).inner {
                    clicked = Some((place, row.top() - view.top()));
                }
            }
        }
        if let Some((place, in_view)) = clicked {
            self.toggle(ui.ctx(), place);
            // The rows over it are folded from now on, whatever was open.
            let mut offset = over_the_rows + top_of(place) - in_view;
            if open == Some(place) {
                // Without blocks, the list may end before: egui would bounce back from there.
                let end = over_the_rows + top_of(self.history.len());
                offset = offset.min(end - view.height());
            }
            self.scroll_to = Some(offset.max(0.0));
        }
        request
    }

    /// Opens the item at `place`, or folds it; a field being typed in is left, its number settled.
    fn toggle(&mut self, ctx: &Context, place: usize) {
        self.history.toggle(place);
        self.opened_at = Instant::now();
        if ctx.text_edit_focused() {
            ctx.memory_mut(Memory::stop_text_input);
        }
        ctx.request_repaint();
    }
}

/// How far the row at `place` is under the first one, all those over it folded; the height of the
/// rows, all folded, for their number.
fn top_of(place: usize) -> f32 {
    let place = u8::try_from(place).expect("one of the items remembered, or their number");
    f32::from(place) * HISTORY_ROW_HEIGHT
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
