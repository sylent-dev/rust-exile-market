//! The texts of a currency: its block, and its category.

use std::sync::LazyLock;

use fluent_bundle::FluentArgs;

use super::ids::{DATE, NO_CURRENCY_FOUND, PRICE_EACH, PRICE_ON_DATE, STACK_OF};
use super::{Message, Translator};
use crate::dates::Day;
use crate::exchange_currencies::Category;
use crate::language::{Language, PerLanguage};
use crate::price::currency_list::{NamedCategory, named_categories};

/// The categories in the order of the Market tab for a player who reads `language`, with their names
/// in each: worked out once, at the first call.
#[must_use]
pub fn categories(language: Language) -> &'static [NamedCategory] {
    static CATEGORIES: LazyLock<PerLanguage<Vec<NamedCategory>>> = LazyLock::new(|| {
        let english = Translator::new(Language::English);
        let french = Translator::new(Language::French);
        let order = |language| {
            named_categories(language, |category| PerLanguage {
                english: english.category(category),
                french: french.category(category),
            })
        };
        PerLanguage {
            english: order(Language::English),
            french: order(Language::French),
        }
    });
    CATEGORIES.of(language)
}

impl Translator {
    /// The size of a copied stack, under its name: "Stack of 7".
    #[must_use]
    pub fn stack_of(&self, size: u32) -> String {
        self.format_with(STACK_OF, "size", size)
    }

    /// The `price` of one unit of a stack: "5.24 ex each".
    #[must_use]
    pub fn price_each(&self, price: &str) -> String {
        self.format_with(PRICE_EACH, "price", price)
    }

    /// A day, without its year: "Dec 22".
    #[must_use]
    pub fn date(&self, day: Day) -> String {
        let (month, date) = day.month_and_date();
        let mut args = FluentArgs::new();
        args.set("month", month);
        args.set("day", date);
        self.format(DATE, Some(&args))
    }

    /// The `price` of a currency on a `day`: "Dec 22: 7.91 ex".
    #[must_use]
    pub fn price_on_date(&self, day: Day, price: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("date", self.date(day));
        args.set("price", price);
        self.format(PRICE_ON_DATE, Some(&args))
    }

    /// What takes the place of the list when the `text` typed finds no currency.
    #[must_use]
    pub fn no_currency_found(&self, text: &str) -> String {
        self.format_with(NO_CURRENCY_FOUND, "text", text)
    }

    /// The name of `category`, e.g. "Soul Cores".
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
    fn a_date_is_written_as_each_language_does() {
        let dates = |language| {
            let translator = Translator::new(language);
            ["2026-01-01", "2026-05-02", "2026-12-22"]
                .map(|day| translator.date(Day::parse(day).expect("a day")))
        };

        assert_eq!(dates(Language::English), ["Jan 1", "May 2", "Dec 22"]);
        assert_eq!(dates(Language::French), ["1er janv.", "2 mai", "22 déc."]);
    }

    #[test]
    fn the_price_of_a_day_follows_its_date() {
        let day = Day::parse("2026-12-22").expect("a day");
        let texts = Language::ALL.map(|language| {
            let translator = Translator::new(language);
            translator.price_on_date(day, "7.91 ex")
        });

        assert_eq!(texts, ["Dec 22: 7.91 ex", "22 déc.\u{a0}: 7.91 ex"]);
    }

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
