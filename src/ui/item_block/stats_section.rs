//! The stats of the item under its facts: the pill that unfolds them, with the number of active
//! filters and the buttons of every filter at once on its row, then the stats.

use egui::{Response, Role, Ui, WidgetInfo};

use super::{ItemBlock, ItemBlockAction};
use crate::i18n::Message;
use crate::item::Item;
use crate::ui::TitlePlace;
use crate::ui::item_stats;
use crate::ui::theme::{color, text};
use crate::ui::widgets;

/// The space above the pill of the stats: a block with a background carries no air of its
/// own, unlike a line of text.
const STATS_PILL_GAP: f32 = 20.0;
/// The same under the row that writes the name of the item, whose facts start the block.
const ROW_STATS_PILL_GAP: f32 = 12.0;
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

    /// The words of the button.
    fn label(self) -> Message {
        match self {
            Self::Reset => Message::ResetFilters,
            Self::UncheckAll => Message::UncheckAll,
        }
    }
}

impl ItemBlock<'_> {
    /// The row of the pill of the stats ([`Self::pills_row`]), and, once unfolded, the stats; under
    /// the row that writes the name of the item, the Check on trade pill alone for an item without
    /// a stat nor a filter, nothing in its own block.
    pub(super) fn stats_section(&mut self, ui: &mut Ui) -> Option<ItemBlockAction> {
        let (gap, trade_label) = match self.title_place {
            TitlePlace::Block => (STATS_PILL_GAP, None),
            TitlePlace::Row => {
                let label = || self.i18n.text(Message::CheckOnTrade);
                (ROW_STATS_PILL_GAP, self.tradable.then(label))
            }
        };
        if self.stats.is_empty() && trade_label.is_none() {
            return None;
        }
        ui.add_space(gap);
        let action = self.pills_row(ui, trade_label.as_deref());
        if self.stats_open && !self.stats.is_empty() {
            ui.add_space(STATS_GAP);
            self.stats.show(ui, self.filters, self.i18n);
        }
        action
    }

    /// The label of the pill of the stats; "Show filters" for an item without modifiers, nothing
    /// when it has no filter either.
    fn stats_pill_label(&self) -> Option<String> {
        if self.stats.is_empty() {
            return None;
        }
        Some(match (item_stats::count(self.item()), self.stats_open) {
            (0, false) => self.i18n.text(Message::ShowFilters),
            (0, true) => self.i18n.text(Message::HideFilters),
            (_, true) => self.i18n.text(Message::HideStats),
            (count, false) => self.i18n.show_stats(count),
        })
    }

    /// The pill of the stats and the number of active filters, and at the right end of the row, once
    /// they are unfolded, the buttons of every filter at once, then the Check on trade pill of
    /// `trade_label`; what the player clicked of the two pills.
    fn pills_row(&mut self, ui: &mut Ui, trade_label: Option<&str>) -> Option<ItemBlockAction> {
        let stats_label = self.stats_pill_label();
        let buttons = self.filter_button_labels();
        let are_buttons_apart =
            self.stats_open && trade_label.is_some_and(|trade| !self.holds_every_pill(ui, trade));
        let mut end_labels: Vec<&str> = Vec::new();
        if !are_buttons_apart {
            end_labels.extend(buttons.iter().flatten().map(String::as_str));
        }
        end_labels.extend(trade_label);
        let end_width = pills_width(ui, &end_labels);

        let action = ui
            .horizontal(|ui| {
                let toggles =
                    stats_label.is_some_and(|label| widgets::control_pill(ui, &label).clicked());
                self.active_filters(ui, end_width);
                ui.add_space((ui.available_width() - end_width).max(0.0));
                if !are_buttons_apart {
                    self.filter_buttons(ui, &buttons);
                }
                let trades = trade_label.is_some_and(|label| {
                    let width = widgets::pill_size(ui, label).x;
                    ui.add_space((ui.available_width() - width).max(0.0));
                    widgets::control_pill(ui, label).clicked()
                });
                if trades {
                    Some(ItemBlockAction::CheckOnTrade)
                } else {
                    toggles.then_some(ItemBlockAction::ToggleStats)
                }
            })
            .inner;
        if are_buttons_apart {
            ui.add_space(FILTER_BUTTONS_GAP);
            ui.horizontal(|ui| {
                ui.set_min_height(widgets::pill_size(ui, "").y);
                let labels: Vec<&str> = buttons.iter().flatten().map(String::as_str).collect();
                let width = pills_width(ui, &labels);
                ui.add_space((ui.available_width() - width).max(0.0));
                self.filter_buttons(ui, &buttons);
            });
        }
        action
    }

    /// Whether one row holds the pill of the stats, both buttons of the filters and the Check on
    /// trade pill of `trade_label`. Both buttons count, drawn or not: once they have a row of their
    /// own, no click may take it away and move the stats under the pointer.
    fn holds_every_pill(&self, ui: &Ui, trade_label: &str) -> bool {
        let stats_label = self.stats_pill_label().unwrap_or_default();
        let buttons = FilterButton::ALL.map(|button| self.i18n.text(button.label()));
        let [reset, uncheck_all] = &buttons;
        let end_width = pills_width(ui, &[reset, uncheck_all, trade_label]);
        let stats_width = widgets::pill_size(ui, &stats_label).x;
        stats_width + FILTERS_GAP + end_width <= ui.available_width()
    }

    /// The number of active filters, on the line of the pill of the stats; nothing without any,
    /// nor when the row has no room for it before the pills at its right end, `end_width` across:
    /// the checkboxes tell it.
    fn active_filters(&self, ui: &mut Ui, end_width: f32) {
        let active = self.stats.active_filters(self.filters);
        let label = self.i18n.active_filters(active);
        let galley = widgets::text_line(ui, label.as_str(), text::pill());
        // As far from the pills at the end as from that of the stats.
        let before_end = if end_width > 0.0 { FILTERS_GAP } else { 0.0 };
        let needed = FILTERS_GAP + galley.size().x + before_end + end_width;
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
            (self.stats_open && self.has_to_do(button)).then(|| self.i18n.text(button.label()))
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

    /// The buttons of every filter at once, pills as the one of the stats: those with a label in
    /// `labels`, in the order of [`FilterButton::ALL`].
    fn filter_buttons(&mut self, ui: &mut Ui, labels: &[Option<String>; 2]) {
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
            let pill = widgets::control_pill(ui, label).on_hover_text(self.i18n.text(tooltip));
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
fn pills_width(ui: &Ui, labels: &[&str]) -> f32 {
    let pills = labels.iter().enumerate();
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
