//! What the base of an item is weighed at: the quality any item of the base may have.

use super::USUAL_QUALITY;

/// The quality the base of an item at the quality `own` is weighed at, in percent: the usual
/// one, which any item of the base may have, or `own` when it is higher.
#[must_use]
pub fn quality_of_the_base(own: u32) -> u32 {
    own.max(USUAL_QUALITY)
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
}
