//! The titles of the market, Popular then the categories, one under the other, the currencies of the
//! open one under its own.

use egui::Ui;

use super::Clicked;
use super::currency_rows::CurrencyRows;
use super::moving::OpenRows;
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
    /// The rows of the section open then, its own or another; none when all were folded.
    pub(super) open: Option<OpenRows>,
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
        let now = ui.input(|input| input.time);
        let moving = self
            .market
            .moving()
            .map(|moving| (moving, moving.motion(now)));
        let mut rows = CurrencyRows::new(ui, self, i18n);
        let sections: Vec<MarketSection> = sections(i18n.language()).collect();
        let mut clicked = None;
        let mut open = None;
        // The place the list has the room to scroll to, whatever is under it: the title of the open
        // section; while another folds, where the list is.
        let mut highest = moving.map(|_| view.top());
        for (place, &section) in sections.iter().enumerate() {
            let currencies = self.market.currencies(section);
            let mut rect = list::allocate_row(ui, CATEGORY_TITLE_HEIGHT);
            let mut state = RowState::Folded {
                is_even: place % 2 == 0,
            };
            if self.market.open_section == Some(section) {
                state = RowState::Open;
                highest = Some(rect.top());
                match moving {
                    Some((_, motion)) => rows.rise(ui, &currencies, motion),
                    None => rows.show_section(ui, &currencies),
                }
                let bottom = ui.cursor().top();
                open = Some(OpenRows {
                    place,
                    fold: list::Fold::in_view(rect, bottom, view),
                });
                rect = list::held_title(rect, view.top(), bottom);
            } else if let Some((moving, motion)) = moving
                && let Some(left) = moving.left_at(place)
            {
                rows.fold_away(ui, left, motion);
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
                clicked = Some((section, place, rect.top() - view.top()));
            }
        }
        let bottom = ui.cursor().top();
        if let Some(top) = highest {
            ui.add_space((view.height() - (bottom - top)).max(0.0));
        }
        if let Some((section, place, in_view)) = clicked {
            return Some(Clicked::Title(ClickedTitle {
                section,
                place,
                count: sections.len(),
                in_view,
                view: view.height(),
                open,
            }));
        }
        rows.clicked(highest?, bottom)
    }
}
