//! The defences of an armour piece or a shield, read from its properties, and what its base
//! reaches of them.

use super::labels::Labels;
use super::{Property, quality_of_the_base};
use crate::format;

/// The decimals the defence a base reaches is exact to, without the noise of its product: a
/// `f64` may give 58 / 1.2 × 1.2 a little under 58, which a minimum of 58 would then be beyond.
const REACH_DECIMALS: u8 = 3;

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

/// What lines of an armour piece give a defence of its base: what they add to it, and their
/// increased defence in percent.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DefenceLines {
    pub added: f64,
    pub increased: f64,
}

/// The defence the base of an armour piece reaches with the lines it `keeps` (its runes, which
/// any item of the base may have), from the item at `quality` (in percent) that shows `shown`,
/// whose `lines` (its modifiers and runes) the property counts; at the usual quality, or at its
/// own when higher. The property counts what the lines add first, then their increased
/// defence, then the quality apart, as the physical damage of a weapon: the reading that gives
/// the armour pieces of the test items a whole base (`docs/game-data.md`).
#[must_use]
pub fn base_defence(shown: u32, quality: u32, lines: DefenceLines, keeps: DefenceLines) -> f64 {
    let percent = |value: f64| 1.0 + value / 100.0;
    let base =
        f64::from(shown) / (percent(lines.increased) * percent(f64::from(quality))) - lines.added;
    let reached = (base + keeps.added).max(0.0)
        * percent(keeps.increased)
        * percent(f64::from(quality_of_the_base(quality)));
    format::rounded(reached, REACH_DECIMALS)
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

    /// Lines that add `added` to a defence and increase it by `increased` percent.
    fn lines(added: f64, increased: f64) -> DefenceLines {
        DefenceLines { added, increased }
    }

    #[test]
    fn the_base_of_an_item_reaches_its_defence_without_its_lines_at_the_usual_quality() {
        let none = DefenceLines::default();
        // A crown of 333 of armour with 69 % increased: 197.04 at its base, 236.45 at 20 %.
        assert_eq!(base_defence(333, 0, lines(0.0, 69.0), none), 236.45);
        // A body armour of 479 with +23 and 47 % increased: 302.85 at its base.
        assert_eq!(base_defence(479, 0, lines(23.0, 47.0), none), 363.42);
        // Boots with nothing but their base: their 58, at 20 %.
        assert_eq!(base_defence(58, 0, none, none), 69.6);
        // At 10 % of quality, 110 is 100 at its base.
        assert_eq!(base_defence(110, 10, none, none), 120.0);
    }

    #[test]
    fn the_base_of_an_item_at_the_usual_quality_or_above_reaches_it_at_that_quality() {
        let none = DefenceLines::default();
        // Nothing but its base: the very number it shows, without the noise of the product.
        for shown in 1..=2000 {
            assert_eq!(base_defence(shown, 20, none, none), f64::from(shown));
            assert_eq!(base_defence(shown, 27, none, none), f64::from(shown));
        }
        // A tiara of 511 at 20 %, with +69 and 139 % increased: 109.173 at its base.
        assert_eq!(base_defence(511, 20, lines(69.0, 139.0), none), 131.008);
    }

    #[test]
    fn the_base_of_an_item_keeps_its_runes() {
        // The crown with a rune of 20 % more: 333 / 1.89 at its base, its rune and the usual
        // quality then, each apart.
        let with_rune = lines(0.0, 89.0);
        assert_eq!(base_defence(333, 0, with_rune, lines(0.0, 20.0)), 253.714);
        // A rune that adds 30 to a base of 100, with 50 % increased: (100 + 30) × 1.2.
        assert_eq!(
            base_defence(195, 0, lines(30.0, 50.0), lines(30.0, 0.0)),
            156.0
        );
        // A rune that adds 30 and a rune of 20 % on a base of 100, with a prefix of 50 %: the
        // base keeps what its runes add first, then their increase, (100 + 30) × 1.2 × 1.2, not
        // 100 × 1.2 + 30.
        assert_eq!(
            base_defence(221, 0, lines(30.0, 70.0), lines(30.0, 20.0)),
            187.2
        );
        // Lines that add more than the item shows leave nothing to its base.
        assert_eq!(
            base_defence(10, 0, lines(50.0, 0.0), DefenceLines::default()),
            0.0
        );
    }
}
