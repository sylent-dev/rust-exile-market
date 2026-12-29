//! The orb the price of a currency reads best in, and what it is worth in each orb, as a row of
//! the Market tab and what it unfolds write it.

use super::{Orb, Rates};

/// The Divine Orbs from which a price reads in them: under two, their decimals say less than
/// its Chaos Orbs do.
const DIVINE_ORBS_FROM: f64 = 2.0;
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
}

/// The orb in which `exalted` Exalted Orbs of a currency read best, one unit or a stack: never
/// the currency itself, `own` when it is one of the orbs.
#[must_use]
pub fn best_orb(exalted: f64, own: Option<Orb>, rates: Rates) -> Orb {
    match own {
        Some(Orb::Divine) => Orb::Chaos,
        Some(Orb::Chaos) => Orb::Exalted,
        Some(Orb::Exalted) => Orb::Divine,
        None => {
            if rates.amount_in(Orb::Divine, exalted) >= DIVINE_ORBS_FROM {
                Orb::Divine
            } else if rates.amount_in(Orb::Chaos, exalted) >= 1.0 {
                Orb::Chaos
            } else {
                Orb::Exalted
            }
        }
    }
}

/// What `exalted` Exalted Orbs of a currency are worth in the orbs but the best one
/// ([`best_orb`]), from the most worth: never in itself, `own`, nor under a hundredth of one.
#[must_use]
pub fn also_worth(exalted: f64, own: Option<Orb>, rates: Rates) -> Vec<(Orb, f64)> {
    let best = best_orb(exalted, own, rates);
    Orb::ALL
        .into_iter()
        .filter(|orb| *orb != best && Some(*orb) != own)
        .map(|orb| (orb, rates.amount_in(orb, exalted)))
        .filter(|(_, amount)| *amount >= LEAST_AMOUNT)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: Rates = Rates {
        chaos: 20.0,
        divine: 400.0,
    };

    #[test]
    fn a_price_reads_in_divine_orbs_from_two_then_in_chaos_orbs_from_one() {
        for (exalted, orb) in [
            (800.0, Orb::Divine),
            (799.0, Orb::Chaos),
            (20.0, Orb::Chaos),
            (19.0, Orb::Exalted),
            (0.1, Orb::Exalted),
        ] {
            assert_eq!(best_orb(exalted, None, RATES), orb, "{exalted}");
        }
    }

    #[test]
    fn an_orb_is_never_priced_in_itself() {
        let price = |own, exalted| {
            let orb = best_orb(exalted, Some(own), RATES);
            (orb, UnitPrice::of(exalted, orb, RATES))
        };

        assert_eq!(
            price(Orb::Divine, 400.0),
            (Orb::Chaos, UnitPrice::Orbs(20.0))
        );
        assert_eq!(
            price(Orb::Chaos, 20.0),
            (Orb::Exalted, UnitPrice::Orbs(20.0))
        );
        assert_eq!(
            price(Orb::Exalted, 1.0),
            (Orb::Divine, UnitPrice::UnitsForOne(400.0))
        );
        // Nor a stack of it, whose worth would read in it.
        assert_eq!(best_orb(4000.0, Some(Orb::Divine), RATES), Orb::Chaos);
    }

    #[test]
    fn a_price_is_turned_around_when_two_units_make_one_orb() {
        let price = |exalted| UnitPrice::of(exalted, Orb::Exalted, RATES);

        assert_eq!(price(0.25), UnitPrice::UnitsForOne(4.0));
        assert_eq!(price(0.5), UnitPrice::UnitsForOne(2.0));
        assert_eq!(price(0.51), UnitPrice::Orbs(0.51));
        assert_eq!(price(3.0), UnitPrice::Orbs(3.0));
    }

    #[test]
    fn a_price_is_also_worth_the_other_orbs_from_a_hundredth() {
        assert_eq!(
            also_worth(1000.0, None, RATES),
            [(Orb::Chaos, 50.0), (Orb::Exalted, 1000.0)]
        );
        assert_eq!(
            also_worth(40.0, None, RATES),
            [(Orb::Divine, 0.1), (Orb::Exalted, 40.0)]
        );
        // 0.01 Divine Orb, then under it.
        assert_eq!(
            also_worth(4.0, None, RATES),
            [(Orb::Divine, 0.01), (Orb::Chaos, 0.2)]
        );
        assert_eq!(also_worth(3.0, None, RATES), [(Orb::Chaos, 0.15)]);
        // Neither in itself: the Divine Orb reads in Chaos Orbs.
        assert_eq!(
            also_worth(400.0, Some(Orb::Divine), RATES),
            [(Orb::Exalted, 400.0)]
        );
    }
}
