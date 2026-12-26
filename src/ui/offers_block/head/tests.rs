use egui::Pos2;

use super::*;
use crate::item::Item;
use crate::language::Language;
use crate::offers_state::Offers;
use crate::roll_difference::CopiedLines;
use crate::trade::query::SearchKind;

#[test]
fn the_block_searches_only_once_the_wait_is_over_and_no_answer_is_awaited() {
    assert_eq!(block(Block::Again, Duration::ZERO, false), Block::Again);
    let eight = Duration::from_secs(8);
    assert_eq!(
        block(Block::Again, eight, false),
        Block::Waiting(Some(eight))
    );
    assert_eq!(
        block(Block::Again, eight, true),
        Block::Waiting(Some(eight)),
        "the countdown stays while more offers come"
    );
    assert_eq!(
        block(Block::Search, Duration::ZERO, true),
        Block::Waiting(None)
    );
}

#[test]
fn the_search_block_beats_twice_from_a_while_after_the_copy() {
    let at = Duration::from_millis;

    assert_eq!(beat(at(0)), Beat::Before(at(300)));
    assert_eq!(beat(at(100)), Beat::Before(at(200)));
    assert_eq!(beat(at(300)), Beat::Ring(0.0));
    assert_eq!(beat(at(650)), Beat::Ring(0.5));
    // The second beat.
    assert_eq!(beat(at(1000)), Beat::Ring(0.0));
    assert_eq!(beat(at(1350)), Beat::Ring(0.5));
    assert_eq!(beat(at(1700)), Beat::Over);
    assert_eq!(beat(Duration::from_secs(60)), Beat::Over);
}

/// The characters of `galley` inside each of `rects`, its spaces left out.
fn found_in(galley: &Galley, rects: &[Rect]) -> Vec<String> {
    rects
        .iter()
        .map(|rect| {
            galley
                .rows
                .iter()
                .flat_map(|row| {
                    row.row.glyphs.iter().filter_map(move |glyph| {
                        let at = glyph.logical_rect().translate(row.pos.to_vec2());
                        (rect.contains(at.center()) && !glyph.chr.is_whitespace())
                            .then_some(glyph.chr)
                    })
                })
                .collect()
        })
        .collect()
}

#[test]
fn the_link_of_a_hint_is_found_on_each_row_it_wraps_on() {
    let mut checked = 0;
    crate::ui::fixtures::run_frame(&context(), egui::RawInput::default(), |ui| {
        for language in Language::ALL {
            let i18n = Translator::new(language);
            // The link inside the sentence, after accented letters in French, and first
            // in a sentence of its own.
            for hint in [i18n.offers_refused_hint(), i18n.offers_unreadable_hint()] {
                let words: String = hint.text[hint.link.clone()]
                    .chars()
                    .filter(|chr| !chr.is_whitespace())
                    .collect();
                // Wide, the link on one row; narrow, its words on several rows (cut at
                // the hyphen of "signalez-le").
                for (width, rows) in [(1000.0, 1..=1), (40.0, 2..=3)] {
                    let galley = linked_galley(ui, &hint, width);
                    let found = found_in(&galley, &link_rects(&galley, &hint));
                    assert_eq!(found.concat(), words, "{hint:?} at {width}");
                    assert!(rows.contains(&found.len()), "{found:?} at {width}");
                    checked += 1;
                }
            }
        }
    });
    assert_eq!(checked, 8);
}

/// What the offers block of a test window reads: a bow copied, nothing searched yet.
struct Copied {
    item: Item,
    offers: Offers,
    lines: CopiedLines,
    i18n: Translator,
}

impl Copied {
    fn new(language: Language) -> Self {
        let text = include_str!("../../../item/test-items/en-rare-bow-fractured.txt");
        Self {
            item: Item::parse(&crate::item::CopiedItem::from_text(text).unwrap()).unwrap(),
            offers: Offers::default(),
            lines: CopiedLines::default(),
            i18n: Translator::new(language),
        }
    }

    /// Its offers block, in a window that has the bug report or not.
    fn block(&self, has_bug_report: bool) -> OffersBlock<'_> {
        OffersBlock {
            offers: &self.offers,
            kind: SearchKind::Items,
            reference: None,
            estimate_worth: None,
            item: &self.item,
            lines: &self.lines,
            has_bug_report,
            first_search_asked_since_copy: None,
            hotkey_searches: false,
            i18n: &self.i18n,
        }
    }
}

/// A context with the fonts of the application.
fn context() -> egui::Context {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    ctx
}

/// Draws the hint of a refused search, one frame per call, in a window that has the bug
/// report or not.
struct HintWindow {
    ctx: egui::Context,
    hint: Linked,
    has_bug_report: bool,
    copied: Copied,
}

impl HintWindow {
    const WIDTH: f32 = 300.0;

    fn new(has_bug_report: bool) -> Self {
        let copied = Copied::new(Language::English);
        let window = Self {
            ctx: context(),
            hint: copied.i18n.offers_refused_hint(),
            has_bug_report,
            copied,
        };
        window.frame(vec![]);
        window
    }

    /// One frame with `events`: whether the link was clicked, where the sentence starts
    /// and where its link is.
    fn frame(&self, events: Vec<egui::Event>) -> (bool, Pos2, Vec<Rect>) {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut drawn = (false, Pos2::ZERO, Vec::new());
        crate::ui::fixtures::run_frame(&self.ctx, input, |ui| {
            let origin = ui.cursor().min + vec2(size::BAND_PADDING, 0.0);
            let galley = linked_galley(ui, &self.hint, Self::WIDTH);
            let rects = link_rects(&galley, &self.hint)
                .into_iter()
                .map(|rect| rect.translate(origin.to_vec2()))
                .collect();
            let clicked = self.block().failure_hint(ui, &self.hint, Self::WIDTH);
            drawn = (clicked, origin, rects);
        });
        drawn
    }

    /// The height the hint takes, in one frame.
    fn height(&self) -> f32 {
        let mut height = 0.0;
        crate::ui::fixtures::run_frame(&self.ctx, egui::RawInput::default(), |ui| {
            let top = ui.cursor().min.y;
            let block = self.block();
            block.failure_hint(ui, &self.hint, Self::WIDTH);
            height = ui.cursor().min.y - top;
        });
        height
    }

    /// The block of the offers of the window, which draws the hint.
    fn block(&self) -> OffersBlock<'_> {
        self.copied.block(self.has_bug_report)
    }

    /// Whether a click at `at` clicked the link.
    fn click(&self, at: Pos2) -> bool {
        let [_, _, (clicked, ..)] =
            crate::ui::fixtures::click_frames(at).map(|events| self.frame(events));
        clicked
    }
}

#[test]
fn a_click_on_the_words_of_the_link_opens_the_bug_report() {
    let window = HintWindow::new(true);
    let (_, origin, rects) = window.frame(vec![]);

    assert!(window.click(rects[0].center()));
    // The start of the sentence isn't the link.
    assert!(!window.click(origin + vec2(4.0, 6.0)));
}

#[test]
fn in_the_window_over_the_game_the_words_are_no_link() {
    let window = HintWindow::new(false);
    let (_, _, rects) = window.frame(vec![]);

    assert!(!window.click(rects[0].center()));
}

#[test]
fn the_plain_hint_wraps_on_as_many_rows_as_the_linked_one() {
    let plain = HintWindow::new(false).height();

    assert_eq!(plain, HintWindow::new(true).height());
    // On several rows, so that the cut of the sentence is compared too.
    let window = HintWindow::new(false);
    let mut one_row = 0.0;
    crate::ui::fixtures::run_frame(&window.ctx, egui::RawInput::default(), |ui| {
        one_row = widgets::text_line(ui, "Report", text::item_line()).size().y;
    });
    assert!(plain > one_row, "{plain} for a row of {one_row}");
}

/// Draws the title row of the offers during a long wait, its yellow line in `language`, in a
/// window `width` wide: a frame per call, a tenth of a second after the last.
struct TitleRow {
    ctx: egui::Context,
    time: f64,
    width: f32,
    line: String,
    copied: Copied,
}

impl TitleRow {
    const WAIT: Duration = Duration::from_mins(28);

    fn new(language: Language, width: f32) -> Self {
        let copied = Copied::new(language);
        Self {
            ctx: context(),
            time: 0.0,
            width,
            line: copied.i18n.offers_limit(Self::WAIT),
            copied,
        }
    }

    /// One frame after `events`, and all it drew.
    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        self.time += 0.1;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(self.width, 400.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let waiting = Block::Waiting(Some(Self::WAIT));
        let head = Head::of((self.line.clone(), color::WARNING), waiting);
        crate::ui::fixtures::run_frame(&self.ctx, input, |ui| {
            self.copied.block(true).head(ui, &head);
        })
    }

    /// One frame after `events`: each time the line was drawn, where and whether cut.
    fn line(&mut self, events: Vec<egui::Event>) -> Vec<(Rect, bool)> {
        let output = self.frame(events);
        crate::ui::fixtures::drawn_text_shapes(&output.shapes)
            .into_iter()
            .filter(|shape| shape.galley.text() == self.line)
            .map(|shape| (shape.visual_bounding_rect(), shape.galley.elided))
            .collect()
    }

    /// Whether the line is cut each time it is drawn once the pointer has stayed over it
    /// for a second: in the row, then in its tooltip if it has one.
    fn cut_under_the_pointer(&mut self) -> Vec<bool> {
        let [(in_the_row, _)] = self.line(vec![])[..] else {
            panic!("the line, drawn once");
        };
        let mut drawn = self.line(vec![egui::Event::PointerMoved(in_the_row.center())]);
        for _ in 0..10 {
            drawn = self.line(vec![]);
        }
        drawn.into_iter().map(|(_, is_cut)| is_cut).collect()
    }
}

/// The mock-up section "The wait at the launch (22ag)", its two windows at the smallest width,
/// and the French line at the default one.
#[test]
fn a_line_of_the_title_row_cut_shows_whole_under_the_pointer() {
    let cut_under_the_pointer =
        |language, width| TitleRow::new(language, width).cut_under_the_pointer();

    // Cut in the row, whole in its tooltip.
    assert_eq!(
        cut_under_the_pointer(Language::French, 360.0),
        [true, false]
    );
    // A line that fits is whole in the row already: no tooltip repeats it.
    assert_eq!(cut_under_the_pointer(Language::French, 420.0), [false]);
    assert_eq!(cut_under_the_pointer(Language::English, 360.0), [false]);
}

/// The mock-up section "The countdown of the wait": 28 minutes left.
#[test]
fn the_countdown_is_a_number_over_its_unit_in_the_gray_of_the_waiting_block() {
    let width = 420.0;
    let output = TitleRow::new(Language::French, width).frame(vec![]);
    let drawn = |words: &str| {
        crate::ui::fixtures::drawn_text(&output.shapes, |text| text == words)
            .unwrap_or_else(|| panic!("{words} drawn"))
    };
    let (number, unit) = (drawn("28"), drawn("MIN"));

    // Not clickable: never the white of what is.
    assert_eq!(number.fallback_color, color::WEAK);
    assert_eq!(unit.fallback_color, color::WEAK);
    let (number, unit) = (number.visual_bounding_rect(), unit.visual_bounding_rect());
    assert!(number.bottom() <= unit.top(), "{number:?} over {unit:?}");
    // Both in the middle of the block, the square at the right end of the row.
    let block = Rect::from_min_size(Pos2::new(width - BLOCK_SIZE, 0.0), Vec2::splat(BLOCK_SIZE));
    for text in [number, unit] {
        assert!(
            (text.center().x - block.center().x).abs() <= 1.0,
            "{text:?}"
        );
    }
    let stack = number.union(unit);
    assert!(
        (stack.center().y - block.center().y).abs() <= 1.5,
        "{stack:?}"
    );
}
