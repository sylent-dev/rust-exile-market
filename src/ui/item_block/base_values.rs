//! The main values of the base of the item: the DPS of a weapon, the defences of an armour piece
//! or a shield, or the properties of a waystone.

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, Label, Ui, Vec2, vec2};

use super::ItemBlock;
use crate::i18n::{Message, Translator};
use crate::item::{DamageKind, Defence, WaystoneProperty, whole_dps};
use crate::ui::theme::{color, text};
use crate::ui::widgets;

/// The space between the base values, across and down when they wrap.
const VALUE_SPACING: Vec2 = vec2(14.0, 4.0);
/// The space between the label of a base value and its number.
const VALUE_NUMBER_GAP: f32 = 5.0;

/// A main value of the base: the DPS of a weapon, of each kind it deals, a defence of an armour
/// piece or a shield, or a property of a waystone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BaseValue {
    Dps(DamageKind, u32),
    /// A defence; the block, a chance in percent.
    Defence(Defence, u32),
    /// A property of a waystone, in percent but for the revives.
    Waystone(WaystoneProperty, i32),
}

impl BaseValue {
    /// The name of the value, before its number.
    pub(super) fn label(self) -> Message {
        match self {
            Self::Dps(DamageKind::Physical, _) => Message::DpsPhysical,
            Self::Dps(DamageKind::Elemental, _) => Message::DpsElemental,
            Self::Dps(DamageKind::Chaos, _) => Message::DpsChaos,
            Self::Defence(defence, _) => match defence {
                Defence::Armour => Message::DefenceArmour,
                Defence::Evasion => Message::DefenceEvasion,
                Defence::EnergyShield => Message::DefenceEnergyShield,
                Defence::Block => Message::DefenceBlock,
                Defence::RunicWard => Message::DefenceRunicWard,
            },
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
    pub(super) fn tooltip(self, i18n: &Translator) -> Option<String> {
        let tooltip = match self {
            Self::Dps(..) => Message::DpsTooltip,
            Self::Waystone(WaystoneProperty::Revives, _) => Message::WaystoneRevivesFull,
            Self::Waystone(WaystoneProperty::DropChance, _) => Message::WaystoneDropChanceFull,
            Self::Defence(..)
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
    pub(super) fn label_color(self) -> Color32 {
        match self {
            Self::Defence(Defence::Armour, _) => color::STRENGTH,
            Self::Defence(Defence::Evasion, _) => color::DEXTERITY,
            Self::Defence(Defence::EnergyShield, _) => color::INTELLIGENCE,
            Self::Defence(Defence::RunicWard, _) => color::RUNIC_WARD,
            Self::Dps(..) | Self::Defence(Defence::Block, _) | Self::Waystone(..) => color::WEAK,
        }
    }

    /// The number of the value, as the game writes it.
    pub(super) fn number(self) -> String {
        match self {
            Self::Defence(Defence::Block, percent) => format!("{percent}%"),
            // As the game writes it: `+11%`.
            Self::Waystone(property, value) if property.is_percent() => format!("{value:+}%"),
            Self::Waystone(_, value) => value.to_string(),
            Self::Dps(_, value)
            | Self::Defence(
                Defence::Armour | Defence::Evasion | Defence::EnergyShield | Defence::RunicWard,
                value,
            ) => value.to_string(),
        }
    }
}

impl ItemBlock<'_> {
    /// The base values, each label in gray or in the color of its attribute and its number
    /// in white bold, wrapped when needed.
    pub(super) fn base_values_line(&self, ui: &mut Ui, values: &[BaseValue]) {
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

    /// The DPS of a weapon, each kind it deals; the defences of an armour piece or a shield;
    /// or the properties of a waystone, in the order of the item.
    pub(super) fn base_values(&self) -> Vec<BaseValue> {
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
        self.item()
            .defences()
            .listed()
            .map(|(defence, value)| BaseValue::Defence(defence, value))
            .collect()
    }
}
