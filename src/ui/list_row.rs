//! A row of a list that a click unfolds in place, an item of the item history or a currency of the
//! market: its ground, its tooltip, and what a screen reader is told of it.

use egui::{Color32, CursorIcon, Rect, Response, Role, Sense, Ui, WidgetInfo};

use super::theme::color;
use super::widgets;

/// How a row is drawn: folded, its ground one of two, one row in two, or over what it unfolds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowState {
    Folded { is_even: bool },
    Open,
}

/// A row that senses the pointer and the keyboard, to paint then to end ([`Self::end`]).
pub(super) struct ListRow {
    response: Response,
    state: RowState,
}

impl ListRow {
    /// The row across `rect`, in this `state`.
    pub(super) fn sense(ui: &Ui, rect: Rect, state: RowState) -> Self {
        let response = ui
            .interact(rect, ui.scope_id().with("row"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        Self { response, state }
    }

    /// Whether it is lit: under the pointer, with the focus of the keyboard, and while it is open.
    pub(super) fn is_lit(&self) -> bool {
        self.state == RowState::Open || widgets::is_hovered_or_focused(&self.response)
    }

    /// Its ground.
    pub(super) fn fill(&self) -> Color32 {
        if self.is_lit() {
            color::CONTROL_LINE
        } else if self.state == (RowState::Folded { is_even: true }) {
            color::ROW_ALT
        } else {
            color::BAND_B
        }
    }

    /// Gives the row its tooltip, the lines `untold`, none without any, and tells the screen readers
    /// what it reads, `spoken`; whether the player clicked it, to open it or fold it.
    pub(super) fn end(self, untold: &[String], spoken: impl Fn() -> String) -> bool {
        let response = if untold.is_empty() {
            self.response
        } else {
            self.response.on_hover_text(untold.join("\n"))
        };
        let is_open = self.state == RowState::Open;
        response.widget_info(|| {
            WidgetInfo::selected(Role::DisclosureTriangle, true, is_open, spoken())
        });
        response.clicked()
    }
}
