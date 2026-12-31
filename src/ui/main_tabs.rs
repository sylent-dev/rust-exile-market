//! The tabs of the main window, under its title bar: the items copied, and the market.

use egui::{Frame, Panel, Ui, Vec2};

use super::widgets;
use crate::i18n::{Message, Translator};

/// A tab of the main window.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MainTab {
    /// The items copied, the one shown at the launch.
    #[default]
    ItemHistory,
    /// The prices of the currencies.
    Market,
}

impl MainTab {
    /// The tabs, in their order.
    const ALL: [Self; 2] = [Self::ItemHistory, Self::Market];

    /// Its name.
    fn name(self) -> Message {
        match self {
            Self::ItemHistory => Message::TabItemHistory,
            Self::Market => Message::TabMarket,
        }
    }
}

/// The band of the tabs.
pub struct MainTabs<'a> {
    pub shown: MainTab,
    pub i18n: &'a Translator,
}

impl MainTabs<'_> {
    /// Draws the band at the top of `ui`, before what the tab shows; the tab clicked, if another
    /// one.
    pub fn show(&self, ui: &mut Ui) -> Option<MainTab> {
        let tabs = MainTab::ALL.map(|tab| (tab, self.i18n.text(tab.name())));
        Panel::top("main-tabs")
            .resizable(false)
            .exact_size(widgets::TABS_HEIGHT)
            .frame(Frame::NONE)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                widgets::tabs(ui, ui.make_persistent_id("tabs"), &tabs, self.shown)
            })
            .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::Language;
    use crate::ui::{fixtures, install};

    /// The tab clicked by the name `name` while `shown` is.
    fn clicked(shown: MainTab, name: &str) -> Option<MainTab> {
        let i18n = Translator::new(Language::English);
        let ctx = egui::Context::default();
        install(&ctx);
        let mut clicked = None;
        let mut frame = |events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            fixtures::run_frame(&ctx, input, |ui| {
                clicked = clicked.or(MainTabs { shown, i18n: &i18n }.show(ui));
            })
        };
        let output = frame(Vec::new());
        let tab = fixtures::drawn_text(&output.shapes, |text| text == name).expect("its name");
        for events in fixtures::click_frames(tab.visual_bounding_rect().center()) {
            let _ = frame(events);
        }
        clicked
    }

    #[test]
    fn the_item_history_is_the_one_shown_at_the_launch() {
        assert_eq!(MainTab::default(), MainTab::ItemHistory);
    }

    #[test]
    fn a_click_on_the_other_tab_shows_it() {
        use MainTab::{ItemHistory, Market};

        assert_eq!(clicked(ItemHistory, "Market"), Some(Market));
        assert_eq!(clicked(Market, "Item History"), Some(ItemHistory));
        assert_eq!(clicked(ItemHistory, "Item History"), None);
        assert_eq!(clicked(Market, "Market"), None);
    }
}
