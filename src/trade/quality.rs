//! The quality the trade site compares an offer at, which the filters of the numbers a quality
//! raises follow: the armour, the evasion, the energy shield and the Runic Ward of an armour
//! piece, the physical DPS of a weapon.
//!
//! Measured on 2026-12-26 (`docs/trade-site-usage.md`): the usual quality, or that of the offer
//! when it is higher or when the offer is corrupted. Not measured: a sanctified or a mirrored
//! offer, read here as a corrupted one, so that its filter holds the number the item shows,
//! too low at worst.

use crate::item::{Defence, Dps, Item, ItemState, USUAL_QUALITY, Weapon};

/// The quality the trade site compares the numbers of an item at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparedQuality {
    /// The usual quality, above that of the item, `own`, in percent: its numbers are brought
    /// to it.
    Usual { own: u32 },
    /// That of the item, its numbers as it shows them: at the usual quality or above, or
    /// corrupted, sanctified or mirrored.
    Own,
}

impl ComparedQuality {
    /// The quality the trade site compares `item` at.
    #[must_use]
    pub fn of(item: &Item) -> Self {
        let own = item.quality().unwrap_or(0);
        if own >= USUAL_QUALITY || item.states().iter().copied().any(keeps_its_numbers) {
            Self::Own
        } else {
            Self::Usual { own }
        }
    }

    /// The quality the numbers of the item are brought to, in percent; none when they are
    /// compared as the item shows them.
    #[must_use]
    pub fn raised_to(self) -> Option<u32> {
        match self {
            Self::Usual { .. } => Some(USUAL_QUALITY),
            Self::Own => None,
        }
    }

    /// The number the trade site compares where the item shows `shown`, a number its quality
    /// raises. Brought to the usual quality, it is the lowest value `shown` can stand for, half
    /// a point under it, rounded down: the trade site works its number out from the base, the
    /// game shows one already rounded. On the 51 numbers it raised among the 72 read on
    /// 2026-12-26, this one was 1 under its number for 45, 2 under for 3 and the same for 3,
    /// never above: the item always passes its own filter.
    fn compared(self, shown: u32) -> u32 {
        match self {
            Self::Own => shown,
            Self::Usual { own } => {
                // (shown - 1/2) × (100 + usual) / (100 + own), in whole numbers.
                let halves = (2 * u64::from(shown)).saturating_sub(1);
                let compared = halves * u64::from(100 + USUAL_QUALITY) / (2 * u64::from(100 + own));
                u32::try_from(compared).unwrap_or(u32::MAX)
            }
        }
    }

    /// The number the trade site compares where the item shows `shown` of `defence`: brought to
    /// the quality compared ([`Self::compared`]), but for the block, which no quality raises.
    #[must_use]
    pub fn compared_defence(self, defence: Defence, shown: u32) -> u32 {
        if defence.is_raised_by_quality() {
            self.compared(shown)
        } else {
            shown
        }
    }

    /// The DPS the trade site compares `weapon` by, its physical one at the quality compared:
    /// the numbers the game rounded being the bounds of its physical damage, each is brought
    /// to it ([`Self::compared`]), and the DPS worked out from them as the trade site does,
    /// their average times the attacks per second the weapon shows. On the ten weapons read
    /// on 2026-12-26, the physical one was 0.57 to 3.2 under the number of the trade site,
    /// never above; brought to the usual quality from the DPS itself, a product of rounded
    /// numbers, it could be above. The elemental and the chaos DPS have no quality.
    #[must_use]
    pub fn compared_dps(self, weapon: &Weapon) -> Dps {
        match self {
            Self::Own => weapon.dps(),
            Self::Usual { .. } => weapon
                .with_physical_damage(|bound| self.compared(bound))
                .dps(),
        }
    }
}

/// Whether the trade site compares an item in `state` at its own quality: corrupted, as
/// measured; sanctified or mirrored, read as a corrupted one.
fn keeps_its_numbers(state: ItemState) -> bool {
    match state {
        ItemState::Corrupted
        | ItemState::TwiceCorrupted
        | ItemState::Sanctified
        | ItemState::Mirrored => true,
        ItemState::Fractured | ItemState::Unidentified => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::CopiedItem;

    /// A rare crown that shows 333 of armour: `quality`, its line of quality if it has one, and
    /// `states`, the lines of its states.
    fn crown(quality: &str, states: &str) -> Item {
        let text = format!(
            "Item Class: Helmets\nRarity: Rare\nGloom Guardian\nDivine Crown\n--------\n\
             {quality}Armour: 333 (augmented)\n--------\nItem Level: 80\n--------\n\
             {{ Prefix Modifier }}\n69% increased Armour{states}"
        );
        Item::parse(&CopiedItem::from_text(&text).expect("an item")).expect("read")
    }

    #[test]
    fn an_item_under_the_usual_quality_is_compared_at_it() {
        assert_eq!(
            ComparedQuality::of(&crown("", "")),
            ComparedQuality::Usual { own: 0 }
        );
        let ten = crown("Quality: +10% (augmented)\n", "");
        assert_eq!(
            ComparedQuality::of(&ten),
            ComparedQuality::Usual { own: 10 }
        );
        assert_eq!(ComparedQuality::of(&ten).raised_to(), Some(20));
        // A fractured item can still be raised.
        let fractured = crown("", "\n--------\nFractured Item");
        assert!(fractured.has_state(ItemState::Fractured));
        assert_eq!(
            ComparedQuality::of(&fractured),
            ComparedQuality::Usual { own: 0 }
        );
    }

    #[test]
    fn an_item_at_the_usual_quality_or_above_is_compared_at_its_own() {
        for quality in [20, 23, 30] {
            let item = crown(&format!("Quality: +{quality}% (augmented)\n"), "");
            assert_eq!(
                ComparedQuality::of(&item),
                ComparedQuality::Own,
                "{quality}"
            );
        }
        assert_eq!(ComparedQuality::Own.raised_to(), None);
    }

    #[test]
    fn an_item_nothing_can_raise_any_more_is_compared_at_its_own_quality() {
        for state in ["Corrupted", "Twice Corrupted", "Sanctified", "Mirrored"] {
            let item = crown("", &format!("\n--------\n{state}"));
            assert_eq!(ComparedQuality::of(&item), ComparedQuality::Own, "{state}");
            // Under the usual quality too.
            let item = crown(
                "Quality: +12% (augmented)\n",
                &format!("\n--------\n{state}"),
            );
            assert_eq!(ComparedQuality::of(&item), ComparedQuality::Own, "{state}");
        }
    }

    #[test]
    fn a_number_is_brought_to_the_usual_quality_from_half_a_point_under_it_rounded_down() {
        let without_quality = ComparedQuality::Usual { own: 0 };
        // 332.5 × 1.2 = 399, and 92.5 × 1.2 = 111: the crown of the test items.
        assert_eq!(without_quality.compared(333), 399);
        assert_eq!(without_quality.compared(93), 111);
        // 313.5 × 1.2 = 376.2 and 55.5 × 1.2 = 66.6, rounded down.
        assert_eq!(without_quality.compared(314), 376);
        assert_eq!(without_quality.compared(56), 66);
        // 75.5 × 120 / 110 = 82.4: an offer read on 2026-12-26 showed 76 of Runic Ward at 10 %
        // of quality, compared at 83 by the trade site.
        assert_eq!(ComparedQuality::Usual { own: 10 }.compared(76), 82);
        // 99.5 × 120 / 119 = 100.3: a point of quality still raises it.
        assert_eq!(ComparedQuality::Usual { own: 19 }.compared(100), 100);
        assert_eq!(without_quality.compared(1), 0);
        assert_eq!(without_quality.compared(0), 0);
    }

    #[test]
    fn a_number_compared_at_the_quality_of_the_item_is_the_one_it_shows() {
        assert_eq!(ComparedQuality::Own.compared(511), 511);
        assert_eq!(ComparedQuality::Own.compared(0), 0);
    }

    #[test]
    fn a_defence_is_brought_to_the_usual_quality_but_the_block_which_none_raises() {
        let without_quality = ComparedQuality::Usual { own: 0 };
        for raised in [
            Defence::Armour,
            Defence::Evasion,
            Defence::EnergyShield,
            Defence::RunicWard,
        ] {
            assert_eq!(
                without_quality.compared_defence(raised, 333),
                399,
                "{raised:?}"
            );
            assert_eq!(ComparedQuality::Own.compared_defence(raised, 333), 333);
        }
        // Raised, a block of 26 % would be compared at 30 %.
        assert_eq!(without_quality.compared_defence(Defence::Block, 26), 26);
        assert_eq!(
            ComparedQuality::Own.compared_defence(Defence::Block, 26),
            26
        );
    }

    /// The defences of the offers read on the trade site on 2026-12-26
    /// (`docs/trade-site-usage.md`): the number the offer shows, its quality in percent, whether
    /// it is corrupted, and the number the trade site compares it at.
    #[rustfmt::skip]
    const MEASURED: [(u32, u32, bool, u32); 72] = [
        // Body armours to 5 % of quality, not corrupted.
        (513, 2, false, 603), (510, 1, false, 606), (529, 5, false, 605), (526, 5, false, 601),
        (525, 5, false, 600), (505, 1, false, 600), (526, 4, false, 607), (512, 2, false, 602),
        (532, 5, false, 607), (521, 3, false, 607),
        // Body armours from 22 % of quality, corrupted or not.
        (607, 22, true, 607), (600, 22, true, 600), (602, 22, false, 602), (605, 23, false, 605),
        (604, 28, true, 604), (606, 23, true, 606), (607, 25, false, 607), (605, 23, false, 605),
        (601, 24, true, 601), (600, 26, true, 600),
        // Corrupted body armours to 12 % of quality.
        (264, 7, true, 264), (334, 6, true, 334), (335, 10, true, 335), (363, 5, true, 363),
        (321, 11, true, 321), (440, 3, true, 440), (310, 6, true, 310), (947, 6, true, 947),
        (268, 6, true, 268), (331, 7, true, 331), (347, 8, true, 347),
        // Runeforged armour pieces to 10 % of quality, each defence then its Runic Ward.
        (558, 10, false, 608), (76, 10, false, 83), (182, 2, false, 214), (69, 2, false, 82),
        (687, 8, false, 763), (75, 8, false, 83), (129, 5, false, 148), (128, 5, false, 146),
        (41, 5, false, 47), (230, 2, false, 271), (53, 2, false, 62), (495, 9, false, 545),
        (83, 9, false, 91), (294, 7, false, 330), (74, 7, false, 83), (372, 10, false, 406),
        (90, 10, false, 98), (434, 10, false, 473), (43, 10, false, 47), (101, 5, false, 115),
        (59, 5, false, 67),
        // Divine Crowns without quality, their armour then their energy shield.
        (289, 0, false, 347), (84, 0, false, 101), (244, 0, false, 293), (68, 0, false, 82),
        (327, 0, false, 392), (91, 0, false, 110), (197, 0, false, 236), (55, 0, false, 66),
        (197, 0, false, 236), (55, 0, false, 66), (276, 0, false, 331), (77, 0, false, 92),
        (217, 0, false, 260), (61, 0, false, 73), (260, 0, false, 312), (73, 0, false, 87),
        (296, 0, false, 355), (84, 0, false, 101), (355, 0, false, 426), (99, 0, false, 119),
    ];

    #[test]
    fn the_number_compared_is_never_above_the_one_the_trade_site_measured() {
        let mut under = [0_u32; 3];
        for (shown, quality, corrupted, measured) in MEASURED {
            let quality_line = match quality {
                0 => String::new(),
                quality => format!("Quality: +{quality}% (augmented)\n"),
            };
            let states = if corrupted {
                "\n--------\nCorrupted"
            } else {
                ""
            };
            let quality = ComparedQuality::of(&crown(&quality_line, states));
            let compared = quality.compared(shown);
            let case = format!("{shown} at {quality:?}: {compared}, measured {measured}");

            assert!(compared <= measured, "{case}");
            match quality {
                // As the offer shows it: the very number of the trade site.
                ComparedQuality::Own => assert_eq!(compared, measured, "{case}"),
                ComparedQuality::Usual { .. } => {
                    let gap = usize::try_from(measured - compared).expect("a small gap");
                    *under.get_mut(gap).expect(&case) += 1;
                }
            }
        }
        // Brought to the usual quality: the same for 3, 1 under for 45, 2 under for 3.
        assert_eq!(under, [3, 45, 3]);
    }

    /// A rare maul with `properties`, its lines of quality, of damage and of attacks per second,
    /// and `states`, the lines of its states.
    fn maul(properties: &str, states: &str) -> Item {
        let text = format!(
            "Item Class: Two Hand Maces\nRarity: Rare\nStorm Fall\nTemple Maul\n--------\n\
             {properties}\n--------\nItem Level: 80\n--------\n\
             {{ Prefix Modifier }}\n100% increased Physical Damage{states}"
        );
        Item::parse(&CopiedItem::from_text(&text).expect("an item")).expect("read")
    }

    /// The DPS the trade site compares `weapon` by.
    fn compared_dps(weapon: &Item) -> Dps {
        ComparedQuality::of(weapon).compared_dps(weapon.weapon().expect("a weapon"))
    }

    #[test]
    fn the_physical_damage_of_a_weapon_is_brought_to_the_usual_quality_bound_by_bound() {
        let damage = "Physical Damage: 20-40 (augmented)\nLightning Damage: 1-59 (lightning)\n\
                      Chaos Damage: 10-30 (chaos)\nAttacks per Second: 1.40";
        // 19.5 × 1.2 = 23.4 and 39.5 × 1.2 = 47.4, rounded down: a hit of 35 at 1.40, where the
        // weapon shows one of 30; its other damage as it is.
        assert_eq!(
            compared_dps(&maul(damage, "")),
            Dps {
                physical: 49.0,
                elemental: 42.0,
                chaos: 28.0
            }
        );
        // At 10 % of quality, 19.5 × 120 / 110 = 21.3 and 39.5 × 120 / 110 = 43.1: a hit of 32.
        let ten = maul(&format!("Quality: +10% (augmented)\n{damage}"), "");
        assert_eq!(compared_dps(&ten).physical, 44.8);
    }

    #[test]
    fn the_dps_of_a_weapon_compared_at_its_own_quality_is_the_one_it_shows() {
        let damage = "Physical Damage: 20-40 (augmented)\nLightning Damage: 1-59 (lightning)\n\
                      Attacks per Second: 1.40";
        let shown = Dps {
            physical: 42.0,
            elemental: 42.0,
            chaos: 0.0,
        };
        let at_the_usual_quality = maul(&format!("Quality: +20% (augmented)\n{damage}"), "");
        assert_eq!(compared_dps(&at_the_usual_quality), shown);
        let corrupted = maul(damage, "\n--------\nCorrupted");
        assert_eq!(compared_dps(&corrupted), shown);
    }

    /// The weapons of the offers read on the trade site on 2026-12-26
    /// (`docs/trade-site-usage.md`), none corrupted: the quality of the offer in percent, the
    /// physical damage and the attacks per second it shows, the physical DPS the trade site
    /// compares it by, and the one worked out here.
    const MEASURED_WEAPONS: [(u32, &str, &str, f64, f64); 10] = [
        (5, "58-269", "1.60", 300.0, 296.8),
        (6, "87-250", "1.60", 305.6, 303.2),
        (5, "174-286", "1.15", 302.45, 301.3),
        (8, "119-270", "1.40", 302.4, 301.0),
        (5, "137-321", "1.15", 300.72, 300.15),
        (9, "119-276", "1.40", 304.5, 303.1),
        (4, "159-262", "1.25", 303.13, 301.875),
        (9, "155-261", "1.35", 309.15, 307.8),
        (8, "89-235", "1.67", 300.6, 298.93),
        (6, "214-326", "1.00", 306.0, 304.5),
    ];

    #[test]
    fn the_physical_dps_compared_is_never_above_the_one_the_trade_site_measured() {
        for (quality, damage, speed, measured, expected) in MEASURED_WEAPONS {
            let weapon = maul(
                &format!(
                    "Quality: +{quality}% (augmented)\nPhysical Damage: {damage} (augmented)\n\
                     Attacks per Second: {speed}"
                ),
                "",
            );
            let compared = compared_dps(&weapon).physical;
            assert_eq!(compared, expected, "{damage} at {speed}");
            assert!(compared <= measured, "{damage} at {speed}");
        }
    }

    #[test]
    fn the_number_brought_to_the_usual_quality_is_never_above_what_the_item_reaches_there() {
        // Whatever the value the game rounded to `shown`, from half a point under it.
        for own in 0..USUAL_QUALITY {
            for shown in 1..=3000_u32 {
                let lowest = (f64::from(shown) - 0.5) * f64::from(100 + USUAL_QUALITY)
                    / f64::from(100 + own);
                let compared = f64::from(ComparedQuality::Usual { own }.compared(shown));
                assert!(compared <= lowest, "{shown} at {own} %: {compared}");
                assert!(compared > lowest - 1.0, "{shown} at {own} %: {compared}");
            }
        }
    }
}
