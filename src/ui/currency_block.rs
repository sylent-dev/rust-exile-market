//! The block of a currency, in place of the item and price blocks: its title, lit as an open row
//! of a list (its name, its price in the orb it reads best in, its change over 7 days); under it,
//! the bars of its 7 days and, at their right, its price in the other orbs and the units
//! exchanged; or, without a price, why.
//!
//! What the block writes is decided apart from the drawing ([`Title`], [`Side`]), and tested; the
//! `bars` draw the days.

mod bars;

use std::sync::Arc;
use std::time::Duration;

use egui::text::LayoutJob;
use egui::{Color32, FontId, Frame, Galley, Rect, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::orbs::{orb, orb_name, orb_tooltip};
use super::price_block::{ShownLeague, no_price_line};
use super::theme::{color, size, text};
use super::{game_colors, widgets};
use crate::exchange_currencies;
use crate::format;
use crate::i18n::{Message, Translator};
use crate::item::Item;
use crate::price::currency_snapshot::{CurrencySnapshot, PastDay};
use crate::price::fixed::NoFixedPrice;
use crate::price::in_orbs::UnitPrice;
use crate::price::{Direction, Orb, Trend};
use bars::Bars;

/// The height of the title, and of each of its two lines.
const TITLE_HEIGHT: f32 = 46.0;
const NAME_LINE: f32 = 17.5;
const DETAIL_LINE: f32 = 15.5;
/// The space between the name, the price and the change, and the least room of the change.
const COLUMN_GAP: f32 = 8.0;
const CHANGE_WIDTH: f32 = 44.0;
/// The space between an amount and its orb, and the size of the orb, in the title and at the right
/// of the bars.
const ORB_GAP: f32 = 5.0;
const TITLE_ORB: f32 = 17.0;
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
    /// How long ago it was copied: its bars rise then.
    pub since_copy: Duration,
    pub i18n: &'a Translator,
}

impl CurrencyBlock<'_> {
    /// Draws the block, the whole width of `ui`.
    pub fn show(&self, ui: &mut Ui) {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let priced = self.price.as_ref().map(|snapshot| Priced {
                snapshot,
                stack: self.stack(),
                i18n: self.i18n,
            });
            self.show_title(ui, priced.as_ref().ok());
            match priced {
                Ok(priced) => priced.show_days(ui, self.since_copy),
                Err(&no_price) => self.show_no_price(ui, no_price),
            }
        });
    }

    /// The size of a copied stack of more than one unit.
    fn stack(&self) -> Option<u32> {
        let stack = self.item.stack()?;
        (stack.size > 1).then_some(stack.size)
    }

    /// Under its name: the size of a stack, with the price of one when it is `priced`; for one
    /// unit, its category in the currency exchange, or its class when the application doesn't know
    /// the currency yet.
    fn detail(&self, priced: Option<&Priced>) -> String {
        if let Some(size) = self.stack() {
            let stack = self.i18n.stack_of(size);
            return match priced {
                Some(priced) => [stack, priced.price_of_one()].join(text::SEPARATOR),
                None => stack,
            };
        }
        exchange_currencies::currency(self.id)
            .and_then(|currency| currency.category)
            .map_or_else(
                || self.item.class().to_owned(),
                |category| self.i18n.category(category),
            )
    }

    /// Draws the title: the change at the right, the price before it when it is `priced`, and in
    /// the room left the name over its detail.
    fn show_title(&self, ui: &mut Ui, priced: Option<&Priced>) {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), TITLE_HEIGHT), Sense::hover());
        ui.painter().rect_filled(rect, 0.0, color::CONTROL_LINE);
        let inside = rect.shrink2(vec2(size::BAND_PADDING, 0.0));
        let name = self.item.title();
        let detail = self.detail(priced);
        let mut spoken = vec![name.to_owned(), detail.clone()];
        let mut room = inside;
        if let Some(priced) = priced {
            let title = Title::of(priced);
            room.max.x = priced.show_title(ui, inside, &title) - COLUMN_GAP;
            spoken.extend(title.spoken(self.i18n));
        }

        let width = room.width().max(0.0);
        let top = rect.center().y - f32::midpoint(NAME_LINE, DETAIL_LINE);
        let line = Rect::from_min_size(pos2(room.left(), top), vec2(width, NAME_LINE));
        let tint = game_colors::rarity(self.item.rarity());
        paint_cut_line(ui, name, line, (text::row_name(), tint));
        let line = Rect::from_min_size(line.left_bottom(), vec2(width, DETAIL_LINE));
        paint_cut_line(ui, &detail, line, (text::row_detail(), color::WEAK));

        response
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, spoken.join(SPOKEN_SEPARATOR)));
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

/// Between two parts of what a screen reader reads.
const SPOKEN_SEPARATOR: &str = ", ";

/// What the title writes of a price: that of the whole of a stack, never turned around.
#[derive(Debug, Clone, PartialEq)]
struct Title {
    amount: String,
    /// The amount is how many units make one orb.
    is_turned_around: bool,
    orb: Orb,
    /// The change of one unit, as the bars tell it.
    change: Option<Trend>,
    /// On too few units exchanged: in weak text, with its change.
    is_thin: bool,
}

impl Title {
    /// What the title of `priced` writes.
    fn of(priced: &Priced) -> Self {
        let snapshot = priced.snapshot;
        let rates = snapshot.rates();
        let (amount, is_turned_around, orb) = match (priced.stack, snapshot.unit_price()) {
            (Some(size), _) => {
                let units = snapshot.units(size);
                let orb = units.best_orb(rates);
                (units.amount_in(orb, rates), false, orb)
            }
            (None, UnitPrice::Orbs(orbs)) => (orbs, false, snapshot.orb()),
            (None, UnitPrice::UnitsForOne(units)) => (units, true, snapshot.orb()),
        };
        Self {
            amount: format::amount(amount, orb),
            is_turned_around,
            orb,
            change: snapshot.trend(),
            is_thin: snapshot.is_thin(),
        }
    }

    /// Its price then its change, as a screen reader reads them: "1.89 Chaos Orb", "−34%".
    fn spoken(&self, i18n: &Translator) -> impl Iterator<Item = String> {
        let turned_around = if self.is_turned_around {
            format::TURNED_AROUND
        } else {
            ""
        };
        let orb = orb_name(self.orb, i18n.language());
        let price = format!("{}{turned_around} {orb}", self.amount);
        std::iter::once(price).chain(self.change.map(format::change))
    }
}

/// What is written at the right of the bars.
#[derive(Debug, Clone, PartialEq)]
struct Side {
    /// The worth of the currency, of the whole of a stack, in the orbs but that of the title.
    also_worth: Vec<(Orb, String)>,
    /// The units exchanged: in the last hour, or on the day under the pointer.
    units: String,
    units_tint: Color32,
}

impl Side {
    /// What is written beside the bars of `priced`, with the `hovered` day: its units take the
    /// place of those of the last hour when the price database gives them. The units of the hour
    /// are in the yellow of the warnings when they are too few to be sure of the price.
    fn of(priced: &Priced, hovered: Option<PastDay>) -> Self {
        let snapshot = priced.snapshot;
        let units = snapshot.units(priced.stack.unwrap_or(1));
        let (exchanged, units_tint) = match hovered.filter(|day| day.units > 0) {
            Some(day) => (format::units(day.units), color::TEXT),
            None if snapshot.is_thin() => (
                format::hourly_units(snapshot.hourly_units()),
                color::WARNING,
            ),
            None => (format::hourly_units(snapshot.hourly_units()), color::TEXT),
        };
        Self {
            also_worth: units
                .also_worth(snapshot.rates())
                .into_iter()
                .map(|(orb, amount)| (orb, format::amount(amount, orb)))
                .collect(),
            units: exchanged,
            units_tint,
        }
    }

    /// What a screen reader reads: "Also worth, 0.09 Divine Orb, 37 Exalted Orb, Exchanged,
    /// 125K/h".
    fn spoken(&self, i18n: &Translator) -> String {
        let mut parts = Vec::new();
        if !self.also_worth.is_empty() {
            parts.push(i18n.text(Message::AlsoWorth));
        }
        for (orb, amount) in &self.also_worth {
            parts.push(format!("{amount} {}", orb_name(*orb, i18n.language())));
        }
        parts.extend([i18n.text(Message::UnitsExchanged), self.units.clone()]);
        parts.join(SPOKEN_SEPARATOR)
    }
}

/// The color of a change, in the title and on the bar of today: gray for a stable price, one of
/// low reliability (`is_thin`), and one without a day before.
fn change_tint(change: Option<Trend>, is_thin: bool) -> Color32 {
    match change.map(Trend::direction) {
        Some(Direction::Rise) if !is_thin => color::RISE,
        Some(Direction::Fall) if !is_thin => color::FALL,
        Some(Direction::Rise | Direction::Fall | Direction::Stable) | None => color::WEAK,
    }
}

/// An amount with its orb.
struct AmountOfOrbs {
    amount: Arc<Galley>,
    tint: Color32,
    orb: Orb,
    orb_size: f32,
}

impl AmountOfOrbs {
    /// The room it takes, across.
    fn width(&self) -> f32 {
        self.amount.size().x + ORB_GAP + self.orb_size
    }
}

/// A currency with a price.
struct Priced<'a> {
    snapshot: &'a CurrencySnapshot,
    /// The size of a copied stack of more than one unit.
    stack: Option<u32>,
    i18n: &'a Translator,
}

impl Priced<'_> {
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

    /// Draws the price and the change of the `title` at the right of the room `inside` it; the
    /// left edge of the price.
    fn show_title(&self, ui: &Ui, inside: Rect, title: &Title) -> f32 {
        let change = title.change.map(format::change).unwrap_or_default();
        let change = widgets::text_line(ui, change, text::row_detail());
        let change_width = change.size().x;
        let mut line = inside;
        line.min.x = inside.right() - change_width;
        paint_line(ui, change, line, change_tint(title.change, title.is_thin));

        let tint = if title.is_thin {
            color::WEAK
        } else {
            color::TEXT
        };
        let mut amount = LayoutJob::default();
        let font = text::row_price();
        widgets::append(&mut amount, &title.amount, &font, tint);
        if title.is_turned_around {
            widgets::append(&mut amount, format::TURNED_AROUND, &font, color::WEAK);
        }
        let price = AmountOfOrbs {
            amount: ui.painter().layout_job(amount),
            tint,
            orb: title.orb,
            orb_size: TITLE_ORB,
        };
        let right = inside.right() - change_width.max(CHANGE_WIDTH) - COLUMN_GAP;
        let left = right - price.width();
        self.show_amount(ui, pos2(left, inside.top()), (price, TITLE_HEIGHT));
        left
    }

    /// Draws `amount` with its orb and the tooltip of the orb, on a line of the height given from
    /// `at`.
    fn show_amount(&self, ui: &Ui, at: egui::Pos2, (amount, height): (AmountOfOrbs, f32)) {
        let line = Rect::from_min_size(at, vec2(amount.width(), height));
        let icon = Rect::from_center_size(
            pos2(line.right() - amount.orb_size / 2.0, line.center().y),
            Vec2::splat(amount.orb_size),
        );
        orb(amount.orb, amount.orb_size).paint_at(ui, icon);
        paint_line(ui, amount.amount, line, amount.tint);
        // The title and the column beside the bars never write the same orb.
        let id = ui.scope_id().with(("amount of", amount.orb.id()));
        let response = ui.interact(line, id, Sense::hover());
        orb_tooltip(response, amount.orb, self.snapshot.rates(), self.i18n);
    }

    /// Draws the bars of the days, their dates under them, and what is written at their right; the
    /// bars rise `since_copy`.
    fn show_days(&self, ui: &mut Ui, since_copy: Duration) {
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
            since_copy,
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
            paint_line(ui, written, line, color::FAINT);
        }
        let today = self.i18n.date(self.snapshot.today());
        let today = widgets::text_line(ui, today, text::small());
        line.min.x = line.right() - today.size().x;
        paint_line(ui, today, line, color::FAINT);
    }

    /// Draws the `side` of the bars in its `room`: what the currency is also worth at its top, the
    /// units exchanged at its bottom.
    fn show_side(&self, ui: &Ui, room: Rect, side: Side) {
        let label = |message, top| {
            let title = self.i18n.text(message).to_uppercase();
            let spacing = text::SIDE_LABEL_LETTER_SPACING;
            let galley = widgets::spaced_line(ui, title, text::side_label(), spacing);
            let line = Rect::from_min_size(pos2(room.left(), top), vec2(room.width(), LABEL_LINE));
            paint_line(ui, galley, line, color::WEAK);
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
            self.show_amount(ui, at, (amount, VALUE_LINE));
            at.y += VALUE_LINE + VALUE_GAP;
        }
        let mut line = room;
        line.min.y = room.bottom() - VALUE_LINE;
        label(Message::UnitsExchanged, line.top() - LABEL_GAP - LABEL_LINE);
        let units = widgets::text_line(ui, side.units, text::side_value());
        paint_line(ui, units, line, side.units_tint);
    }
}

/// Paints `written` on `line` in its font and its tint, cut with "…" when it is wider, whole under
/// the pointer then.
fn paint_cut_line(ui: &Ui, written: &str, line: Rect, (font, tint): (FontId, Color32)) {
    let galley = widgets::truncated_line(ui, written, font, line.width());
    if galley.elided {
        ui.interact(line, ui.scope_id().with(("whole", written)), Sense::hover())
            .on_hover_text(written);
    }
    paint_line(ui, galley, line, tint);
}

/// Paints `galley` at the left of `line`, in the middle of its height, in `tint`.
fn paint_line(ui: &Ui, galley: Arc<Galley>, line: Rect, tint: Color32) {
    let top = line.center().y - galley.size().y / 2.0;
    ui.painter().galley(pos2(line.left(), top), galley, tint);
}

#[cfg(test)]
mod tests;
