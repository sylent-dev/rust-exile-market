//! A text as the strings of the stats are looked up. One file for two crates: the application
//! looks a copied line up by it, and the generator of the game data includes this file by its
//! path (`tools/game-data/src/stats.rs`) to merge the stats a line can't tell apart. Written
//! twice, the two would drift, and two stats the application reads as one would stay apart in
//! the data, one id searched in place of two.

/// A line as the strings are looked up: the no-break spaces of French (`#\u{a0}%`) as
/// spaces, and each line without the spaces around it.
#[must_use]
pub fn normalize(text: &str) -> String {
    text.replace(['\u{a0}', '\u{202f}'], " ")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
}
