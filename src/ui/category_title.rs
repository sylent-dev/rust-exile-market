//! The title of a category of the market: its name, the number of its currencies and its chevron.

use egui::{Color32, Rect, Ui, Vec2, pos2, vec2};

use super::list_row::{ListRow, RowState};
use super::theme::{color, motion, size, text};
use super::title_row::SPOKEN_SEPARATOR;
use super::{icons, widgets};
use crate::exchange_currencies::Category;
use crate::i18n::{Message, Translator};

/// The height of a title.
pub const HEIGHT: f32 = 42.0;
/// The room of the chevron, at the right end, its opening, and the space between it and the number.
const CHEVRON_ROOM: f32 = 14.0;
const CHEVRON: f32 = 6.0;
const COUNT_GAP: f32 = 10.0;

/// What a title of the market opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarketSection {
    /// The orbs every price is in, first of the list; not a category of the game.
    Popular,
    Of(Category),
}

/// The title of a category, or of Popular.
pub struct CategoryTitle<'a> {
    pub section: MarketSection,
    /// The number of its currencies.
    pub count: usize,
    pub i18n: &'a Translator,
}

impl CategoryTitle<'_> {
    /// Draws the title across `rect`; whether the player clicked it, to open the category or fold it.
    pub fn show(&self, ui: &Ui, rect: Rect, state: RowState) -> bool {
        let row = ListRow::sense(ui, rect, state);
        ui.painter().rect_filled(rect, 0.0, self.ground(&row));
        let inside = rect.shrink2(vec2(size::BAND_PADDING, 0.0));
        let name = widgets::text_line(ui, self.name(), text::category());
        widgets::paint_in_line(ui, name, inside, color::TEXT);

        let count = widgets::text_line(ui, self.count.to_string(), text::category_count());
        let mut count_room = inside;
        count_room.min.x = inside.right() - CHEVRON_ROOM - COUNT_GAP - count.size().x;
        widgets::paint_in_line(ui, count, count_room, color::TEXT);

        let chevron = Rect::from_center_size(
            pos2(inside.right() - CHEVRON_ROOM / 2.0, inside.center().y),
            Vec2::splat(CHEVRON),
        );
        let turn = ui.ctx().animate_bool_with_time(
            ui.scope_id().with("chevron"),
            state == RowState::Open,
            motion::OPEN,
        );
        icons::chevron(ui.painter(), chevron, turn, color::TEXT);
        row.end(&[], || {
            [self.name(), self.count.to_string()].join(SPOKEN_SEPARATOR)
        })
    }

    /// Its name in the language of the interface.
    fn name(&self) -> String {
        match self.section {
            MarketSection::Popular => self.i18n.text(Message::MarketPopular),
            MarketSection::Of(category) => self.i18n.category(category),
        }
    }

    /// Its ground, that of any `row`; slightly orange for Popular, which it sets apart from the
    /// categories of the game.
    fn ground(&self, row: &ListRow) -> Color32 {
        match (self.section, row.is_lit()) {
            (MarketSection::Popular, false) => color::POPULAR,
            (MarketSection::Popular, true) => color::POPULAR_LIT,
            (MarketSection::Of(_), _) => row.fill(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::Language;
    use crate::ui::fixtures::{drawn_texts, run_frame};

    #[test]
    fn a_title_says_its_name_and_the_number_of_its_currencies() {
        let title = |section, language| {
            let i18n = Translator::new(language);
            let ctx = egui::Context::default();
            crate::ui::install(&ctx);
            let output = run_frame(&ctx, egui::RawInput::default(), |ui| {
                let rect = Rect::from_min_size(egui::Pos2::ZERO, vec2(420.0, HEIGHT));
                let title = CategoryTitle {
                    section,
                    count: 38,
                    i18n: &i18n,
                };
                title.show(ui, rect, RowState::Folded { is_even: false });
            });
            drawn_texts(&output.shapes)
        };

        assert_eq!(
            title(MarketSection::Of(Category::SoulCores), Language::English),
            ["Soul Cores", "38"]
        );
        assert_eq!(
            title(MarketSection::Popular, Language::French),
            ["Populaire", "38"]
        );
    }
}
