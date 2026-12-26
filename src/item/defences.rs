//! The defences of an armour piece or a shield, read from its properties.

use super::Property;
use super::labels::Labels;

/// A defence of an armour piece or a shield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Defence {
    Armour,
    Evasion,
    EnergyShield,
    /// The chance to block of a shield, in percent.
    Block,
    /// The Runic Ward of a runeforged base, a defence without attribute.
    RunicWard,
}

impl Defence {
    /// Whether the quality of the item raises it: every defence but the chance to block (the
    /// tips of their filters on the trade site, read on 2026-12-21; the Runic Ward measured on
    /// 2026-12-26, `docs/trade-site-usage.md`).
    #[must_use]
    pub fn is_raised_by_quality(self) -> bool {
        match self {
            Self::Armour | Self::Evasion | Self::EnergyShield | Self::RunicWard => true,
            Self::Block => false,
        }
    }
}

/// The defences of an armour piece or a shield.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Defences {
    pub armour: Option<u32>,
    pub evasion: Option<u32>,
    pub energy_shield: Option<u32>,
    /// The chance to block, in percent.
    pub block: Option<u32>,
    /// The Runic Ward of a runeforged base, a defence without attribute.
    pub runic_ward: Option<u32>,
}

impl Defences {
    /// The defences among the `properties` of an item, named in the words of `labels`, as the
    /// game shows them, with the quality, the modifiers and the runes.
    pub(super) fn read(properties: &[Property], labels: &Labels) -> Self {
        let value = |name: &str| {
            properties
                .iter()
                .find(|property| property.name == name)
                .and_then(|property| leading_number(&property.value))
        };
        Self {
            armour: value(labels.armour),
            evasion: value(labels.evasion),
            energy_shield: value(labels.energy_shield),
            block: value(labels.block),
            runic_ward: value(labels.runic_ward),
        }
    }

    /// The defences the item has, each with its value, in the order the item block and its
    /// filters list them.
    pub fn listed(self) -> impl Iterator<Item = (Defence, u32)> {
        [
            (Defence::Armour, self.armour),
            (Defence::Evasion, self.evasion),
            (Defence::EnergyShield, self.energy_shield),
            (Defence::Block, self.block),
            (Defence::RunicWard, self.runic_ward),
        ]
        .into_iter()
        .filter_map(|(defence, value)| Some((defence, value?)))
    }
}

/// The number at the start of a property value, e.g. 26 in `26%`.
fn leading_number(value: &str) -> Option<u32> {
    let end = value
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(value.len());
    value.get(..end)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defences_an_item_has_are_listed_in_the_order_of_their_filters() {
        let shield = Defences {
            armour: Some(112),
            evasion: Some(102),
            block: Some(25),
            ..Defences::default()
        };
        assert_eq!(
            shield.listed().collect::<Vec<_>>(),
            [
                (Defence::Armour, 112),
                (Defence::Evasion, 102),
                (Defence::Block, 25)
            ]
        );
        // The Runic Ward after the block, the energy shield before it.
        let runeforged = Defences {
            energy_shield: Some(88),
            block: Some(20),
            runic_ward: Some(56),
            ..Defences::default()
        };
        assert_eq!(
            runeforged.listed().collect::<Vec<_>>(),
            [
                (Defence::EnergyShield, 88),
                (Defence::Block, 20),
                (Defence::RunicWard, 56)
            ]
        );
        assert_eq!(Defences::default().listed().count(), 0);
    }

    #[test]
    fn the_quality_raises_every_defence_but_the_block() {
        let raised = [
            Defence::Armour,
            Defence::Evasion,
            Defence::EnergyShield,
            Defence::RunicWard,
        ];
        assert!(raised.into_iter().all(Defence::is_raised_by_quality));
        assert!(!Defence::Block.is_raised_by_quality());
    }
}
