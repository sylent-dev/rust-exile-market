//! What the player searches in the market.

use crate::i18n;
use crate::language::Language;
use crate::price::currency_list::ListedCurrency;
use crate::price::currency_search::{Found, SearchedText};

/// The search of the market, and what it finds, kept from one frame to the next.
#[derive(Debug, Default)]
pub(super) struct Search {
    /// The text of the field, as the player typed it.
    pub(super) typed: String,
    /// What it searches; none without a letter nor a digit, when the list is shown.
    text: Option<SearchedText>,
    /// What the text finds, for a player who reads that language; none until it is searched.
    found: Option<(Language, Found)>,
}

impl Search {
    /// Reads the text typed; whether it searches something else than before.
    pub(super) fn read_typed(&mut self) -> bool {
        let text = SearchedText::new(&self.typed);
        let is_other = text != self.text;
        self.text = text;
        is_other
    }

    /// Whether the results take the place of the list.
    pub(super) fn is_on(&self) -> bool {
        self.text.is_some()
    }

    /// Lets go of what was found, to search again.
    pub(super) fn renew(&mut self) {
        self.found = None;
    }

    /// Searches the text among `currencies`, unless it was already for a player who reads
    /// `language`.
    pub(super) fn find(&mut self, currencies: &[ListedCurrency], language: Language) {
        let Some(text) = &self.text else {
            return;
        };
        if self
            .found
            .as_ref()
            .is_none_or(|(read, _)| *read != language)
        {
            let found = text.find(currencies, i18n::categories(language), language);
            self.found = Some((language, found));
        }
    }

    /// What the text finds; none without a text.
    pub(super) fn found(&self) -> Option<&Found> {
        self.text.as_ref()?;
        self.found.as_ref().map(|(_, found)| found)
    }
}
