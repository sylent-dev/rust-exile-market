//! The orb the price of a currency reads best in, and what it is worth in each orb, as a row of
//! the Market tab and the block of a currency write it.

use serde::{Deserialize, Serialize};

use super::{Orb, Rates};

/// The Divine Orbs from which a price reads in them: under two, their decimals say less than
/// its Chaos Orbs do.
const DIVINE_ORBS_FROM: f64 = 2.0;
/// The Chaos Orbs from which a price reads in them.
const CHAOS_ORBS_FROM: f64 = 1.0;
/// The units that make one orb from which a price is turned around: "4.2 = 1 ex" rather than
/// "0.24 ex".
const TURNED_AROUND_FROM: f64 = 2.0;
/// The least amount of another orb worth telling: under it, it is written "<0.01".
const LEAST_AMOUNT: f64 = 0.01;

/// The price of one unit of a currency in an orb.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnitPrice {
    /// One unit is worth this many orbs.
    Orbs(f64),
    /// This many units make one orb.
    UnitsForOne(f64),
}

impl UnitPrice {
    /// The price of a unit worth `exalted` Exalted Orbs, above 0, in `orb`.
    #[must_use]
    pub fn of(exalted: f64, orb: Orb, rates: Rates) -> Self {
        let orbs = rates.amount_in(orb, exalted);
        let units = 1.0 / orbs;
        if units >= TURNED_AROUND_FROM {
            Self::UnitsForOne(units)
        } else {
            Self::Orbs(orbs)
        }
    }

    /// The price of a unit worth `orbs` of the same orb on another day, the same way round as this
    /// one, so that the two compare.
    #[must_use]
    pub fn on_a_day_at(self, orbs: f64) -> Self {
        match self {
            Self::Orbs(_) => Self::Orbs(orbs),
            Self::UnitsForOne(_) => Self::UnitsForOne(1.0 / orbs),
        }
    }
}

/// Units of a currency: the one of a row of the Market tab, or the stack copied.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Units {
    /// The price of one, in Exalted Orbs, above 0.
    pub each: f64,
    /// How many they are, one at least.
    pub count: u32,
    /// The orb they are, which they are never priced in; `None` for another currency.
    pub own: Option<Orb>,
}

impl Units {
    /// The orb their worth reads best in, the whole of a stack.
    #[must_use]
    pub fn best_orb(self, rates: Rates) -> Orb {
        let reads_in = |orb, least| self.own != Some(orb) && self.amount_in(orb, rates) >= least;
        if reads_in(Orb::Divine, DIVINE_ORBS_FROM) {
            Orb::Divine
        } else if reads_in(Orb::Chaos, CHAOS_ORBS_FROM) {
            Orb::Chaos
        } else if self.own != Some(Orb::Exalted) {
            Orb::Exalted
        } else if self.count == 1 {
            // Turned around: how many of them make a Divine Orb.
            Orb::Divine
        } else {
            // A few of them, too little of a Divine Orb to read.
            Orb::Chaos
        }
    }

    /// Their worth in the orbs but the best one ([`Self::best_orb`]), from the most worth: never
    /// in themselves, nor under a hundredth of an orb.
    #[must_use]
    pub fn also_worth(self, rates: Rates) -> Vec<(Orb, f64)> {
        let best = self.best_orb(rates);
        Orb::ALL
            .into_iter()
            .filter(|orb| *orb != best && Some(*orb) != self.own)
            .map(|orb| (orb, self.amount_in(orb, rates)))
            .filter(|(_, amount)| *amount >= LEAST_AMOUNT)
            .collect()
    }

    /// What the whole of them is worth in `orb`: the worth of a stack is never turned around.
    #[must_use]
    pub fn amount_in(self, orb: Orb, rates: Rates) -> f64 {
        rates.amount_in(orb, self.each * f64::from(self.count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: Rates = Rates {
        chaos: 20.0,
        divine: 400.0,
    };

    /// One unit worth `each` Exalted Orbs, of a currency that isn't an orb.
    fn one(each: f64) -> Units {
        Units {
            each,
            count: 1,
            own: None,
        }
    }

    /// `count` units of `orb`.
    fn orbs(count: u32, orb: Orb) -> Units {
        Units {
            each: RATES.exalted_per(orb),
            count,
            own: Some(orb),
        }
    }

    #[test]
    fn a_price_reads_in_divine_orbs_from_two_then_in_chaos_orbs_from_one() {
        for (exalted, orb) in [
            (800.0, Orb::Divine),
            (799.0, Orb::Chaos),
            (20.0, Orb::Chaos),
            (19.0, Orb::Exalted),
            (0.1, Orb::Exalted),
        ] {
            assert_eq!(one(exalted).best_orb(RATES), orb, "{exalted}");
        }
    }

    #[test]
    fn an_orb_is_never_priced_in_itself() {
        let price = |own| {
            let unit = orbs(1, own);
            let orb = unit.best_orb(RATES);
            (orb, UnitPrice::of(unit.each, orb, RATES))
        };

        assert_eq!(price(Orb::Divine), (Orb::Chaos, UnitPrice::Orbs(20.0)));
        assert_eq!(price(Orb::Chaos), (Orb::Exalted, UnitPrice::Orbs(20.0)));
        assert_eq!(
            price(Orb::Exalted),
            (Orb::Divine, UnitPrice::UnitsForOne(400.0))
        );
    }

    #[test]
    fn a_stack_reads_in_the_best_orb_for_the_whole_of_it() {
        // 7 at 5 Exalted Orbs each, more than a Chaos Orb together.
        let stack = Units {
            count: 7,
            ..one(5.0)
        };
        assert_eq!(stack.best_orb(RATES), Orb::Chaos);
        assert_eq!(
            stack.also_worth(RATES),
            [(Orb::Divine, 0.0875), (Orb::Exalted, 35.0)]
        );

        for (count, own, orb) in [
            (10, Orb::Divine, Orb::Chaos),
            // 2 Divine Orbs, then under it.
            (40, Orb::Chaos, Orb::Divine),
            (39, Orb::Chaos, Orb::Exalted),
            (800, Orb::Exalted, Orb::Divine),
            (799, Orb::Exalted, Orb::Chaos),
            // Under a Chaos Orb: 0.1 of one rather than less than 0.01 Divine Orb.
            (2, Orb::Exalted, Orb::Chaos),
        ] {
            assert_eq!(orbs(count, own).best_orb(RATES), orb, "{count} {own:?}");
        }
    }

    #[test]
    fn a_price_is_turned_around_when_two_units_make_one_orb() {
        let price = |exalted| UnitPrice::of(exalted, Orb::Exalted, RATES);

        assert_eq!(price(0.25), UnitPrice::UnitsForOne(4.0));
        assert_eq!(price(0.5), UnitPrice::UnitsForOne(2.0));
        assert_eq!(price(0.51), UnitPrice::Orbs(0.51));
        assert_eq!(price(3.0), UnitPrice::Orbs(3.0));
        // Another day, the same way round whatever its price.
        assert_eq!(price(0.25).on_a_day_at(0.8), UnitPrice::UnitsForOne(1.25));
        assert_eq!(price(3.0).on_a_day_at(0.25), UnitPrice::Orbs(0.25));
    }

    #[test]
    fn a_price_is_also_worth_the_other_orbs_from_a_hundredth() {
        assert_eq!(
            one(1000.0).also_worth(RATES),
            [(Orb::Chaos, 50.0), (Orb::Exalted, 1000.0)]
        );
        assert_eq!(
            one(40.0).also_worth(RATES),
            [(Orb::Divine, 0.1), (Orb::Exalted, 40.0)]
        );
        // 0.01 Divine Orb, then under it.
        assert_eq!(
            one(4.0).also_worth(RATES),
            [(Orb::Divine, 0.01), (Orb::Chaos, 0.2)]
        );
        assert_eq!(one(3.0).also_worth(RATES), [(Orb::Chaos, 0.15)]);
        // Neither in itself: the Divine Orb reads in Chaos Orbs.
        assert_eq!(
            orbs(1, Orb::Divine).also_worth(RATES),
            [(Orb::Exalted, 400.0)]
        );
    }
}
