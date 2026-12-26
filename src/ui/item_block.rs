//! The item block: the name of the copied item in its rarity color, the Check on trade pill,
//! its base type and class (the base and the tier of a waystone), then its facts (the main
//! values of its base, the skills it grants, its requirements, its tags), and the pill of its
//! stats, with the pills that uncheck every stat or bring every filter back to its start. A
//! click on a state tag (Corrupted, Fractured…) lights it: the offers of that state only.

use std::borrow::Cow;

use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Color32, CornerRadius, CursorIcon, Frame, Label, Layout, Response, RichText, Role,
    Sense, Ui, Vec2, WidgetInfo, vec2,
};

use super::game_colors;
use super::item_stats::{self, Stats};
use super::requirements;
use super::theme::{color, size, text};
use super::widgets;
use crate::filters::Filters;
use crate::i18n::{Message, NumberTag, Translator};
use crate::item::{
    self, DamageKind, Item, ItemState, MAX_GEM_SOCKETS, TOP_GEM_QUALITY, WaystoneProperty,
    whole_dps,
};

/// The space above and under the block.
const PADDING_Y: f32 = 12.0;
/// The space between the name and the Check on trade pill.
const NAME_GAP: f32 = 12.0;
/// The space between the name and the base type.
const BASE_GAP: f32 = 2.0;
/// The space above the facts: the block reads in two groups, what the item is, then its
/// facts.
const FACTS_GAP: f32 = 12.0;
/// The space between two facts.
const FACT_GAP: f32 = 6.0;
/// The space between the base values and the requirements, which look farther apart than
/// the other facts.
const VALUES_REQUIREMENTS_GAP: f32 = 3.0;
/// The space above the pill of the stats: a block with a background carries no air of its
/// own, unlike a line of text.
const STATS_PILL_GAP: f32 = 20.0;
/// The space above the stats.
const STATS_GAP: f32 = 8.0;
/// The space between the pill of the stats and the number of active filters.
const FILTERS_GAP: f32 = 10.0;
/// The space between the buttons of the filters, at the right end of the row of the pill.
const FILTER_BUTTONS_GAP: f32 = 6.0;
/// The space between the base values, across and down when they wrap.
const VALUE_SPACING: Vec2 = vec2(14.0, 4.0);
/// The space between the label of a base value and its number.
const VALUE_NUMBER_GAP: f32 = 5.0;
/// The space between the tags, across and down when they wrap.
const TAG_SPACING: Vec2 = vec2(6.0, 5.0);
/// The space around the text of a tag.
const TAG_PADDING: Vec2 = vec2(7.0, 1.0);

/// What the player did in the item block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemBlockAction {
    CheckOnTrade,
    /// The pill of the stats: unfolds them, or folds them.
    ToggleStats,
}

/// What a tag is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TagKind {
    Plain,
    /// A number of a gem at its top, in the color of its level there.
    Top(Color32),
    /// A state of the item, a filter of the search: gray, the offers with or without that
    /// state; lit by a click, the offers of that state only.
    State(ItemState, StateTag),
}

/// A button of every filter at once, a pill at the right end of the row of the pill of the
/// stats, drawn only while it has something to do (the mock-up, section "The buttons of the
/// filters (22ae)").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FilterButton {
    /// Brings every filter back to how the item started.
    Reset,
    /// Unchecks every stat, what the item is left as it was.
    UncheckAll,
}

impl FilterButton {
    /// Both, from left to right: "Uncheck all" at the right edge, "Reset" on its left, or in
    /// its place while it is drawn alone.
    const ALL: [Self; 2] = [Self::Reset, Self::UncheckAll];
}

/// A state tag: its tooltips, and its colors once lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StateTag {
    /// Gray: the offers with or without that state.
    or_not: Message,
    /// Lit: the offers of that state only.
    only: Message,
    /// Lit: its text, its background, and its background under the pointer.
    text: Color32,
    fill: Color32,
    hovered: Color32,
}

impl StateTag {
    /// Its tooltip, gray or `lit`: what it searches now.
    fn tooltip(self, lit: bool) -> Message {
        if lit { self.only } else { self.or_not }
    }
}

/// The state tags, in the order of the specifications.
const STATE_TAGS: [(ItemState, Message); 6] = [
    (ItemState::Corrupted, Message::TagCorrupted),
    (ItemState::TwiceCorrupted, Message::TagTwiceCorrupted),
    (ItemState::Sanctified, Message::TagSanctified),
    (ItemState::Fractured, Message::TagFractured),
    (ItemState::Mirrored, Message::TagMirrored),
    (ItemState::Unidentified, Message::TagUnidentified),
];

/// The tag of `state`, when it is a filter of the search: every state but Unidentified.
fn state_tag(state: ItemState) -> Option<StateTag> {
    let corrupted = |only| StateTag {
        or_not: Message::StateCorruptedOrNot,
        only,
        text: color::CORRUPTED_STATE,
        fill: color::CORRUPTED_STATE_BG,
        hovered: color::CORRUPTED_STATE_HOVER,
    };
    match state {
        ItemState::Corrupted => Some(corrupted(Message::StateCorruptedOnly)),
        ItemState::TwiceCorrupted => Some(corrupted(Message::StateTwiceCorruptedOnly)),
        ItemState::Sanctified => Some(StateTag {
            or_not: Message::StateSanctifiedOrNot,
            only: Message::StateSanctifiedOnly,
            text: color::SANCTIFIED_STATE,
            fill: color::SANCTIFIED_STATE_BG,
            hovered: color::SANCTIFIED_STATE_HOVER,
        }),
        ItemState::Fractured => Some(StateTag {
            or_not: Message::StateFracturedOrNot,
            only: Message::StateFracturedOnly,
            text: color::FRACTURED_STATE,
            fill: color::FRACTURED_STATE_BG,
            hovered: color::FRACTURED_STATE_HOVER,
        }),
        ItemState::Mirrored => Some(StateTag {
            or_not: Message::StateMirroredOrNot,
            only: Message::StateMirroredOnly,
            text: color::MIRRORED_STATE,
            fill: color::MIRRORED_STATE_BG,
            hovered: color::MIRRORED_STATE_HOVER,
        }),
        ItemState::Unidentified => None,
    }
}

/// A main value of the base: the DPS of a weapon, of each kind it deals, or a defence of an
/// armour piece or a shield.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BaseValue {
    Dps(DamageKind, u32),
    Armour(u32),
    Evasion(u32),
    EnergyShield(u32),
    /// The chance to block, in percent.
    Block(u32),
    /// The defence of a runeforged base, without attribute.
    RunicWard(u32),
    /// A property of a waystone, in percent but for the revives.
    Waystone(WaystoneProperty, i32),
}

impl BaseValue {
    /// The name of the value, before its number.
    fn label(self) -> Message {
        match self {
            Self::Dps(DamageKind::Physical, _) => Message::DpsPhysical,
            Self::Dps(DamageKind::Elemental, _) => Message::DpsElemental,
            Self::Dps(DamageKind::Chaos, _) => Message::DpsChaos,
            Self::Armour(_) => Message::DefenceArmour,
            Self::Evasion(_) => Message::DefenceEvasion,
            Self::EnergyShield(_) => Message::DefenceEnergyShield,
            Self::Block(_) => Message::DefenceBlock,
            Self::RunicWard(_) => Message::DefenceRunicWard,
            Self::Waystone(property, _) => match property {
                WaystoneProperty::Revives => Message::WaystoneRevives,
                WaystoneProperty::ItemRarity => Message::WaystoneItemRarity,
                WaystoneProperty::PackSize => Message::WaystonePackSize,
                WaystoneProperty::MonsterRarity => Message::WaystoneMonsterRarity,
                WaystoneProperty::MonsterEffectiveness => Message::WaystoneMonsterEffectiveness,
                WaystoneProperty::DropChance => Message::WaystoneDropChance,
            },
        }
    }

    /// The tooltip of the value: for a DPS, that it is the game's, with the quality, the
    /// modifiers and the runes, not the DPS of the base; for a label written short, the name of
    /// the game (the revives, and in French the drop chance of a waystone), none when the
    /// language writes it whole.
    fn tooltip(self, i18n: &Translator) -> Option<String> {
        let tooltip = match self {
            Self::Dps(..) => Message::DpsTooltip,
            Self::Waystone(WaystoneProperty::Revives, _) => Message::WaystoneRevivesFull,
            Self::Waystone(WaystoneProperty::DropChance, _) => Message::WaystoneDropChanceFull,
            Self::Armour(_)
            | Self::Evasion(_)
            | Self::EnergyShield(_)
            | Self::Block(_)
            | Self::RunicWard(_)
            | Self::Waystone(
                WaystoneProperty::ItemRarity
                | WaystoneProperty::PackSize
                | WaystoneProperty::MonsterRarity
                | WaystoneProperty::MonsterEffectiveness,
                _,
            ) => return None,
        };
        let tooltip = i18n.text(tooltip);
        (tooltip != i18n.text(self.label())).then_some(tooltip)
    }

    /// The color of the label: the one of the attribute a defence comes from, as in the
    /// game; a sky blue of its own for the Runic Ward, which comes from none.
    fn label_color(self) -> Color32 {
        match self {
            Self::Armour(_) => color::STRENGTH,
            Self::Evasion(_) => color::DEXTERITY,
            Self::EnergyShield(_) => color::INTELLIGENCE,
            Self::RunicWard(_) => color::RUNIC_WARD,
            Self::Dps(..) | Self::Block(_) | Self::Waystone(..) => color::WEAK,
        }
    }

    /// The number of the value, as the game writes it.
    fn number(self) -> String {
        match self {
            Self::Block(percent) => format!("{percent}%"),
            // As the game writes it: `+11%`.
            Self::Waystone(property, value) if property.is_percent() => format!("{value:+}%"),
            Self::Waystone(_, value) => value.to_string(),
            Self::Dps(_, value)
            | Self::Armour(value)
            | Self::Evasion(value)
            | Self::EnergyShield(value)
            | Self::RunicWard(value) => value.to_string(),
        }
    }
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
            filters,
        }
    }

    /// Unfolds the stats.
    #[must_use]
    pub fn stats_open(mut self, open: bool) -> Self {
        self.stats_open = open;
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
        Frame::NONE
            .inner_margin(vec2(size::BAND_PADDING, PADDING_Y))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let trade_action = self.name_row(ui);
                ui.add_space(BASE_GAP);
                ui.add(Label::new(self.base_and_class()).wrap());
                if let Some(state) = self.facts(ui) {
                    self.filters.toggle_state(state);
                }
                let stats_action = self.stats_section(ui);
                trade_action.or(stats_action)
            })
            .inner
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
                &format!("T{tier}"),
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
                (None, _) => FACTS_GAP,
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

    /// The tags, wrapped when needed; the state whose tag the player clicked.
    fn tags_line(&self, ui: &mut Ui, tags: &[(String, TagKind)]) -> Option<ItemState> {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = TAG_SPACING;
            let mut clicked = None;
            for (label, kind) in tags {
                match *kind {
                    TagKind::Plain => {
                        tag(ui, label, Sense::hover(), |_| (color::CONTROL, color::TEXT));
                    }
                    TagKind::Top(tint) => {
                        tag(ui, label, Sense::hover(), |_| (color::CONTROL, tint));
                    }
                    TagKind::State(state, state_tag) => {
                        let lit = self.filters.is_lit(state);
                        if state_tag_button(ui, label, lit, state_tag)
                            .on_hover_text(self.i18n.text(state_tag.tooltip(lit)))
                            .clicked()
                        {
                            clicked = Some(state);
                        }
                    }
                }
            }
            clicked
        })
        .inner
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

    /// The base values, each label in gray or in the color of its attribute and its number
    /// in white bold, wrapped when needed.
    fn base_values_line(&self, ui: &mut Ui, values: &[BaseValue]) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = VALUE_SPACING;
            for &value in values {
                let mut job = LayoutJob::default();
                widgets::append(
                    &mut job,
                    &self.i18n.text(value.label()),
                    &text::item_line(),
                    value.label_color(),
                );
                job.append(
                    &value.number(),
                    VALUE_NUMBER_GAP,
                    TextFormat::simple(text::base_value(), color::TEXT),
                );
                let response = ui.add(Label::new(job).extend());
                if let Some(tooltip) = value.tooltip(self.i18n) {
                    response.on_hover_text(tooltip);
                }
            }
        });
    }

    /// The pill of the stats and the number of active filters, and, once unfolded, the buttons
    /// of every filter at once and the stats; "Show filters" for an item without modifiers,
    /// nothing when it has no filter either.
    fn stats_section(&mut self, ui: &mut Ui) -> Option<ItemBlockAction> {
        let stats = self.stats;
        if stats.is_empty() {
            return None;
        }
        ui.add_space(STATS_PILL_GAP);
        let label = match (item_stats::count(self.item()), self.stats_open) {
            (0, false) => self.i18n.text(Message::ShowFilters),
            (0, true) => self.i18n.text(Message::HideFilters),
            (_, true) => self.i18n.text(Message::HideStats),
            (count, false) => self.i18n.show_stats(count),
        };
        let action = ui
            .horizontal(|ui| {
                let clicked = widgets::control_pill(ui, &label).clicked();
                let buttons = self.filter_button_labels();
                let buttons_width = buttons_width(ui, &buttons);
                self.active_filters(ui, buttons_width);
                self.filter_buttons(ui, buttons, buttons_width);
                clicked
            })
            .inner
            .then_some(ItemBlockAction::ToggleStats);
        if self.stats_open {
            ui.add_space(STATS_GAP);
            stats.show(ui, self.filters, self.i18n);
        }
        action
    }

    /// The number of active filters, on the line of the pill of the stats; nothing without any,
    /// nor when the row has no room for it before the buttons of the filters, `buttons_width`
    /// across at its right end: the checkboxes tell it.
    fn active_filters(&self, ui: &mut Ui, buttons_width: f32) {
        let active = self.stats.active_filters(self.filters);
        let label = self.i18n.active_filters(active);
        let galley = widgets::text_line(ui, label.as_str(), text::pill());
        // As far from the buttons as from the pill.
        let before_buttons = if buttons_width > 0.0 {
            FILTERS_GAP
        } else {
            0.0
        };
        let needed = FILTERS_GAP + galley.size().x + before_buttons + buttons_width;
        if active == 0 || needed > ui.available_width() {
            // egui tells the widgets of a row apart by their rank: the buttons keep theirs
            // without the number, or one would take the keyboard focus of the other.
            ui.skip_ahead_auto_ids(1);
            return;
        }
        ui.add_space(FILTERS_GAP);
        widgets::galley_label(ui, galley, color::ACCENT)
            .widget_info(|| WidgetInfo::labeled(Role::Label, true, &label));
    }

    /// The label of each button of every filter at once, in the order of
    /// [`FilterButton::ALL`], when it is drawn: with the stats unfolded and something to do,
    /// so that what shows can be clicked.
    fn filter_button_labels(&self) -> [Option<String>; 2] {
        FilterButton::ALL.map(|button| {
            let message = match button {
                FilterButton::Reset => Message::ResetFilters,
                FilterButton::UncheckAll => Message::UncheckAll,
            };
            (self.stats_open && self.has_to_do(button)).then(|| self.i18n.text(message))
        })
    }

    /// Whether `button` has something to do: "Reset" once the filters aren't as the item
    /// started; "Uncheck all" while a stat is checked, never on an item it could reach nothing
    /// of (a skill gem, a normal item without a line nor a DPS).
    fn has_to_do(&self, button: FilterButton) -> bool {
        match button {
            FilterButton::Reset => self.stats.differs_from_start(self.filters),
            FilterButton::UncheckAll => self.stats.has_checked_stats(self.filters),
        }
    }

    /// The buttons of every filter at once, pills as the one of the stats, `width` across at
    /// the right end of the row: those with a label in `labels`, in the order of
    /// [`FilterButton::ALL`].
    fn filter_buttons(&mut self, ui: &mut Ui, labels: [Option<String>; 2], width: f32) {
        ui.add_space((ui.available_width() - width).max(0.0));
        let mut gap = 0.0;
        for (button, label) in FilterButton::ALL.into_iter().zip(labels) {
            let Some(label) = label else {
                // Each button keeps its rank in the row while the other isn't drawn: "Reset",
                // in the place of "Uncheck all" once it is clicked, must not take the keyboard
                // from it, or Enter pressed again would undo it.
                ui.skip_ahead_auto_ids(1);
                continue;
            };
            ui.add_space(gap);
            gap = FILTER_BUTTONS_GAP;
            let tooltip = match button {
                FilterButton::Reset => Message::ResetFiltersTooltip,
                FilterButton::UncheckAll => uncheck_all_tooltip(self.item()),
            };
            let pill = widgets::control_pill(ui, &label).on_hover_text(self.i18n.text(tooltip));
            if !clicked_once(&pill) {
                continue;
            }
            match button {
                // Before the fields are drawn: the one typed in, left by this click, settles
                // the number the item started with.
                FilterButton::Reset => self.filters.reset(),
                FilterButton::UncheckAll => self.stats.uncheck_stats(self.filters),
            }
        }
    }

    /// The base type under the name of a rare or unique item, as the game writes it, with
    /// "Exceptional"; the other items are named by their base.
    fn base_line(&self) -> Option<&str> {
        self.item().name().map(|_| self.item().written_base_type())
    }

    /// The tags, in the order of the specifications: the states, then the numbers.
    fn tags(&self) -> Vec<(String, TagKind)> {
        let item = self.item();
        let i18n = self.i18n;
        let mut tags: Vec<(String, TagKind)> = STATE_TAGS
            .into_iter()
            .filter(|&(state, _)| item.has_state(state))
            .map(|(state, message)| {
                let kind =
                    state_tag(state).map_or(TagKind::Plain, |tag| TagKind::State(state, tag));
                (i18n.text(message), kind)
            })
            .collect();
        let numbers = [
            (NumberTag::Quality, item.quality()),
            (NumberTag::Sockets, item.sockets()),
            (NumberTag::ItemLevel, item.item_level()),
        ];
        for (number, value) in numbers {
            if let Some(value) = value {
                let kind = match top_color(item, number, value) {
                    Some(tint) => TagKind::Top(tint),
                    None => TagKind::Plain,
                };
                tags.push((i18n.tag(number, value), kind));
            }
        }
        if let Some(stack) = item.stack() {
            tags.push((i18n.stack_tag(stack.size, stack.max), TagKind::Plain));
        }
        tags
    }

    /// The DPS of a weapon, each kind it deals; the defences of an armour piece or a shield;
    /// or the properties of a waystone, in the order of the item.
    fn base_values(&self) -> Vec<BaseValue> {
        let waystone = self.item().waystone_properties();
        if !waystone.is_empty() {
            return waystone
                .into_iter()
                .map(|found| BaseValue::Waystone(found.property, found.value))
                .collect();
        }
        if let Some(weapon) = self.item().weapon() {
            let dps = weapon.dps();
            return [
                (DamageKind::Physical, dps.physical),
                (DamageKind::Elemental, dps.elemental),
                (DamageKind::Chaos, dps.chaos),
            ]
            .into_iter()
            .filter_map(|(kind, value)| Some(BaseValue::Dps(kind, whole_dps(value)?)))
            .collect();
        }
        let defences = self.item().defences();
        [
            defences.armour.map(BaseValue::Armour),
            defences.evasion.map(BaseValue::Evasion),
            defences.energy_shield.map(BaseValue::EnergyShield),
            defences.block.map(BaseValue::Block),
            defences.runic_ward.map(BaseValue::RunicWard),
        ]
        .into_iter()
        .flatten()
        .collect()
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

/// A tag: its label on a small block, sensing `sense`, its background and its text in the
/// `colors` chosen from its response (under the pointer or not).
fn tag(
    ui: &mut Ui,
    label: &str,
    sense: Sense,
    colors: impl FnOnce(&Response) -> (Color32, Color32),
) -> Response {
    let galley = widgets::text_line(ui, label, text::tag());
    let (rect, response) = ui.allocate_exact_size(galley.size() + 2.0 * TAG_PADDING, sense);
    let (fill, tint) = colors(&response);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(size::RADIUS), fill);
    painter.galley(rect.min + TAG_PADDING, galley, tint);
    response
}

/// The tag of a state the player clicks to search it or not: gray, or `lit` in the colors of
/// `state_tag`, a shade lighter under the pointer or the focus of the keyboard; a checkbox to the
/// screen readers.
fn state_tag_button(ui: &mut Ui, label: &str, lit: bool, state_tag: StateTag) -> Response {
    let response = tag(ui, label, Sense::click(), |response| {
        // The keyboard focus looks like the pointer, as on the pills.
        match (lit, response.hovered() || response.has_focus()) {
            (false, false) => (color::CONTROL, color::WEAK),
            (false, true) => (color::CONTROL_LINE, color::TEXT),
            (true, false) => (state_tag.fill, state_tag.text),
            (true, true) => (state_tag.hovered, state_tag.text),
        }
    });
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, lit, label));
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// The width of the pills of the `labels`, with the space between them.
fn buttons_width(ui: &Ui, labels: &[Option<String>; 2]) -> f32 {
    let pills = labels.iter().flatten().enumerate();
    pills
        .map(|(index, label)| {
            let gap = if index == 0 { 0.0 } else { FILTER_BUTTONS_GAP };
            gap + widgets::pill_size(ui, label).x
        })
        .sum()
}

/// `response` was clicked, and not by the second click of a double click, nor by a later one
/// in a row: the other button of the filters is under the pointer by then, and would undo
/// the first click. A double click as egui counts it, whatever the first one fell on: less
/// than 0.3 s after the click before and less than 6 px from it (`max_double_click_delay` and
/// `max_click_dist` of its `InputOptions`), not the delay of the system.
fn clicked_once(response: &Response) -> bool {
    response.clicked() && !response.double_clicked() && !response.triple_clicked()
}

/// The tooltip of "Uncheck all" on `item`: what it unchecks, and what stays.
fn uncheck_all_tooltip(item: &Item) -> Message {
    if item.is_waystone() {
        Message::UncheckAllWaystoneTooltip
    } else {
        Message::UncheckAllTooltip
    }
}

/// The color of the tag of `number` of `item` at its top, in the colors of the level of a gem:
/// for a gem only, its quality of 20 % the orange of tier 1, above it (corrupted) the corrupted
/// red; its 5 sockets, the most, the orange. None for the other items, where a quality of 20 %
/// is usual.
fn top_color(item: &Item, number: NumberTag, value: u32) -> Option<Color32> {
    if !item.is_skill_gem() {
        return None;
    }
    match number {
        NumberTag::Quality if value > TOP_GEM_QUALITY => Some(color::VAAL),
        NumberTag::Quality if value == TOP_GEM_QUALITY => Some(color::TIER_1),
        NumberTag::Sockets if value >= MAX_GEM_SOCKETS => Some(color::TIER_1),
        NumberTag::Quality | NumberTag::Sockets | NumberTag::ItemLevel => None,
    }
}

#[cfg(test)]
mod tests;
