//! A row of the item history: the name of an item over its base, what it was worth when it was
//! copied, or why it has no price, and the age of its copy. The blocks of the item open unfold
//! under it.

use std::time::Duration;

use egui::{CursorIcon, Rect, Role, Sense, Ui, WidgetInfo};

use super::currency_block::{self, Priced};
use super::game_colors;
use super::theme::{color, text};
use super::title_row::{TitleEnd, TitlePrice, TitleRow, TitleWorth};
use super::{until_next_minute, widgets};
use crate::i18n::{Message, Translator};
use crate::item::{Item, ItemState};
use crate::price::item_price::ItemPrice;

/// The room of the age at the right of a row: the widest one, `59m`.
const AGE_WIDTH: f32 = 34.0;

/// What a row tells of the price of its item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RowPrice<'a> {
    Known(&'a ItemPrice),
    /// An unidentified unique, which so many uniques may be.
    OneOf(usize),
    /// An item its offers would price, not searched, or whose search gave no answer.
    NotSearched,
    Searching,
    /// Searched, without an offer to count.
    NoEstimate,
    /// Another item, whose price isn't known.
    NoPriceYet,
}

/// How a row is drawn: folded, its ground one of two, one row in two, or over the blocks of its
/// item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowState {
    Folded { is_even: bool },
    Open,
}

/// The row of an item copied.
pub struct HistoryRow<'a> {
    pub item: &'a Item,
    /// The id of a currency on the currency exchange, which tells its category; none for another
    /// item.
    pub exchange_id: Option<&'a str>,
    pub price: RowPrice<'a>,
    /// How long ago it was copied.
    pub age: Duration,
    pub i18n: &'a Translator,
}

impl HistoryRow<'_> {
    /// Draws the row across `rect`; whether the player clicked it, to open its item or fold it.
    pub fn show(&self, ui: &Ui, rect: Rect, state: RowState) -> bool {
        let title = self.title(state);
        let response = ui
            .interact(rect, ui.scope_id().with("row"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let fill = match state {
            _ if widgets::is_hovered_or_focused(&response) => color::CONTROL_LINE,
            RowState::Folded { is_even: true } => color::ROW_ALT,
            RowState::Folded { is_even: false } => color::BAND_B,
            RowState::Open => color::CONTROL_LINE,
        };
        let painted = title.paint(ui, rect, fill);
        ui.ctx().request_repaint_after(until_next_minute(self.age));
        let is_open = state == RowState::Open;
        let mut is_over_orb = false;
        if let (true, Some((room, orb)), Some(priced)) =
            (is_open, painted.price, self.priced_currency())
        {
            priced.orb_tooltip(ui, room, orb);
            is_over_orb = ui.rect_contains_pointer(room);
        }
        let untold = self.untold(state, painted.cut_lines);
        let response = if untold.is_empty() || is_over_orb {
            response
        } else {
            response.on_hover_text(untold.join("\n"))
        };
        response.widget_info(|| {
            WidgetInfo::selected(
                Role::DisclosureTriangle,
                true,
                is_open,
                title.spoken(self.i18n),
            )
        });
        response.clicked()
    }

    /// What the row in this `state` doesn't tell, for its tooltip: the whole text of its lines cut,
    /// and why its price is gray, unless its blocks say it.
    fn untold(&self, state: RowState, cut_lines: Vec<(Rect, String)>) -> Vec<String> {
        let cut = cut_lines.into_iter().map(|(_, written)| written);
        let why = self.low_reliability().filter(|_| state != RowState::Open);
        cut.chain(why).collect()
    }

    /// What a price of low reliability stands on.
    fn low_reliability(&self) -> Option<String> {
        let RowPrice::Known(price) = self.price else {
            return None;
        };
        let i18n = self.i18n;
        match price {
            ItemPrice::Currency { snapshot, .. } => snapshot
                .is_thin()
                .then(|| i18n.low_reliability_exchanged(snapshot.hourly_units())),
            ItemPrice::Unique(unique) => unique
                .is_thin()
                .then(|| i18n.low_reliability_offers(unique.offers)),
            ItemPrice::Estimated(estimate) => estimate
                .is_thin()
                .then(|| i18n.low_reliability_similar(estimate.counted)),
        }
    }

    /// What the row writes in this `state`.
    fn title(&self, state: RowState) -> TitleRow {
        TitleRow {
            name: self.item.title().to_owned(),
            name_tint: game_colors::rarity(self.item.rarity()),
            detail: self.detail(),
            worth: self.worth(state),
            end: TitleEnd {
                text: self.i18n.short_age(self.age),
                tint: color::FAINT,
                width: AGE_WIDTH,
            },
        }
    }

    /// Under the name: what a currency writes ([`currency_block::detail`]); "Unidentified" for an
    /// item that is; the base of an item with a name of its own, as the game writes it; or the
    /// class of an item named by its base, with the level of a skill gem, which its blocks leave to
    /// the row.
    fn detail(&self) -> String {
        let item = self.item;
        if let Some(id) = self.exchange_id {
            let priced = self.priced_currency();
            return currency_block::detail(item, Some(id), priced.as_ref(), self.i18n);
        }
        if item.has_state(ItemState::Unidentified) {
            return self.i18n.text(Message::TagUnidentified);
        }
        if item.name().is_some() {
            return item.written_base_type().to_owned();
        }
        match item.skill_gem_level() {
            Some(level) => {
                [item.class().to_owned(), self.i18n.gem_level(level)].join(text::SEPARATOR)
            }
            None => item.class().to_owned(),
        }
    }

    /// The item as a currency with a price, when it is one.
    fn priced_currency(&self) -> Option<Priced<'_>> {
        let RowPrice::Known(ItemPrice::Currency { snapshot, .. }) = self.price else {
            return None;
        };
        Some(Priced::of(self.item, snapshot, self.i18n))
    }

    /// What the row writes of the price in this `state`: a price is never written twice, so that
    /// an open row leaves it to the blocks under it, but for that of a currency, whose block has no
    /// title there.
    fn worth(&self, state: RowState) -> TitleWorth {
        let reason = |message| TitleWorth::Reason(self.i18n.text(message));
        match self.price {
            RowPrice::Known(ItemPrice::Currency { snapshot, .. }) => {
                TitleWorth::Price(Priced::of(self.item, snapshot, self.i18n).title_price())
            }
            _ if state == RowState::Open => TitleWorth::InItsBlock,
            RowPrice::Known(ItemPrice::Unique(unique)) => TitleWorth::Price(TitlePrice::of_item(
                unique.exalted,
                unique.rates,
                unique.is_thin(),
            )),
            RowPrice::Known(ItemPrice::Estimated(estimate)) => TitleWorth::Price(
                TitlePrice::of_item(estimate.exalted, estimate.rates, estimate.is_thin()),
            ),
            RowPrice::OneOf(count) => TitleWorth::Reason(self.i18n.possible_count(count)),
            RowPrice::NotSearched => reason(Message::RowNotSearched),
            RowPrice::Searching => reason(Message::RowSearching),
            RowPrice::NoEstimate => reason(Message::RowNoEstimate),
            RowPrice::NoPriceYet => reason(Message::RowNoPriceYet),
        }
    }
}

#[cfg(test)]
mod tests;
