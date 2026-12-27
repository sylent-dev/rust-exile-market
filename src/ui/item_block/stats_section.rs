//! The stats of the item under its facts: the pill that unfolds them, with the number of active
//! filters and the buttons of every filter at once on its row, then the stats.

use egui::{Response, Role, Ui, WidgetInfo};

use super::{ItemBlock, ItemBlockAction};
use crate::i18n::Message;
use crate::item::Item;
use crate::ui::item_stats;
use crate::ui::theme::{color, text};
use crate::ui::widgets;

/// The space above the pill of the stats: a block with a background carries no air of its
/// own, unlike a line of text.
const STATS_PILL_GAP: f32 = 20.0;
/// The space above the stats.
const STATS_GAP: f32 = 8.0;
/// The space between the pill of the stats and the number of active filters.
const FILTERS_GAP: f32 = 10.0;
/// The space between the buttons of the filters, at the right end of the row of the pill.
const FILTER_BUTTONS_GAP: f32 = 6.0;

/// A button of every filter at once, a pill at the right end of the row of the pill of the
/// stats, drawn only while it has something to do (the mock-up, section "The buttons of the
/// filters (22ae)").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FilterButton {
    /// Brings every filter back to how the item started.
    Reset,
    /// Unchecks every stat, what the item is left as it was.
    UncheckAll,
}

impl FilterButton {
    /// Both, from left to right: "Uncheck all" at the right edge, "Reset" on its left, or in
    /// its place while it is drawn alone.
    const ALL: [Self; 2] = [Self::Reset, Self::UncheckAll];
}

impl ItemBlock<'_> {
    /// The pill of the stats and the number of active filters, and, once unfolded, the buttons
    /// of every filter at once and the stats; "Show filters" for an item without modifiers,
    /// nothing when it has no filter either.
    pub(super) fn stats_section(&mut self, ui: &mut Ui) -> Option<ItemBlockAction> {
        let stats = self.stats;
        if stats.is_empty() {
            return None;
        }
        ui.add_space(STATS_PILL_GAP);
        let label = match (item_stats::count(self.item()), self.stats_open) {
            (0, false) => self.i18n.text(Message::ShowFilters),
            (0, true) => self.i18n.text(Message::HideFilters),
            (_, true) => self.i18n.text(Message::HideStats),
            (count, false) => self.i18n.show_stats(count),
        };
        let action = ui
            .horizontal(|ui| {
                let clicked = widgets::control_pill(ui, &label).clicked();
                let buttons = self.filter_button_labels();
                let buttons_width = buttons_width(ui, &buttons);
                self.active_filters(ui, buttons_width);
                self.filter_buttons(ui, buttons, buttons_width);
                clicked
            })
            .inner
            .then_some(ItemBlockAction::ToggleStats);
        if self.stats_open {
            ui.add_space(STATS_GAP);
            stats.show(ui, self.filters, self.i18n);
        }
        action
    }

    /// The number of active filters, on the line of the pill of the stats; nothing without any,
    /// nor when the row has no room for it before the buttons of the filters, `buttons_width`
    /// across at its right end: the checkboxes tell it.
    fn active_filters(&self, ui: &mut Ui, buttons_width: f32) {
        let active = self.stats.active_filters(self.filters);
        let label = self.i18n.active_filters(active);
        let galley = widgets::text_line(ui, label.as_str(), text::pill());
        // As far from the buttons as from the pill.
        let before_buttons = if buttons_width > 0.0 {
            FILTERS_GAP
        } else {
            0.0
        };
        let needed = FILTERS_GAP + galley.size().x + before_buttons + buttons_width;
        if active == 0 || needed > ui.available_width() {
            // egui tells the widgets of a row apart by their rank: the buttons keep theirs
            // without the number, or one would take the keyboard focus of the other.
            ui.skip_ahead_auto_ids(1);
            return;
        }
        ui.add_space(FILTERS_GAP);
        widgets::galley_label(ui, galley, color::ACCENT)
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, &label));
    }

    /// The label of each button of every filter at once, in the order of
    /// [`FilterButton::ALL`], when it is drawn: with the stats unfolded and something to do,
    /// so that what shows can be clicked.
    fn filter_button_labels(&self) -> [Option<String>; 2] {
        FilterButton::ALL.map(|button| {
            let message = match button {
                FilterButton::Reset => Message::ResetFilters,
                FilterButton::UncheckAll => Message::UncheckAll,
            };
            (self.stats_open && self.has_to_do(button)).then(|| self.i18n.text(message))
        })
    }

    /// Whether `button` has something to do: "Reset" once the filters aren't as the item
    /// started; "Uncheck all" while a stat is checked, never on an item it could reach nothing
    /// of (a skill gem, a normal item without a line nor a DPS).
    fn has_to_do(&self, button: FilterButton) -> bool {
        match button {
            FilterButton::Reset => self.stats.differs_from_start(self.filters),
            FilterButton::UncheckAll => self.stats.has_checked_stats(self.filters),
        }
    }

    /// The buttons of every filter at once, pills as the one of the stats, `width` across at
    /// the right end of the row: those with a label in `labels`, in the order of
    /// [`FilterButton::ALL`].
    fn filter_buttons(&mut self, ui: &mut Ui, labels: [Option<String>; 2], width: f32) {
        ui.add_space((ui.available_width() - width).max(0.0));
        let mut gap = 0.0;
        for (button, label) in FilterButton::ALL.into_iter().zip(labels) {
            let Some(label) = label else {
                // Each button keeps its rank in the row while the other isn't drawn: "Reset",
                // in the place of "Uncheck all" once it is clicked, must not take the keyboard
                // from it, or Enter pressed again would undo it.
                ui.skip_ahead_auto_ids(1);
                continue;
            };
            ui.add_space(gap);
            gap = FILTER_BUTTONS_GAP;
            let tooltip = match button {
                FilterButton::Reset => Message::ResetFiltersTooltip,
                FilterButton::UncheckAll => uncheck_all_tooltip(self.item()),
            };
            let pill = widgets::control_pill(ui, &label).on_hover_text(self.i18n.text(tooltip));
            if !clicked_once(&pill) {
                continue;
            }
            match button {
                // Before the fields are drawn: the one typed in, left by this click, settles
                // the number the item started with.
                FilterButton::Reset => self.filters.reset(),
                FilterButton::UncheckAll => self.stats.uncheck_stats(self.filters),
            }
        }
    }
}

/// The width of the pills of the `labels`, with the space between them.
fn buttons_width(ui: &Ui, labels: &[Option<String>; 2]) -> f32 {
    let pills = labels.iter().flatten().enumerate();
    pills
        .map(|(index, label)| {
            let gap = if index == 0 { 0.0 } else { FILTER_BUTTONS_GAP };
            gap + widgets::pill_size(ui, label).x
        })
        .sum()
}

/// `response` was clicked, and not by the second click of a double click, nor by a later one
/// in a row: the other button of the filters is under the pointer by then, and would undo
/// the first click. A double click as egui counts it, whatever the first one fell on: less
/// than 0.3 s after the click before and less than 6 px from it (`max_double_click_delay` and
/// `max_click_dist` of its `InputOptions`), not the delay of the system.
fn clicked_once(response: &Response) -> bool {
    response.clicked() && !response.double_clicked() && !response.triple_clicked()
}

/// The tooltip of "Uncheck all" on `item`: what it unchecks, and what stays.
fn uncheck_all_tooltip(item: &Item) -> Message {
    if item.is_waystone() {
        Message::UncheckAllWaystoneTooltip
    } else {
        Message::UncheckAllTooltip
    }
}

#[cfg(test)]
mod tests;
