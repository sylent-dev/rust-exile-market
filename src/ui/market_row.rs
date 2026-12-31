//! A row of the market: the icon of a currency, its name, its price in the orb it reads best in and
//! its change over the last 7 days.

use egui::{Rect, Ui, Vec2, pos2, vec2};

use super::currency_block::{Priced, change_tint, low_reliability};
use super::list_row::{ListRow, RowState};
use super::theme::{color, size, text};
use super::title_row::{PaintedRight, SPOKEN_SEPARATOR, TitleEnd, TitleWorth, paint_right};
use super::{images, widgets};
use crate::exchange_currencies::ExchangeCurrency;
use crate::format;
use crate::i18n::{Message, Translator};
use crate::price::currency_snapshot::CurrencySnapshot;

/// The height of a row.
pub const HEIGHT: f32 = 32.0;
/// The size of the icon, and the space between it and the name.
const ICON: f32 = 22.0;
const ICON_GAP: f32 = 8.0;
/// The least room of the change at the right of the row, so that the prices line up.
const CHANGE_WIDTH: f32 = 50.0;

/// The row of a currency.
pub struct MarketRow<'a> {
    pub currency: &'static ExchangeCurrency,
    /// Its price now; none when nobody exchanged it lately.
    pub snapshot: Option<CurrencySnapshot>,
    pub i18n: &'a Translator,
}

impl MarketRow<'_> {
    /// Draws the row across `rect`; whether the player clicked it, to unfold the currency or fold it.
    pub fn show(&self, ui: &Ui, rect: Rect, state: RowState) -> bool {
        let mut row = ListRow::sense(ui, rect, state);
        ui.painter().rect_filled(rect, 0.0, row.fill());
        let inside = rect.shrink2(vec2(size::BAND_PADDING, 0.0));
        let PaintedRight { price, mut room } =
            paint_right(ui, inside, &self.worth(), &self.change());
        let icon = Rect::from_min_size(
            pos2(inside.left(), inside.center().y - ICON / 2.0),
            Vec2::splat(ICON),
        );
        images::exchange_icon(self.currency).paint_at(ui, icon);
        room.min.x = icon.right() + ICON_GAP;
        let width = room.width().max(0.0);
        let name = widgets::truncated_line(ui, self.name(), text::body(), width);
        let is_cut = name.elided;
        widgets::paint_in_line(ui, name, room, color::TEXT);
        row.orb_tooltip(ui, self.priced().as_ref(), price);
        row.end(&self.untold(state, is_cut), || self.spoken())
    }

    /// One unit of the currency, when it has a price.
    fn priced(&self) -> Option<Priced<'_>> {
        self.snapshot.as_ref().map(|snapshot| Priced {
            snapshot,
            stack: None,
            i18n: self.i18n,
        })
    }

    /// Its name in the language of the interface.
    fn name(&self) -> &'static str {
        self.currency.name(self.i18n.language())
    }

    /// Its price, or that it has none.
    fn worth(&self) -> TitleWorth {
        match self.priced() {
            Some(priced) => TitleWorth::Price(priced.title_price()),
            None => TitleWorth::Reason(self.i18n.text(Message::RowNoPriceYet)),
        }
    }

    /// The change of its price, empty without a day before today; without a price, no room for it.
    fn change(&self) -> TitleEnd {
        let snapshot = self.snapshot.as_ref();
        let trend = snapshot.and_then(CurrencySnapshot::trend);
        TitleEnd {
            text: trend.map(format::change).unwrap_or_default(),
            tint: change_tint(trend, snapshot.is_some_and(CurrencySnapshot::is_thin)),
            width: snapshot.map_or(0.0, |_| CHANGE_WIDTH),
        }
    }

    /// What the row in this `state` doesn't tell, for its tooltip: its whole name when it `is_cut`,
    /// and why its price is gray, unless what it unfolds says it.
    fn untold(&self, state: RowState, is_cut: bool) -> Vec<String> {
        let name = is_cut.then(|| self.name().to_owned());
        let why = self
            .snapshot
            .as_ref()
            .filter(|_| state != RowState::Open)
            .and_then(|snapshot| low_reliability(snapshot, self.i18n));
        name.into_iter().chain(why).collect()
    }

    /// What a screen reader reads: "Divine Orb, 20 Chaos Orb, +4%".
    fn spoken(&self) -> String {
        let mut parts = vec![
            self.name().to_owned(),
            self.worth().spoken(self.i18n),
            self.change().text,
        ];
        parts.retain(|part| !part.is_empty());
        parts.join(SPOKEN_SEPARATOR)
    }
}

#[cfg(test)]
mod tests;
