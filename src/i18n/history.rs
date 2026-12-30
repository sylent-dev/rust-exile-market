//! The texts of the item history.

use super::Translator;
use super::ids::{HISTORY_COUNT, POSSIBLE_COUNT};

impl Translator {
    /// How many items the history holds: "24 items".
    #[must_use]
    pub fn history_count(&self, count: usize) -> String {
        self.format_with(HISTORY_COUNT, "count", count)
    }

    /// In place of the price of an unidentified unique, how many uniques it can be: "3 possible".
    #[must_use]
    pub fn possible_count(&self, count: usize) -> String {
        self.format_with(POSSIBLE_COUNT, "count", count)
    }
}
