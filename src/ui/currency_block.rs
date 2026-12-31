//! The block of a currency, in place of the item and price blocks: its title, lit as an open row
//! of a list (its name, its price in the orb it reads best in, its change over 7 days); under it,
//! what a row of the market unfolds too ([`UnfoldedCurrency`]): the bars of its 7 days and, at their
//! right, its price in the other orbs and the units exchanged; or, without a price, why.
//!
//! What the block writes is decided apart from the drawing ([`TitleRow`], [`Side`]), and tested; the
//! `bars` draw the days.

mod bars;

use std::time::Duration;

use egui::{Color32, Frame, Rect, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::orbs::{AmountOfOrbs, orb_name, orb_tooltip};
use super::price_block::{ShownLeague, no_price_line};
use super::theme::{color, size, text};
use super::title_row::{self, SPOKEN_SEPARATOR, TitleEnd, TitlePrice, TitleRow, TitleWorth};
use super::{TitlePlace, game_colors, widgets};
use crate::exchange_currencies;
use crate::format;
use crate::i18n::{Message, Translator};
use crate::item::Item;
use crate::price::currency_snapshot::{CurrencySnapshot, PastDay};
use crate::price::fixed::NoFixedPrice;
use crate::price::in_orbs::UnitPrice;
use crate::price::{Direction, Orb, Trend};
use bars::Bars;

/// The least room of the change at the right of the title.
const CHANGE_WIDTH: f32 = 44.0;
/// The size of the orbs at the right of the bars.
const SIDE_ORB: f32 = 18.0;

/// The space above the bars, the one under them, the line of the dates and the space under it.
const BARS_TOP: f32 = 14.0;
const DATES_GAP: f32 = 8.0;
const DATES_LINE: f32 = 16.0;
const DATES_BOTTOM: f32 = 10.0;
const DAYS_HEIGHT: f32 = BARS_TOP + bars::HEIGHT + DATES_GAP + DATES_LINE + DATES_BOTTOM;

/// The width of what is at the right of the bars, the space on its left and the one above it: its
/// first label starts at the top of the highest bar, its last value stands on the line of the
/// dates.
const SIDE_WIDTH: f32 = 96.0;
const SIDE_LEFT: f32 = 10.0;
const SIDE_TOP: f32 = 11.0;
/// There, the line of a label, the space under it, the line of a value and the space between two.
const LABEL_LINE: f32 = 12.0;
const LABEL_GAP: f32 = 4.0;
const VALUE_LINE: f32 = 19.0;
const VALUE_GAP: f32 = 2.0;

/// The space above and under the line that says why there is no price.
const NO_PRICE_PADDING_Y: f32 = 12.0;

/// The block of a currency copied.
pub struct CurrencyBlock<'a> {
    pub item: &'a Item,
    /// Its id on the currency exchange, which tells its category.
    pub id: &'a str,
    /// Its price, or why it has none.
    pub price: Result<CurrencySnapshot, NoFixedPrice>,
    pub league: ShownLeague<'a>,
    /// How long ago the block showed: its bars rise then.
    pub since_shown: Duration,
    pub title_place: TitlePlace,
    pub i18n: &'a Translator,
}

impl CurrencyBlock<'_> {
    /// Draws the block, the whole width of `ui`.
    pub fn show(&self, ui: &mut Ui) {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let price = self.price.as_ref().map_err(|&no_price| no_price);
            match self.title_place {
                TitlePlace::Block => {
                    let priced = price.map(|snapshot| Priced::of(self.item, snapshot, self.i18n));
                    self.show_title(ui, priced.as_ref().ok());
                }
                TitlePlace::Row => {}
            }
            let unfolded = UnfoldedCurrency {
                price,
                stack: stack_size(self.item),
                league: self.league,
                since_shown: self.since_shown,
                i18n: self.i18n,
            };
            unfolded.show(ui);
        });
    }

    /// The title of the currency, with its price and its change when it is `priced`.
    fn title(&self, priced: Option<&Priced>) -> TitleRow {
        let change = priced.and_then(|priced| priced.snapshot.trend());
        let is_thin = priced.is_some_and(|priced| priced.snapshot.is_thin());
        TitleRow {
            name: self.item.title().to_owned(),
            name_tint: game_colors::rarity(self.item.rarity()),
            detail: detail(self.item, Some(self.id), priced, self.i18n),
            worth: priced.map_or(TitleWorth::InItsBlock, |priced| {
                TitleWorth::Price(priced.title_price())
            }),
            end: TitleEnd {
                text: change.map(format::change).unwrap_or_default(),
                tint: change_tint(change, is_thin),
                width: priced.map_or(0.0, |_| CHANGE_WIDTH),
            },
        }
    }

    /// Draws the title, lit as an open row of a list, with the tooltip of the orb of its price and
    /// the whole text of each line cut under the pointer.
    fn show_title(&self, ui: &mut Ui, priced: Option<&Priced>) {
        let title = self.title(priced);
        let (rect, response) = ui.allocate_exact_size(
            vec2(ui.available_width(), title_row::HEIGHT),
            Sense::hover(),
        );
        let painted = title.paint(ui, rect, color::CONTROL_LINE);
        for (line, written) in painted.cut_lines {
            ui.interact(line, response.id.with(&written), Sense::hover())
                .on_hover_text(written);
        }
        if let (Some((room, orb)), Some(priced)) = (painted.price, priced) {
            priced.orb_tooltip(ui, room, orb);
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, title.spoken(self.i18n)));
    }
}

/// What a currency unfolds, under its title or its row: the bars of its days, with what is at their
/// right, or why it has no price.
pub struct UnfoldedCurrency<'a> {
    /// Its price, or why it has none.
    pub price: Result<&'a CurrencySnapshot, NoFixedPrice>,
    /// The size of a copied stack of more than one unit.
    pub stack: Option<u32>,
    pub league: ShownLeague<'a>,
    /// How long ago it unfolded: its bars rise then.
    pub since_shown: Duration,
    pub i18n: &'a Translator,
}

impl UnfoldedCurrency<'_> {
    /// Draws it, the whole width of `ui`.
    pub fn show(&self, ui: &mut Ui) {
        match self.price {
            Ok(snapshot) => {
                let priced = Priced {
                    snapshot,
                    stack: self.stack,
                    i18n: self.i18n,
                };
                priced.show_days(ui, self.since_shown);
            }
            Err(no_price) => self.show_no_price(ui, no_price),
        }
    }

    /// Draws why the currency has no price, for the reason `no_price`.
    fn show_no_price(&self, ui: &mut Ui, no_price: NoFixedPrice) {
        let Some(line) = no_price_line(self.i18n, no_price, self.league) else {
            return;
        };
        Frame::NONE
            .fill(color::BAND_A)
            .inner_margin(vec2(size::BAND_PADDING, NO_PRICE_PADDING_Y))
            .show(ui, |ui| {
                widgets::wrapped_text(ui, &line, text::message(), color::TEXT);
            });
    }
}

/// The size of a copied stack of `item`, of more than one unit.
fn stack_size(item: &Item) -> Option<u32> {
    let stack = item.stack()?;
    (stack.size > 1).then_some(stack.size)
}

/// Under the name of the currency `item`: the size of a stack, with the price of one when it is
/// `priced`; for one unit, its category in the currency exchange, by its `id` there, or its class
/// when the application doesn't know the currency yet.
pub(super) fn detail(
    item: &Item,
    id: Option<&str>,
    priced: Option<&Priced>,
    i18n: &Translator,
) -> String {
    if let Some(size) = stack_size(item) {
        let stack = i18n.stack_of(size);
        return match priced {
            Some(priced) => [stack, priced.price_of_one()].join(text::SEPARATOR),
            None => stack,
        };
    }
    id.and_then(exchange_currencies::currency)
        .and_then(|currency| currency.category)
        .map_or_else(
            || item.class().to_owned(),
            |category| i18n.category(category),
        )
}

/// Why the price of `snapshot` can't be sure, when it stands on too few units exchanged.
pub(super) fn low_reliability(snapshot: &CurrencySnapshot, i18n: &Translator) -> Option<String> {
    let units = snapshot.hourly_units();
    snapshot
        .is_thin()
        .then(|| i18n.low_reliability_exchanged(units))
}

/// What is written at the right of the bars.
#[derive(Debug, Clone, PartialEq)]
struct Side {
    /// The worth of the currency, of the whole of a stack, in the orbs but that of the title.
    also_worth: Vec<(Orb, String)>,
    /// The units exchanged: in the last hour, or on the day under the pointer.
    units: String,
    /// Those of the last hour are too few to be sure of the price: in the yellow of the warnings,
    /// and read aloud in this sentence.
    low_reliability: Option<String>,
}

impl Side {
    /// What is written beside the bars of `priced`, with the `hovered` day: its units take the
    /// place of those of the last hour when the price database gives them.
    fn of(priced: &Priced, hovered: Option<PastDay>) -> Self {
        let snapshot = priced.snapshot;
        let units = snapshot.units(priced.stack.unwrap_or(1));
        let (exchanged, low_reliability) = match hovered.filter(|day| day.units > 0) {
            Some(day) => (format::units(day.units), None),
            None => (
                format::hourly_units(snapshot.hourly_units()),
                low_reliability(snapshot, priced.i18n),
            ),
        };
        Self {
            also_worth: units
                .also_worth(snapshot.rates())
                .into_iter()
                .map(|(orb, amount)| (orb, format::amount(amount, orb)))
                .collect(),
            units: exchanged,
            low_reliability,
        }
    }

    /// What a screen reader reads: "Also worth, 0.09 Divine Orb, 37 Exalted Orb, Exchanged,
    /// 125K/h"; units too few, in the sentence that says so.
    fn spoken(&self, i18n: &Translator) -> String {
        let mut parts = Vec::new();
        if !self.also_worth.is_empty() {
            parts.push(i18n.text(Message::AlsoWorth));
        }
        for (orb, amount) in &self.also_worth {
            parts.push(format!("{amount} {}", orb_name(*orb, i18n.language())));
        }
        match &self.low_reliability {
            Some(sentence) => parts.push(sentence.clone()),
            None => parts.extend([i18n.text(Message::UnitsExchanged), self.units.clone()]),
        }
        parts.join(SPOKEN_SEPARATOR)
    }
}

/// The color of a change, in the title and on the bar of today: gray for a stable price, one of
/// low reliability (`is_thin`), and one without a day before.
pub(super) fn change_tint(change: Option<Trend>, is_thin: bool) -> Color32 {
    match change.map(Trend::direction) {
        Some(Direction::Rise) if !is_thin => color::RISE,
        Some(Direction::Fall) if !is_thin => color::FALL,
        Some(Direction::Rise | Direction::Fall | Direction::Stable) | None => color::WEAK,
    }
}

/// A currency with a price.
pub(super) struct Priced<'a> {
    pub(super) snapshot: &'a CurrencySnapshot,
    /// The size of a copied stack of more than one unit.
    pub(super) stack: Option<u32>,
    pub(super) i18n: &'a Translator,
}

impl<'a> Priced<'a> {
    /// The currency `item`, at the price of its `snapshot`.
    pub(super) fn of(item: &Item, snapshot: &'a CurrencySnapshot, i18n: &'a Translator) -> Self {
        Self {
            snapshot,
            stack: stack_size(item),
            i18n,
        }
    }

    /// The price its title writes, of the whole of a stack.
    pub(super) fn title_price(&self) -> TitlePrice {
        TitlePrice::of_currency(self.snapshot, self.stack)
    }

    /// The price of one unit in words, `on` another day or now: `5.24 ex`, `347 = 1 div`.
    fn written_unit_price(&self, on: Option<PastDay>) -> String {
        let now = self.snapshot.unit_price();
        let price = on.map_or(now, |day| now.on_a_day_at(day.orbs));
        let orb = self.snapshot.orb();
        format!("{} {}", format::unit_price(price, orb), format::orb(orb))
    }

    /// The price of one unit of a stack: "5.24 ex each"; turned around, "347 = 1 div" already
    /// says of how many.
    fn price_of_one(&self) -> String {
        let price = self.written_unit_price(None);
        match self.snapshot.unit_price() {
            UnitPrice::Orbs(_) => self.i18n.price_each(&price),
            UnitPrice::UnitsForOne(_) => price,
        }
    }

    /// The tooltip of `orb`, over an amount of it drawn in `room`.
    pub(super) fn orb_tooltip(&self, ui: &Ui, room: Rect, orb: Orb) {
        // The title and the column beside the bars never write the same orb.
        let id = ui.scope_id().with(("amount of", orb.id()));
        let response = ui.interact(room, id, Sense::hover());
        orb_tooltip(response, orb, self.snapshot.rates(), self.i18n);
    }

    /// Draws the bars of the days, their dates under them, and what is written at their right; the
    /// bars rise `since_shown`.
    fn show_days(&self, ui: &mut Ui, since_shown: Duration) {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), DAYS_HEIGHT), Sense::hover());
        ui.painter().rect_filled(rect, 0.0, color::BAND_A);
        let side_left = rect.right() - SIDE_WIDTH;
        let graph = Rect::from_min_size(
            rect.min + vec2(size::BAND_PADDING, BARS_TOP),
            vec2(
                rect.width() - SIDE_WIDTH - 2.0 * size::BAND_PADDING,
                bars::HEIGHT,
            ),
        );
        let bars = Bars {
            snapshot: self.snapshot,
            today_tint: change_tint(self.snapshot.trend(), self.snapshot.is_thin()),
            since_shown,
        };
        let hovered = bars.show(ui, graph);
        self.show_dates(ui, graph, hovered);

        let side = Side::of(self, hovered);
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, side.spoken(self.i18n)));
        let room = Rect::from_min_max(
            pos2(side_left + SIDE_LEFT, rect.top() + SIDE_TOP),
            pos2(rect.right(), rect.bottom() - DATES_BOTTOM),
        );
        self.show_side(ui, room, side);
    }

    /// Draws the line under the `graph`: the price of the `hovered` day at the left, or else of the
    /// first one known, and the last day at the right.
    fn show_dates(&self, ui: &Ui, graph: Rect, hovered: Option<PastDay>) {
        let mut line = Rect::from_min_size(
            graph.left_bottom() + vec2(0.0, DATES_GAP),
            vec2(graph.width(), DATES_LINE),
        );
        let first = || self.snapshot.past_days().iter().flatten().next().copied();
        if let Some(day) = hovered.or_else(first) {
            let price = self.written_unit_price(Some(day));
            let written = self.i18n.price_on_date(day.day, &price);
            let written = widgets::text_line(ui, written, text::small());
            widgets::paint_in_line(ui, written, line, color::FAINT);
        }
        let today = self.i18n.date(self.snapshot.today());
        let today = widgets::text_line(ui, today, text::small());
        line.min.x = line.right() - today.size().x;
        widgets::paint_in_line(ui, today, line, color::FAINT);
    }

    /// Draws the `side` of the bars in its `room`: what the currency is also worth at its top, the
    /// units exchanged at its bottom.
    fn show_side(&self, ui: &Ui, room: Rect, side: Side) {
        let label = |message, top| {
            let title = self.i18n.text(message).to_uppercase();
            let spacing = text::SIDE_LABEL_LETTER_SPACING;
            let galley = widgets::spaced_line(ui, title, text::side_label(), spacing);
            let line = Rect::from_min_size(pos2(room.left(), top), vec2(room.width(), LABEL_LINE));
            widgets::paint_in_line(ui, galley, line, color::WEAK);
        };
        if !side.also_worth.is_empty() {
            label(Message::AlsoWorth, room.top());
        }
        let mut at = room.min + vec2(0.0, LABEL_LINE + LABEL_GAP);
        for (orb, amount) in side.also_worth {
            let amount = AmountOfOrbs {
                amount: widgets::text_line(ui, amount, text::side_value()),
                tint: color::TEXT,
                orb,
                orb_size: SIDE_ORB,
            };
            let line = Rect::from_min_size(at, vec2(amount.width(), VALUE_LINE));
            amount.paint(ui, line);
            self.orb_tooltip(ui, line, orb);
            at.y += VALUE_LINE + VALUE_GAP;
        }
        let mut line = room;
        line.min.y = room.bottom() - VALUE_LINE;
        label(Message::UnitsExchanged, line.top() - LABEL_GAP - LABEL_LINE);
        let units = widgets::text_line(ui, side.units, text::side_value());
        let tint = match side.low_reliability {
            Some(_) => color::WARNING,
            None => color::TEXT,
        };
        widgets::paint_in_line(ui, units, line, tint);
    }
}

#[cfg(test)]
mod tests;
