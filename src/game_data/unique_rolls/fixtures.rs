//! The modifiers poe2scout writes for the uniques of the tests, read by the tests of their
//! rolls and of the stats shown.

use super::UniqueModifiers;

/// Each of `modifiers`, as poe2scout writes it.
pub(super) fn written(modifiers: &[&str]) -> Vec<String> {
    modifiers
        .iter()
        .map(|&modifier| modifier.to_owned())
        .collect()
}

/// The modifiers of Soul Tether written by poe2scout (its answer of 2026-10-30).
pub fn soul_tether_modifiers() -> UniqueModifiers {
    UniqueModifiers {
        implicit: written(&[
            "(15-20)% increased Charm Effect Duration",
            "Has (1-3) Charm Slots",
        ]),
        explicit: written(&[
            "+(40-60) to maximum Energy Shield",
            "You lose (5-5)% of maximum Energy Shield per second",
            "Excess Life Recovery from Leech is applied to Energy Shield",
        ]),
    }
}
