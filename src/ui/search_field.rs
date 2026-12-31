//! The search field of the market: a flat band over the list, as wide as the window, with a magnifier
//! and, once something is typed, a cross that empties it.

use egui::{
    Align2, CursorIcon, Frame, Margin, Panel, Rect, Role, Sense, TextEdit, Ui, Vec2, WidgetInfo,
    pos2, vec2,
};

use super::theme::{color, size, text};
use super::{icons, widgets};
use crate::i18n::{Message, Translator};

/// The height of the band, all of it the field.
const HEIGHT: f32 = 50.0;
/// The magnifier, and the room before the text: the margin of the band, the magnifier and a space.
const ICON: f32 = 14.0;
const TEXT_LEFT: i8 = 36;
/// The clickable zone of the cross, as high as the band, and the cross.
const CLEAR_ZONE: i8 = 40;
const CLEAR: f32 = 6.0;
/// How far over the middle of the band everything is, its lowercase letters weighing under it (tuned
/// by the owner by eye, 2026-12-29); twice as much under the text brings its middle there.
const RAISED: f32 = 1.5;
const TEXT_BOTTOM: i8 = 3;

/// The search field of the market.
pub struct SearchField<'a> {
    pub i18n: &'a Translator,
}

impl SearchField<'_> {
    /// Draws the field at the top of `ui`, before the list under it, holding the text `typed`;
    /// whether the player changed it.
    pub fn show(self, ui: &mut Ui, typed: &mut String) -> bool {
        Panel::top("search-field")
            .resizable(false)
            .exact_size(HEIGHT)
            .frame(Frame::NONE.fill(color::BAND_A))
            .show(ui, |ui| self.field(ui, typed))
            .inner
    }

    /// Draws what the band holds; whether the player changed the text `typed`.
    fn field(&self, ui: &mut Ui, typed: &mut String) -> bool {
        let has_cross = !typed.is_empty();
        // The margins are part of the field: a click on them, or on the magnifier, edits the text.
        let margin = Margin {
            left: TEXT_LEFT,
            right: if has_cross { CLEAR_ZONE } else { 0 },
            top: 0,
            bottom: TEXT_BOTTOM,
        };
        let edit = TextEdit::singleline(typed)
            .id_salt("typed")
            .hint_text(self.i18n.text(Message::MarketSearch))
            .font(text::body())
            .text_color(color::TEXT)
            .align(Align2::LEFT_CENTER)
            .frame(Frame::NONE.inner_margin(margin))
            .min_size(vec2(ui.available_width(), HEIGHT));
        let field = ui.add(edit);
        let middle = field.rect.center().y - RAISED;
        let icon = Rect::from_center_size(
            pos2(field.rect.left() + size::BAND_PADDING + ICON / 2.0, middle),
            Vec2::splat(ICON),
        );
        let tint = if field.has_focus() {
            color::TEXT
        } else {
            color::WEAK
        };
        icons::search(ui.painter(), icon, tint);
        if has_cross && self.cross(ui, field.rect) {
            typed.clear();
            // The click took the focus from the field.
            field.request_focus();
            return true;
        }
        field.changed()
    }

    /// Draws the cross at the right end of `field`; whether it was clicked.
    fn cross(&self, ui: &Ui, field: Rect) -> bool {
        let mut zone = field;
        zone.min.x = zone.right() - f32::from(CLEAR_ZONE);
        let response = ui.interact(zone, ui.scope_id().with("clear"), Sense::click());
        let label = self.i18n.text(Message::MarketSearchClear);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
        let tint = if widgets::is_hovered_or_focused(&response) {
            color::ACCENT
        } else {
            color::WEAK
        };
        let center = zone.center() - vec2(0.0, RAISED);
        icons::cross(ui.painter(), center, CLEAR, tint);
        response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(label)
            .clicked()
    }
}

#[cfg(test)]
mod tests {
    use egui::{Event, Pos2};

    use super::*;
    use crate::language::Language;
    use crate::ui::fixtures::{click_frames, drawn_text, drawn_texts, run_frame};

    /// A field drawn frame after frame without a screen, 420 points across.
    struct LoneField {
        ctx: egui::Context,
        typed: String,
        time: f64,
    }

    impl LoneField {
        fn new(typed: &str) -> Self {
            let ctx = egui::Context::default();
            crate::ui::install(&ctx);
            Self {
                ctx,
                typed: typed.to_owned(),
                time: 0.0,
            }
        }

        /// The frame after `events`: whether the text changed, and what was drawn.
        fn frame(&mut self, events: Vec<Event>) -> (bool, egui::FullOutput) {
            // Short of the longest click.
            self.time += 0.1;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(420.0, 200.0))),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let i18n = Translator::new(Language::English);
            let mut is_changed = false;
            let output = run_frame(&self.ctx, input, |ui| {
                is_changed |= SearchField { i18n: &i18n }.show(ui, &mut self.typed);
            });
            (is_changed, output)
        }

        /// Clicks at `at`; whether the text changed.
        fn click(&mut self, at: Pos2) -> bool {
            click_frames(at)
                .into_iter()
                .fold(false, |changed, events| self.frame(events).0 | changed)
        }
    }

    #[test]
    fn an_empty_field_says_what_it_searches() {
        // egui also draws the text of the empty field, empty.
        let texts = |typed| {
            let mut texts = drawn_texts(&LoneField::new(typed).frame(Vec::new()).1.shapes);
            texts.retain(|text| !text.is_empty());
            texts
        };

        assert_eq!(texts(""), ["Search a currency or a category"]);
        assert_eq!(texts("ritu"), ["ritu"]);
    }

    #[test]
    fn a_click_anywhere_in_the_band_edits_the_text() {
        // On the magnifier, over the text, at the right end.
        for at in [pos2(20.0, 25.0), pos2(80.0, 2.0), pos2(415.0, 48.0)] {
            let mut field = LoneField::new("");
            assert!(!field.click(at), "{at:?}");
            let (is_changed, _) = field.frame(vec![Event::Text("ritu".to_owned())]);
            assert!(is_changed, "{at:?}");
            assert_eq!(field.typed, "ritu", "{at:?}");
        }
    }

    #[test]
    fn the_cross_empties_the_field_which_is_still_edited() {
        let mut field = LoneField::new("ritu");

        assert!(field.click(pos2(400.0, 25.0)));

        assert_eq!(field.typed, "");
        let _ = field.frame(vec![Event::Text("vaal".to_owned())]);
        assert_eq!(field.typed, "vaal");
    }

    /// What is typed takes the place of what the empty field says, without a jump.
    #[test]
    fn the_text_is_a_little_over_the_middle_of_the_band() {
        for typed in ["", "Search a currency or a category"] {
            let (_, output) = LoneField::new(typed).frame(Vec::new());
            let text = drawn_text(&output.shapes, |text| text.starts_with("Search"))
                .expect("the text of the field");
            let row = text.galley.rect.translate(text.pos.to_vec2());
            let raised = HEIGHT / 2.0 - row.center().y;
            assert!((raised - RAISED).abs() <= 0.5, "{typed:?}: {raised}");
        }
    }
}
