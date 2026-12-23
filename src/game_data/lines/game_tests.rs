//! The lines on the stats of the game as the embedded files hold them: the lines of the copied
//! items, the ids of a stat and the numbers of its strings, to look at again when the game data
//! are generated again.

use super::fixtures::{explicit, searched_ids, stat};
use super::*;
use crate::item::{CopiedItem, Item, StatLine, test_items};

/// The English stats of Exiled Exchange 2 hold the rarity of the items found with that of
/// a map (`explicit.stat_2306002879`, "#% increased Rarity of Items found in Map" on the
/// trade site, checked on 2026-10-28), the French ones apart: an equipment searches its line
/// with both ids in English (either of them), one in French, and finds the same offers,
/// since no equipment rolls the rarity of a map.
#[test]
fn the_rarity_of_the_items_found_has_the_id_of_a_map_too_in_english() {
    let ids = |language, line| searched_ids(&stat(language, &explicit(&[line])));

    assert_eq!(
        ids(Language::English, "16% increased Rarity of Items found"),
        ["explicit.stat_2306002879", "explicit.stat_3917489142"]
    );
    assert_eq!(
        ids(
            Language::French,
            "16% d'Augmentation de la Rareté des Objets cédés"
        ),
        ["explicit.stat_3917489142"]
    );
    assert_eq!(
        ids(
            Language::French,
            "30% d'Augmentation de la Rareté des Objets trouvés dans la Carte"
        ),
        ["explicit.stat_2306002879"]
    );
}

/// The parser reads the numbers of a line into its rolls (`StatLine::parse`), and
/// [`numbers`] reads them again in its text for the strings and the values the stats
/// count: the ranges of a tier are put on the rolls by their place, so both must find
/// the same numbers in the same order. Both take a point into a number only between two
/// digits: the parser used to take the point that ends a sentence too, and read no
/// value in `de 2.5.`, which a French string of the stats can write.
#[test]
fn the_parser_and_the_strings_read_the_same_numbers() {
    // The lines of an offer are read the same, by `line_template`.
    let same = |line: &str| {
        let parsed = StatLine::parse(line);
        let rolls: Vec<f64> = parsed.rolls.iter().map(|roll| roll.value).collect();
        let read: Vec<f64> = numbers(&parsed.text).iter().map(Number::value).collect();
        assert_eq!(read, rolls, "{line}");
    };
    let mut lines = 0;
    for (_, text) in test_items::ALL {
        let item = Item::parse(&CopiedItem::from_text(text).unwrap()).unwrap();
        for line in item.modifiers().iter().flat_map(|modifier| &modifier.lines) {
            let rolls: Vec<f64> = line.rolls.iter().map(|roll| roll.value).collect();
            let read: Vec<f64> = numbers(&line.text).iter().map(Number::value).collect();
            assert_eq!(read, rolls, "{}", line.text);
            lines += 1;
        }
    }
    assert!(lines >= 330, "{lines} lines");
    // Every string of the stats, a number in place of each `#`: a whole one, a decimal
    // one, and one the advanced copy writes with its range.
    let mut strings = 0;
    for language in [Language::English, Language::French] {
        for stat in Stats::of(language).all() {
            for matcher in &stat.matchers {
                for number in ["7", "2.5", "7(5-10)", "2.5(1.5-3.5)"] {
                    matcher.string.replace('#', number).lines().for_each(same);
                }
                strings += 1;
            }
        }
    }
    assert!(strings >= 9_000, "{strings} strings");
}

/// The lines the game data don't know: those of the items copied before Path of Exile 2 1.0
/// that it wrote again or took away (the data generated again for it, 1.0d3; each checked
/// against the templates of the trade site of 2026-12-22). The regeneration of the mana (`de
/// Taux` since), on four modifiers; the charges of a flask (`de Charges gagnées`); the charge
/// of a charm, in both languages (`a charge`, `une charge lorsque vous tuez un ennemi`); the
/// bleeding of a weapon (`to inflict Bleeding on Hit`); the stun threshold of a Time-Lost jewel
/// (`Vous ajoutez #% de votre Bouclier d'énergie maximal à votre Seuil d'Étourdissement`); and
/// the surpassing chance of an additional arrow, in both languages, a stat the game no longer
/// has. Every line of the copies of 1.0 (`fr-1-0-*` and `en-owner-1-0-*`, 1.0b1) is known.
const UNKNOWN_LINES: [&str; 11] = [
    "50% d'Augmentation du Taux de Régénération de Mana",
    "67% d'Augmentation du Taux de Régénération de Mana",
    "49% d'Augmentation du Taux de Régénération de Mana",
    "Les Talents Mineurs dans le Rayon octroient également 1% d'Augmentation du Taux de Régénération de Mana",
    "55% d'Augmentation de Charges",
    "22% Chance to gain a Charge when you kill an enemy",
    "22% de chances de gagner une Charge lorsque vous Tuez un Ennemi",
    "12% chance to cause Bleeding on Hit",
    "Les Talents Mineurs dans le Rayon octroient également Vous gagnez du Seuil d'Étourdissement équivalent à 2% de votre Bouclier d'énergie maximal",
    "+181% Surpassing chance to fire an additional Arrow",
    "+200% de chances Cumulatives de tirer une Flèche supplémentaire",
];

/// Every modifier line of the copied items (`src/item/test-items/`) finds its stat, and an
/// id in its group, but the [`UNKNOWN_LINES`], none of which does.
#[test]
fn every_line_of_the_copied_items_finds_its_stat() {
    let mut missing = Vec::new();
    let mut unknown = Vec::new();
    let mut found = 0;
    for (name, text) in test_items::ALL {
        let item = Item::parse(&CopiedItem::from_text(text).unwrap()).unwrap();
        for modifier in item.modifiers() {
            let group = TradeGroup::of(modifier);
            for line in modifier_stats(item.language(), modifier, None) {
                let texts: Vec<&str> = modifier.lines[line.lines.clone()]
                    .iter()
                    .map(|line| line.text.as_str())
                    .collect();
                match line.stat {
                    Some(stat) if stat.can_be_searched() => found += 1,
                    Some(_) => missing.push(format!("{name}: no {group:?} id: {texts:?}")),
                    None if texts.iter().all(|text| UNKNOWN_LINES.contains(text)) => {
                        unknown.extend(
                            UNKNOWN_LINES
                                .into_iter()
                                .filter(|line| texts.contains(line)),
                        );
                    }
                    None => missing.push(format!("{name}: {texts:?}")),
                }
            }
        }
    }

    assert!(missing.is_empty(), "{missing:#?}");
    // A line the data know again leaves the list.
    let known_again: Vec<&str> = UNKNOWN_LINES
        .into_iter()
        .filter(|line| !unknown.contains(line))
        .collect();
    assert_eq!(known_again, [""; 0]);
    assert!(found >= 360, "{found} lines");
}
