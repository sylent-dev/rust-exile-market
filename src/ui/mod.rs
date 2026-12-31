//! The interface: the visual style and the components of the window.
//!
//! Each component borrows the data it shows and draws itself; the state lives in the
//! application ([`crate::app`]).

mod bubble;
mod bug_report_panel;
mod category_title;
mod copy_invitation;
mod currency_block;
mod empty_state;
#[cfg(test)]
pub mod fixtures;
mod fonts;
mod game_colors;
mod history_band;
mod history_row;
mod hotkey_list;
mod icons;
mod images;
mod item_block;
mod item_stats;
mod keys;
mod league_list;
pub mod list;
mod list_row;
mod main_tabs;
mod market_row;
mod number_field;
mod offer_tooltip;
mod offers_block;
mod orbs;
mod price_block;
mod relief;
mod requirements;
mod resize_edges;
mod search_field;
mod section_motion;
mod settings_panel;
mod status_bar;
mod theme;
mod title_bar;
mod title_row;
mod unreadable_item;
mod warning_band;
mod widgets;

use std::time::Duration;

pub use bubble::{Bubble, BubbleAction};
pub use bug_report_panel::{BugReportAction, BugReportPanel};
pub use category_title::{CategoryTitle, HEIGHT as CATEGORY_TITLE_HEIGHT, MarketSection};
pub use copy_invitation::{CopyInvitation, CopyKeys};
pub use currency_block::{CurrencyBlock, UnfoldedCurrency};
pub use empty_state::{EmptyState, MissingPrices, PriceDownload};
pub use history_band::{ClearedNotice, HistoryBand};
pub use history_row::{HistoryRow, RowPrice};
pub use item_block::{ItemBlock, ItemBlockAction};
pub use item_stats::{LineFacts, Stats};
pub use keys::written as written_keys;
pub use league_list::{LeagueList, LeagueListAction};
pub use list_row::RowState;
pub use main_tabs::{MainTab, MainTabs};
pub use market_row::{HEIGHT as MARKET_ROW_HEIGHT, MarketRow};
pub use offers_block::{ComparedItem, OffersAction, OffersBlock, SearchHelp};
pub use price_block::{BlockPrice, PriceBlock, ShownLeague};
pub use resize_edges::ResizeEdges;
pub use search_field::SearchField;
pub use section_motion::{RisingRow, SectionMotion};
pub use settings_panel::{SettingsAction, SettingsPanel, SettingsTab};
pub use status_bar::{KeyboardOwner, StatusBar, TradeStatus};
pub use title_bar::{TitleBar, TitleBarAction};
pub use unreadable_item::UnreadableItem;
pub use warning_band::WarningBand;

/// The height of a row of the item history.
pub const HISTORY_ROW_HEIGHT: f32 = title_row::HEIGHT;

/// Fills `rect` darker than the rows of a list: the space that closes what an open row unfolds
/// ([`list::GAP`]), whose ground may be that of the row after it, and what the rows of a section rise
/// over.
pub fn fill_dark(ui: &egui::Ui, rect: egui::Rect) {
    ui.painter().rect_filled(rect, 0.0, theme::color::BAND_A);
}

/// Where the name of an item shown is written, with its base or its category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitlePlace {
    /// In its own block: the item is alone in the window.
    Block,
    /// On the row its blocks unfold under.
    Row,
}

/// The height of the status bar, under the content of the window over the game.
pub const STATUS_BAR_HEIGHT: f32 = theme::size::STATUS_BAR_HEIGHT;

/// The content under the title bar and the bands, on band B: the blocks of the copied item,
/// which scroll together when they are taller than the window, to `scroll_to` when it is given.
/// Also gives the height of the blocks, which sizes the window over the game.
pub fn content<R>(
    ui: &mut egui::Ui,
    scroll_to: Option<f32>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (R, f32) {
    egui::CentralPanel::no_frame()
        .frame(egui::Frame::NONE.fill(theme::color::BAND_B))
        .show(ui, |ui| {
            let mut area = egui::ScrollArea::vertical().auto_shrink(false);
            if let Some(offset) = scroll_to {
                area = area.vertical_scroll_offset(offset);
                // Under the end of the last frame, it isn't a list pulled too far, to spring back.
                ui.spacing_mut().scroll.kinetic.rubber_band = false;
            }
            let output = scroll(ui, area, add);
            (output.inner, output.content_size.y)
        })
        .inner
}

/// Shows `area` around what `add` draws, with the rounding of the scroll bars of the
/// application: egui gives a scroll bar that of the widgets of the ui around it, which get
/// their look back in the area and after it.
#[expect(
    clippy::disallowed_methods,
    reason = "the one place that shows a scroll area"
)]
fn scroll<R>(
    ui: &mut egui::Ui,
    area: egui::ScrollArea,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::scroll_area::ScrollAreaOutput<R> {
    let widgets = ui.visuals().widgets.clone();
    theme::round_widgets(ui.visuals_mut(), theme::size::SCROLL_BAR_RADIUS);
    let output = area.show(ui, |ui| {
        ui.visuals_mut().widgets = widgets.clone();
        add(ui)
    });
    ui.visuals_mut().widgets = widgets;
    output
}

/// The time until the next whole minute of `age`: an age shown by
/// [`crate::i18n::Translator::age`], rounded down to the minute, can change only then, without
/// an event, so the window is drawn again at that time.
#[must_use]
pub fn until_next_minute(age: Duration) -> Duration {
    Duration::from_secs(60 - age.as_secs() % 60)
}

/// Sets up the image loaders, the fonts and the style, once, before the first frame.
pub fn install(ctx: &egui::Context) {
    egui_extras::install_image_loaders(ctx);
    fonts::install(ctx);
    theme::apply(ctx);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use egui::{CornerRadius, Rect, Shape, pos2, vec2};

    use super::{fixtures, install, scroll, theme, until_next_minute};

    #[test]
    fn a_scroll_bar_is_rounded_by_1_px_and_the_widgets_around_and_in_it_as_ever() {
        let ctx = egui::Context::default();
        install(&ctx);
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0));
        let input = egui::RawInput {
            screen_rect: Some(window),
            ..Default::default()
        };
        let mut widgets = Vec::new();

        let output = fixtures::run_frame(&ctx, input, |ui| {
            let mut note =
                |ui: &egui::Ui| widgets.push(ui.visuals().widgets.inactive.corner_radius);
            let area = egui::ScrollArea::vertical().auto_shrink(false);
            scroll(ui, area, |ui| {
                note(ui);
                // Taller than the window, so that the bar is drawn.
                ui.allocate_space(vec2(50.0, 400.0));
            });
            note(ui);
        });

        // The bar, narrow: its background, then its handle.
        let bar: Vec<CornerRadius> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Shape::Rect(shape) if shape.rect.width() < 20.0 => Some(shape.corner_radius),
                _ => None,
            })
            .collect();
        assert_eq!(bar, [CornerRadius::same(1); 2]);
        assert_eq!(widgets, [CornerRadius::same(theme::size::RADIUS); 2]);
    }

    #[test]
    fn an_age_is_drawn_again_when_its_minute_changes() {
        let wait = |seconds| until_next_minute(Duration::from_secs(seconds));

        assert_eq!(wait(0), Duration::from_secs(60));
        assert_eq!(wait(59), Duration::from_secs(1));
        assert_eq!(wait(60), Duration::from_secs(60));
        assert_eq!(wait(61), Duration::from_secs(59));
        assert_eq!(wait(3_600 + 30), Duration::from_secs(30));
        // Drawn at 60.5 s, after the minute changed: the age shown is rounded down too.
        assert_eq!(
            until_next_minute(Duration::from_millis(59_500)),
            Duration::from_secs(1)
        );
    }
}
