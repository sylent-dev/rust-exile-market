//! The list of the offers: the titles of its columns, then a row per offer, its price, its stock
//! and its listing time, and the tooltip of an offer of items under the pointer.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use egui::text::LayoutJob;
use egui::{
    Color32, Galley, Id, Key, Modifiers, OpenUrl, Pos2, Rangef, Rect, RectAlign, Response, Role,
    Sense, Stroke, Tooltip, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::{List, OffersBlock};
use crate::clipboard;
use crate::exchange_currencies::{self, ExchangeCurrency};
use crate::format;
use crate::i18n::{Message, Translator};
use crate::item::Catalyst;
use crate::language::Language;
use crate::price::Orb;
use crate::price::estimate::{OfferWorth, Reference, Worth};
use crate::trade::link;
use crate::trade::offers::{ExchangeOffer, ItemOffer, Price, Sale};
use crate::trade::query::SearchKind;
use crate::ui::game_colors;
use crate::ui::offer_tooltip::{BandAction, OfferTooltip, Pointer, TooltipState, reach};
use crate::ui::theme::{color, size, text};
use crate::ui::{images, widgets};

/// The rows: the space above and under their text, and between their columns.
const ROW_PADDING_Y: f32 = 5.0;
const COLUMN_GAP: f32 = 12.0;

/// The column of the listing time of the currency exchange, right of the stock.
const LISTED_WIDTH: f32 = 90.0;

/// The space under the titles of the columns.
const COLUMNS_PADDING_BOTTOM: f32 = 4.0;
const ROW_ORB: f32 = 18.0;
const ORB_GAP: f32 = 6.0;

/// The seller status, or the bolt of an offer of instant buyout, before the listing time.
const DOT_RADIUS: f32 = 3.0;
const DOT_GAP: f32 = 6.0;
/// Around the bolt, where the pointer tells its name: a little more than the bolt itself.
const BOLT_REACH: f32 = 3.0;

/// The "?" after a suspicious price.
const SUSPICIOUS_GAP: f32 = 2.0;

/// The icon of an offer the estimate doesn't count, faint.
const NOT_COUNTED_ORB: u8 = 115;

/// The price of a row, in its currency.
#[derive(Debug, Clone, PartialEq)]
pub struct RowPrice {
    pub amount: String,
    /// Its currency, drawn by its icon, its name after it in a row; `None` for a currency
    /// whose offers aren't shown (a waystone, or one the application doesn't know): the
    /// offers of items in it are left out, those of the currency exchange are paid in
    /// Exalted or Divine Orbs.
    pub currency: Option<&'static ExchangeCurrency>,
}

impl RowPrice {
    /// The amount and the name of its currency in `language`, as a screen reader reads the
    /// row: `1 Vaal Orb`.
    pub fn label(&self, language: Language) -> String {
        match self.currency {
            Some(currency) => format!("{} {}", self.amount, currency.name(language)),
            None => self.amount.clone(),
        }
    }
}

/// A row of the list.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Row {
    /// `None` for an item listed without a price.
    price: Option<RowPrice>,
    /// Far below the reference price: usually bait or a mistake.
    is_suspicious: bool,
    /// Why the estimate doesn't count the offer, if it doesn't.
    not_counted: Option<NotCounted>,
    /// The stock of an offer of the currency exchange.
    stock: Option<u64>,
    /// Told by the dot of its seller, or by a bolt for an offer of instant buyout.
    sale: Sale,
    listed: Option<Duration>,
}

/// What drawing a row tells the list.
struct DrawnRow {
    is_name_cut: bool,
    /// The square of the bolt of an offer of instant buyout.
    bolt: Option<Rect>,
}

impl Row {
    /// Whether its price is drawn faint: a suspicious offer, or one the estimate doesn't count.
    fn is_faint(&self) -> bool {
        self.is_suspicious || self.not_counted.is_some()
    }

    /// What a screen reader says of the row: its price, then the name of the bolt of an
    /// offer of instant buyout, which only shows.
    fn label(&self, language: Language, i18n: &Translator) -> String {
        let price = self
            .price
            .as_ref()
            .map(|price| price.label(language))
            .unwrap_or_default();
        match self.sale {
            Sale::InstantBuyout { .. } => format!("{price}, {}", i18n.text(Message::InstantBuyout)),
            Sale::InPerson(_) => price,
        }
    }
}

/// Where the name of the bolt shows while the `pointer` is on the `bolt`: under it, as in the
/// mock-up, or over it when the tooltip of the item opens under the row, whose head it would
/// cover; nowhere while the pointer is off the bolt.
fn bolt_name_align(bolt: Rect, pointer: Option<Pos2>, is_item_above: bool) -> Option<RectAlign> {
    let is_on_bolt = pointer.is_some_and(|pointer| bolt.expand(BOLT_REACH).contains(pointer));
    is_on_bolt.then_some(if is_item_above {
        RectAlign::BOTTOM_START
    } else {
        RectAlign::TOP_START
    })
}

/// The tooltip of the name of the `bolt` of an offer of instant buyout in `row`, while the
/// pointer is on it: on the side the tooltip of the item of `offer` leaves free
/// ([`bolt_name_align`]).
fn bolt_name(
    ui: &Ui,
    row: &Response,
    bolt: Rect,
    offer: Option<&ItemOffer>,
) -> Option<Tooltip<'static>> {
    let align = bolt_name_align(bolt, row.hover_pos(), item_opens_above(ui, offer, row.rect))?;
    let mut name = Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), row.id.with("bolt"), bolt);
    name.popup = name.popup.align(align);
    Some(name)
}

/// Whether the tooltip of the item of `offer` opens over its `row`, as the tooltip places it.
fn item_opens_above(ui: &Ui, offer: Option<&ItemOffer>, row: Rect) -> bool {
    offer.is_none_or(|offer| {
        OfferTooltip::opens_above(ui.ctx(), &offer.id, row, ui.clip_rect().top())
    })
}

/// Why the estimate doesn't count an offer, written after the name of its currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NotCounted {
    /// The kind of the quality of a catalyst of the offer, when it isn't the kind searched.
    OtherQuality(Catalyst),
    /// Its currency has no price, or one on too few trades.
    UnpricedCurrency,
}

/// How the offers of a search of items count.
#[derive(Debug, Clone, Copy)]
pub(super) struct Counting<'a> {
    /// The price that tells the suspicious offers.
    pub reference: Option<Reference<'a>>,
    /// What the currencies are worth to the estimate, for an item priced by its offers.
    pub estimate_worth: Option<Worth<'a>>,
    /// The kind of the quality of a catalyst searched.
    pub searched_catalyst: Option<Catalyst>,
}

/// `amount` of the currency `id`, as a row writes it: the other currencies than the three
/// of the prices with the decimals of the Divine Orbs.
fn row_price(amount: f64, id: &str) -> RowPrice {
    RowPrice {
        amount: format::amount(amount, Orb::of(id).unwrap_or(Orb::Divine)),
        currency: exchange_currencies::shown(id),
    }
}

/// The price of an offer of items, as its row and its tooltip write it.
pub fn offer_price(price: &Price) -> RowPrice {
    row_price(price.amount, &price.currency)
}

/// Whether one item for `amount` of the currency `id` is far below `reference`.
fn is_suspicious(amount: f64, id: &str, reference: Option<Reference>) -> bool {
    reference.is_some_and(|reference| reference.suspicious(amount, id))
}

/// How long ago an offer was `listed`, at `now`; zero when it was listed after `now`, the
/// clocks disagreeing.
fn listed_since(listed: Option<SystemTime>, now: SystemTime) -> Option<Duration> {
    listed.map(|listed| now.duration_since(listed).unwrap_or_default())
}

impl Counting<'_> {
    /// Why the estimate doesn't count `offer`, as its row marks it: as the estimate counts it
    /// ([`OfferWorth::of`]) for an item priced by its offers; otherwise, another kind of
    /// quality only.
    fn not_counted(self, offer: &ItemOffer) -> Option<NotCounted> {
        let Some(worth) = self.estimate_worth else {
            return offer
                .other_quality(self.searched_catalyst)
                .map(NotCounted::OtherQuality);
        };
        match OfferWorth::of(offer, worth, self.searched_catalyst) {
            OfferWorth::OtherQuality(kind) => Some(NotCounted::OtherQuality(kind)),
            OfferWorth::UnpricedCurrency => Some(NotCounted::UnpricedCurrency),
            OfferWorth::Exalted(_) | OfferWorth::Unpriced => None,
        }
    }
}

/// The rows of the offers of a search of items, at `now`, as they count: an offer the
/// estimate doesn't count is marked, and never suspicious, its market or its currency not the
/// item's.
pub(super) fn item_rows(offers: &[ItemOffer], counting: Counting, now: SystemTime) -> Vec<Row> {
    offers
        .iter()
        .map(|offer| {
            let not_counted = counting.not_counted(offer);
            Row {
                price: offer.price.as_ref().map(offer_price),
                is_suspicious: not_counted.is_none()
                    && offer
                        .price
                        .as_ref()
                        .is_some_and(|Price { amount, currency }| {
                            is_suspicious(*amount, currency, counting.reference)
                        }),
                not_counted,
                stock: None,
                sale: offer.sale,
                listed: listed_since(offer.listed, now),
            }
        })
        .collect()
}

/// The rows of the offers of the currency exchange, at `now`: the price of one item.
pub(super) fn exchange_rows(
    offers: &[ExchangeOffer],
    reference: Option<Reference>,
    now: SystemTime,
) -> Vec<Row> {
    offers
        .iter()
        .map(|offer| {
            let unit = offer.unit_price();
            Row {
                price: Some(row_price(unit, &offer.pay.currency)),
                is_suspicious: is_suspicious(unit, &offer.pay.currency, reference),
                not_counted: None,
                stock: Some(offer.stock),
                sale: Sale::InPerson(offer.seller),
                listed: listed_since(offer.listed, now),
            }
        })
        .collect()
}

/// What follows the name of the currency of an offer, drawn after it.
struct AfterName {
    galley: Arc<Galley>,
    /// The space between the name and it.
    gap: f32,
    tint: Color32,
}

/// Draws the `amount` of the price of `row` from `start`, at the middle of its row, struck
/// through on a suspicious offer; its width.
fn row_amount(ui: &Ui, row: &Row, amount: &str, start: Pos2) -> f32 {
    let galley = widgets::text_line(ui, amount, text::list_amount());
    let size = galley.size();
    let tint = if row.is_faint() {
        color::FAINT
    } else {
        color::TEXT
    };
    let painter = ui.painter();
    painter.galley(pos2(start.x, start.y - size.y / 2.0), galley, tint);
    if row.is_suspicious {
        painter.hline(
            start.x..=start.x + size.x,
            start.y,
            Stroke::new(1.0, color::FAINT),
        );
    }
    size.x
}

/// The titles of the columns of the offers of a search of `kind`, from left to right.
fn column_titles(i18n: &Translator, kind: SearchKind) -> Vec<String> {
    match kind {
        SearchKind::Exchange => vec![
            i18n.text(Message::OffersColumnPerUnit),
            i18n.text(Message::OffersColumnStock),
            i18n.text(Message::OffersColumnListed),
        ],
        SearchKind::Items => vec![
            i18n.text(Message::OffersColumnPrice),
            i18n.text(Message::OffersColumnListed),
        ],
    }
}

/// What the pointer and the keyboard did over the rows of the offers of `ids`, their
/// `responses`, and over the tooltip `open`, if one is.
fn pointer<'a>(
    ui: &Ui,
    open: Option<&str>,
    ids: &[&'a str],
    responses: &[Response],
) -> Pointer<'a> {
    let ctx = ui.ctx();
    let id_at = |index: Option<usize>| index.and_then(|index| ids.get(index).copied());
    // The tooltip as drawn at the last frame, and the gap to its row.
    let over_tooltip = open.is_some_and(|id| {
        let area = ctx.memory(|memory| memory.area_rect(OfferTooltip::area_id(id)));
        let row = ids
            .iter()
            .position(|other| *other == id)
            .and_then(|index| responses.get(index));
        match (area, row, ctx.pointer_latest_pos()) {
            (Some(area), Some(row), Some(pointer)) => {
                area.contains(pointer) || reach(area, row.rect).contains(pointer)
            }
            _ => false,
        }
    });
    let (any_click, escape, time) = ui.input(|input| {
        (
            input.pointer.any_click(),
            input.key_pressed(Key::Escape),
            input.time,
        )
    });
    Pointer {
        hovered: id_at(responses.iter().position(Response::hovered)),
        clicked: id_at(responses.iter().position(Response::clicked)),
        over_tooltip,
        any_click,
        escape,
        time,
    }
}

/// Where the columns are across a row, the titles or an offer.
struct Columns {
    left: f32,
    right: f32,
    /// The top and the bottom of the row, whose texts are centered across it.
    y_range: Rangef,
    /// The search of the offers: those of the currency exchange have a column of their stock.
    kind: SearchKind,
}

impl Columns {
    /// The columns across `row`, the titles or an offer, for a search of `kind`.
    fn of(row: Rect, kind: SearchKind) -> Self {
        Self {
            left: row.left() + size::BAND_PADDING,
            right: row.right() - size::BAND_PADDING,
            y_range: row.y_range(),
            kind,
        }
    }

    /// The right edges of the columns after the first one, whose text is aligned on the
    /// right.
    fn right_edges(&self) -> Vec<f32> {
        match self.kind {
            SearchKind::Exchange => vec![self.right - LISTED_WIDTH - COLUMN_GAP, self.right],
            SearchKind::Items => vec![self.right],
        }
    }
}

impl OffersBlock<'_> {
    /// The titles of the columns, then the rows, the whole width of the band.
    pub(super) fn list(&self, ui: &mut Ui, list: &List) {
        let kind = list.kind();
        self.titles_row(ui, kind);

        // Only the offers of items have a tooltip, and light up under the pointer; without
        // the focus of the keyboard, which the rows wouldn't show.
        let has_tooltips = kind == SearchKind::Items;
        let sense = if has_tooltips {
            Sense::CLICK
        } else {
            Sense::hover()
        };
        let height = ROW_ORB + 2.0 * ROW_PADDING_Y;
        let responses: Vec<Response> = list
            .rows
            .iter()
            .map(|_| {
                ui.allocate_exact_size(vec2(ui.available_width(), height), sense)
                    .1
            })
            .collect();
        let open = self.tooltip(ui, list, &responses);
        for (index, (row, response)) in list.rows.iter().zip(&responses).enumerate() {
            let rect = response.rect;
            if has_tooltips {
                let label = row.label(self.item.language(), self.i18n);
                response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
            }
            let highlighted = has_tooltips && (response.hovered() || open == Some(index));
            if highlighted {
                ui.painter().rect_filled(rect, 0.0, color::CONTROL_LINE);
            } else if index % 2 == 0 {
                ui.painter().rect_filled(rect, 0.0, color::ROW_ALT);
            }
            let drawn = self.row(ui, &Columns::of(rect, kind), row);
            // The whole name of a currency cut, under the pointer; the offers of items have
            // the tooltip of their item instead.
            if drawn.is_name_cut
                && !has_tooltips
                && let Some(price) = &row.price
            {
                response
                    .clone()
                    .on_hover_text(price.label(self.item.language()));
            }
            let offer = list.items.and_then(|offers| offers.get(index));
            if let Some(name) = drawn
                .bolt
                .and_then(|bolt| bolt_name(ui, response, bolt, offer))
            {
                name.show(|ui| ui.label(self.i18n.text(Message::InstantBuyout)));
            }
        }
    }

    /// The titles of the columns of a search of `kind`, each over its column.
    fn titles_row(&self, ui: &mut Ui, kind: SearchKind) {
        let galleys: Vec<_> = column_titles(self.i18n, kind)
            .into_iter()
            .map(|title| {
                widgets::spaced_line(
                    ui,
                    title.to_uppercase(),
                    text::column(),
                    text::COLUMN_LETTER_SPACING,
                )
            })
            .collect();
        let height = ROW_PADDING_Y
            + galleys.first().map_or(0.0, |galley| galley.size().y)
            + COLUMNS_PADDING_BOTTOM;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let columns = Columns::of(rect, kind);
        let painter = ui.painter();
        let top = rect.top() + ROW_PADDING_Y;
        let mut cells = columns.right_edges().into_iter();
        for (index, galley) in galleys.into_iter().enumerate() {
            let left = if index == 0 {
                columns.left
            } else {
                cells.next().unwrap_or(columns.right) - galley.size().x
            };
            painter.galley(pos2(left, top), galley, color::FAINT);
        }
    }

    /// Opens, pins or closes the tooltip of an offer of items of `list` after what the
    /// pointer did over their rows (`responses`), then draws it; the index of the offer whose
    /// tooltip is open. The offers of the currency exchange have none.
    fn tooltip(&self, ui: &Ui, list: &List, responses: &[Response]) -> Option<usize> {
        let offers = list.items?;
        let ctx = ui.ctx();
        // One per window: the main one and the one over the game each have their own.
        let state_id = Id::NULL.with(("offer-tooltip-state", ctx.viewport_id()));
        let mut state: TooltipState = ctx.data(|data| data.get_temp(state_id).unwrap_or_default());
        let ids: Vec<&str> = offers.iter().map(|offer| offer.id.as_str()).collect();
        let pointer = pointer(ui, state.open(), &ids, responses);
        let time = pointer.time;
        // Esc closes the tooltip, and nothing under it (the window over the game on a single
        // screen, which Esc closes too).
        if pointer.escape && state.open().is_some() {
            ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        }
        if let Some(redraw) = state.update(&pointer, &ids) {
            ctx.request_repaint_after(redraw);
        }
        let open = state
            .open()
            .and_then(|id| ids.iter().position(|other| *other == id));
        if let Some(index) = open
            && let (Some(offer), Some(row), Some(response)) = (
                offers.get(index),
                list.rows.get(index),
                responses.get(index),
            )
        {
            let tooltip = OfferTooltip {
                offer,
                item: self.item,
                searched_catalyst: self.offers.searched_catalyst(self.item),
                lines: self.lines,
                name_color: game_colors::rarity(offer.item.rarity.unwrap_or(self.item.rarity())),
                is_suspicious: row.is_suspicious,
                whisper: state.whisper(&offer.id, time),
                i18n: self.i18n,
            };
            match tooltip.show(ui, response.rect, ui.clip_rect().top()) {
                Some(BandAction::CopyWhisper) => {
                    state.copy_result(&offer.id, time, clipboard::write_text(&offer.whisper));
                    ctx.request_repaint();
                }
                Some(BandAction::CheckOnTrade) => {
                    if let Some(search) = self.offers.found_by() {
                        let url = link::offer_url(search, offer.seller_account.as_deref());
                        ctx.open_url(OpenUrl::new_tab(url));
                    }
                }
                None => {}
            }
        }
        ctx.data_mut(|data| data.insert_temp(state_id, state));
        open
    }

    /// Draws `row` in its `columns`: its stock, its listing time and the mark of its sale on
    /// the right, then its price before them.
    fn row(&self, ui: &Ui, columns: &Columns, row: &Row) -> DrawnRow {
        let center_y = columns.y_range.center();
        let painter = ui.painter();
        let mut edges = columns.right_edges().into_iter();
        // The left of what is drawn on the right, before which the price stops.
        let mut used = columns.right;
        if let Some(stock) = row.stock {
            let galley = widgets::text_line(ui, stock.to_string(), text::body());
            let size = galley.size();
            let right = edges.next().unwrap_or(columns.right);
            used = used.min(right - size.x);
            painter.galley(
                pos2(right - size.x, center_y - size.y / 2.0),
                galley,
                color::TEXT,
            );
        }
        let right = edges.next().unwrap_or(columns.right);
        let listed = row
            .listed
            .map(|listed| self.i18n.age(listed))
            .unwrap_or_default();
        let galley = widgets::text_line(ui, listed, text::body());
        let size = galley.size();
        let left = right - size.x;
        painter.galley(pos2(left, center_y - size.y / 2.0), galley, color::TEXT);
        // The bolt centered where the dot is: its drawing, about 6 px wide in its 10 px
        // square, keeps the gap of the dot to the listing time.
        let mark = pos2(left - DOT_GAP - DOT_RADIUS, center_y);
        let bolt = match row.sale {
            Sale::InstantBuyout { .. } => {
                let square = Rect::from_center_size(mark, Vec2::splat(size::BOLT));
                widgets::bolt(ui, square, 1.0);
                Some(square)
            }
            Sale::InPerson(seller) => {
                painter.circle_filled(mark, DOT_RADIUS, game_colors::seller_status(seller));
                None
            }
        };
        used = used.min(mark.x - DOT_RADIUS);
        // A narrow row leaves the price no room: an empty one, never an inverted rectangle.
        let right = (used - COLUMN_GAP).max(columns.left);
        let room = Rect::from_x_y_ranges(columns.left..=right, columns.y_range);
        DrawnRow {
            is_name_cut: self.row_price(ui, row, room),
            bolt,
        }
    }

    /// Draws the price of `row` in the `room` left for it, from its left at its middle: its
    /// amount, the icon of its currency, its name, then the kind of another quality or the "?"
    /// of a suspicious offer; whether the name was cut. An item listed without a price draws
    /// nothing.
    fn row_price(&self, ui: &Ui, row: &Row, room: Rect) -> bool {
        let Some(price) = &row.price else {
            return false;
        };
        let painter = ui.painter();
        let start = room.left_center();
        let center_y = start.y;
        let mut right = start.x + row_amount(ui, row, &price.amount, start);
        // What follows the name of the currency: the name is cut so that it fits.
        let after = self.after_name(ui, row);
        let after_width = after
            .as_ref()
            .map_or(0.0, |after| after.gap + after.galley.size().x);
        let mut cut = false;
        if let Some(currency) = price.currency {
            let icon_rect = Rect::from_min_size(
                pos2(right + ORB_GAP, center_y - ROW_ORB / 2.0),
                Vec2::splat(ROW_ORB),
            );
            let icon = images::exchange_icon(currency);
            if row.not_counted.is_some() {
                icon.tint(Color32::from_white_alpha(NOT_COUNTED_ORB))
            } else {
                icon
            }
            .paint_at(ui, icon_rect);
            let left = icon_rect.right() + ORB_GAP;
            let width = (room.right() - after_width - left).max(0.0);
            let name = currency.name(self.item.language());
            let galley = widgets::truncated_line(ui, name, text::note(), width);
            cut = galley.elided;
            let name_size = galley.size();
            let name_tint = if row.is_faint() {
                color::FAINT
            } else {
                color::WEAK
            };
            painter.galley(pos2(left, center_y - name_size.y / 2.0), galley, name_tint);
            right = left + name_size.x;
        }
        if let Some(after) = after {
            let top = center_y - after.galley.size().y / 2.0;
            painter.galley(pos2(right + after.gap, top), after.galley, after.tint);
        }
        cut
    }

    /// What follows the name of the currency of `row`: why the estimate doesn't count it,
    /// after a dot, the kind of another quality written as its filter, "· Caster quality", so
    /// that it isn't read as a name, or "· not counted" for its currency; or else the "?" of a
    /// suspicious offer.
    fn after_name(&self, ui: &Ui, row: &Row) -> Option<AfterName> {
        if let Some(not_counted) = row.not_counted {
            let reason = match not_counted {
                NotCounted::OtherQuality(catalyst) => self.i18n.offer_quality_kind(catalyst),
                NotCounted::UnpricedCurrency => self.i18n.text(Message::OfferNotCounted),
            };
            let font = text::note();
            let mut job = LayoutJob::default();
            widgets::append(&mut job, text::SEPARATOR, &font, color::FAINT);
            widgets::append(&mut job, &reason, &font, color::WEAK);
            Some(AfterName {
                galley: ui.painter().layout_job(job),
                gap: 0.0,
                tint: color::WEAK,
            })
        } else if row.is_suspicious {
            Some(AfterName {
                galley: widgets::text_line(ui, "?", text::list_amount()),
                gap: ORB_GAP + SUSPICIOUS_GAP,
                tint: color::WARNING,
            })
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests;
