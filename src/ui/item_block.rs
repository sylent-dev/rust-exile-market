//! The item block: the name of the copied item in its rarity color, the Check on trade pill,
//! its base type and class (the base and the tier of a waystone), then its facts (the main
//! values of its base, the skills it grants, its requirements, its tags), and the pill of its
//! stats, with the pills that uncheck every stat or bring every filter back to its start. A
//! click on a state tag (Corrupted, Fractured…) lights it: the offers of that state only.
//!
//! Under its row of the item history, which writes its name and its base, the block starts with its
//! facts, and the Check on trade pill ends the row of the pill of the stats.

use std::borrow::Cow;

use egui::text::LayoutJob;
use egui::{Align, Color32, Frame, Label, Layout, RichText, Ui, Vec2, vec2};

use self::base_values::BaseValue;
use self::tags::TagKind;
use super::game_colors;
use super::item_stats::Stats;
use super::requirements;
use super::theme::{color, size, text};
use super::{TitlePlace, widgets};
use crate::filters::Filters;
use crate::format;
use crate::i18n::{Message, Translator};
use crate::item::{self, Item, ItemState};

mod base_values;
#[cfg(test)]
mod fixtures;
mod stats_section;
mod tags;

/// The space above and under the block.
const PADDING_Y: f32 = 12.0;
/// The space between the name and the Check on trade pill.
const NAME_GAP: f32 = 12.0;
/// The space between the name and the base type.
const BASE_GAP: f32 = 2.0;
/// The space above the block under its row, closer to it.
const ROW_PADDING_TOP: f32 = 10.0;
/// The space above the facts: the block reads in two groups, what the item is, then its
/// facts.
const FACTS_GAP: f32 = 12.0;
/// The space between two facts.
const FACT_GAP: f32 = 6.0;
/// The space between the base values and the requirements, which look farther apart than
/// the other facts.
const VALUES_REQUIREMENTS_GAP: f32 = 3.0;

/// What the player did in the item block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemBlockAction {
    CheckOnTrade,
    /// The pill of the stats: unfolds them, or folds them.
    ToggleStats,
}

/// A fact of the item, under its base type.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Fact {
    BaseValues(Vec<BaseValue>),
    Skills(String),
    /// Each part with its color.
    Requirements(Vec<(String, Color32)>),
    Tags(Vec<(String, TagKind)>),
}

/// The block of the item shown: its name, its base, its facts and its stats, with the Check on
/// trade pill.
pub struct ItemBlock<'a> {
    /// Its stats and filters, which its search reads too.
    stats: &'a Stats<'a>,
    i18n: &'a Translator,
    /// The trade site has a search for this item.
    tradable: bool,
    /// The stats are unfolded.
    stats_open: bool,
    title_place: TitlePlace,
    /// The filters of the search, as the player set them.
    filters: &'a mut Filters,
}

impl<'a> ItemBlock<'a> {
    /// The block of the item of `stats`, which it draws as its search reads them, with the
    /// `filters` the player set.
    #[must_use]
    pub fn new(stats: &'a Stats<'a>, filters: &'a mut Filters, i18n: &'a Translator) -> Self {
        Self {
            stats,
            i18n,
            tradable: false,
            stats_open: false,
            title_place: TitlePlace::Block,
            filters,
        }
    }

    /// Unfolds the stats.
    #[must_use]
    pub fn stats_open(mut self, open: bool) -> Self {
        self.stats_open = open;
        self
    }

    /// Writes the name and the base of the item at `title_place`: in the block, unless it is told
    /// otherwise.
    #[must_use]
    pub fn title_place(mut self, title_place: TitlePlace) -> Self {
        self.title_place = title_place;
        self
    }

    /// The item of the block, the one of its stats.
    fn item(&self) -> &'a Item {
        self.stats.item()
    }

    /// Shows the Check on trade pill: the trade site has a search for this item.
    #[must_use]
    pub fn tradable(mut self, tradable: bool) -> Self {
        self.tradable = tradable;
        self
    }

    /// Draws the block at the top of `ui`, on its band B, its whole width; what the player
    /// did in it.
    pub fn show(mut self, ui: &mut Ui) -> Option<ItemBlockAction> {
        if self.is_empty() {
            return None;
        }
        Frame::NONE
            .inner_margin(vec2(size::BAND_PADDING, 0.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let trade_action = match self.title_place {
                    TitlePlace::Block => {
                        ui.add_space(PADDING_Y);
                        let action = self.name_row(ui);
                        ui.add_space(BASE_GAP);
                        ui.add(Label::new(self.base_and_class()).wrap());
                        action
                    }
                    TitlePlace::Row => {
                        ui.add_space(ROW_PADDING_TOP);
                        None
                    }
                };
                if let Some(state) = self.facts(ui) {
                    self.filters.toggle_state(state);
                }
                let stats_action = self.stats_section(ui);
                ui.add_space(PADDING_Y);
                trade_action.or(stats_action)
            })
            .inner
    }

    /// Nothing to draw: under the row that writes its name, an item without a fact, a filter nor a
    /// search.
    fn is_empty(&self) -> bool {
        match self.title_place {
            TitlePlace::Block => false,
            TitlePlace::Row => {
                self.fact_list().is_empty() && self.stats.is_empty() && !self.tradable
            }
        }
    }

    /// The name, wrapped beside the Check on trade pill at the top right.
    fn name_row(&self, ui: &mut Ui) -> Option<ItemBlockAction> {
        let pill_label = self.i18n.text(Message::CheckOnTrade);
        let pill_width = if self.tradable {
            widgets::pill_size(ui, &pill_label).x + NAME_GAP
        } else {
            0.0
        };
        ui.horizontal_top(|ui| {
            let name = RichText::new(self.title())
                .font(text::item_name())
                .color(game_colors::rarity(self.item().rarity()));
            ui.allocate_ui_with_layout(
                vec2((ui.available_width() - pill_width).max(0.0), 0.0),
                Layout::top_down(Align::Min),
                |ui| ui.add(Label::new(name).wrap()),
            );
            if !self.tradable {
                return None;
            }
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                widgets::control_pill(ui, &pill_label)
                    .clicked()
                    .then_some(ItemBlockAction::CheckOnTrade)
            })
            .inner
        })
        .inner
    }

    /// The name of the item; a waystone without its tier, which the line under it writes:
    /// `Burning Waystone`.
    fn title(&self) -> Cow<'_, str> {
        let title = self.item().title();
        if self.waystone_base().is_some()
            && let Some((name, _)) = item::without_tier(self.item().language(), title)
        {
            return Cow::Owned(name);
        }
        Cow::Borrowed(title)
    }

    /// The base and the tier of a waystone whose base is known: `Waystone` of tier 12.
    fn waystone_base(&self) -> Option<(&str, u32)> {
        let base_type = self
            .stats
            .base_type()
            .filter(|_| self.item().is_waystone())?;
        item::base_and_tier(self.item().language(), base_type)
    }

    /// The base type of a rare or unique item, then its class in gray: "Wanderer Coat · Body
    /// Armours"; the class alone for the other items, named by their base. A waystone, of any
    /// rarity, writes its base and its tier, in its color, without its class, which only repeats
    /// it: "Waystone · T12". A gem writes its level after its class, in the color of its level:
    /// "Skill Gems · Level 2".
    fn base_and_class(&self) -> LayoutJob {
        let mut job = LayoutJob::default();
        let font = text::item_line();
        if let Some((name, tier)) = self.waystone_base() {
            widgets::append(&mut job, name, &font, color::TEXT);
            widgets::append(&mut job, text::SEPARATOR, &font, color::WEAK);
            widgets::append(
                &mut job,
                &format::tier(tier),
                &text::base_value(),
                game_colors::waystone_tier(tier),
            );
            return job;
        }
        if let Some(base_type) = self.base_line() {
            widgets::append(&mut job, base_type, &font, color::TEXT);
            widgets::append(&mut job, text::SEPARATOR, &font, color::WEAK);
        }
        widgets::append(&mut job, self.item().class(), &font, color::WEAK);
        if let Some(level) = self.item().skill_gem_level() {
            widgets::append(&mut job, text::SEPARATOR, &font, color::WEAK);
            widgets::append(
                &mut job,
                &self.i18n.gem_level(level),
                &text::base_value(),
                game_colors::gem_level(level),
            );
        }
        job
    }

    /// The facts of the item, those it has, 6 px apart; the state whose tag the player
    /// clicked.
    fn facts(&self, ui: &mut Ui) -> Option<ItemState> {
        let mut clicked = None;
        let mut previous = None;
        for fact in self.fact_list() {
            ui.add_space(match (&previous, &fact) {
                (None, _) => match self.title_place {
                    TitlePlace::Block => FACTS_GAP,
                    TitlePlace::Row => 0.0,
                },
                (Some(Fact::BaseValues(_)), Fact::Requirements(_)) => VALUES_REQUIREMENTS_GAP,
                _ => FACT_GAP,
            });
            match &fact {
                Fact::BaseValues(values) => self.base_values_line(ui, values),
                Fact::Skills(skills) => {
                    ui.add(
                        Label::new(
                            RichText::new(skills)
                                .font(text::item_line())
                                .color(color::TEXT),
                        )
                        .wrap(),
                    );
                }
                Fact::Requirements(parts) => {
                    ui.add(Label::new(self.requirements_line(parts)).wrap());
                }
                Fact::Tags(tags) => clicked = self.tags_line(ui, tags),
            }
            previous = Some(fact);
        }
        clicked
    }

    /// The facts the item has, in their order.
    fn fact_list(&self) -> Vec<Fact> {
        let base_values = self.base_values();
        let tags = self.tags();
        [
            (!base_values.is_empty()).then_some(Fact::BaseValues(base_values)),
            self.skills().map(Fact::Skills),
            self.requirements().map(Fact::Requirements),
            (!tags.is_empty()).then_some(Fact::Tags(tags)),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// The base type under the name of a rare or unique item, as the game writes it, with
    /// "Exceptional"; the other items are named by their base.
    fn base_line(&self) -> Option<&str> {
        self.item().name().map(|_| self.item().written_base_type())
    }

    /// The skills the item grants, e.g. a staff.
    fn skills(&self) -> Option<String> {
        let skills = self.item().granted_skills();
        (!skills.is_empty()).then(|| self.i18n.granted_skill(&skills.join(text::SEPARATOR)))
    }

    /// The level and the attributes the item requires, each in its color.
    fn requirements(&self) -> Option<Vec<(String, Color32)>> {
        requirements::parts(self.item().requirements(), self.i18n)
    }

    /// The requirements line, in gray with each attribute in its color: "Requires Level 65 ·
    /// 145 Dex".
    fn requirements_line(&self, parts: &[(String, Color32)]) -> LayoutJob {
        requirements::line(parts, self.i18n, &text::item_line())
    }
}

#[cfg(test)]
mod tests;
