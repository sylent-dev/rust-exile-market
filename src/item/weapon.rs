//! The damage and the speed of a weapon, read from its properties, for its damage per second.
//!
//! The properties already count the quality and the modifiers of the weapon (`augmented`):
//! its DPS is the average of each damage range times its attacks per second.

use super::Property;
use super::base_reach::{PropertyLines, reached_by_the_base};
use super::labels::Labels;
use crate::format;

/// The decimals a DPS is exact to: the average of a whole damage is a multiple of a half, and
/// the attacks per second are written with two decimals.
const DPS_DECIMALS: u8 = 3;

/// `dps` without the noise of the product it comes from, rounded to [`DPS_DECIMALS`]: a `f64`
/// holds 1.40 a little under it, so that 45 × 1.40 gives 62.999…, which a minimum rounded down
/// would turn into a whole point lost.
fn without_noise(dps: f64) -> f64 {
    format::rounded(dps, DPS_DECIMALS)
}

/// The kind of damage of a range, told by the marker after it in every language, e.g.
/// `1-50 (lightning)`; a range without marker is physical.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageKind {
    Physical,
    Elemental,
    Chaos,
}

impl DamageKind {
    /// The kind of the marker `marker`, without its parentheses.
    fn of_marker(marker: &str) -> Option<Self> {
        match marker {
            "fire" | "cold" | "lightning" => Some(Self::Elemental),
            "chaos" => Some(Self::Chaos),
            _ => None,
        }
    }
}

/// A damage range of a weapon, e.g. `74-231`: whole numbers, which the game rounded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DamageRange {
    kind: DamageKind,
    min: u32,
    max: u32,
}

impl DamageRange {
    /// The average damage of a hit in this range.
    fn average(self) -> f64 {
        f64::midpoint(f64::from(self.min), f64::from(self.max))
    }
}

/// The damage per second of a weapon, by kind: each the nearest `f64` to its exact value,
/// which has [`DPS_DECIMALS`] decimals at most.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Dps {
    pub physical: f64,
    /// Fire, cold and lightning together.
    pub elemental: f64,
    pub chaos: f64,
}

/// The largest DPS shown: far over any weapon, under the largest `u32`.
const MAX_DPS: f64 = 1e6;

/// A DPS of [`Dps`] rounded to a whole number, as the item block and the filters of the DPS
/// show it; none when it rounds to zero, or past [`MAX_DPS`].
#[must_use]
pub fn whole_dps(dps: f64) -> Option<u32> {
    let rounded = dps.round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive DPS under MAX_DPS"
    )]
    (1.0..=MAX_DPS).contains(&rounded).then_some(rounded as u32)
}

/// What lines of a weapon add to the damage and the speed of its base: their increased
/// physical damage in percent, their added physical and elemental damage (the average of a
/// hit), their increased attack speed in percent.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WeaponLines {
    pub increased_physical: f64,
    pub added_physical: f64,
    pub added_elemental: f64,
    pub attack_speed: f64,
}

impl WeaponLines {
    /// What they give the physical damage of the base.
    fn physical(self) -> PropertyLines {
        PropertyLines {
            added: self.added_physical,
            increased: self.increased_physical,
        }
    }
}

/// The damage per second the base of a weapon reaches, of the kinds a filter searches, rounded
/// like [`Dps`] so that a weapon with nothing but its base reaches its own DPS exactly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BaseDps {
    pub physical: f64,
    /// Fire, cold and lightning together.
    pub elemental: f64,
}

/// The damage and the speed of a weapon.
#[derive(Debug, Clone, PartialEq)]
pub struct Weapon {
    damage: Vec<DamageRange>,
    attacks_per_second: f64,
}

impl Weapon {
    /// The damage and the speed of a weapon, from the `properties` of the item, named in the
    /// words of `labels`; none for an item without attacks per second or damage.
    pub(super) fn read(properties: &[Property], labels: &Labels) -> Option<Self> {
        let mut damage = Vec::new();
        let mut attacks_per_second = None;
        for Property { name, value, .. } in properties {
            if name == labels.attacks_per_second {
                attacks_per_second = value.parse::<f64>().ok();
            } else if let Some(ranges) = damage_ranges(value) {
                // A physical range has no marker: only the physical damage line has one.
                let physical = ranges
                    .iter()
                    .any(|range| range.kind == DamageKind::Physical);
                if !physical || name == labels.physical_damage {
                    damage.extend(ranges);
                }
            }
        }
        let attacks_per_second = attacks_per_second?;
        (!damage.is_empty()).then_some(Self {
            damage,
            attacks_per_second,
        })
    }

    /// The weapon with each bound of its physical damage turned into `raised` of it: what it
    /// deals at another quality, which raises its physical damage alone.
    #[must_use]
    pub fn with_physical_damage(&self, raised: impl Fn(u32) -> u32) -> Self {
        let damage = self.damage.iter().map(|&range| match range.kind {
            DamageKind::Physical => DamageRange {
                min: raised(range.min),
                max: raised(range.max),
                ..range
            },
            DamageKind::Elemental | DamageKind::Chaos => range,
        });
        Self {
            damage: damage.collect(),
            attacks_per_second: self.attacks_per_second,
        }
    }

    /// The damage per second of each kind, without the noise of its product
    /// ([`without_noise`]).
    #[must_use]
    pub fn dps(&self) -> Dps {
        let per_second = |kind| without_noise(self.hit(kind) * self.attacks_per_second);
        Dps {
            physical: per_second(DamageKind::Physical),
            elemental: per_second(DamageKind::Elemental),
            chaos: per_second(DamageKind::Chaos),
        }
    }

    /// The average damage of a hit of `kind`.
    fn hit(&self, kind: DamageKind) -> f64 {
        self.damage
            .iter()
            .filter(|range| range.kind == kind)
            .map(|range| range.average())
            .sum()
    }

    /// The DPS its base reaches with the lines it `keeps` (its runes, which any weapon of the
    /// base may have), from the weapon at `quality` (in percent) whose `lines` (its modifiers
    /// and runes) the properties count. The quality raises the physical damage alone, which
    /// the base reaches as a defence of an armour piece ([`reached_by_the_base`]); the
    /// elemental damage only loses what the lines add and keeps what its runes do, never
    /// under zero, and the attack speed multiplies both apart.
    #[must_use]
    pub fn base_dps(&self, quality: u32, lines: WeaponLines, keeps: WeaponLines) -> BaseDps {
        let percent = |value: f64| 1.0 + value / 100.0;
        let physical = reached_by_the_base(
            self.hit(DamageKind::Physical),
            quality,
            lines.physical(),
            keeps.physical(),
        );
        let elemental = (self.hit(DamageKind::Elemental) - lines.added_elemental
            + keeps.added_elemental)
            .max(0.0);
        let speed =
            self.attacks_per_second / percent(lines.attack_speed) * percent(keeps.attack_speed);
        BaseDps {
            physical: without_noise(physical * speed),
            elemental: without_noise(elemental * speed),
        }
    }
}

/// The damage ranges of the value of a damage property, e.g. `74-231` or
/// `10-20 (fire), 1-30 (lightning)`; `None` when a part can't be read.
fn damage_ranges(value: &str) -> Option<Vec<DamageRange>> {
    value
        .split(", ")
        .map(|part| {
            let (range, kind) = match part.strip_suffix(')').and_then(|p| p.rsplit_once(" (")) {
                Some((range, marker)) => (range, DamageKind::of_marker(marker)?),
                None => (part, DamageKind::Physical),
            };
            let (min, max) = range.split_once('-')?;
            Some(DamageRange {
                kind,
                min: min.trim().parse().ok()?,
                max: max.trim().parse().ok()?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(kind: DamageKind, min: u32, max: u32) -> DamageRange {
        DamageRange { kind, min, max }
    }

    #[test]
    fn a_dps_under_one_or_past_the_largest_isnt_shown() {
        assert_eq!(whole_dps(0.4), None);
        assert_eq!(whole_dps(244.6), Some(245));
        assert_eq!(whole_dps(2e6), None);
    }

    #[test]
    fn the_dps_of_the_base_leaves_out_the_lines_and_takes_the_usual_quality() {
        let none = WeaponLines::default();
        let base = |physical, elemental| BaseDps {
            physical,
            elemental,
        };
        // 10-20, a hit of 15, with 20 % increased physical damage and no quality: 12.5 from
        // the base, 15 at 20 % quality.
        let weapon = Weapon {
            damage: vec![range(DamageKind::Physical, 10, 20)],
            attacks_per_second: 1.0,
        };
        let increased = WeaponLines {
            increased_physical: 20.0,
            ..none
        };
        assert_eq!(weapon.base_dps(0, increased, none), base(15.0, 0.0));
        // Its own quality, higher, multiplying apart: 15 / (1.2 × 1.3) × 1.3 = 12.5.
        assert_eq!(weapon.base_dps(30, increased, none), base(12.5, 0.0));
        // Added damage and attack speed: (40 - 10) × 1.2 × (1.2 / 1.2) = 36; no elemental
        // damage of the base under the 30 a modifier adds.
        let weapon = Weapon {
            damage: vec![
                range(DamageKind::Physical, 30, 50),
                range(DamageKind::Elemental, 1, 59),
            ],
            attacks_per_second: 1.2,
        };
        let lines = WeaponLines {
            added_physical: 10.0,
            added_elemental: 30.0,
            attack_speed: 20.0,
            ..none
        };
        assert_eq!(weapon.base_dps(0, lines, none), base(36.0, 0.0));
        // Lines that add more elemental damage than the weapon shows leave none to its base.
        let more = WeaponLines {
            added_elemental: 40.0,
            ..lines
        };
        assert_eq!(weapon.base_dps(0, more, none), base(36.0, 0.0));
        // Runes kept, which any weapon of the base may have: their 10 added and their 20 %
        // of attack speed stay, (30 + 10) × 1.2 × 1.2 = 57.6, and their 30 of elemental
        // damage, 30 × 1.2 = 36; the quality raises the physical damage only.
        assert_eq!(weapon.base_dps(0, lines, lines), base(57.6, 36.0));
        // The lines that add 40 of elemental damage, 30 of them from the runes kept: the 20
        // left over zero with them, (30 - 40 + 30) × 1.2 = 24, not the 30 of the runes over a
        // damage brought back to zero.
        assert_eq!(weapon.base_dps(0, more, lines), base(57.6, 24.0));
        // A rune that adds 20 and a rune of 20 % on a hit of 30 of the base, with a modifier of
        // 50 %: the base keeps what its runes add first, then their increase,
        // (30 + 20) × 1.2 × 1.2, not 30 × 1.2 + 20.
        let weapon = Weapon {
            damage: vec![range(DamageKind::Physical, 70, 100)],
            attacks_per_second: 1.0,
        };
        let lines = WeaponLines {
            increased_physical: 70.0,
            added_physical: 20.0,
            ..none
        };
        let runes = WeaponLines {
            increased_physical: 20.0,
            added_physical: 20.0,
            ..none
        };
        assert_eq!(weapon.base_dps(0, lines, runes), base(72.0, 0.0));
    }

    #[test]
    fn the_dps_of_a_weapon_and_of_its_base_lose_the_noise_of_their_product() {
        let none = WeaponLines::default();
        // A weapon dealing `least` to `most` of each kind, at `speed` attacks per second.
        let weapon = |least: u32, most: u32, speed: f64| Weapon {
            damage: [
                DamageKind::Physical,
                DamageKind::Elemental,
                DamageKind::Chaos,
            ]
            .map(|kind| range(kind, least, most))
            .to_vec(),
            attacks_per_second: speed,
        };
        // 30-60 at 1.40: 63 a second, not the 62.999… of the product in a `f64`; at 20 %
        // quality, its base reaches the same 63.
        let maul = weapon(30, 60, 1.40);
        assert_eq!(maul.dps().physical, 63.0);
        assert_eq!(maul.base_dps(20, none, none).physical, 63.0);
        // 12 % of increased physical damage divided out of 30-44 at 1.12 and 20 % quality: the
        // base reaches 37, not the 36.999… of the division in a `f64`.
        let increased = WeaponLines {
            increased_physical: 12.0,
            ..none
        };
        let sword = weapon(30, 44, 1.12);
        assert_eq!(sword.base_dps(20, increased, none).physical, 37.0);
        // Every sum of the least and the most up to 1,600, a hit of 800, at every speed from
        // 0.80 to 2.50.
        for least_and_most in 2..=1600_u32 {
            for hundredths in 80..=250_u32 {
                let exact = f64::from(least_and_most * hundredths) / 200.0;
                let weapon = weapon(1, least_and_most - 1, f64::from(hundredths) / 100.0);
                assert_eq!(
                    weapon.dps(),
                    Dps {
                        physical: exact,
                        elemental: exact,
                        chaos: exact
                    },
                    "{least_and_most} at {hundredths}"
                );
                assert_eq!(
                    weapon.base_dps(20, none, none),
                    BaseDps {
                        physical: exact,
                        elemental: exact
                    },
                    "{least_and_most} at {hundredths}"
                );
            }
        }
    }

    #[test]
    fn reads_the_ranges_and_their_kinds() {
        assert_eq!(
            damage_ranges("381-705"),
            Some(vec![range(DamageKind::Physical, 381, 705)])
        );
        assert_eq!(
            damage_ranges("10-20 (fire), 1-30 (lightning)"),
            Some(vec![
                range(DamageKind::Elemental, 10, 20),
                range(DamageKind::Elemental, 1, 30)
            ])
        );
        assert_eq!(
            damage_ranges("12-24 (chaos)"),
            Some(vec![range(DamageKind::Chaos, 12, 24)])
        );
        assert_eq!(damage_ranges("5 (unknown)"), None);
        assert_eq!(damage_ranges("high"), None);
        // A bound is a whole number in the game.
        assert_eq!(damage_ranges("12.5-24"), None);
    }

    #[test]
    fn the_physical_damage_alone_is_turned_into_what_the_weapon_deals_at_another_quality() {
        let weapon = Weapon {
            damage: vec![
                range(DamageKind::Physical, 74, 231),
                range(DamageKind::Elemental, 10, 273),
                range(DamageKind::Chaos, 10, 30),
            ],
            attacks_per_second: 2.0,
        };

        assert_eq!(
            weapon.with_physical_damage(|bound| bound + 10),
            Weapon {
                damage: vec![
                    range(DamageKind::Physical, 84, 241),
                    range(DamageKind::Elemental, 10, 273),
                    range(DamageKind::Chaos, 10, 30),
                ],
                attacks_per_second: 2.0,
            }
        );
    }

    #[test]
    fn the_dps_is_the_average_damage_times_the_attacks_per_second() {
        let weapon = Weapon {
            damage: vec![
                range(DamageKind::Physical, 74, 231),
                range(DamageKind::Elemental, 10, 273),
                range(DamageKind::Chaos, 10, 30),
            ],
            attacks_per_second: 2.0,
        };

        assert_eq!(
            weapon.dps(),
            Dps {
                physical: 305.0,
                elemental: 283.0,
                chaos: 40.0
            }
        );
    }
}
