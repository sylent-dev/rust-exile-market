//! The bottom of the tooltip of an offer: a band out to its edges, in two halves of the same
//! width (the owner's design, mock-up section "Offer tooltips (22s)"). An offer of instant
//! buyout: its label and its gold fee on the darker shade, a faint bolt behind them, then Check
//! on trade on white. An offer in person: its seller status above the band, then Check on
//! trade on the darker shade and Copy whisper, on white while the seller is online, on the
//! control line while away.

use egui::emath::easing;
use egui::{
    Color32, CornerRadius, CursorIcon, FontId, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo,
    pos2, vec2,
};

use crate::format;
use crate::i18n::{Message, Translator};
use crate::trade::offers::{Sale, SellerStatus};
use crate::ui::game_colors;
use crate::ui::icons;
use crate::ui::theme::{color, size, text};
use crate::ui::widgets;

use super::{PADDING_X, PADDING_Y};

/// The height of the band, out to the bottom edge of the tooltip.
const HEIGHT: f32 = 38.0;
/// The space between the seller status and the band.
const STATUS_GAP: f32 = 10.0;
const DOT_RADIUS: f32 = 3.5;
const DOT_GAP: f32 = 6.0;
/// The bolt behind the last word of "Instant buyout", right of its center, and how much
/// higher than it, in its own height: it rises a little above the darker shade.
const BOLT: f32 = 46.0;
const BOLT_SHIFT: f32 = 28.0;
const BOLT_RISE: f32 = 0.08;
/// The opacity of the bolt, and while Check on trade is under the pointer.
const BOLT_OPACITY: f32 = 0.1;
const BOLT_LIT: f32 = 0.3;
/// How much the label of a button grows under the pointer, and in how long, with a slight
/// overshoot.
const GROWTH: f32 = 0.04;
const GROW_TIME: f32 = 0.2;
/// The check mark after "Copied".
const CHECK_SIZE: f32 = 12.0;
const CHECK_GAP: f32 = 5.0;

/// What Copy whisper reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhisperButton {
    Copy,
    Copied,
    /// The system refused the text: a click tries again.
    Failed,
}

/// A button of the band clicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandAction {
    CheckOnTrade,
    CopyWhisper,
}

/// The fill and the text of a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Look {
    fill: Color32,
    tint: Color32,
}

/// Check on trade on the darker shade, beside Copy whisper.
const SHADED: Look = Look {
    fill: color::BAND_SHADE,
    tint: color::TEXT,
};
/// The main action, on white.
const MAIN: Look = Look {
    fill: color::ACCENT,
    tint: color::ON_ACCENT,
};

/// Copy whisper of a seller `status`, reading `whisper`: on white while the seller is online, on
/// the control line while away, no white in the tooltip then, the whisper being less likely
/// to be answered (owner, 2026-11-28). A copy refused keeps the fill, its words in red, darker
/// on white.
fn whisper_look(status: SellerStatus, whisper: WhisperButton) -> Look {
    let online = status == SellerStatus::Online;
    let fill = if online {
        color::ACCENT
    } else {
        color::CONTROL_LINE
    };
    let tint = match (whisper, online) {
        (WhisperButton::Failed, true) => color::FALL_ON_ACCENT,
        (WhisperButton::Failed, false) => color::FALL,
        (WhisperButton::Copy | WhisperButton::Copied, true) => color::ON_ACCENT,
        (WhisperButton::Copy | WhisperButton::Copied, false) => color::TEXT,
    };
    Look { fill, tint }
}

/// Draws the bottom of the tooltip of an offer bought by `sale`, with Copy whisper reading
/// `whisper`; the button clicked. A seller gone offline since the search has their status
/// alone: Check on trade would open a search without them, which asks for the sellers online
/// or away, and they can't answer a whisper.
pub(super) fn show(
    ui: &mut Ui,
    sale: Sale,
    whisper: WhisperButton,
    i18n: &Translator,
) -> Option<BandAction> {
    let trade_label = i18n.text(Message::CheckOnTrade);
    let check_on_trade = |cell, look| Button {
        cell,
        id: "check-on-trade",
        label: &trade_label,
        font: text::band_button(),
        look,
        copied: false,
    };
    let action = |response: &Response, action| response.clicked().then_some(action);
    match sale {
        Sale::InstantBuyout { gold } => {
            let [left, right] = halves(ui);
            let label = InstantBuyoutLabel {
                name: i18n.text(Message::InstantBuyout),
                gold: i18n.gold_fee(&format::gold(gold)),
            };
            let trade = check_on_trade(right, MAIN).show(ui);
            label.paint(ui, left, trade.hovered());
            action(&trade, BandAction::CheckOnTrade)
        }
        Sale::InPerson(status) => {
            status_line(ui, status, i18n);
            if !sale.can_whisper() {
                return None;
            }
            ui.add_space(STATUS_GAP);
            let [left, right] = halves(ui);
            let trade = check_on_trade(left, SHADED).show(ui);
            let (whisper_label, font) = match whisper {
                WhisperButton::Copy => (Message::CopyWhisper, text::band_button()),
                WhisperButton::Copied => (Message::WhisperCopied, text::band_button()),
                WhisperButton::Failed => (Message::WhisperCopyFailed, text::pill()),
            };
            let whisper_label = i18n.text(whisper_label);
            let copy = Button {
                cell: right,
                id: "copy-whisper",
                label: &whisper_label,
                font,
                look: whisper_look(status, whisper),
                copied: whisper == WhisperButton::Copied,
            }
            .show(ui);
            action(&trade, BandAction::CheckOnTrade)
                .or_else(|| action(&copy, BandAction::CopyWhisper))
        }
    }
}

/// The band, out to the edges of the tooltip past its margin, which it takes the place of at
/// the bottom; each half rounded at its outer corner as the tooltip.
fn band(ui: &mut Ui) -> Cell {
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), HEIGHT - f32::from(PADDING_Y)),
        Sense::hover(),
    );
    let side = f32::from(PADDING_X);
    let rect = Rect::from_min_max(
        pos2(rect.left() - side, rect.top()),
        pos2(rect.right() + side, rect.top() + HEIGHT),
    );
    let radius = size::BUBBLE_RADIUS;
    Cell {
        rect,
        corners: CornerRadius {
            sw: radius,
            se: radius,
            ..CornerRadius::ZERO
        },
    }
}

/// The two halves of the band, of the same width.
fn halves(ui: &mut Ui) -> [Cell; 2] {
    let whole = band(ui);
    let middle = whole.rect.center().x;
    let (left, right) = (whole.rect.left(), whole.rect.right());
    [
        Cell {
            rect: Rect::from_x_y_ranges(left..=middle, whole.rect.y_range()),
            corners: CornerRadius {
                sw: whole.corners.sw,
                ..CornerRadius::ZERO
            },
        },
        Cell {
            rect: Rect::from_x_y_ranges(middle..=right, whole.rect.y_range()),
            corners: CornerRadius {
                se: whole.corners.se,
                ..CornerRadius::ZERO
            },
        },
    ]
}

/// A part of the band, with the rounding of its corners.
#[derive(Debug, Clone, Copy)]
struct Cell {
    rect: Rect,
    corners: CornerRadius,
}

/// The seller status of an offer in person on its line, its dot before it.
fn status_line(ui: &mut Ui, status: SellerStatus, i18n: &Translator) {
    let words = i18n.text(match status {
        SellerStatus::Online => Message::SellerOnline,
        SellerStatus::Away => Message::SellerAway,
        SellerStatus::Offline => Message::SellerOffline,
    });
    let galley = widgets::text_line(ui, words, text::band_words());
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), galley.size().y), Sense::hover());
    let center_y = rect.center().y;
    let painter = ui.painter();
    painter.circle_filled(
        pos2(rect.left() + DOT_RADIUS, center_y),
        DOT_RADIUS,
        game_colors::seller_status(status),
    );
    painter.galley(
        pos2(
            rect.left() + 2.0 * DOT_RADIUS + DOT_GAP,
            center_y - galley.size().y / 2.0,
        ),
        galley,
        color::TEXT,
    );
}

/// The label of an offer of instant buyout: "Instant buyout", and the gold the buyer pays.
struct InstantBuyoutLabel {
    name: String,
    gold: String,
}

impl InstantBuyoutLabel {
    /// Paints the label in `cell`, on the darker shade: its name and under it, very small, its
    /// gold, both centered; behind them the bolt, right of the last word, lit while Check on
    /// trade is under the pointer (`lit`).
    fn paint(&self, ui: &Ui, cell: Cell, lit: bool) {
        let (before, last) = match self.name.rsplit_once(' ') {
            Some((before, last)) => (format!("{before} "), last.to_owned()),
            None => (String::new(), self.name.clone()),
        };
        let before = widgets::text_line(ui, before, text::band_words());
        let last = widgets::text_line(ui, last, text::band_words());
        let gold = widgets::text_line(ui, self.gold.as_str(), text::gold_fee());
        let name_width = before.size().x + last.size().x;
        let name_height = last.size().y;
        let center = cell.rect.center();
        let top = center.y - f32::midpoint(name_height, gold.size().y);
        let left = center.x - name_width / 2.0;
        let last_center = pos2(
            left + before.size().x + last.size().x / 2.0,
            top + name_height / 2.0,
        );
        let response = ui.interact(
            cell.rect,
            ui.scope_id().with("instant-buyout"),
            Sense::hover(),
        );
        response.widget_info(|| {
            WidgetInfo::labeled(Role::Label, true, format!("{}, {}", self.name, self.gold))
        });
        let painter = ui.painter();
        painter.rect_filled(cell.rect, cell.corners, color::BAND_SHADE);
        let glow = ui
            .ctx()
            .animate_bool_with_time(ui.scope_id().with("bolt-lit"), lit, GROW_TIME);
        let bolt = Rect::from_center_size(
            last_center + vec2(BOLT_SHIFT, -BOLT_RISE * BOLT),
            Vec2::splat(BOLT),
        );
        widgets::bolt(ui, bolt, BOLT_OPACITY + (BOLT_LIT - BOLT_OPACITY) * glow);
        painter.galley(pos2(left, top), before, color::TEXT);
        painter.galley(
            pos2(left + name_width - last.size().x, top),
            last,
            color::TEXT,
        );
        painter.galley(
            pos2(center.x - gold.size().x / 2.0, top + name_height),
            gold,
            color::WEAK,
        );
    }
}

/// A button of the band, filling its cell.
struct Button<'a> {
    cell: Cell,
    id: &'static str,
    label: &'a str,
    font: FontId,
    look: Look,
    /// "Copied", with a check mark after it.
    copied: bool,
}

impl Button<'_> {
    /// Draws the button: its fill, and its label centered, which the screen readers read,
    /// growing under the pointer with a slight overshoot.
    fn show(self, ui: &Ui) -> Response {
        let cell = self.cell;
        let response = ui
            .interact(cell.rect, ui.scope_id().with(self.id), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, self.label));
        let growth = ui.ctx().animate_bool_with_time_and_easing(
            response.id.with("grow"),
            response.hovered(),
            GROW_TIME,
            easing::back_out,
        );
        let scale = 1.0 + GROWTH * growth;
        // To a tenth of a pixel, so that the motion lays out a few sizes of the font only.
        let size = (self.font.size * scale * 10.0).round() / 10.0;
        let galley = widgets::text_line(ui, self.label, FontId::new(size, self.font.family));
        let check = if self.copied {
            (CHECK_GAP + CHECK_SIZE) * scale
        } else {
            0.0
        };
        let width = galley.size().x + check;
        let center = cell.rect.center();
        let left = center.x - width / 2.0;
        let painter = ui.painter();
        painter.rect_filled(cell.rect, cell.corners, self.look.fill);
        painter.galley(
            pos2(left, center.y - galley.size().y / 2.0),
            galley,
            self.look.tint,
        );
        if self.copied {
            icons::check_mark(
                painter,
                pos2(left + width - CHECK_SIZE * scale / 2.0, center.y),
                CHECK_SIZE * scale,
                self.look.tint,
            );
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Away: no white in the tooltip; a copy refused in red, darker on white.
    #[test]
    fn copy_whisper_is_white_while_the_seller_is_online_and_on_the_control_line_while_away() {
        use SellerStatus::{Away, Online};
        use WhisperButton::{Copied, Copy, Failed};

        let looks = [
            whisper_look(Online, Copy),
            whisper_look(Online, Copied),
            whisper_look(Online, Failed),
            whisper_look(Away, Copy),
            whisper_look(Away, Copied),
            whisper_look(Away, Failed),
        ];

        let on_white = |tint| Look {
            fill: color::ACCENT,
            tint,
        };
        let on_line = |tint| Look {
            fill: color::CONTROL_LINE,
            tint,
        };
        assert_eq!(
            looks,
            [
                on_white(color::ON_ACCENT),
                on_white(color::ON_ACCENT),
                on_white(color::FALL_ON_ACCENT),
                on_line(color::TEXT),
                on_line(color::TEXT),
                on_line(color::FALL),
            ]
        );
    }
}
