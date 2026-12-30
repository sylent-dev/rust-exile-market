//! The title row of the offers block: its label, the line under it and the count of the offers,
//! the action block in its corner (search, search again, the countdown, the spinner), and
//! what to do after a failed search, its words that open the bug report a link.

use std::sync::Arc;
use std::time::Duration;

use egui::emath::easing;
use egui::text::LayoutJob;
use egui::{
    Color32, CursorIcon, Galley, Rect, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::{
    HEAD_GAP, HOVER_TIME, List, OffersAction, OffersBlock, PADDING_Y, SearchHelp, TITLE_GAP, band,
    label, overshoot,
};
use crate::i18n::{Linked, Message, Translator};
use crate::search_gate::{SearchGate, is_long_wait};
use crate::trade::search::{Failure, WaitCause};
use crate::ui::theme::{color, size, text};
use crate::ui::{icons, widgets};

/// The title row, and the square action block in its corner: search, wait, search again.
const HEAD_HEIGHT: f32 = 48.0;
const BLOCK_SIZE: f32 = HEAD_HEIGHT;

/// The space between the count and the action block, and before the count.
const COUNT_GAP: f32 = 12.0;

/// The space between the number of the countdown and its unit under it.
const COUNTDOWN_GAP: f32 = 2.0;

/// The icons of the search and refresh blocks.
const SEARCH_ICON: f32 = 22.0;
const REFRESH_ICON: f32 = 18.0;

/// The growth of the icons under the pointer, and the quarter turn of the refresh icon.
const SEARCH_GROWTH: f32 = 0.15;
const REFRESH_GROWTH: f32 = 0.12;

/// The beats of the search block where the first search of the item is asked for (the mock-up
/// section "Call to estimate (22n)"): from a while after the item is copied, so that the eye has
/// found the window, a ring of the white of the block spreads around it and fades, a few times.
const BEAT_DELAY: Duration = Duration::from_millis(300);
const BEAT_TIME: Duration = Duration::from_millis(700);
const BEATS: u32 = 2;
/// How far the ring spreads, and how much of its white it starts with.
const RING_SPREAD: f32 = 12.0;
const RING_OPACITY: f32 = 0.6;

/// Where the beats of the search block are, some time after the item was copied.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Beat {
    /// Not yet: the first beat comes after this time.
    Before(Duration),
    /// A beat, this far through it, from 0 to 1.
    Ring(f32),
    Over,
}

/// The beat of the search block `since_copy` after the item was copied.
fn beat(since_copy: Duration) -> Beat {
    let Some(beating) = since_copy.checked_sub(BEAT_DELAY) else {
        return Beat::Before(BEAT_DELAY.saturating_sub(since_copy));
    };
    if beating >= BEAT_TIME * BEATS {
        return Beat::Over;
    }
    let through = beating.as_secs_f32() / BEAT_TIME.as_secs_f32();
    Beat::Ring(through.fract())
}

/// The action block of the band.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Block {
    /// The first search of the item.
    Search,
    /// Search again.
    Again,
    /// The time left before the next search; `None` once it is over while an answer is
    /// awaited.
    Waiting(Option<Duration>),
    /// The search is sent: the spinner, until its answer.
    Searching,
}

/// The block of a band whose action is `ready` once the `wait` is over and no answer is awaited
/// (`is_busy`, [`SearchGate::is_busy`]).
pub(super) fn block(ready: Block, wait: Duration, is_busy: bool) -> Block {
    if !wait.is_zero() {
        Block::Waiting(Some(wait))
    } else if is_busy {
        Block::Waiting(None)
    } else {
        ready
    }
}

/// The title row of the offers.
pub(super) struct Head {
    /// Under the label: the age of the offers, or what happens before they show.
    line: String,
    line_color: Color32,
    count: Option<String>,
    block: Block,
}

impl Head {
    /// The title row before the offers show, without a count: `line` under the label, in
    /// its color, and the action `block` in the corner.
    pub(super) fn of((line, line_color): (String, Color32), block: Block) -> Self {
        Self {
            line,
            line_color,
            count: None,
            block,
        }
    }
}

/// Paints the countdown of `wait` in the middle of `rect`, the waiting block: its number
/// over its unit in capitals, each on a line as high as its font, both in the weak color of
/// a block that takes no click. Each digit has a cell as wide as the widest one, so that the
/// number doesn't move sideways as it counts down: the "1" of the font is narrower.
fn paint_countdown(ui: &Ui, i18n: &Translator, rect: Rect, wait: Duration) {
    let (number, unit) = i18n.countdown(wait);
    let (number_font, unit_font) = (text::countdown_number(), text::countdown_unit());
    let (number_height, unit_height) = (number_font.size, unit_font.size);
    let top = rect.center().y - (number_height + COUNTDOWN_GAP + unit_height) / 2.0;
    // In the middle of a line `height` high, around `center`.
    let paint = |galley: Arc<Galley>, center: f32, line_top: f32, height: f32| {
        let size = galley.size();
        let at = pos2(center - size.x / 2.0, line_top + (height - size.y) / 2.0);
        ui.painter().galley(at, galley, color::WEAK);
    };
    let digit_line = |digit: char| widgets::text_line(ui, digit, number_font.clone());
    let cell = ('0'..='9')
        .map(|digit| digit_line(digit).size().x)
        .fold(0.0, f32::max);
    let digits = number.to_string();
    #[expect(clippy::cast_precision_loss, reason = "four digits at most")]
    let left = rect.center().x - cell * digits.len() as f32 / 2.0;
    let mut center = left + cell / 2.0;
    for digit in digits.chars() {
        paint(digit_line(digit), center, top, number_height);
        center += cell;
    }
    let unit = widgets::spaced_line(
        ui,
        unit.to_uppercase(),
        unit_font,
        text::COUNTDOWN_UNIT_LETTER_SPACING,
    );
    let unit_top = top + number_height + COUNTDOWN_GAP;
    paint(unit, rect.center().x, unit_top, unit_height);
}

/// The line of the title row after a search that failed for `failure`, and what to do under the
/// row, with what the block over the offers has (`help`): nothing when trying again is enough.
pub(super) fn failure_lines(
    i18n: &Translator,
    failure: Failure,
    help: SearchHelp,
) -> ((String, Color32), Option<Linked>) {
    let line = i18n.text(failure_message(failure));
    match failure {
        Failure::Unreachable => ((line, color::WEAK), None),
        Failure::Refused => {
            let hint = match help {
                SearchHelp::FiltersAndLink => i18n.offers_refused_hint(),
                SearchHelp::Link | SearchHelp::Nothing => i18n.offers_report_hint(),
            };
            ((line, color::WARNING), Some(hint))
        }
        // The offers are in the browser; nothing to report.
        Failure::AccountNeeded => {
            let hint = i18n.text(match help {
                SearchHelp::FiltersAndLink | SearchHelp::Link => Message::OffersAccountHint,
                SearchHelp::Nothing => Message::OffersSearchesWithoutAccount,
            });
            ((line, color::WARNING), Some(Linked::without_link(hint)))
        }
        Failure::Unreadable => ((line, color::WARNING), Some(i18n.offers_unreadable_hint())),
    }
}

/// The line of the title row while nothing may be sent for `cause`, `wait` left, and what to
/// do under the row; none once the wait is over, the line before a search showing again
/// ([`search_hint`]).
pub(super) fn limited_lines(
    i18n: &Translator,
    cause: WaitCause,
    wait: Duration,
) -> Option<((String, Color32), Option<Linked>)> {
    if wait.is_zero() {
        return None;
    }
    Some(match cause {
        WaitCause::Limits | WaitCause::TooManyRequests => (limit_line(i18n, wait), None),
        WaitCause::Forbidden => (
            (i18n.offers_forbidden(wait), color::WARNING),
            Some(i18n.offers_report_hint()),
        ),
    })
}

/// The line of a long `wait` before the next search, in its color, whatever asked it: when to
/// come back; none for a wait that isn't long ([`is_long_wait`]).
pub(super) fn long_wait_line(i18n: &Translator, wait: Duration) -> Option<(String, Color32)> {
    is_long_wait(wait).then(|| limit_line(i18n, wait))
}

/// The line of a limit of the trade site, in its color: the next search in `wait`.
fn limit_line(i18n: &Translator, wait: Duration) -> (String, Color32) {
    (i18n.offers_limit(wait), color::WARNING)
}

/// The line of the title row before a search, in its color, `wait` left before it may leave:
/// one search per click; or, while the price-check hotkey that would search by itself
/// (`hotkey_searches`) leaves the searches to a click (`gate`), what happened and what to
/// do, since the search block looks ready and the player expects the hotkey to search
/// (`specs.md`, The first search started by the hotkey). A long wait tells its own line
/// first ([`long_wait_line`]).
pub(super) fn search_hint(
    i18n: &Translator,
    gate: &SearchGate,
    wait: Duration,
    hotkey_searches: bool,
) -> (String, Color32) {
    if let Some(line) = long_wait_line(i18n, wait) {
        return line;
    }
    let message = if hotkey_searches && gate.left_to_a_click() {
        Message::OffersLeftToClick
    } else {
        Message::OffersSearchHint
    };
    (i18n.text(message), color::FAINT)
}

/// The line of the title row, in its color, while the offers of a search made `age` ago aren't kept
/// with the estimate they gave, `wait` left before the next one: how old it is, and how to see its
/// offers. A long wait tells its own line first ([`long_wait_line`]).
pub(super) fn forgotten_line(
    i18n: &Translator,
    wait: Duration,
    age: Duration,
) -> (String, Color32) {
    long_wait_line(i18n, wait)
        .unwrap_or_else(|| (i18n.offers_forgotten(&i18n.age(age)), color::FAINT))
}

/// What a search, or the fetch of its next offers, that failed for `failure` says.
pub(super) fn failure_message(failure: Failure) -> Message {
    match failure {
        Failure::Unreachable => Message::OffersUnreachable,
        Failure::Refused => Message::OffersRefused,
        Failure::AccountNeeded => Message::OffersAccount,
        Failure::Unreadable => Message::OffersUnreadable,
    }
}

/// What to do after a failed search, wrapped at `width`, in the window that has the bug
/// report: its words that open the report are in the color of the text, underlined under the
/// pointer and with the tooltip `tooltip`. Whether they were clicked.
fn linked_hint(ui: &mut Ui, hint: &Linked, width: f32, tooltip: &str) -> bool {
    let galley = linked_galley(ui, hint, width);
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), galley.size().y), Sense::hover());
    let origin = pos2(rect.left() + size::BAND_PADDING, rect.top());
    let words = hint.text.get(hint.link.clone()).unwrap_or_default();
    let mut clicked = false;
    let mut lit = false;
    let id = ui.make_persistent_id("report-link");
    let rects: Vec<Rect> = link_rects(&galley, hint)
        .into_iter()
        .map(|part| part.translate(origin.to_vec2()))
        .collect();
    for (index, part) in rects.iter().enumerate() {
        // One stop of the keyboard for the whole link, on its first part.
        let sense = if index == 0 {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let response = ui.interact(*part, id.with(index), sense);
        if index == 0 {
            response.widget_info(|| WidgetInfo::labeled(Role::Link, true, words));
        }
        let response = response.on_hover_text(tooltip);
        lit |= widgets::is_hovered_or_focused(&response);
        clicked |= response.clicked();
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
    }
    let painter = ui.painter();
    painter.galley(origin, galley, color::WEAK);
    if lit {
        for part in &rects {
            painter.hline(part.x_range(), part.bottom(), Stroke::new(1.0, color::TEXT));
        }
    }
    clicked
}

/// The hint laid out at `width`: in the weak color, the words of its link in the color of the
/// text.
fn linked_galley(ui: &Ui, hint: &Linked, width: f32) -> Arc<Galley> {
    let font = text::item_line();
    let mut job = LayoutJob::default();
    let text = hint.text.as_str();
    let (start, end) = (hint.link.start, hint.link.end);
    for (part, tint) in [
        (text.get(..start), color::WEAK),
        (text.get(start..end), color::TEXT),
        (text.get(end..), color::WEAK),
    ] {
        if let Some(part) = part.filter(|part| !part.is_empty()) {
            widgets::append(&mut job, part, &font, tint);
        }
    }
    job.wrap.max_width = width;
    ui.painter().layout_job(job)
}

/// Where the words of the link of `hint` are in its `galley`, one rectangle per row they
/// are on (the words wrap like the rest of the sentence). The glyphs are counted as the
/// characters of the text, as `Galley::layout_from_cursor` of epaint counts them: a row keeps
/// the space it breaks at, and a newline has no glyph. To check again when egui changes.
fn link_rects(galley: &Galley, hint: &Linked) -> Vec<Rect> {
    let first = hint
        .text
        .get(..hint.link.start)
        .unwrap_or_default()
        .chars()
        .count();
    let last = first
        + hint
            .text
            .get(hint.link.clone())
            .unwrap_or_default()
            .chars()
            .count();
    let mut rects = Vec::new();
    let mut index = 0;
    for row in &galley.rows {
        let mut part: Option<Rect> = None;
        for glyph in &row.row.glyphs {
            if (first..last).contains(&index) && !glyph.chr.is_whitespace() {
                let glyph_rect = glyph.logical_rect().translate(row.pos.to_vec2());
                part = Some(part.map_or(glyph_rect, |part| part.union(glyph_rect)));
            }
            index += 1;
        }
        if row.ends_with_newline {
            index += 1;
        }
        rects.extend(part);
    }
    rects
}

impl OffersBlock<'_> {
    /// Until the offers show, the band is only the title row, its `head`; after a search that
    /// failed, what to do under the row (`hint`).
    pub(super) fn title_row(
        &self,
        ui: &mut Ui,
        head: &Head,
        hint: Option<&Linked>,
    ) -> Option<OffersAction> {
        let mut action = None;
        band(ui, |ui, width| {
            if self.head(ui, head) {
                action = Some(OffersAction::Search);
            }
            if let Some(hint) = hint {
                ui.add_space(HEAD_GAP);
                if self.failure_hint(ui, hint, width) {
                    action = Some(OffersAction::ReportBug);
                }
                ui.add_space(PADDING_Y);
            }
        });
        action
    }

    /// What to do after a failed search, `hint`, wrapped at `width`: its words that open the
    /// bug report, when it has some, are a link in the window that has the report, plain
    /// elsewhere. Whether they were clicked.
    fn failure_hint(&self, ui: &mut Ui, hint: &Linked, width: f32) -> bool {
        if self.has_bug_report && !hint.link.is_empty() {
            linked_hint(ui, hint, width, &self.i18n.text(Message::BugReportTooltip))
        } else {
            let galley = widgets::wrapped_line(ui, &hint.text, text::item_line(), width);
            widgets::text_row(ui, galley, size::BAND_PADDING, color::WEAK);
            false
        }
    }

    /// The title row of the results: when the search was sent, `age` ago, the count of the
    /// offers shown out of all found, and the block to search again once `wait` is over.
    pub(super) fn results_head(&self, list: &List, wait: Duration, age: Duration) -> Head {
        let i18n = self.i18n;
        Head {
            line: i18n.offers_searched(&i18n.age(age)),
            line_color: color::FAINT,
            count: results_count(i18n, list),
            block: block(Block::Again, wait, self.gate.is_busy()),
        }
    }

    /// The label and the line under it, the count on the right, then the action block in
    /// the top right corner; whether the block was clicked. A line too long for its place is
    /// cut, and told whole by its tooltip.
    pub(super) fn head(&self, ui: &mut Ui, head: &Head) -> bool {
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), HEAD_HEIGHT), Sense::hover());
        let left = rect.left() + size::BAND_PADDING;
        let block_rect = Rect::from_min_max(
            pos2(rect.right() - BLOCK_SIZE, rect.top()),
            rect.right_bottom(),
        );
        let mut line_right = block_rect.left() - COUNT_GAP;
        if let Some(count) = &head.count {
            let galley = widgets::text_line(ui, count.as_str(), text::tag());
            let size = galley.size();
            line_right -= size.x + COUNT_GAP;
            ui.painter().galley(
                pos2(
                    block_rect.left() - COUNT_GAP - size.x,
                    rect.center().y - size.y / 2.0,
                ),
                galley,
                color::WEAK,
            );
        }
        let label = label(ui, self.i18n);
        // Cut with "…" in a window too narrow for it, and then whole under the pointer.
        let line = widgets::truncated_line(
            ui,
            head.line.as_str(),
            text::small(),
            (line_right - left).max(0.0),
        );
        let top = rect.center().y - (label.size().y + TITLE_GAP + line.size().y) / 2.0;
        let line_rect =
            Rect::from_min_size(pos2(left, top + label.size().y + TITLE_GAP), line.size());
        if line.elided {
            ui.interact(line_rect, ui.scope_id().with("offers-line"), Sense::hover())
                .on_hover_text(head.line.as_str());
        }
        let painter = ui.painter();
        painter.galley(pos2(left, top), label.clone(), color::WEAK);
        painter.galley(line_rect.min, line, head.line_color);
        self.action_block(ui, block_rect, head.block)
    }

    /// Draws `block` in `rect`; whether it was clicked, and could be.
    fn action_block(&self, ui: &mut Ui, rect: Rect, block: Block) -> bool {
        let i18n = self.i18n;
        let clickable = matches!(block, Block::Search | Block::Again);
        let sense = if clickable {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(rect, ui.scope_id().with("offers-block"), sense);
        let tooltip = match block {
            Block::Search => i18n.text(Message::OffersSearchTooltip),
            Block::Again => i18n.text(Message::OffersAgainTooltip),
            Block::Waiting(Some(wait)) => i18n.offers_next_search_tooltip(wait),
            Block::Waiting(None) | Block::Searching => i18n.text(Message::OffersBusyTooltip),
        };
        let hover = ui.ctx().animate_bool_with_time_and_easing(
            response.id.with("hover"),
            clickable && response.hovered(),
            HOVER_TIME,
            overshoot,
        );
        let painter = ui.painter();
        match block {
            Block::Search => {
                self.search_ring(ui, rect);
                let painter = ui.painter();
                painter.rect_filled(rect, 0.0, color::ACCENT);
                let size = SEARCH_ICON * (1.0 + SEARCH_GROWTH * hover);
                let square = Rect::from_center_size(rect.center(), Vec2::splat(size));
                icons::search(painter, square, color::ON_ACCENT);
            }
            Block::Again => {
                painter.rect_filled(rect, 0.0, color::ACCENT);
                let size = REFRESH_ICON * (1.0 + REFRESH_GROWTH * hover);
                let square = Rect::from_center_size(rect.center(), Vec2::splat(size));
                icons::refresh(painter, square, hover, color::ON_ACCENT);
            }
            Block::Searching => {
                painter.rect_filled(rect, 0.0, color::CONTROL);
                icons::spinner(painter, rect.center(), ui.input(|input| input.time));
                ui.ctx().request_repaint();
            }
            Block::Waiting(wait) => {
                painter.rect_filled(rect, 0.0, color::CONTROL);
                if let Some(wait) = wait {
                    paint_countdown(ui, i18n, rect, wait);
                }
            }
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Button, clickable, &tooltip));
        let response = response.on_hover_text(tooltip);
        clickable && response.on_hover_cursor(CursorIcon::PointingHand).clicked()
    }

    /// Where the first search of the item is asked for, the ring of a beat around the search
    /// block in `rect`, drawn under it, the window drawn again until the beats are over.
    fn search_ring(&self, ui: &Ui, rect: Rect) {
        match self.first_search_asked_since_copy.map_or(Beat::Over, beat) {
            Beat::Before(wait) => ui.ctx().request_repaint_after(wait),
            Beat::Ring(through) => {
                let spread = easing::cubic_out(through);
                let white = color::ACCENT.gamma_multiply(RING_OPACITY * (1.0 - spread));
                ui.painter()
                    .rect_filled(rect.expand(RING_SPREAD * spread), 0.0, white);
                ui.ctx().request_repaint();
            }
            Beat::Over => {}
        }
    }
}

/// The count of the offers of `list` on the right of its title: those shown out of all found,
/// "online" when every seller searched is; none when none was found.
pub(super) fn results_count(i18n: &Translator, list: &List) -> Option<String> {
    (list.total > 0).then(|| {
        i18n.offers_count(
            u64::try_from(list.rows.len()).unwrap_or(u64::MAX),
            list.total,
            list.sellers,
        )
    })
}

#[cfg(test)]
mod tests;
