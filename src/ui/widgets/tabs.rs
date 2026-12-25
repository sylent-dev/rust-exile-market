//! A row of tabs, on a band of its own under the title bar: their names, a white line under the
//! one shown (mock-up section "Settings in tabs (20e)", 10).

use egui::{CursorIcon, Id, Rangef, Rect, Role, Sense, Ui, WidgetInfo, lerp, pos2, vec2};

use super::{chosen_fill, resting_tint, slide, text_line};
use crate::ui::theme::{color, size, text};

/// The height of the band.
const HEIGHT: f32 = 35.0;
/// The space above the names, and under them, over the edge of what the tabs show.
const PADDING_TOP: f32 = 7.0;
const PADDING_BOTTOM: f32 = 9.0;
/// The space between two names.
const GAP: f32 = 20.0;
/// The thickness of the line under the tab shown.
const LINE: f32 = 2.0;

/// A tab for each of `names`, the one of `shown` in the color of the text over a white line as
/// wide as its name, the others in weak text, lighter under the pointer or with the focus of the
/// keyboard; the tab clicked, if another one. The line slides to it
/// ([`mark_place`](slide::mark_place)).
pub fn tabs(ui: &mut Ui, id: Id, names: &[&str], shown: usize) -> Option<usize> {
    let (band, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    ui.painter().rect_filled(band, 0.0, color::BAND_TABS);
    let middle = band.top() + (PADDING_TOP + HEIGHT - PADDING_BOTTOM) / 2.0;
    let mut left = band.left() + size::BAND_PADDING;
    let mut widths = Vec::with_capacity(names.len());
    let mut line_fill = color::ACCENT;
    let mut clicked = None;
    for (index, name) in names.iter().enumerate() {
        let galley = text_line(ui, *name, text::tab());
        let rect = Rect::from_min_size(pos2(left, band.top()), vec2(galley.size().x, HEIGHT));
        left = rect.right() + GAP;
        widths.push(rect.x_range());
        let response = ui.interact(rect, id.with(index), Sense::click());
        let is_shown = index == shown;
        response.widget_info(|| WidgetInfo::labeled(Role::Tab, true, *name));
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_selected(is_shown));
        let tint = if is_shown {
            line_fill = chosen_fill(&response);
            color::TEXT
        } else {
            resting_tint(&response)
        };
        let top = middle - galley.size().y / 2.0;
        ui.painter().galley(pos2(rect.left(), top), galley, tint);
        if !is_shown && response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            clicked = Some(index);
        }
    }
    let line = line_at(&widths, slide::mark_place(ui, id, shown));
    ui.painter().rect_filled(
        Rect::from_x_y_ranges(line, band.bottom() - LINE..=band.bottom()),
        0.0,
        line_fill,
    );
    clicked
}

/// How far the line reaches across at `place`, counted from 0 at the first tab: under the name
/// of a tab, whose left and right edges are in `names`, or between two on its way.
fn line_at(names: &[Rangef], place: f32) -> Rangef {
    let mut line = names.first().copied().unwrap_or(Rangef::NOTHING);
    // What is left to go from each tab to the next one: the whole way, a part of it, or none.
    let mut left_to_go = place;
    for next in names.iter().skip(1) {
        let way = left_to_go.clamp(0.0, 1.0);
        line = Rangef::new(
            lerp(line.min..=next.min, way),
            lerp(line.max..=next.max, way),
        );
        left_to_go -= 1.0;
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::fixtures::{click_frames, drawn_text, run_frame};

    const NAMES: [&str; 3] = ["General", "Search", "Market"];

    /// The tabs of [`NAMES`] drawn in `ctx` at `time`, the one of `shown` shown, with `events`:
    /// the tab clicked, and what the frame drew.
    fn drawn(
        ctx: &egui::Context,
        time: f64,
        shown: usize,
        events: Vec<egui::Event>,
    ) -> (Option<usize>, egui::FullOutput) {
        let input = egui::RawInput {
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut clicked = None;
        let output = run_frame(ctx, input, |ui| {
            clicked = tabs(ui, Id::NULL.with("tabs"), &NAMES, shown);
        });
        (clicked, output)
    }

    /// The left and right edges of the name of the tab `index` drawn in `output`.
    fn name(output: &egui::FullOutput, index: usize) -> Rangef {
        let text = drawn_text(&output.shapes, |text| text == NAMES[index]).expect("its name");
        Rangef::new(text.pos.x, text.pos.x + text.galley.size().x)
    }

    /// The left and right edges of the white line drawn in `output`.
    fn line(output: &egui::FullOutput) -> Rangef {
        let lines: Vec<Rangef> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == color::ACCENT => Some(rect.rect.x_range()),
                _ => None,
            })
            .collect();
        assert_eq!(lines.len(), 1, "one line: {lines:?}");
        lines[0]
    }

    fn installed() -> egui::Context {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        ctx
    }

    #[test]
    fn a_click_on_another_tab_tells_it_and_the_tab_shown_tells_nothing() {
        let ctx = installed();
        let (_, output) = drawn(&ctx, 0.0, 1, vec![]);
        let click = |index: usize| {
            let at = pos2(name(&output, index).center(), HEIGHT / 2.0);
            let [_, _, (clicked, _)] = click_frames(at).map(|events| drawn(&ctx, 0.0, 1, events));
            clicked
        };

        assert_eq!(click(0), Some(0));
        assert_eq!(click(1), None);
        assert_eq!(click(2), Some(2));
    }

    #[test]
    fn the_line_is_under_the_tab_shown_and_slides_to_the_one_clicked() {
        let ctx = installed();
        let (_, first) = drawn(&ctx, 0.0, 0, vec![]);
        assert_eq!(line(&first), name(&first, 0), "placed at once");

        // The tab clicked is shown from the next frame.
        let (_, leaving) = drawn(&ctx, 1.0, 1, vec![]);
        let (_, going) = drawn(&ctx, 1.05, 1, vec![]);
        let (_, arrived) = drawn(&ctx, 2.0, 1, vec![]);

        assert_eq!(line(&leaving), name(&first, 0));
        let between = line(&going);
        assert!(between.min > name(&first, 0).min && between.min < name(&first, 1).min);
        assert_eq!(line(&arrived), name(&first, 1));
    }

    #[test]
    fn the_line_goes_from_a_name_to_the_next_with_their_widths() {
        let names = [
            Rangef::new(10.0, 50.0),
            Rangef::new(70.0, 90.0),
            Rangef::new(110.0, 190.0),
        ];

        assert_eq!(line_at(&names, 0.0), names[0]);
        assert_eq!(line_at(&names, 0.5), Rangef::new(40.0, 70.0));
        assert_eq!(line_at(&names, 1.0), names[1]);
        assert_eq!(line_at(&names, 1.5), Rangef::new(90.0, 140.0));
        assert_eq!(line_at(&names, 2.0), names[2]);
    }

    #[test]
    fn a_screen_reader_says_a_tab_selected_or_not() {
        let ctx = installed();
        ctx.enable_accesskit();

        let (_, output) = drawn(&ctx, 0.0, 1, vec![]);

        let update = output
            .platform_output
            .accesskit_update
            .expect("the accessibility tree");
        let selected = NAMES.map(|name| {
            let tab = update
                .nodes
                .iter()
                .map(|(_, node)| node)
                .find(|node| node.role() == Role::Tab && node.label() == Some(name));
            tab.and_then(egui::accesskit::Node::is_selected)
        });
        assert_eq!(selected, [Some(false), Some(true), Some(false)]);
    }
}
