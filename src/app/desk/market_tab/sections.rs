//! The titles of the market, Popular then the categories, one under the other, the currencies of the
//! open one under its own.

use egui::Ui;

use super::Clicked;
use super::currency_rows::CurrencyRows;
use crate::app::desk::Desk;
use crate::i18n::{self, Translator};
use crate::language::Language;
use crate::ui::{CATEGORY_TITLE_HEIGHT, CategoryTitle, MarketSection, RowState, list};

/// A title clicked in the list.
#[derive(Debug, Clone, Copy)]
pub(super) struct ClickedTitle {
    pub(super) section: MarketSection,
    /// Its place among the titles, from 0, and their number.
    pub(super) place: usize,
    pub(super) count: usize,
    /// How far under the top of the list it was.
    pub(super) in_view: f32,
    /// The height of the list.
    pub(super) view: f32,
}

/// The titles of the list, in its order for a player who reads `language`.
pub(super) fn sections(language: Language) -> impl Iterator<Item = MarketSection> {
    let categories = i18n::categories(language).iter();
    std::iter::once(MarketSection::Popular)
        .chain(categories.map(|named| MarketSection::Of(named.category)))
}

/// The height of `count` titles, all folded.
pub(super) fn titles_height(count: usize) -> f32 {
    let count = u8::try_from(count).expect("the titles of Popular and of the categories");
    f32::from(count) * CATEGORY_TITLE_HEIGHT
}

impl Desk {
    /// Draws the titles, the currencies of the open one under its own; what was clicked.
    pub(super) fn sections(&self, ui: &mut Ui, i18n: &Translator) -> Option<Clicked> {
        let view = ui.clip_rect();
        let mut rows = CurrencyRows::new(ui, self, i18n);
        let sections: Vec<MarketSection> = sections(i18n.language()).collect();
        let mut clicked = None;
        let mut open_top = None;
        for (place, &section) in sections.iter().enumerate() {
            let currencies = self.market.currencies(section);
            let mut rect = list::allocate_row(ui, CATEGORY_TITLE_HEIGHT);
            let mut state = RowState::Folded {
                is_even: place % 2 == 0,
            };
            if self.market.open_section == Some(section) {
                state = RowState::Open;
                open_top = Some(rect.top());
                list::under_title(ui, CATEGORY_TITLE_HEIGHT, |ui| {
                    for &currency in &currencies {
                        rows.show(ui, currency);
                    }
                });
                let gap = list::allocate_row(ui, list::GAP);
                rect = list::held_title(rect, view.top(), gap.bottom());
            }
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let title = CategoryTitle {
                section,
                count: currencies.len(),
                i18n,
            };
            if ui.push_id(section, |ui| title.show(ui, rect, state)).inner {
                clicked = Some(ClickedTitle {
                    section,
                    place,
                    count: sections.len(),
                    in_view: rect.top() - view.top(),
                    view: view.height(),
                });
            }
        }
        let clicked = clicked.map(Clicked::Title);
        let Some(open_top) = open_top else {
            return clicked;
        };
        // Under the last title, the room the open one needs to go up to the top too.
        let bottom = ui.cursor().top();
        ui.add_space((view.height() - (bottom - open_top)).max(0.0));
        clicked.or_else(|| rows.clicked(open_top, bottom))
    }
}
