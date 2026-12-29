//! The texts of the Market tab.

use super::{Message, Translator};
use crate::exchange_currencies::Category;

impl Translator {
    /// The name of `category`, e.g. "Soul Cores".
    #[cfg_attr(not(test), expect(dead_code, reason = "the Market tab, step 26d"))]
    #[must_use]
    pub fn category(&self, category: Category) -> String {
        self.text(match category {
            Category::Currency => Message::CategoryCurrency,
            Category::Abyss => Message::CategoryAbyss,
            Category::AtzirisTemple => Message::CategoryAtzirisTemple,
            Category::Breach => Message::CategoryBreach,
            Category::Conquerors => Message::CategoryConquerors,
            Category::Delirium => Message::CategoryDelirium,
            Category::Essences => Message::CategoryEssences,
            Category::Expedition => Message::CategoryExpedition,
            Category::Fragments => Message::CategoryFragments,
            Category::Idols => Message::CategoryIdols,
            Category::LineageGems => Message::CategoryLineageGems,
            Category::Ritual => Message::CategoryRitual,
            Category::Runes => Message::CategoryRunes,
            Category::SoulCores => Message::CategorySoulCores,
            Category::UncutGems => Message::CategoryUncutGems,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::Language;

    #[test]
    fn each_category_has_its_name_in_the_language_of_the_player() {
        let names =
            |category| Language::ALL.map(|language| Translator::new(language).category(category));

        for (category, english, french) in [
            (Category::Currency, "Currency", "Monnaie"),
            (Category::Abyss, "Abyss", "Abysse"),
            (
                Category::AtzirisTemple,
                "Atziri's Temple",
                "Temple d'Atziri",
            ),
            (Category::Breach, "Breach", "Brèche"),
            (Category::Conquerors, "Conquerors", "Conquérants"),
            (Category::Delirium, "Delirium", "Délire"),
            (Category::Essences, "Essences", "Essences"),
            (Category::Expedition, "Expedition", "Expédition"),
            (Category::Fragments, "Fragments", "Fragments"),
            (Category::Idols, "Idols", "Idoles"),
            (Category::LineageGems, "Lineage Gems", "Gemmes de lignée"),
            (Category::Ritual, "Ritual", "Rituel"),
            (Category::Runes, "Runes", "Runes"),
            (Category::SoulCores, "Soul Cores", "Noyaux d'âme"),
            (Category::UncutGems, "Uncut Gems", "Gemmes brutes"),
        ] {
            assert_eq!(names(category), [english, french]);
        }
    }
}
