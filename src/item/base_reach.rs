//! What the base of an item is weighed at: the quality any item of the base may have, and what
//! the base reaches of a property that quality raises, a defence of an armour piece or the
//! physical damage of a weapon.

use super::USUAL_QUALITY;

/// What lines of an item give a property of its base: what they add to it, and their increase
/// in percent.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PropertyLines {
    pub added: f64,
    pub increased: f64,
}

/// The quality the base of an item at the quality `own` is weighed at, in percent: the usual
/// one, which any item of the base may have, or `own` when it is higher.
#[must_use]
pub fn quality_of_the_base(own: u32) -> u32 {
    own.max(USUAL_QUALITY)
}

/// What the base of an item reaches of a property with the lines it `keeps` (its runes, which
/// any item of the base may have), from the item at `quality` (in percent) that shows `shown`
/// of it, whose `lines` (its modifiers and runes) the property counts: weighed at the quality
/// of the base ([`quality_of_the_base`]), never under zero, not rounded. The property counts
/// what the lines add first, then their increase, then the quality apart: the reading that
/// gives the armour pieces of the test items a whole base, and the two copies of one weapon
/// base among them, with other lines, the same whole damage (`docs/game-data.md`).
pub(super) fn reached_by_the_base(
    shown: f64,
    quality: u32,
    lines: PropertyLines,
    keeps: PropertyLines,
) -> f64 {
    let percent = |value: f64| 1.0 + value / 100.0;
    let base = shown / (percent(lines.increased) * percent(f64::from(quality))) - lines.added;
    (base + keeps.added).max(0.0)
        * percent(keeps.increased)
        * percent(f64::from(quality_of_the_base(quality)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_is_weighed_at_the_usual_quality_or_at_the_one_of_the_item_when_higher() {
        assert_eq!(quality_of_the_base(0), 20);
        assert_eq!(quality_of_the_base(19), 20);
        assert_eq!(quality_of_the_base(20), 20);
        assert_eq!(quality_of_the_base(21), 21);
    }

    #[test]
    fn lines_that_add_more_than_the_item_shows_leave_nothing_to_its_base() {
        let lines = |added| PropertyLines {
            added,
            increased: 0.0,
        };
        let none = PropertyLines::default();
        // 10 shown, of which the lines add 50: nothing, not 40 under zero raised by the
        // quality.
        assert_eq!(reached_by_the_base(10.0, 0, lines(50.0), none), 0.0);
        // A rune of 30 among them, kept: still nothing, what is left being 20 under zero; not
        // the 30 of the rune over a base brought back to zero.
        assert_eq!(reached_by_the_base(10.0, 0, lines(50.0), lines(30.0)), 0.0);
        // One of 45, kept: the 5 it leaves over zero, at the usual quality.
        assert_eq!(reached_by_the_base(10.0, 0, lines(50.0), lines(45.0)), 6.0);
    }
}
