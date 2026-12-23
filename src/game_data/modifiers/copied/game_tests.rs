//! The lines of a copied modifier on the stats of the game: the English templates of a French
//! line, which the tables are searched with, to look at when the game data are generated again.

use super::*;
use crate::game_data::lines::modifier_stats;
use crate::game_data::modifiers::fixtures::modifier;
use crate::language::Language;

/// The immunity to the chill, in French: the line of two English stats, `Cannot be Chilled`
/// and `Immune to Chill`.
const CHILL: &str = "Immunité à la Frigorification";
/// The chance to inflict a bleeding, in French: the line of two English stats too, the one of
/// a weapon written `on Hit`.
const BLEEDING: &str = "15% de chances d'infliger le Saignement au Toucher";
/// The rarity of the items found, in French: the line of the equipment, a stat of its own
/// (`#% increased Rarity of Items found`), which the English data write as one stat with the
/// rarity of a tablet, under the template of the tablet.
const RARITY: &str = "20% d'Augmentation de la Rareté des Objets cédés";

/// The English templates of the one line `text`, written in French, which the game marks of
/// `origin`.
fn english_templates(text: &str, origin: Option<ModifierOrigin>) -> Option<Vec<&'static str>> {
    let line = Modifier {
        origin,
        ..modifier(None, &[text])
    };
    let matches = modifier_stats(Language::French, &line, None);
    let copied = Copied::of(&line, &matches)?;
    Some(
        copied
            .lines
            .into_iter()
            .flat_map(|line| line.templates)
            .collect(),
    )
}

#[test]
fn a_french_line_has_the_english_templates_of_every_stat_that_writes_it() {
    assert_eq!(
        english_templates(CHILL, None),
        Some(vec!["Cannot be Chilled", "Immune to Chill"])
    );
    assert_eq!(
        english_templates(BLEEDING, None),
        Some(vec![
            "#% chance to inflict Bleeding",
            "#% chance to inflict Bleeding on Hit"
        ])
    );
    assert_eq!(
        english_templates(RARITY, None),
        Some(vec!["#% increased Rarity of Items found in Map"])
    );
}

#[test]
fn a_french_line_has_the_same_english_templates_whatever_the_game_marks_it() {
    // Neither the chill nor the bleeding has an id in the crafted group of the trade site:
    // read in the group of its mark, a crafted line lost the template of its table. The rarity
    // has an id in each of these groups, and takes its template by its game stat.
    for text in [CHILL, BLEEDING, RARITY] {
        let unmarked = english_templates(text, None);
        for origin in [
            ModifierOrigin::Crafted,
            ModifierOrigin::Fractured,
            ModifierOrigin::Desecrated,
        ] {
            assert_eq!(
                english_templates(text, Some(origin)),
                unmarked,
                "{text}, {origin:?}"
            );
        }
    }
}
