//! A title on two lines: the name of an item over its detail, its price and what ends the row at
//! the right. The title of the block of a currency and a row of the item history are both drawn
//! here, and what a row of the market writes at its right.

use egui::{Color32, FontId, Rect, Ui, pos2, vec2};

use super::orbs::{AmountOfOrbs, orb_name};
use super::price_block::list_price;
use super::theme::{color, size, text};
use super::widgets;
use crate::format;
use crate::i18n::Translator;
use crate::price::currency_snapshot::CurrencySnapshot;
use crate::price::in_orbs::UnitPrice;
use crate::price::{Orb, Rates};

/// The height of a title, and of each of its two lines.
pub(super) const HEIGHT: f32 = 46.0;
const NAME_LINE: f32 = 17.5;
const DETAIL_LINE: f32 = 15.5;
/// The space between the name, the price and what ends the row.
const COLUMN_GAP: f32 = 8.0;
/// The size of the orb of the price.
const ORB_SIZE: f32 = 17.0;

/// Between two parts of what a screen reader reads.
pub(super) const SPOKEN_SEPARATOR: &str = ", ";

/// A price in one orb, as a title writes it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct TitlePrice {
    pub(super) amount: String,
    /// The amount is how many units make one orb.
    pub(super) is_turned_around: bool,
    pub(super) orb: Orb,
    /// On too little to be sure of it: in weak text.
    pub(super) is_thin: bool,
}

impl TitlePrice {
    /// The price of the currency of `snapshot` in the orb it reads best in: that of the whole of a
    /// copied `stack` of more than one unit, never turned around.
    pub(super) fn of_currency(snapshot: &CurrencySnapshot, stack: Option<u32>) -> Self {
        let rates = snapshot.rates();
        let (amount, is_turned_around, orb) = match (stack, snapshot.unit_price()) {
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
            is_thin: snapshot.is_thin(),
        }
    }

    /// The price of another item, worth `exalted` Exalted Orbs by these `rates`, in the orb of a
    /// row of a list ([`list_price`]).
    pub(super) fn of_item(exalted: f64, rates: Rates, is_thin: bool) -> Self {
        let (amount, orb) = list_price(exalted, rates);
        Self {
            amount,
            is_turned_around: false,
            orb,
            is_thin,
        }
    }

    /// As a screen reader reads it: "1.89 Chaos Orb".
    pub(super) fn spoken(&self, i18n: &Translator) -> String {
        let turned_around = if self.is_turned_around {
            format::TURNED_AROUND
        } else {
            ""
        };
        let orb = orb_name(self.orb, i18n.language());
        format!("{}{turned_around} {orb}", self.amount)
    }

    /// The amount with its orb, laid out in `ui`.
    fn laid_out(&self, ui: &Ui) -> AmountOfOrbs {
        let tint = if self.is_thin {
            color::WEAK
        } else {
            color::TEXT
        };
        let font = text::row_price();
        let mut amount = egui::text::LayoutJob::default();
        widgets::append(&mut amount, &self.amount, &font, tint);
        if self.is_turned_around {
            widgets::append(&mut amount, format::TURNED_AROUND, &font, color::WEAK);
        }
        AmountOfOrbs {
            amount: ui.painter().layout_job(amount),
            tint,
            orb: self.orb,
            orb_size: ORB_SIZE,
        }
    }
}

/// What a title writes where the price of the item goes.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum TitleWorth {
    Price(TitlePrice),
    /// Why it has no price.
    Reason(String),
    /// Nothing: a block under the title writes it.
    InItsBlock,
}

impl TitleWorth {
    /// The orb of the price; none without one.
    fn orb(&self) -> Option<Orb> {
        match self {
            Self::Price(price) => Some(price.orb),
            Self::Reason(_) | Self::InItsBlock => None,
        }
    }

    /// Paints the price, or why there is none, at the right of `room`; the part of it it takes, the
    /// whole height.
    fn paint(&self, ui: &Ui, room: Rect) -> Option<Rect> {
        let part = |width: f32| {
            let left = room.right() - width;
            Rect::from_min_max(pos2(left, room.top()), room.max)
        };
        match self {
            Self::Price(price) => {
                let price = price.laid_out(ui);
                let part = part(price.width());
                price.paint(ui, part);
                Some(part)
            }
            Self::Reason(reason) => {
                let reason = widgets::text_line(ui, reason.as_str(), text::row_detail());
                let part = part(reason.size().x);
                widgets::paint_in_line(ui, reason, part, color::FAINT);
                Some(part)
            }
            Self::InItsBlock => None,
        }
    }

    /// What a screen reader reads: the price, or why there is none; empty when a block writes it.
    pub(super) fn spoken(&self, i18n: &Translator) -> String {
        match self {
            Self::Price(price) => price.spoken(i18n),
            Self::Reason(reason) => reason.clone(),
            Self::InItsBlock => String::new(),
        }
    }
}

/// What ends a title, at the right edge: the change of a price, the age of a copy.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct TitleEnd {
    pub(super) text: String,
    pub(super) tint: Color32,
    /// The least room it takes, so that the prices of the rows of a list line up.
    pub(super) width: f32,
}

/// Where the right of a row was painted.
pub(super) struct PaintedRight {
    /// The price with its orb, the whole height of the row, and which orb; none without a price.
    pub(super) price: Option<(Rect, Orb)>,
    /// What is left before it, for the name.
    pub(super) room: Rect,
}

/// Paints `end` at the right of `inside`, the row without its margins, and `worth` before it.
pub(super) fn paint_right(
    ui: &Ui,
    inside: Rect,
    worth: &TitleWorth,
    end: &TitleEnd,
) -> PaintedRight {
    let mut end_width = 0.0;
    if !end.text.is_empty() {
        let written = widgets::text_line(ui, end.text.as_str(), text::row_detail());
        end_width = written.size().x;
        let mut line = inside;
        line.min.x = inside.right() - end_width;
        widgets::paint_in_line(ui, written, line, end.tint);
    }

    let mut room = inside;
    let end_room = end_width.max(end.width);
    if end_room > 0.0 {
        room.max.x -= end_room + COLUMN_GAP;
    }
    let painted = worth.paint(ui, room);
    if let Some(painted) = painted {
        room.max.x = painted.left() - COLUMN_GAP;
    }
    PaintedRight {
        price: painted.zip(worth.orb()),
        room,
    }
}

/// A title, as it is written.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct TitleRow {
    pub(super) name: String,
    pub(super) name_tint: Color32,
    pub(super) detail: String,
    pub(super) worth: TitleWorth,
    pub(super) end: TitleEnd,
}

/// Where the parts of a title were painted.
pub(super) struct PaintedTitle {
    /// That of the right of the row ([`PaintedRight::price`]).
    pub(super) price: Option<(Rect, Orb)>,
    /// The lines cut with "…", with their whole text.
    pub(super) cut_lines: Vec<(Rect, String)>,
}

impl TitleRow {
    /// Paints the title across `rect`, on `fill`: what ends it at the right, the price before it,
    /// and in the room left the name over its detail, each cut when it is wider.
    pub(super) fn paint(&self, ui: &Ui, rect: Rect, fill: Color32) -> PaintedTitle {
        ui.painter().rect_filled(rect, 0.0, fill);
        let inside = rect.shrink2(vec2(size::BAND_PADDING, 0.0));
        let PaintedRight { price, room } = paint_right(ui, inside, &self.worth, &self.end);
        PaintedTitle {
            price,
            cut_lines: self.paint_name(ui, room),
        }
    }

    /// Paints the name over its detail across `room`, in the middle of its height; the lines cut.
    fn paint_name(&self, ui: &Ui, room: Rect) -> Vec<(Rect, String)> {
        let width = room.width().max(0.0);
        let top = room.center().y - f32::midpoint(NAME_LINE, DETAIL_LINE);
        let name = Rect::from_min_size(pos2(room.left(), top), vec2(width, NAME_LINE));
        let detail = Rect::from_min_size(name.left_bottom(), vec2(width, DETAIL_LINE));
        let lines: [(&str, Rect, (FontId, Color32)); 2] = [
            (&self.name, name, (text::row_name(), self.name_tint)),
            (&self.detail, detail, (text::row_detail(), color::WEAK)),
        ];
        let mut cut_lines = Vec::new();
        for (written, line, (font, tint)) in lines {
            let galley = widgets::truncated_line(ui, written, font, width);
            if galley.elided {
                cut_lines.push((line, written.to_owned()));
            }
            widgets::paint_in_line(ui, galley, line, tint);
        }
        cut_lines
    }

    /// What a screen reader reads: its name, its detail, its price or why it has none, and what
    /// ends it.
    pub(super) fn spoken(&self, i18n: &Translator) -> String {
        let mut parts = vec![
            self.name.clone(),
            self.detail.clone(),
            self.worth.spoken(i18n),
            self.end.text.clone(),
        ];
        parts.retain(|part| !part.is_empty());
        parts.join(SPOKEN_SEPARATOR)
    }
}
