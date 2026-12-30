//! The titles of the market, Popular then the categories, one under the other, the currencies of the
//! open one under its own.

use egui::{Rect, Ui};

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
    pub(super) under_top: f32,
    /// The height of the list in the window.
    pub(super) view_height: f32,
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

/// Draws the `title` across `rect`, if it is in view; whether the player clicked it.
fn show_title(ui: &mut Ui, title: &CategoryTitle<'_>, rect: Rect, state: RowState) -> bool {
    let show = |ui: &mut Ui| title.show(ui, rect, state);
    ui.is_rect_visible(rect) && ui.push_id(title.section, show).inner
}

impl Desk {
    /// Draws the titles, the currencies of the open one under its own; what was clicked.
    pub(super) fn show_sections(&self, ui: &mut Ui, i18n: &Translator) -> Option<Clicked> {
        let view = ui.clip_rect();
        let moving = self.market_tab.moving();
        let now = ui.input(|input| input.time);
        let motion = moving.map(|moving| moving.motion(now));
        let mut rows = CurrencyRows::new(ui, self, i18n);
        let mut clicked = None;
        let mut open = None;
        // What the list has the room to scroll to the top, whatever is under it: the title of the open
        // section; while one folds, what is there already.
        let mut title_top = moving.map(|_| view.top());
        let sections: Vec<MarketSection> = sections(i18n.language()).collect();
        for (place, &section) in sections.iter().enumerate() {
            let currencies = self.market_tab.currencies(section);
            let mut rect = list::allocate_row(ui, CATEGORY_TITLE_HEIGHT);
            let mut state = RowState::Folded {
                is_even: place % 2 == 0,
            };
            let left = moving.and_then(|moving| moving.left_at(place));
            if self.market_tab.open_section == Some(section) {
                state = RowState::Open;
                title_top = Some(rect.top());
                match motion {
                    Some(motion) => rows.rise(ui, &currencies, motion),
                    None => rows.show_section(ui, &currencies),
                }
                let bottom = ui.cursor().top();
                let fold = list::Fold::in_view(rect, bottom, view);
                open = Some(OpenRows { place, fold });
                rect = list::held_title(rect, view.top(), bottom);
            } else if let Some((left, motion)) = left.zip(motion) {
                rows.fold_away(ui, left, motion);
            }
            let title = CategoryTitle {
                section,
                count: currencies.len(),
                i18n,
            };
            if show_title(ui, &title, rect, state) {
                clicked = Some((section, place, rect.top() - view.top()));
            }
        }
        let clicked_row = rows.end(ui, title_top);
        let Some((section, place, under_top)) = clicked else {
            return clicked_row;
        };
        Some(Clicked::Title(ClickedTitle {
            section,
            place,
            count: sections.len(),
            under_top,
            view_height: view.height(),
            open,
        }))
    }
}
