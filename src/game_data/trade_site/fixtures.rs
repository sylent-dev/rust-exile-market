//! The stats of the trade site the tests read: a few templates, some unknown to the data of
//! the game, read by the tests of the lines, of the copied modifiers, of the stat filters and of
//! the roll differences.

use super::TradeStats;
use crate::item_names::StatTemplate;

/// The templates of `pairs` of id and text.
pub(super) fn templates(pairs: &[(&str, &str)]) -> Vec<StatTemplate> {
    pairs
        .iter()
        .map(|&(id, text)| StatTemplate {
            id: id.to_owned(),
            text: text.to_owned(),
        })
        .collect()
}

/// The trade site listing the templates of `pairs` of id and text in English, and none in
/// French.
pub fn english_trade_stats(pairs: &[(&str, &str)]) -> TradeStats {
    TradeStats::new(&templates(pairs), &[])
}

/// A few templates of the trade site on 2026-10-26, which Exiled Exchange 2 doesn't know (the
/// Sacrifice), or not in their group (the prefixes allowed as a rune; the Mark skills too until
/// Path of Exile 2 1.0, whose data know them as a rune), and fake new modifiers; one it knows
/// (the maximum Life). They are all the trade site lists: any other stat of the game data has
/// no id listed, and its lines can't be searched.
pub fn trade_stats() -> TradeStats {
    TradeStats::new(
        &templates(&[
            ("explicit.stat_3299347043", "# to maximum Life"),
            (
                "explicit.stat_3076483222|49977",
                "Sacrifice up to 10 Chaos Orbs to receive double on Trial completion",
            ),
            ("rune.stat_1992191903", "# to Level of all Mark Skills"),
            ("rune.stat_3182714256", "# Prefix Modifier allowed"),
            ("explicit.stat_1000000001", "#% reduced Damage per Patch"),
            (
                "explicit.stat_1000000002",
                "Gain # Patches\nwhile it Patches",
            ),
        ]),
        &templates(&[
            (
                "explicit.stat_1000000001",
                "#% de Réduction des Dégâts par patch",
            ),
            (
                "explicit.stat_1000000003",
                "#% de Réduction de quelque chose",
            ),
        ]),
    )
}
