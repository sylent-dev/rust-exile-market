//! The offers block, on band B under the price block: its title row, with a square action
//! block in the top right corner (search, the spinner of the search, the countdown to the
//! next search, then search again), and once they come, the offers of the trade site, the
//! cheapest first.
//!
//! The `head` draws the title row; the `list`, the titles of the columns and a row per offer,
//! which `rows` decides apart from the drawing ([`item_rows`], [`currency_rows`]), and tests.

mod head;
mod list;
mod rows;

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use egui::{
    Color32, CursorIcon, Galley, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::theme::{color, size, text};
use super::{icons, until_next_minute, widgets};
use crate::i18n::{Message, Translator};
use crate::item::Item;
use crate::language::Language;
use crate::offers_state::{ItemOffers, NextOffers, OffersState};
use crate::price::estimate::{Reference, Worth};
use crate::roll_difference::CopiedLines;
use crate::search_gate::SearchGate;
use crate::trade::offers::ItemOffer;
use crate::trade::query::{SearchKind, Sellers};
use crate::trade::search::Failure;
use head::{
    Block, Head, block, failure_lines, failure_message, forgotten_line, limited_lines,
    long_wait_line, search_hint,
};
use list::ColumnSet;
use rows::{Counting, OfferFacts, Row, currency_rows, item_rows};
pub(super) use rows::{RowPrice, offer_price};

/// The space above and under the content of the band, and between the label and a message.
const PADDING_Y: f32 = 12.0;

/// The space between the label and the line under it.
const TITLE_GAP: f32 = size::TITLE_LINE_GAP;

/// The space between two messages.
const MESSAGE_GAP: f32 = 2.0;

/// The space under the title row.
const HEAD_GAP: f32 = 6.0;

/// The length of the hover motions, in seconds.
const HOVER_TIME: f32 = 0.22;

/// The double chevron under the list: its icon, its height, the space above it, how high it
/// is raised to look centered, and how far it slides down under the pointer.
const MORE_ICON: f32 = 16.0;
const MORE_HEIGHT: f32 = 32.0;
const MORE_GAP: f32 = 6.0;
const MORE_RAISE: f32 = 3.0;
const MORE_SLIDE: f32 = 2.0;

/// The space above the message of the next offers that couldn't come.
const MORE_FAILED_GAP: f32 = 8.0;

/// What the player asks from the block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffersAction {
    Search,
    More,
    /// The words of the hint of a failed search that open the bug report.
    ReportBug,
}

/// What the block over the offers has to change a search, or to see its offers elsewhere: the hints
/// name nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchHelp {
    /// The item block: its filters, and its Check on trade pill.
    FiltersAndLink,
    /// The item block of an item without any filter, as a support gem: its pill alone.
    Link,
    /// The block of a currency, a lineage gem searched among the items too.
    Nothing,
}

/// A copied item, as the offers of its search are compared with it.
#[derive(Clone, Copy)]
pub struct ComparedItem<'a> {
    /// The item, and its lines, which the tooltips compare.
    pub item: &'a Item,
    pub lines: &'a CopiedLines,
    /// The price that tells the suspicious offers.
    pub reference: Option<Reference<'a>>,
    /// What the currencies are worth to the estimate, for an item priced by its offers: an
    /// offer in a currency it doesn't count is marked.
    pub estimate_worth: Option<Worth<'a>>,
}

/// The block of the offers of an item, once searched or to search.
pub struct OffersBlock<'a> {
    pub offers: &'a OffersState,
    /// The orders to the trade site, whatever the item: the wait before the next one.
    pub gate: &'a SearchGate,
    pub help: SearchHelp,
    /// The copied item; none for a currency of the market, whose offers are compared with nothing.
    pub compared: Option<ComparedItem<'a>>,
    /// The window has the bug report, which the hint of a failed search opens: the main
    /// window only.
    pub has_bug_report: bool,
    /// How long ago the item showed, when its first search is asked for (its search would
    /// estimate it, and its offers block shows no search of it): the search block beats for it.
    pub first_search_asked_since_shown: Option<Duration>,
    /// The price-check hotkey starts by itself the first search of the items it copies: the
    /// line before a search says when it leaves the searches to a click instead.
    pub hotkey_searches: bool,
    pub i18n: &'a Translator,
}

impl OffersBlock<'_> {
    /// The block of an unidentified unique, which can't be searched.
    pub fn identify(ui: &mut Ui, i18n: &Translator) {
        band(ui, |ui, width| {
            ui.add_space(PADDING_Y);
            let label = label(ui, i18n);
            let message = widgets::wrapped_line(
                ui,
                &i18n.text(Message::OffersIdentify),
                text::message(),
                width,
            );
            let height = label.size().y + TITLE_GAP * 2.0 + message.size().y;
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            let painter = ui.painter();
            let left = rect.left() + size::BAND_PADDING;
            painter.galley(pos2(left, rect.top()), label.clone(), color::WEAK);
            let top = rect.top() + label.size().y + TITLE_GAP * 2.0;
            painter.galley(pos2(left, top), message, color::WEAK);
            ui.add_space(PADDING_Y);
        });
    }

    /// The language of the names of the currencies: that of the copied item, or else of the
    /// interface.
    fn currency_language(&self) -> Language {
        self.compared
            .map_or(self.i18n.language(), |compared| compared.item.language())
    }

    /// The line before a search, in its color, `wait` left before it may leave
    /// ([`search_hint`]).
    fn search_hint(&self, wait: Duration) -> (String, Color32) {
        search_hint(self.i18n, self.gate, wait, self.hotkey_searches)
    }

    /// Draws the block, the whole width of `ui`.
    pub fn show(self, ui: &mut Ui) -> Option<OffersAction> {
        let now = SystemTime::now();
        let wait = self.gate.wait(Instant::now());
        let is_busy = self.gate.is_busy();
        repaint_at_next_second(ui, wait);
        let i18n = self.i18n;
        match self.offers {
            OffersState::Idle => {
                let head = Head::of(self.search_hint(wait), block(Block::Search, wait, is_busy));
                self.title_row(ui, &head, None)
            }
            &OffersState::Failed(failure) => {
                let (line, hint) = failure_lines(i18n, failure, self.help);
                let head = Head::of(line, block(Block::Search, wait, is_busy));
                self.title_row(ui, &head, hint.as_ref())
            }
            &OffersState::Limited(cause) => {
                // The wait over, the line before a search.
                let (line, hint) = limited_lines(i18n, cause, wait)
                    .unwrap_or_else(|| (self.search_hint(wait), None));
                let head = Head::of(line, block(Block::Search, wait, is_busy));
                self.title_row(ui, &head, hint.as_ref())
            }
            &OffersState::Forgotten(searched) => {
                let age = now.duration_since(searched).unwrap_or_default();
                ui.ctx().request_repaint_after(until_next_minute(age));
                let line = forgotten_line(i18n, wait, age);
                self.title_row(
                    ui,
                    &Head::of(line, block(Block::Search, wait, is_busy)),
                    None,
                )
            }
            OffersState::Searching(_) => {
                let line = (i18n.text(Message::OffersSearching), color::FAINT);
                self.title_row(ui, &Head::of(line, Block::Searching), None)
            }
            OffersState::Found(found) => match (found.search.query.kind(), self.compared) {
                (SearchKind::Currency, _) | (SearchKind::Items, None) => {
                    let rows = currency_rows(&found.offers, now);
                    self.results(ui, &List::of_currency(found, &rows), wait)
                }
                (SearchKind::Items, Some(compared)) => {
                    let counting = Counting {
                        reference: compared.reference,
                        estimate_worth: compared.estimate_worth,
                        searched_catalyst: self.offers.searched_catalyst(compared.item),
                    };
                    let facts = OfferFacts::of(compared.item);
                    let rows = item_rows(&found.offers, counting, facts, now);
                    let list = List::of_items(found, &rows, facts.compared_level);
                    self.results(ui, &list, wait)
                }
            },
        }
    }

    /// The title row, then the list, or why it is empty.
    fn results(&self, ui: &mut Ui, list: &List, wait: Duration) -> Option<OffersAction> {
        let age = SystemTime::now()
            .duration_since(list.searched)
            .unwrap_or_default();
        ui.ctx().request_repaint_after(until_next_minute(age));
        let mut action = None;
        band(ui, |ui, width| {
            if self.head(ui, &self.results_head(list, wait, age)) {
                action = Some(OffersAction::Search);
            }
            ui.add_space(HEAD_GAP);
            let messages = results_messages(self.i18n, list, self.help, wait);
            for (index, (message, tint)) in messages.iter().enumerate() {
                if index > 0 {
                    ui.add_space(MESSAGE_GAP);
                }
                let galley = widgets::wrapped_line(ui, message, text::item_line(), width);
                widgets::text_row(ui, galley, size::BAND_PADDING, *tint);
            }
            if !list.rows.is_empty() {
                if !messages.is_empty() {
                    ui.add_space(HEAD_GAP);
                }
                self.list(ui, list);
            }
            if let Some(failure) = list.more_failed {
                ui.add_space(MORE_FAILED_GAP);
                let message = self.i18n.text(failure_message(failure));
                let galley = widgets::wrapped_line(ui, &message, text::note(), width);
                widgets::text_row(ui, galley, size::BAND_PADDING, color::WEAK);
            }
            if more_row(ui, list.more, self.i18n) {
                action = Some(OffersAction::More);
            }
        });
        action
    }
}

/// The messages over the list of the offers, each in its color: the warning of a long wait
/// before the next search, and that no offer is left, with what the block over them has to change
/// the search (`help`).
fn results_messages(
    i18n: &Translator,
    list: &List,
    help: SearchHelp,
    wait: Duration,
) -> Vec<(String, Color32)> {
    let mut messages = Vec::from_iter(long_wait_line(i18n, wait));
    if no_offer(list.rows, list.more) {
        let has_floor = match list.shown {
            Shown::Items { .. } => false,
            Shown::Currency { has_floor, .. } => has_floor,
        };
        let lines = match help {
            SearchHelp::FiltersAndLink => vec![
                i18n.offers_none(list.sellers),
                i18n.text(Message::OffersNoneHint),
            ],
            SearchHelp::Link | SearchHelp::Nothing if has_floor => {
                vec![i18n.text(Message::OffersNoneNearPrice)]
            }
            SearchHelp::Link | SearchHelp::Nothing => vec![i18n.offers_none_of_item(list.sellers)],
        };
        messages.extend(lines.into_iter().map(|line| (line, color::WEAK)));
    }
    messages
}

/// While the countdown of `wait` runs, draws the block again when it changes, every second.
fn repaint_at_next_second(ui: &Ui, wait: Duration) {
    if wait.is_zero() {
        return;
    }
    let to_next_second = Duration::from_nanos(u64::from(wait.subsec_nanos()));
    ui.ctx().request_repaint_after(if to_next_second.is_zero() {
        Duration::from_secs(1)
    } else {
        to_next_second
    });
}

/// Under the list: the chevron of the next offers, the spinner while they come, or the
/// space under the band; whether the chevron was clicked.
fn more_row(ui: &mut Ui, next: More, i18n: &Translator) -> bool {
    match next {
        More::Chevron => {
            ui.add_space(MORE_GAP);
            more(ui, i18n).clicked()
        }
        More::Loading => {
            ui.add_space(MORE_GAP);
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), MORE_HEIGHT), Sense::hover());
            let time = ui.input(|input| input.time);
            icons::spinner(ui.painter(), rect.center() - vec2(0.0, MORE_RAISE), time);
            ui.ctx().request_repaint();
            false
        }
        More::None => {
            ui.add_space(PADDING_Y);
            false
        }
    }
}

/// The offers a list shows, which decide its columns.
#[derive(Debug, Clone, Copy)]
enum Shown<'a> {
    /// Offers of items, whose rows open their tooltips; with the levels of their items when
    /// they are compared with the level of the copied item.
    Items {
        offers: &'a [ItemOffer],
        has_levels: bool,
    },
    /// Offers of a currency, whose rows open nothing: with the sizes of their stacks when it
    /// has stacks, and searched from a floor of its price when it has one.
    Currency { has_stacks: bool, has_floor: bool },
}

/// What the list shows.
struct List<'a> {
    rows: &'a [Row],
    shown: Shown<'a>,
    total: u64,
    more: More,
    /// Why the next offers couldn't come.
    more_failed: Option<Failure>,
    /// When the search was sent.
    searched: SystemTime,
    /// The sellers whose offers the search asked for, which the count and the sentence of no
    /// offer tell when they are all online.
    sellers: Sellers,
}

impl<'a> List<'a> {
    /// The list of the offers of a search of items, `items`, drawn as their `rows`, with the
    /// levels of their items when they are compared with the `compared_level` of the copied
    /// item.
    fn of_items(items: &'a ItemOffers, rows: &'a [Row], compared_level: Option<u32>) -> Self {
        let shown = Shown::Items {
            offers: &items.offers,
            has_levels: compared_level.is_some(),
        };
        Self::of(items, rows, shown)
    }

    /// The list of the offers of a currency, `items`, drawn as their `rows`.
    fn of_currency(items: &ItemOffers, rows: &'a [Row]) -> Self {
        let shown = Shown::Currency {
            has_stacks: rows.iter().any(|row| row.middle.is_some()),
            has_floor: items.search.query.has_floor(),
        };
        Self::of(items, rows, shown)
    }

    /// The list of the offers of the search `items`, drawn as their `rows`, which shows
    /// `shown`.
    fn of(items: &ItemOffers, rows: &'a [Row], shown: Shown<'a>) -> Self {
        Self {
            rows,
            shown,
            total: items.total,
            more: More::of_items(items),
            more_failed: items.next.failure(),
            searched: items.searched,
            sellers: items.search.query.sellers(),
        }
    }

    /// The offers of items, whose rows open their tooltips; `None` for the offers of a
    /// currency.
    fn item_offers(&self) -> Option<&'a [ItemOffer]> {
        match self.shown {
            Shown::Items { offers, .. } => Some(offers),
            Shown::Currency { .. } => None,
        }
    }

    /// Its columns, from left to right.
    fn column_set(&self) -> ColumnSet {
        match self.shown {
            Shown::Items {
                has_levels: true, ..
            } => ColumnSet::ItemsWithLevels,
            Shown::Items {
                has_levels: false, ..
            }
            | Shown::Currency {
                has_stacks: false, ..
            } => ColumnSet::Items,
            Shown::Currency {
                has_stacks: true, ..
            } => ColumnSet::Stacks,
        }
    }
}

/// Whether the block says that no offer was found: none shown, and none left to fetch. A page
/// whose offers were all left out for their currency (the waystones) shows nothing above the
/// double chevron, which fetches the next ones.
fn no_offer(rows: &[Row], more: More) -> bool {
    rows.is_empty() && more == More::None
}

/// What is under the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum More {
    None,
    /// The double chevron, which shows more offers.
    Chevron,
    /// The spinner, while the next offers come.
    Loading,
}

impl More {
    /// What is under the offers of the search `items`: the spinner while the next ones
    /// come, the chevron while some are left to fetch.
    fn of_items(items: &ItemOffers) -> Self {
        match items.next {
            NextOffers::Loading => Self::Loading,
            NextOffers::NotAwaited | NextOffers::Failed(_) if items.rest.is_empty() => Self::None,
            NextOffers::NotAwaited | NextOffers::Failed(_) => Self::Chevron,
        }
    }
}

/// Band B the whole width of `ui`, its content drawn by `add` with the width inside the
/// padding of the band.
fn band(ui: &mut Ui, add: impl FnOnce(&mut Ui, f32)) {
    egui::Frame::NONE.fill(color::BAND_B).show(ui, |ui| {
        let width = ui.available_width();
        ui.set_width(width);
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        add(ui, (width - 2.0 * size::BAND_PADDING).max(0.0));
    });
}

/// The label of the band, "OFFERS".
fn label(ui: &Ui, i18n: &Translator) -> Arc<Galley> {
    widgets::small_title_line(ui, &i18n.text(Message::OffersLabel))
}

/// The double chevron under the list, the whole width of the band clickable.
fn more(ui: &mut Ui, i18n: &Translator) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), MORE_HEIGHT), Sense::click());
    let tooltip = i18n.text(Message::OffersMoreTooltip);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &tooltip));
    let lit = response.hovered();
    let slide = ui.ctx().animate_bool_with_time_and_easing(
        response.id.with("slide"),
        lit,
        HOVER_TIME,
        overshoot,
    );
    let tint = if lit { color::ACCENT } else { color::WEAK };
    let center = rect.center() + vec2(0.0, -MORE_RAISE + MORE_SLIDE * slide);
    let square = Rect::from_center_size(center, Vec2::splat(MORE_ICON));
    icons::double_chevron(ui.painter(), square, tint);
    response
        .on_hover_text(tooltip)
        .on_hover_cursor(CursorIcon::PointingHand)
}

/// An ease out with a slight overshoot, for the hover motions.
fn overshoot(t: f32) -> f32 {
    let eased = 1.0 - (1.0 - t).powi(3);
    eased + 0.12 * (PI * t).sin() * t
}

#[cfg(test)]
mod tests;
