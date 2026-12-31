//! The item history as the main window draws it: the band over the list, then a row per item
//! copied, the last one first, the blocks of the open one under its row; or the bubble that brings
//! it back once cleared.

use std::time::{Instant, SystemTime};

use egui::{Context, Memory, Ui};

use super::{Desk, DeskRequest, DrawnItem, Surroundings};
use crate::app::item_view::history_row;
use crate::filters::Window;
use crate::i18n::Translator;
use crate::ui::{
    self, ClearedNotice, CopyInvitation, HISTORY_ROW_HEIGHT, HistoryBand, RowState, UnreadableItem,
    list,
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
        let (request, height) = list::show(ui, scroll_to, |ui| self.rows(ui, i18n, around));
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

    /// Draws the rows of the items, under the invitation to copy until the first copy of this launch,
    /// or the message of the last one when it can't be read, and opens or folds the one clicked.
    fn rows(
        &mut self,
        ui: &mut Ui,
        i18n: &Translator,
        around: Surroundings,
    ) -> Option<DeskRequest> {
        let content_top = ui.cursor().top();
        if self.history.unreadable().is_some() {
            UnreadableItem::new(i18n).show_over_list(ui);
        } else if self.history.awaits_first_copy() {
            let keys = around.copy_keys;
            CopyInvitation { keys, i18n }.show(ui);
        }
        let over_the_rows = ui.cursor().top() - content_top;
        let view = ui.clip_rect();
        let open = self.history.place_in(Window::Main);
        let now = SystemTime::now();
        let mut request = None;
        let mut room_from = None;
        let mut clicked = None;
        for place in 0..self.history.len() {
            let mut row = list::allocate_row(ui, HISTORY_ROW_HEIGHT);
            let mut state = RowState::Folded {
                is_even: place % 2 == 0,
            };
            if open == Some(place) {
                state = RowState::Open;
                room_from = Some(row.top() - self.open_under_top);
                request =
                    list::under_title(ui, HISTORY_ROW_HEIGHT, |ui| self.blocks(ui, i18n, around));
                let gap = list::allocate_row(ui, list::GAP);
                ui::fill_dark(ui, gap);
                row = list::held_title(row, view.top(), gap.bottom());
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
        // For the row of the open item to stay where it was clicked, however little is under it.
        if let Some(from) = room_from {
            list::leave_room(ui, from, view);
        }
        if let Some((place, under_top)) = clicked {
            self.toggle(ui.ctx(), place);
            self.open_under_top = under_top;
            // The rows over it are folded from now on, whatever was open.
            let mut offset = over_the_rows + top_of(place) - under_top;
            if open == Some(place) {
                let rows = over_the_rows + top_of(self.history.len());
                offset = list::reachable(offset, rows, view.height());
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

#[cfg(test)]
mod tests;
