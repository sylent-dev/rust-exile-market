//! The price block, on band A under the item block: the price of a unique in the three
//! currencies, with its offers and its trend; the estimated price of the other items, once their
//! similar offers are searched, or else what to do to get one; the possible uniques of an
//! unidentified item; or, without a price, why. A currency has a block of its own
//! ([`CurrencyBlock`](super::CurrencyBlock)).
//!
//! What the block shows is decided apart from the drawing ([`view`]), and tested.

use egui::{
    Align, Color32, Frame, Image, Label, Layout, Rect, Response, RichText, Sense, Ui, Vec2, pos2,
    vec2,
};

use super::orbs::{orb, orb_tooltip};
use super::theme::{color, size, text};
use super::widgets;
use crate::format;
use crate::i18n::{Message, Translator, WrittenRange};
use crate::item::Item;
use crate::market::Failure;
use crate::price::estimate::{Estimate, MOST_COUNTED, NoEstimate};
use crate::price::fixed::{Candidate, FoundUnique, NoFixedPrice};
use crate::price::{Direction, Orb, Rates, UniquePrice};
use crate::session::PricesState;
use crate::trade::stat_checks::StatChecks;

/// The space above and under the block.
const PADDING_Y: f32 = 12.0;
/// The space under the title row.
const TITLE_GAP: f32 = 8.0;
/// The space above the lines under the amounts.
const LINE_GAP: f32 = 9.0;
/// How much of an orb shows where an estimate will go, as the mock-up fades it (35 %).
const PENDING_ORB_ALPHA: u8 = 90;
/// The orbs beside the amounts, and in a list.
const ORB_SIZE: f32 = 24.0;
const LIST_ORB_SIZE: f32 = 18.0;
/// The space between an orb and its amount, beside the amounts and in a list.
const ORB_GAP: f32 = 7.0;
const LIST_ORB_GAP: f32 = 6.0;
/// The space above the list of the possible uniques.
const LIST_GAP: f32 = 6.0;
/// The space above and under the text of a row of the list, and its height.
const ROW_PADDING_Y: f32 = 4.0;
const ROW_HEIGHT: f32 = LIST_ORB_SIZE + 2.0 * ROW_PADDING_Y;
/// The least space between the name of a possible unique and its price.
const NAME_GAP: f32 = 12.0;
/// Under this many Divine or Chaos Orbs, an amount is too small to matter and isn't shown.
const SMALL_AMOUNT: f64 = 0.1;

/// What the price block shows.
#[derive(Debug, Clone, PartialEq)]
enum PriceView<'a> {
    /// The price of a unique, with the rates of the prices it is read in.
    Unique {
        unique: &'a UniquePrice,
        rates: Rates,
    },
    /// The price of a rare, magic or normal item, from its similar offers.
    Estimated(Estimate<'a>),
    /// A rare, magic or normal item, or a skill gem, priced from similar offers, before an
    /// estimate: what to do to get one.
    ToEstimate,
    /// The uniques an unidentified item can be.
    Candidates {
        candidates: &'a [Candidate<'a>],
        rates: Rates,
    },
    /// Why there is no price.
    Notice(Notice<'a>),
}

/// Why a price stands on too little to be sure of it, with the count it stands on; nothing is
/// said of a reliable price, which a price of the trade site can't promise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LowReliability {
    /// A unique on fewer than [`crate::price::MIN_OFFERS`] offers.
    Offers(u32),
    /// An estimate from fewer than [`MOST_COUNTED`] offers, the suspicious ones left out.
    SimilarOffers(usize),
}

/// Why the price of `view` has a low reliability, if it has.
fn low_reliability(view: &PriceView) -> Option<LowReliability> {
    match *view {
        PriceView::Unique { unique, .. } => unique
            .is_thin()
            .then_some(LowReliability::Offers(unique.price.quantity)),
        PriceView::Estimated(estimate) => (estimate.counted < MOST_COUNTED)
            .then_some(LowReliability::SimilarOffers(estimate.counted)),
        PriceView::ToEstimate | PriceView::Candidates { .. } | PriceView::Notice(_) => None,
    }
}

/// The range of the offers counted in `estimate`, written in one currency, as a row of a list
/// ([`list_currency`]) chosen by the estimate; none from one offer, nor when both ends are
/// written the same.
fn written_range(estimate: &Estimate) -> Option<WrittenRange> {
    let rates = estimate.reference.worth.rates;
    let currency = list_currency(estimate.exalted, rates);
    let (cheapest, abbreviation) = in_currency(estimate.cheapest, currency, rates);
    let (dearest, _) = in_currency(estimate.dearest, currency, rates);
    (cheapest != dearest).then_some(WrittenRange {
        cheapest,
        dearest,
        currency: abbreviation,
    })
}

/// What the line under the dashes of an item without estimate asks or says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EstimateHint {
    /// Search the offers: before the first search, the search block beats for it.
    Search,
    /// Check a stat that sets the item apart first.
    CheckStat,
    /// No offer found is paid in a currency with a price on enough units exchanged.
    UnpricedCurrencies,
}

impl EstimateHint {
    /// The line the hint writes.
    fn message(self) -> Message {
        match self {
            Self::Search => Message::SearchToEstimate,
            Self::CheckStat => Message::CheckToEstimate,
            Self::UnpricedCurrencies => Message::NoOfferCountedToEstimate,
        }
    }
}

/// The line under the dashes of an item without estimate, given the `checks` of its filters and why
/// it has `no_estimate`: an item priced by its stats ([`Item::is_priced_by_stats`]) is estimated
/// only from a search that compares some, so that it asks for one to be checked, and says nothing
/// when none can be (the offers of any item of its base would say nothing of its price); nothing
/// while its search runs, which the line would ask for; once searched, why no offer is counted, or
/// nothing when the offers block says it. Before a search, it asks for one exactly where the search
/// would estimate the item ([`crate::price::estimate::is_estimated_by_search`]), which the first
/// search started by the hotkey reads.
fn estimate_hint(
    is_priced_by_stats: bool,
    checks: StatChecks,
    no_estimate: NoEstimate,
) -> Option<EstimateHint> {
    if is_priced_by_stats {
        match checks {
            StatChecks::Checked => {}
            StatChecks::Unchecked => return Some(EstimateHint::CheckStat),
            StatChecks::NoneToCheck => return None,
        }
    }
    match no_estimate {
        NoEstimate::NotSearched => Some(EstimateHint::Search),
        NoEstimate::Searching | NoEstimate::NothingCounted => None,
        NoEstimate::UnpricedCurrencies => Some(EstimateHint::UnpricedCurrencies),
    }
}

/// Why the price block shows no price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Notice<'a> {
    /// The prices of the league are downloading; the league once it is known.
    PricesDownloading(Option<&'a str>),
    /// No price of the league, and the price database can't be read for this reason.
    PricesUnavailable(Failure),
    FrenchNamesDownloading,
    /// Missing from the complete prices of the league.
    NoPriceFound(&'a str),
}

impl Notice<'_> {
    /// The line it writes.
    fn text(self, i18n: &Translator) -> String {
        match self {
            Self::PricesDownloading(Some(league)) => i18n.prices_downloading(league),
            Self::PricesDownloading(None) => i18n.text(Message::PricesDownloadingNoLeague),
            Self::PricesUnavailable(failure) => i18n.prices_unavailable(failure),
            Self::FrenchNamesDownloading => i18n.text(Message::FrenchNamesDownloading),
            Self::NoPriceFound(league) => i18n.no_price_found(league),
        }
    }
}

/// The league shown: its name, once it is known, and where its prices stand.
#[derive(Debug, Clone, Copy)]
pub struct ShownLeague<'a> {
    pub name: Option<&'a str>,
    pub prices: PricesState,
}

/// Why a fixed-name item without a price, for the reason `no_price`, shows none in the `league`
/// shown; `None` for an item that has no fixed price.
fn notice(no_price: NoFixedPrice, league: ShownLeague<'_>) -> Option<Notice<'_>> {
    let ShownLeague { name, prices } = league;
    let downloading = match prices {
        PricesState::Unavailable(failure) => Notice::PricesUnavailable(failure),
        PricesState::Downloading { .. } | PricesState::Known { .. } => {
            Notice::PricesDownloading(name)
        }
    };
    match no_price {
        NoFixedPrice::NotFixedName => None,
        NoFixedPrice::NamesUnknown => Some(Notice::FrenchNamesDownloading),
        NoFixedPrice::PricesUnknown => Some(downloading),
        NoFixedPrice::NotPriced => Some(match (prices, name) {
            // Complete prices: the item isn't in them.
            (PricesState::Known { .. }, Some(league)) => Notice::NoPriceFound(league),
            // Its category may still come.
            _ => downloading,
        }),
    }
}

/// The line that says why a fixed-name item has no price in the `league` shown, for the reason
/// `no_price`; `None` for an item that has no fixed price.
pub(super) fn no_price_line(
    i18n: &Translator,
    no_price: NoFixedPrice,
    league: ShownLeague<'_>,
) -> Option<String> {
    notice(no_price, league).map(|notice| notice.text(i18n))
}

/// What the block shows for the `price` of a unique, or else the `estimate` of the item, given
/// the prices of the `league` shown.
fn view<'a>(
    price: &'a Result<(FoundUnique<'a>, Rates), NoFixedPrice>,
    estimate: Option<Estimate<'a>>,
    league: ShownLeague<'a>,
) -> PriceView<'a> {
    match price {
        &Ok((FoundUnique::Known(unique), rates)) => PriceView::Unique { unique, rates },
        Ok((FoundUnique::OneOf(candidates), rates)) => PriceView::Candidates {
            candidates,
            rates: *rates,
        },
        Err(no_price) => match (notice(*no_price, league), estimate) {
            (Some(notice), _) => PriceView::Notice(notice),
            (None, Some(estimate)) => PriceView::Estimated(estimate),
            (None, None) => PriceView::ToEstimate,
        },
    }
}

/// The block of an item that isn't a currency: the price of a unique, or why it has none; for
/// another item, its estimate from its similar offers, or else what to do to get one.
pub struct PriceBlock<'a> {
    pub item: &'a Item,
    /// The price of a unique with the rates of its prices, or why the item has none.
    pub price: Result<(FoundUnique<'a>, Rates), NoFixedPrice>,
    /// The estimated price of an item without a fixed price, from its similar offers, or why
    /// it has none.
    pub estimate: Result<Estimate<'a>, NoEstimate>,
    /// Whether the filters of the item, as the player left them, compare its stats.
    pub checks: StatChecks,
    pub league: ShownLeague<'a>,
    pub i18n: &'a Translator,
}

impl PriceBlock<'_> {
    /// The line under the dashes of an item without estimate ([`estimate_hint`]).
    fn estimate_hint(&self) -> Option<EstimateHint> {
        let Err(no_estimate) = self.estimate else {
            return None;
        };
        estimate_hint(self.item.is_priced_by_stats(), self.checks, no_estimate)
    }

    /// Draws the block, the whole width of `ui`.
    pub fn show(self, ui: &mut Ui) {
        let view = view(&self.price, self.estimate.ok(), self.league);
        Frame::NONE
            .fill(color::BAND_A)
            .inner_margin(vec2(size::BAND_PADDING, PADDING_Y))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                self.title_row(ui, &view);
                ui.add_space(TITLE_GAP);
                match view {
                    PriceView::Unique { unique, rates } => self.unique(ui, unique, rates),
                    PriceView::Estimated(estimate) => self.estimated(ui, estimate),
                    PriceView::ToEstimate => self.to_estimate(ui),
                    PriceView::Candidates { candidates, rates } => {
                        self.candidates(ui, candidates, rates);
                    }
                    PriceView::Notice(notice) => message(ui, &notice.text(self.i18n), color::TEXT),
                }
            });
    }

    /// The title, and on its right the offers of a unique or of an estimate; under it, why the
    /// price has a low reliability.
    fn title_row(&self, ui: &mut Ui, view: &PriceView) {
        let title = match view {
            PriceView::Estimated(_) | PriceView::ToEstimate => Message::EstimatedPriceLabel,
            PriceView::Unique { .. } | PriceView::Candidates { .. } | PriceView::Notice(_) => {
                Message::PriceLabel
            }
        };
        let caption = match *view {
            PriceView::Unique { unique, .. } => Some(self.i18n.offers(unique.price.quantity)),
            PriceView::Estimated(estimate) => Some(self.i18n.similar(estimate.total)),
            PriceView::ToEstimate | PriceView::Candidates { .. } | PriceView::Notice(_) => None,
        };
        ui.horizontal(|ui| {
            widgets::small_title(ui, &self.i18n.text(title), color::WEAK);
            if let Some(caption) = caption {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(caption).font(text::tag()).color(color::WEAK));
                });
            }
        });
        if let Some(reliability) = low_reliability(view) {
            let i18n = self.i18n;
            let reason = match reliability {
                LowReliability::Offers(count) => i18n.low_reliability_offers(count),
                LowReliability::SimilarOffers(counted) => i18n.low_reliability_similar(counted),
            };
            ui.add_space(size::TITLE_LINE_GAP);
            ui.add(
                Label::new(
                    RichText::new(reason)
                        .font(text::small())
                        .color(color::WARNING),
                )
                .wrap(),
            );
        }
    }

    /// The price of `unique` in the three currencies, then its trend.
    fn unique(&self, ui: &mut Ui, unique: &UniquePrice, rates: Rates) {
        amounts(ui, unique.price.exalted, rates, self.i18n);
        if let Some(trend) = unique.price.trend() {
            let direction = trend.direction();
            let tint = match direction {
                Direction::Rise => color::RISE,
                Direction::Fall => color::FALL,
                Direction::Stable => color::WEAK,
            };
            let text = self
                .i18n
                .trend(direction, format::percent(trend.change), trend.days);
            ui.add_space(LINE_GAP);
            line(ui, &text, tint);
        }
    }

    /// The estimated price in the three currencies, then how it is made, with the range of its
    /// offers.
    fn estimated(&self, ui: &mut Ui, estimate: Estimate) {
        amounts(
            ui,
            estimate.exalted,
            estimate.reference.worth.rates,
            self.i18n,
        );
        let counted = estimate.counted;
        let range = written_range(&estimate);
        let note = if counted == MOST_COUNTED {
            self.i18n
                .estimate_median_cheapest(counted, estimate.searched_catalyst, range.as_ref())
        } else {
            self.i18n
                .estimate_median(counted, estimate.searched_catalyst, range.as_ref())
        };
        ui.add_space(LINE_GAP);
        line(ui, &note, color::WEAK);
    }

    /// Faint dashes where the estimate will go, then what to do to get one, or why the search
    /// gave none.
    fn to_estimate(&self, ui: &mut Ui) {
        pending_amounts(ui);
        if let Some(hint) = self.estimate_hint() {
            ui.add_space(LINE_GAP);
            line(ui, &self.i18n.text(hint.message()), color::WEAK);
        }
    }

    /// The uniques an unidentified item can be, each with its price in its own currency and the
    /// tooltip of its orb ([`orb_tooltip`]); a name too long is cut with "…", and shown whole
    /// under the pointer.
    fn candidates(&self, ui: &mut Ui, candidates: &[Candidate], rates: Rates) {
        message(ui, &self.i18n.text(Message::IdentifyToPrice), color::TEXT);
        ui.add_space(LINE_GAP);
        line(ui, &self.i18n.text(Message::PossibleUniques), color::WEAK);
        ui.add_space(LIST_GAP);
        let language = self.item.language();
        for (index, candidate) in candidates.iter().enumerate() {
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
            // The rows go to the edges of the band.
            let row = rect.expand2(vec2(size::BAND_PADDING, 0.0));
            if index % 2 == 0 {
                ui.painter().rect_filled(row, 0.0, color::ROW_VEIL);
            }
            let listed = candidate
                .price
                .map(|unique| list_price(unique.price.exalted, rates));
            let currency = listed.as_ref().map(|&(_, currency)| currency);
            let price = self.candidate_price(ui, rect, listed);
            let is_price_hovered = currency.is_some_and(|currency| {
                let id = response.id.with("price");
                orb_tooltip(
                    ui.interact(price, id, Sense::hover()),
                    currency,
                    rates,
                    self.i18n,
                )
                .hovered()
            });
            let name = &candidate.names.of(language).name;
            let name_width = (rect.width() - price.width() - NAME_GAP).max(0.0);
            let galley = widgets::truncated_line(ui, name.as_str(), text::body(), name_width);
            let cut = galley.elided;
            let top = rect.center().y - galley.size().y / 2.0;
            ui.painter()
                .galley(pos2(rect.left(), top), galley, color::UNIQUE);
            // Not over the price, which has a tooltip of its own.
            if cut && !is_price_hovered {
                response.on_hover_text(name.as_str());
            }
        }
    }

    /// Draws the price of a possible unique at the right of its `row`, as [`list_price`] writes
    /// it, or that it has no offers; the part of the row it takes, the whole height of the row.
    fn candidate_price(&self, ui: &Ui, row: Rect, listed: Option<(String, Orb)>) -> Rect {
        let painter = ui.painter();
        let Some((amount, currency)) = listed else {
            let label = self.i18n.text(Message::NoOffers);
            let galley = widgets::text_line(ui, label, text::tag());
            let size = galley.size();
            painter.galley(
                pos2(row.right() - size.x, row.center().y - size.y / 2.0),
                galley,
                color::WEAK,
            );
            return price_part(row, size.x);
        };
        let orb_rect = Rect::from_center_size(
            pos2(row.right() - LIST_ORB_SIZE / 2.0, row.center().y),
            Vec2::splat(LIST_ORB_SIZE),
        );
        orb(currency, LIST_ORB_SIZE).paint_at(ui, orb_rect);
        let galley = widgets::text_line(ui, amount, text::list_amount());
        let size = galley.size();
        let left = orb_rect.left() - LIST_ORB_GAP - size.x;
        painter.galley(
            pos2(left, row.center().y - size.y / 2.0),
            galley,
            color::TEXT,
        );
        price_part(row, row.right() - left)
    }
}

/// The amounts in the three currencies, side by side, each with its orb, a third of the width
/// each, and its tooltip ([`orb_tooltip`]). An amount too small to matter is left out, and the
/// currencies after it move to the left.
fn amounts(ui: &mut Ui, exalted: f64, rates: Rates, i18n: &Translator) {
    let width = ui.available_width() / 3.0;
    ui.horizontal(|ui| {
        for currency in Orb::ALL {
            let Some((amount, _)) = shown_amount(exalted, currency, rates) else {
                continue;
            };
            let amount = RichText::new(amount).color(color::TEXT);
            let shown = amount_cell(ui, width, orb(currency, ORB_SIZE), amount);
            orb_tooltip(shown, currency, rates, i18n);
        }
    });
}

/// Where the amounts of an estimate will go: each orb faint, a dash in place of its amount.
fn pending_amounts(ui: &mut Ui) {
    let width = ui.available_width() / 3.0;
    let faded = Color32::from_white_alpha(PENDING_ORB_ALPHA);
    ui.horizontal(|ui| {
        for currency in Orb::ALL {
            let icon = orb(currency, ORB_SIZE).tint(faded);
            amount_cell(ui, width, icon, RichText::new("—").color(color::FAINT));
        }
    });
}

/// An `orb` and its `amount`, in the font of the prices, in a cell `width` across, whatever the
/// length of the amount; the part they take.
fn amount_cell(ui: &mut Ui, width: f32, orb: Image, amount: RichText) -> Response {
    ui.allocate_ui_with_layout(
        vec2(width, ORB_SIZE),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_min_width(width);
            ui.spacing_mut().item_spacing.x = ORB_GAP;
            let icon = ui.add(orb);
            let amount = ui.label(amount.font(text::price()));
            icon.union(amount)
        },
    )
    .inner
}

/// `exalted` Exalted Orbs in `currency`, written as [`in_currency`] does, when worth showing:
/// always in Exalted Orbs, the smallest currency; in Divine or Chaos Orbs, when the amount as
/// written, rounded to two decimals, reaches [`SMALL_AMOUNT`].
fn shown_amount(exalted: f64, currency: Orb, rates: Rates) -> Option<(String, &'static str)> {
    let written = (rates.amount_in(currency, exalted) * 100.0).round() / 100.0;
    (currency == Orb::Exalted || written >= SMALL_AMOUNT)
        .then(|| in_currency(exalted, currency, rates))
}

/// `exalted` Exalted Orbs in `currency`, written, with the abbreviation of the currency, the
/// same in every language.
fn in_currency(exalted: f64, currency: Orb, rates: Rates) -> (String, &'static str) {
    (
        format::amount(rates.amount_in(currency, exalted), currency),
        format::orb(currency),
    )
}

/// The part of a `row` of a list its price takes, `width` across on its right.
fn price_part(row: Rect, width: f32) -> Rect {
    Rect::from_min_max(pos2(row.right() - width, row.top()), row.max)
}

/// The price of a row of a list, in one currency ([`list_currency`]).
fn list_price(exalted: f64, rates: Rates) -> (String, Orb) {
    let currency = list_currency(exalted, rates);
    (in_currency(exalted, currency, rates).0, currency)
}

/// The one currency of `exalted` Exalted Orbs in a list or a range: Divine Orbs from one
/// Divine Orb, Exalted Orbs under it.
fn list_currency(exalted: f64, rates: Rates) -> Orb {
    if exalted >= rates.divine {
        Orb::Divine
    } else {
        Orb::Exalted
    }
}

/// A line under the amounts, in `tint`.
fn line(ui: &mut Ui, text: &str, tint: Color32) {
    ui.add(Label::new(RichText::new(text).font(text::item_line()).color(tint)).wrap());
}

/// A message in place of the price, in `tint`.
fn message(ui: &mut Ui, text: &str, tint: Color32) {
    ui.add(Label::new(RichText::new(text).font(text::message()).color(tint)).wrap());
}

#[cfg(test)]
mod tests;
