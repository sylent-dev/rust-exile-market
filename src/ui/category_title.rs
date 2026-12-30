//! The title of a category of the market: its name on a plain ground, into which fades a band of the
//! art of its mechanic, then the number of its currencies and its chevron over that art.

use egui::epaint::Vertex;
use egui::load::TexturePoll;
use egui::{Color32, Mesh, Pos2, Rect, Shadow, Shape, Ui, Vec2, lerp, pos2, vec2};

use super::list_row::{ListRow, RowState};
use super::theme::{color, motion, size, text};
use super::title_row::SPOKEN_SEPARATOR;
use super::{icons, images, widgets};
use crate::exchange_currencies::Category;
use crate::i18n::{Message, Translator};

/// The height of a title.
pub const HEIGHT: f32 = 42.0;
/// The room of the chevron, at the right end, its opening, and the space between it and the number.
const CHEVRON_ROOM: f32 = 14.0;
const CHEVRON: f32 = 6.0;
const COUNT_GAP: f32 = 10.0;
/// Where the art starts in the width of the title, and how much of its own width it takes to appear.
const ART_START: f32 = 0.26;
const ART_FADE: f32 = 0.75;
/// How much of the art shows, and how much under the pointer and while the category is open.
const ART_OPACITY: f32 = 0.55;
const ART_LIT_OPACITY: f32 = 0.95;
/// The dark halo that keeps the number and the chevron readable over the art: egui draws no shadow
/// around the letters themselves.
const HALO: Shadow = Shadow {
    offset: [0, 0],
    blur: 12,
    spread: 2,
    color: Color32::from_black_alpha(120),
};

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
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, self.ground(&row));
        let lit =
            ui.ctx()
                .animate_bool_with_time(ui.scope_id().with("art"), row.is_lit(), motion::ART);
        paint_art(
            ui,
            self.section,
            rect,
            lerp(ART_OPACITY..=ART_LIT_OPACITY, lit),
        );

        let inside = rect.shrink2(vec2(size::BAND_PADDING, 0.0));
        let name = widgets::text_line(ui, self.name(), text::category());
        widgets::paint_in_line(ui, name, inside, color::TEXT);

        let chevron = Rect::from_center_size(
            pos2(inside.right() - CHEVRON_ROOM / 2.0, inside.center().y),
            Vec2::splat(CHEVRON),
        );
        let count = widgets::text_line(ui, self.count.to_string(), text::category_count());
        let count_right = inside.right() - CHEVRON_ROOM - COUNT_GAP;
        let count_room = Rect::from_center_size(
            pos2(count_right - count.size().x / 2.0, inside.center().y),
            vec2(count.size().x, CHEVRON),
        );
        for over_art in [count_room, chevron] {
            painter.add(HALO.as_shape(over_art, 4.0));
        }
        widgets::paint_in_line(ui, count, count_room, color::TEXT);
        let turn = ui.ctx().animate_bool_with_time(
            ui.scope_id().with("chevron"),
            state == RowState::Open,
            motion::OPEN,
        );
        icons::chevron(painter, chevron, turn, color::TEXT);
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

/// Paints the art of `section` at the right of its title, `rect`: from nothing to `opacity`, over the
/// ground. Nothing until its image is read, a frame or two after it first shows.
fn paint_art(ui: &Ui, section: MarketSection, rect: Rect, opacity: f32) {
    let left = lerp(rect.x_range(), ART_START);
    let room = Rect::from_min_max(pos2(left, rect.top()), rect.max);
    let image = images::category_art(section);
    let Ok(TexturePoll::Ready { texture }) = image.load_for_size(ui.ctx(), room.size()) else {
        return;
    };
    let part = covering_part(texture.size, room.size());
    let mut mesh = Mesh::with_texture(texture.id);
    for (across, opacity) in [(0.0, 0.0), (ART_FADE, opacity), (1.0, opacity)] {
        for down in [0.0, 1.0] {
            let at = |rect: Rect| -> Pos2 {
                pos2(lerp(rect.x_range(), across), lerp(rect.y_range(), down))
            };
            mesh.vertices.push(Vertex {
                pos: at(room),
                uv: at(part),
                color: Color32::WHITE.gamma_multiply(opacity),
            });
        }
    }
    for corner in 0..4 {
        mesh.add_triangle(corner, corner + 1, corner + 2);
    }
    ui.painter().add(Shape::mesh(mesh));
}

/// The part of an image of `size` that covers `room` without a change of its proportions, from its
/// middle, in shares of the image.
fn covering_part(size: Vec2, room: Vec2) -> Rect {
    let shares = room / size;
    let shown = shares / shares.max_elem();
    Rect::from_center_size(pos2(0.5, 0.5), shown)
}

#[cfg(test)]
mod tests;
