//! A row of tabs, on a band of its own under the title bar: their names, a white mark under the
//! one shown (mock-up section "Settings in tabs (20e)", 10).

use egui::{
    CursorIcon, Id, Rangef, Rect, Role, Sense, Ui, UiBuilder, WidgetInfo, lerp, pos2, vec2,
};

use super::{chosen_fill, resting_tint, slide, text_line};
use crate::ui::theme::{color, size, text};

/// The height of the band.
pub const HEIGHT: f32 = 35.0;
/// The space above the names, and under them, over the edge of what the tabs show.
const PADDING_TOP: f32 = 7.0;
const PADDING_BOTTOM: f32 = 9.0;
/// The space between two names.
const GAP: f32 = 20.0;
/// The thickness of the mark under the tab shown.
const MARK_THICKNESS: f32 = 2.0;

/// The `tabs`, each with its name, the one `shown` in the color of the text over a white mark as
/// wide as its name, the others in weak text, lighter under the pointer or with the focus of the
/// keyboard; the tab clicked, if another one. The mark slides to it
/// ([`mark_place`](slide::mark_place)).
pub fn tabs<T: Copy + PartialEq>(ui: &mut Ui, id: Id, tabs: &[(T, String)], shown: T) -> Option<T> {
    let (band, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    ui.painter().rect_filled(band, 0.0, color::BAND_TABS);
    // A screen reader says the tabs as one row of them.
    let row = ui.new_child(
        UiBuilder::new()
            .max_rect(band)
            .accessibility_role(Role::TabList),
    );
    let middle = band.top() + (PADDING_TOP + HEIGHT - PADDING_BOTTOM) / 2.0;
    let mut left = band.left() + size::BAND_PADDING;
    let mut edges = Vec::with_capacity(tabs.len());
    let mut mark_fill = color::ACCENT;
    let mut shown_index = 0;
    let mut clicked = None;
    for (index, (tab, name)) in tabs.iter().enumerate() {
        let galley = text_line(ui, name.as_str(), text::tab());
        let rect = Rect::from_min_size(pos2(left, band.top()), vec2(galley.size().x, HEIGHT));
        left = rect.right() + GAP;
        edges.push(rect.x_range());
        let response = row.interact(rect, id.with(index), Sense::click());
        let is_shown = *tab == shown;
        response.widget_info(|| WidgetInfo::labeled(Role::Tab, true, name));
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_selected(is_shown));
        let tint = if is_shown {
            shown_index = index;
            mark_fill = chosen_fill(&response);
            color::TEXT
        } else {
            resting_tint(&response)
        };
        let top = middle - galley.size().y / 2.0;
        ui.painter().galley(pos2(rect.left(), top), galley, tint);
        if !is_shown && response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            clicked = Some(*tab);
        }
    }
    let mark = mark_at(&edges, slide::mark_place(ui, id, shown_index));
    ui.painter().rect_filled(
        Rect::from_x_y_ranges(mark, band.bottom() - MARK_THICKNESS..=band.bottom()),
        0.0,
        mark_fill,
    );
    clicked
}

/// How far the mark reaches across at `place`, counted from 0 at the first tab: under the name
/// of a tab, whose left and right edges are in `edges`, or between two on its way.
fn mark_at(edges: &[Rangef], place: f32) -> Rangef {
    let mut mark = edges.first().copied().unwrap_or(Rangef::NOTHING);
    // What is left to go from each tab to the next one: the whole way, a part of it, or none.
    let mut left_to_go = place;
    for next in edges.iter().skip(1) {
        let way = left_to_go.clamp(0.0, 1.0);
        mark = Rangef::new(
            lerp(mark.min..=next.min, way),
            lerp(mark.max..=next.max, way),
        );
        left_to_go -= 1.0;
    }
    mark
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::fixtures::{click_frames, drawn_text, run_frame};

    const NAMES: [&str; 3] = ["General", "Search", "Market"];
    const ID: Id = Id::NULL;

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
        let named: Vec<(usize, String)> =
            NAMES.map(str::to_owned).into_iter().enumerate().collect();
        let mut clicked = None;
        let output = run_frame(ctx, input, |ui| {
            clicked = tabs(ui, ID, &named, shown);
        });
        (clicked, output)
    }

    /// The left and right edges of the name of the tab `index` drawn in `output`.
    fn name(output: &egui::FullOutput, index: usize) -> Rangef {
        let text = drawn_text(&output.shapes, |text| text == NAMES[index]).expect("its name");
        Rangef::new(text.pos.x, text.pos.x + text.galley.size().x)
    }

    /// The left and right edges of the white mark drawn in `output`.
    fn mark(output: &egui::FullOutput) -> Rangef {
        let marks: Vec<Rangef> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.fill == color::ACCENT => Some(rect.rect.x_range()),
                _ => None,
            })
            .collect();
        assert_eq!(marks.len(), 1, "one mark: {marks:?}");
        marks[0]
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
    fn enter_on_a_tab_with_the_focus_of_the_keyboard_tells_it() {
        let ctx = installed();
        drawn(&ctx, 0.0, 0, vec![]);
        ctx.memory_mut(|memory| memory.request_focus(ID.with(1)));

        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let (clicked, _) = drawn(&ctx, 0.1, 0, vec![enter]);

        assert_eq!(clicked, Some(1));
    }

    #[test]
    fn the_mark_is_under_the_tab_shown_and_slides_to_the_one_clicked() {
        let ctx = installed();
        let (_, first) = drawn(&ctx, 0.0, 0, vec![]);
        assert_eq!(mark(&first), name(&first, 0), "placed at once");

        // The tab clicked is shown from the next frame.
        let (_, leaving) = drawn(&ctx, 1.0, 1, vec![]);
        let (_, going) = drawn(&ctx, 1.05, 1, vec![]);
        let (_, arrived) = drawn(&ctx, 2.0, 1, vec![]);

        assert_eq!(mark(&leaving), name(&first, 0));
        let between = mark(&going);
        assert!(between.min > name(&first, 0).min && between.min < name(&first, 1).min);
        assert_eq!(mark(&arrived), name(&first, 1));
    }

    #[test]
    fn the_mark_goes_from_a_name_to_the_next_with_their_widths() {
        let names = [
            Rangef::new(10.0, 50.0),
            Rangef::new(70.0, 90.0),
            Rangef::new(110.0, 190.0),
        ];

        assert_eq!(mark_at(&names, 0.0), names[0]);
        assert_eq!(mark_at(&names, 0.5), Rangef::new(40.0, 70.0));
        assert_eq!(mark_at(&names, 1.0), names[1]);
        assert_eq!(mark_at(&names, 1.5), Rangef::new(90.0, 140.0));
        assert_eq!(mark_at(&names, 2.0), names[2]);
    }

    #[test]
    fn a_screen_reader_says_a_row_of_tabs_each_selected_or_not() {
        let ctx = installed();
        ctx.enable_accesskit();

        let (_, output) = drawn(&ctx, 0.0, 1, vec![]);

        let update = output
            .platform_output
            .accesskit_update
            .expect("the accessibility tree");
        let node = |id| {
            let (_, node) = update.nodes.iter().find(|(of, _)| *of == id)?;
            Some(node)
        };
        let row = update
            .nodes
            .iter()
            .map(|(_, node)| node)
            .find(|node| node.role() == Role::TabList)
            .expect("the row of tabs");
        let tabs: Vec<_> = row
            .children()
            .iter()
            .filter_map(|id| node(*id))
            .map(|tab| (tab.role(), tab.label(), tab.is_selected()))
            .collect();
        assert_eq!(
            tabs,
            [
                (Role::Tab, Some("General"), Some(false)),
                (Role::Tab, Some("Search"), Some(true)),
                (Role::Tab, Some("Market"), Some(false)),
            ]
        );
    }
}
