//! The market as the main window draws it, in its own tab: the prices of the currencies, a row each.

use egui::{Ui, Vec2};

use super::Desk;
use crate::exchange_currencies;
use crate::i18n::Translator;
use crate::price::Orb;
use crate::ui::{self, MARKET_ROW_HEIGHT, MarketRow, RowState};

#[cfg_attr(not(test), expect(dead_code, reason = "drawn with the categories"))]
mod rows;

/// The currencies of **Popular**, in its order: those every price is in.
const POPULAR: [Orb; 3] = Orb::ALL;

impl Desk {
    /// Draws the currencies of Popular.
    pub(in crate::app) fn show_market(&mut self, ui: &mut Ui, i18n: &Translator) {
        ui::content(ui, None, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let popular = POPULAR.map(Orb::id).into_iter();
            for (place, currency) in popular
                .filter_map(exchange_currencies::currency)
                .enumerate()
            {
                let rect = ui::allocate_row(ui, MARKET_ROW_HEIGHT);
                let row = MarketRow {
                    currency,
                    snapshot: self.session.currency_snapshot(&currency.id),
                    i18n,
                };
                let state = RowState::Folded {
                    is_even: place % 2 == 0,
                };
                ui.push_id(&currency.id, |ui| row.show(ui, rect, state));
            }
        });
    }
}

#[cfg(test)]
mod tests;
