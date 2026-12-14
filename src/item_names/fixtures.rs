//! The names of the tests: a few items of the trade site in English and French, read by the
//! tests of the names, of the session, of the fixed prices and of the links to the trade site.

use std::time::SystemTime;

use super::{ItemNames, Names, UniqueName, UniqueNames};

/// The unique `name` of the base type `base_type`.
pub(super) fn unique(name: &str, base_type: &str) -> UniqueName {
    UniqueName {
        name: name.to_owned(),
        base_type: base_type.to_owned(),
    }
}

/// Names of a few items, as the trade site gives them on 2026-10-25, without any stat
/// template, which the trade site never gives: once applied, no stat of the game data has an
/// id listed, and no modifier line can be searched.
pub fn item_names() -> ItemNames {
    let names = |exchange: &[(&str, &str)], base_types: &[&str]| Names {
        exchange: exchange
            .iter()
            .map(|&(name, id)| (name.to_owned(), id.to_owned()))
            .collect(),
        base_types: base_types.iter().map(|&base| base.to_owned()).collect(),
        stats: Vec::new(),
    };
    ItemNames::new(
        SystemTime::UNIX_EPOCH,
        names(
            &[
                ("Divine Orb", "divine"),
                ("Orb of Transmutation", "transmute"),
                ("Uncut Skill Gem (Level 2)", "uncut-skill-gem-2"),
            ],
            &["Maul", "Temple Maul", "Ruby Ring", "Emerald"],
        ),
        names(
            &[
                ("Orbe divin", "divine"),
                ("Orbe de transmutation", "transmute"),
                ("Gemme d'aptitude brute (Niveau 4)", "uncut-skill-gem-4"),
            ],
            &["Massue", "Massue du temple", "Bague de rubis", "Émeraude"],
        ),
        vec![
            UniqueNames {
                english: unique("Grand Spectrum", "Emerald"),
                french: unique("Grand spectre", "Émeraude"),
            },
            UniqueNames {
                english: unique("Prism Guardian", "Emerald"),
                french: unique("Gardien prismatique", "Émeraude"),
            },
            UniqueNames {
                english: unique("Mist Whisper", "Makeshift Crossbow"),
                french: unique("Murmure des brumes", "Arbalète de fortune"),
            },
        ],
    )
}
