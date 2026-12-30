//! The orbs the prices are written in: their icons, and the tooltip that names them and tells
//! what one is worth.

use std::sync::Arc;

use egui::{Color32, Galley, Image, ImageSource, Rect, Response, RichText, Ui, Vec2, pos2};

use super::images;
use super::theme::color;
use super::widgets;
use crate::exchange_currencies;
use crate::format;
use crate::i18n::Translator;
use crate::language::Language;
use crate::price::{Orb, Rates};

/// The orb of `currency`, `size` across.
pub fn orb(currency: Orb, size: f32) -> Image<'static> {
    let source: ImageSource<'static> = match currency {
        Orb::Divine => images::divine_orb(),
        Orb::Chaos => images::chaos_orb(),
        Orb::Exalted => images::exalted_orb(),
    };
    Image::new(source).fit_to_exact_size(Vec2::splat(size))
}

/// The space between an amount and its orb.
const AMOUNT_GAP: f32 = 5.0;

/// An amount with its orb, laid out.
pub struct AmountOfOrbs {
    pub amount: Arc<Galley>,
    pub tint: Color32,
    pub orb: Orb,
    pub orb_size: f32,
}

impl AmountOfOrbs {
    /// The room it takes, across.
    pub fn width(&self) -> f32 {
        self.amount.size().x + AMOUNT_GAP + self.orb_size
    }

    /// Paints the amount at the left of `line`, its orb at the right, in the middle of its height.
    pub fn paint(self, ui: &Ui, line: Rect) {
        let icon = Rect::from_center_size(
            pos2(line.right() - self.orb_size / 2.0, line.center().y),
            Vec2::splat(self.orb_size),
        );
        orb(self.orb, self.orb_size).paint_at(ui, icon);
        widgets::paint_in_line(ui, self.amount, line, self.tint);
    }
}

/// Under the pointer over an orb or its amount, the name of the orb in the language of the
/// interface, then in gray what one is worth in the others ([`orb_rate`]).
pub fn orb_tooltip(response: Response, currency: Orb, rates: Rates, i18n: &Translator) -> Response {
    response.on_hover_ui(|ui| {
        ui.label(RichText::new(orb_name(currency, i18n.language())).color(color::TEXT));
        ui.label(RichText::new(orb_rate(currency, rates, i18n)).color(color::WEAK));
    })
}

/// The name of `currency` in `language`, as the trade site writes it: "Divine Orb", "Orbe
/// divin".
pub fn orb_name(currency: Orb, language: Language) -> &'static str {
    exchange_currencies::currency(currency.id())
        .expect("the three orbs are among the currencies of the exchange")
        .name(language)
}

/// What one orb of `currency` is worth in the others, by the `rates` every price of its block
/// is converted with: a Divine or a Chaos Orb in Exalted Orbs, an Exalted Orb by how many make
/// a Divine Orb; each amount as [`written_rate`] writes it.
fn orb_rate(currency: Orb, rates: Rates, i18n: &Translator) -> String {
    match currency {
        Orb::Divine | Orb::Chaos => {
            i18n.orb_rate_in_exalted(&written_rate(rates.exalted_per(currency)))
        }
        Orb::Exalted => i18n.orb_rate_for_divine(&written_rate(rates.divine)),
    }
}

/// A rate in Exalted Orbs, whole from 10 and with two decimals at most under it, never cut
/// short with `K` as the prices are: a rate is read for its precision ("1049", not "1K").
fn written_rate(exalted: f64) -> String {
    let decimals = if exalted >= 10.0 { 0 } else { 2 };
    format::number(format::rounded(exalted, decimals))
}

#[cfg(test)]
mod tests;
