//! The band over the item history, always in view: how many items it holds, and **Clear history**.
//! Then the bubble that undoes it, over the invitation of the first launch.

use egui::{
    Align, Align2, Area, Context, CursorIcon, Frame, Id, Label, Layout, Margin, Order, Panel,
    RichText, Role, Sense, Ui, WidgetInfo, vec2,
};

use super::theme::{self, color, size, text};
use super::widgets;
use crate::i18n::{Message, Translator};

/// The height of the band.
const HEIGHT: f32 = 32.0;

/// The bubble: its width, its margins and how far it is over the bottom of the window.
const NOTICE_WIDTH: f32 = 230.0;
const NOTICE_MARGIN: Margin = Margin {
    left: 14,
    right: 10,
    top: 10,
    bottom: 10,
};
const NOTICE_BOTTOM: f32 = 40.0;

/// The band over the item history.
pub struct HistoryBand<'a> {
    /// How many items the history holds.
    pub count: usize,
    pub i18n: &'a Translator,
}

impl HistoryBand<'_> {
    /// Draws the band at the top of `ui`, before the list under it; whether the player clears the
    /// history.
    pub fn show(self, ui: &mut Ui) -> bool {
        Panel::top("history-band")
            .resizable(false)
            .exact_size(HEIGHT)
            .frame(Frame::NONE.fill(color::BAND_A))
            .show(ui, |ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add_space(size::BAND_PADDING);
                    let count = RichText::new(self.i18n.history_count(self.count));
                    ui.add(Label::new(count.font(text::bubble()).color(color::WEAK)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        self.clear_button(ui)
                    })
                    .inner
                })
                .inner
            })
            .inner
    }

    /// **Clear history**, as high as the band: red under the pointer, or with the focus of the
    /// keyboard. Whether it was clicked.
    fn clear_button(&self, ui: &mut Ui) -> bool {
        let label = self.i18n.text(Message::HistoryClear);
        let galley = widgets::text_line(ui, label.as_str(), text::band_action());
        let button = vec2(galley.size().x + 2.0 * size::BAND_PADDING, HEIGHT);
        let (rect, response) = ui.allocate_exact_size(button, Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
        let mut tint = color::WEAK;
        if widgets::is_hovered_or_focused(&response) {
            tint = color::CORRUPTED_STATE;
            let ground = color::CORRUPTED_STATE_BG;
            ui.painter().rect_filled(rect, 0.0, ground);
        }
        let place = rect.center() - galley.size() / 2.0;
        ui.painter().galley(place, galley, tint);
        response.on_hover_cursor(CursorIcon::PointingHand).clicked()
    }
}

/// The bubble over the invitation of the first launch, once the history is cleared: how many items
/// were, and **Undo**.
pub struct ClearedNotice<'a> {
    pub count: usize,
    pub i18n: &'a Translator,
}

impl ClearedNotice<'_> {
    /// Draws the bubble at the bottom of the window; whether the player brings the items back.
    pub fn show(self, ctx: &Context) -> bool {
        Area::new(Id::NULL.with("history-cleared"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -NOTICE_BOTTOM))
            .show(ctx, |ui| {
                theme::bubble_frame()
                    .inner_margin(NOTICE_MARGIN)
                    .show(ui, |ui| {
                        ui.set_width(NOTICE_WIDTH - NOTICE_MARGIN.sum().x);
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| self.content(ui))
                            .inner
                    })
                    .inner
            })
            .inner
    }

    fn content(&self, ui: &mut Ui) -> bool {
        let cleared = RichText::new(self.i18n.history_cleared(self.count));
        ui.add(Label::new(cleared.font(text::bubble()).color(color::TEXT)));
        let undo = self.i18n.text(Message::HistoryUndo);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            widgets::pill(ui, &undo).clicked()
        })
        .inner
    }
}
