//! The list of the offers: the titles of its columns, then a row per offer, the rarity of its item
//! by a bar on its left edge, its price, the size of its stack or the level of its item, and its listing time,
//! and the tooltip of an offer of items under the pointer.

use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{
    Color32, Galley, Id, Key, Modifiers, OpenUrl, Painter, Pos2, Rangef, Rect, RectAlign, Response,
    Role, Sense, Stroke, Tooltip, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::rows::{NotCounted, Row};
use super::{ComparedItem, List, OffersBlock};
use crate::clipboard;
use crate::i18n::{Message, Translator};
use crate::item::Rarity;
use crate::trade::link;
use crate::trade::offers::{ItemOffer, Sale};
use crate::ui::game_colors;
use crate::ui::offer_tooltip::{BandAction, OfferTooltip, Pointer, TooltipState, reach};
use crate::ui::theme::{color, size, text};
use crate::ui::{images, widgets};

/// The rows: the space above and under their text, and between their columns.
const ROW_PADDING_Y: f32 = 5.0;
const COLUMN_GAP: f32 = 12.0;

/// The column of the listing time, right of the sizes of the stacks or of the levels of the
/// items.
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

/// The bar on the left edge of a row, in the color of the rarity of its item: the mock-up,
/// section "Offers by rarity (22w)".
const RARITY_BAR_WIDTH: f32 = 3.0;

/// The "?" after a suspicious price.
const SUSPICIOUS_GAP: f32 = 2.0;

/// The icon of an offer the estimate doesn't count, faint.
const NOT_COUNTED_ORB: u8 = 115;

/// What drawing a row tells the list.
struct DrawnRow {
    is_name_cut: bool,
    /// The square of the bolt of an offer of instant buyout.
    bolt: Option<Rect>,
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

/// The columns of the list, from left to right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ColumnSet {
    /// The offers of a currency with stacks: the price of one unit, the size of the stack and
    /// the listing time.
    Stacks,
    /// The offers of items, or of a currency without stacks: the price and the listing time.
    Items,
    /// The offers of an item whose level they are compared with
    /// ([`OfferFacts::compared_level`](super::rows::OfferFacts::compared_level)): the price, the
    /// level of the item and the listing time.
    ItemsWithLevels,
}

/// The titles of the columns of `column_set`, from left to right.
fn column_titles(i18n: &Translator, column_set: ColumnSet) -> Vec<String> {
    let messages: &[Message] = match column_set {
        ColumnSet::Stacks => &[
            Message::OffersColumnPerUnit,
            Message::OffersColumnStack,
            Message::OffersColumnListed,
        ],
        ColumnSet::Items => &[Message::OffersColumnPrice, Message::OffersColumnListed],
        ColumnSet::ItemsWithLevels => &[
            Message::OffersColumnPrice,
            Message::OffersColumnItemLevel,
            Message::OffersColumnListed,
        ],
    };
    messages.iter().map(|&message| i18n.text(message)).collect()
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
struct ColumnEdges {
    left: f32,
    right: f32,
    /// The top and the bottom of the row, whose texts are centered across it.
    y_range: Rangef,
    /// The columns whose edges they are.
    column_set: ColumnSet,
}

impl ColumnEdges {
    /// The edges of the columns of `column_set` across `row`, the titles or an offer.
    fn of(row: Rect, column_set: ColumnSet) -> Self {
        Self {
            left: row.left() + size::BAND_PADDING,
            right: row.right() - size::BAND_PADDING,
            y_range: row.y_range(),
            column_set,
        }
    }

    /// The right edge of the column between the price and the listing time, if the list has
    /// one: the sizes of the stacks, or the levels of the items.
    fn middle_right(&self) -> Option<f32> {
        match self.column_set {
            ColumnSet::Stacks | ColumnSet::ItemsWithLevels => {
                Some(self.right - LISTED_WIDTH - COLUMN_GAP)
            }
            ColumnSet::Items => None,
        }
    }

    /// The right edges of the columns after the first one, whose text is aligned on the
    /// right.
    fn right_edges(&self) -> Vec<f32> {
        self.middle_right()
            .into_iter()
            .chain([self.right])
            .collect()
    }
}

/// The background of a row in `rect`: its `fill` (under the pointer, or one row out of two),
/// then the bar of the `rarity` of its item on its left edge.
fn paint_background(painter: &Painter, rect: Rect, fill: Option<Color32>, rarity: Option<Rarity>) {
    if let Some(fill) = fill {
        painter.rect_filled(rect, 0.0, fill);
    }
    if let Some(rarity) = rarity {
        let bar = Rect::from_min_size(rect.min, vec2(RARITY_BAR_WIDTH, rect.height()));
        painter.rect_filled(bar, 0.0, game_colors::rarity(rarity));
    }
}

impl OffersBlock<'_> {
    /// The titles of the columns, then the rows, the whole width of the band.
    pub(super) fn list(&self, ui: &mut Ui, list: &List) {
        let column_set = list.column_set();
        self.titles_row(ui, column_set);

        // Only the offers of items have a tooltip, and light up under the pointer; without
        // the focus of the keyboard, which the rows wouldn't show.
        let item_offers = list.item_offers();
        let has_tooltips = item_offers.is_some();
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
                let label = row.label(self.currency_language(), self.i18n);
                response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
            }
            let highlighted = has_tooltips && (response.hovered() || open == Some(index));
            let fill = if highlighted {
                Some(color::CONTROL_LINE)
            } else {
                (index % 2 == 0).then_some(color::ROW_ALT)
            };
            paint_background(ui.painter(), rect, fill, row.rarity);
            let drawn = self.row(ui, &ColumnEdges::of(rect, column_set), row);
            // The whole name of a currency cut, under the pointer; the offers of items have
            // the tooltip of their item instead.
            if drawn.is_name_cut
                && !has_tooltips
                && let Some(price) = &row.price
            {
                response
                    .clone()
                    .on_hover_text(price.label(self.currency_language()));
            }
            let offer = item_offers.and_then(|offers| offers.get(index));
            if let Some(name) = drawn
                .bolt
                .and_then(|bolt| bolt_name(ui, response, bolt, offer))
            {
                name.show(|ui| ui.label(self.i18n.text(Message::InstantBuyout)));
            }
        }
    }

    /// The titles of the columns of `column_set`, each over its column.
    fn titles_row(&self, ui: &mut Ui, column_set: ColumnSet) {
        let galleys: Vec<_> = column_titles(self.i18n, column_set)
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
        let edges = ColumnEdges::of(rect, column_set);
        let painter = ui.painter();
        let top = rect.top() + ROW_PADDING_Y;
        let mut cells = edges.right_edges().into_iter();
        for (index, galley) in galleys.into_iter().enumerate() {
            let left = if index == 0 {
                edges.left
            } else {
                cells.next().unwrap_or(edges.right) - galley.size().x
            };
            painter.galley(pos2(left, top), galley, color::FAINT);
        }
    }

    /// Opens, pins or closes the tooltip of an offer of items of `list` after what the
    /// pointer did over their rows (`responses`), then draws it; the index of the offer whose
    /// tooltip is open. The offers of a currency have none.
    fn tooltip(&self, ui: &Ui, list: &List, responses: &[Response]) -> Option<usize> {
        let offers = list.item_offers()?;
        let ComparedItem { item, lines, .. } = self.compared?;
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
                item,
                searched_catalyst: self.offers.searched_catalyst(item),
                lines,
                name_color: game_colors::rarity(offer.item.rarity.unwrap_or(item.rarity())),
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
                    let account = offer.seller_account.as_deref();
                    if let Some(search) = self.offers.found_by()
                        && let Some(url) = link::offer_url(search, account)
                    {
                        ctx.open_url(OpenUrl::new_tab(url));
                    }
                }
                None => {}
            }
        }
        ctx.data_mut(|data| data.insert_temp(state_id, state));
        open
    }

    /// Draws `row` between its column `edges`: the size of its stack or the level of its item, its listing
    /// time and the mark of its sale on the right, then its price before them.
    fn row(&self, ui: &Ui, edges: &ColumnEdges, row: &Row) -> DrawnRow {
        let center_y = edges.y_range.center();
        let painter = ui.painter();
        // The left of what is drawn on the right, before which the price stops.
        let mut used = edges.right;
        if let Some(right) = edges.middle_right() {
            // An empty cell keeps its column too: the price never runs under it.
            let mut left = right;
            if let Some(middle) = row.middle {
                let (value, tint) = middle.text_and_tint();
                let galley = widgets::text_line(ui, value, text::body());
                let size = galley.size();
                left = right - size.x;
                painter.galley(pos2(left, center_y - size.y / 2.0), galley, tint);
            }
            used = used.min(left);
        }
        let listed = row
            .listed
            .map(|listed| self.i18n.age(listed))
            .unwrap_or_default();
        let galley = widgets::text_line(ui, listed, text::body());
        let size = galley.size();
        let left = edges.right - size.x;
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
        let right = (used - COLUMN_GAP).max(edges.left);
        let room = Rect::from_x_y_ranges(edges.left..=right, edges.y_range);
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
            let name = currency.name(self.currency_language());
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
