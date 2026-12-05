use super::fixtures::{item_names, unique};
use super::*;
use crate::item::{CopiedItem, Item};

#[test]
fn an_item_of_the_currency_exchange_has_the_same_id_in_every_language() {
    let names = item_names();

    assert_eq!(
        names.exchange_id(Language::French, "Orbe divin"),
        Some("divine")
    );
    assert_eq!(
        names.exchange_id(Language::English, "Divine Orb"),
        Some("divine")
    );
    assert_eq!(names.exchange_id(Language::French, "Divine Orb"), None);
}

#[test]
fn a_french_unique_has_its_english_name() {
    let names = item_names();

    assert_eq!(
        names.english_unique(Language::French, "Murmure des brumes"),
        Some("Mist Whisper")
    );
    assert_eq!(names.english_unique(Language::French, "Inconnu"), None);
}

#[test]
fn the_uniques_of_a_base_type_are_found_in_its_language() {
    let names = item_names();

    let names_of = |language, base_type| -> Vec<(String, String)> {
        names
            .uniques_of_base(language, base_type)
            .into_iter()
            .map(|unique| (unique.english.name.clone(), unique.french.name.clone()))
            .collect()
    };
    let pair = |english: &str, french: &str| (english.to_owned(), french.to_owned());

    assert_eq!(
        names_of(Language::French, "Émeraude"),
        [
            pair("Grand Spectrum", "Grand spectre"),
            pair("Prism Guardian", "Gardien prismatique")
        ]
    );
    assert_eq!(
        names_of(Language::English, "Makeshift Crossbow"),
        [pair("Mist Whisper", "Murmure des brumes")]
    );
}

#[test]
fn the_base_type_of_a_magic_item_is_the_longest_one_in_its_name() {
    let names = item_names();

    assert_eq!(
        names.magic_base_type(Language::English, "Crackling Temple Maul of the Brute"),
        Some("Temple Maul")
    );
    assert_eq!(
        names.magic_base_type(Language::French, "Massue du temple crépitante de la Brute"),
        Some("Massue du temple")
    );
    assert_eq!(
        names.magic_base_type(Language::English, "Mauling Ring of the Bear"),
        None,
        "a base type inside a longer word doesn't count"
    );
}

#[test]
fn the_base_type_of_a_magic_tablet_or_waystone_is_found() {
    let names = |base_types: &[&str]| Names {
        exchange: HashMap::new(),
        base_types: base_types.iter().map(|&base| base.to_owned()).collect(),
        stats: Vec::new(),
    };
    let names = ItemNames::new(
        SystemTime::UNIX_EPOCH,
        names(&[
            "Irradiated Tablet",
            "Waystone (Tier 1)",
            "Waystone (Tier 15)",
        ]),
        names(&["Tablette irradiée", "Pierre de téléportation (Palier 15)"]),
        Vec::new(),
    );
    let base_type = |text: &str| {
        let item = Item::parse(&CopiedItem::from_text(text).expect("an item")).expect("read");
        names
            .magic_base_type(item.language(), item.base_type())
            .map(str::to_owned)
    };

    // The owner's tablets, and a waystone whose tier holds another one (`Tier 1`).
    assert_eq!(
        base_type(include_str!("../item/test-items/en-owner-magic-tablet.txt")).as_deref(),
        Some("Irradiated Tablet")
    );
    assert_eq!(
        base_type(include_str!("../item/test-items/fr-magic-tablet.txt")).as_deref(),
        Some("Tablette irradiée")
    );
    assert_eq!(
        base_type(
            "Item Class: Waystones\nRarity: Magic\nBurning Waystone (Tier 15)\n--------\n\
             Item Level: 80"
        )
        .as_deref(),
        Some("Waystone (Tier 15)")
    );
    // Written by hand: the French affix after the base.
    assert_eq!(
        base_type(
            "Classe d'objet: Pierres de téléportation\nRareté: Magique\n\
             Pierre de téléportation (Palier 15) incendiaire\n--------\n\
             Niveau de l'objet: 80"
        )
        .as_deref(),
        Some("Pierre de téléportation (Palier 15)")
    );
}

#[test]
fn the_base_type_of_a_copied_magic_item_is_found() {
    let text = include_str!("../item/test-items/en-magic-mace.txt");
    let copied = CopiedItem::from_text(text).expect("an item");
    let item = Item::parse(&copied).expect("read");

    assert_eq!(
        item_names().magic_base_type(item.language(), item.base_type()),
        Some("Temple Maul")
    );
}

#[test]
fn the_names_keep_the_shape_of_the_cache_of_their_version() {
    // A cache of version 2, as the application wrote it on 2026-11-13.
    let cache = serde_json::json!({
        "updated": { "secs_since_epoch": 0, "nanos_since_epoch": 0 },
        "english": {
            "exchange": { "Divine Orb": "divine" },
            "base_types": ["Ruby Ring"],
            "stats": [{ "id": "explicit.stat_3299347043", "text": "# to maximum Life" }],
        },
        "french": {
            "exchange": { "Orbe divin": "divine" },
            "base_types": ["Bague de rubis"],
            "stats": [],
        },
        "uniques": [{
            "english": { "name": "Grand Spectrum", "base_type": "Emerald" },
            "french": { "name": "Grand spectre", "base_type": "Émeraude" },
        }],
    });
    let names = |exchange: (&str, &str), base_type: &str, stats| Names {
        exchange: HashMap::from([(exchange.0.to_owned(), exchange.1.to_owned())]),
        base_types: vec![base_type.to_owned()],
        stats,
    };
    let expected = ItemNames::new(
        SystemTime::UNIX_EPOCH,
        names(
            ("Divine Orb", "divine"),
            "Ruby Ring",
            vec![StatTemplate {
                id: "explicit.stat_3299347043".to_owned(),
                text: "# to maximum Life".to_owned(),
            }],
        ),
        names(("Orbe divin", "divine"), "Bague de rubis", Vec::new()),
        vec![UniqueNames {
            english: unique("Grand Spectrum", "Emerald"),
            french: unique("Grand spectre", "Émeraude"),
        }],
    );

    assert_eq!(
        serde_json::from_value::<ItemNames>(cache.clone()).ok(),
        Some(expected.clone())
    );
    assert_eq!(serde_json::to_value(expected).ok(), Some(cache));
}

#[test]
fn a_base_type_is_held_between_spaces_and_is_never_empty() {
    assert!(holds_words("Crackling Temple Maul", "Temple Maul"));
    assert!(!holds_words("Temple-Maul", "Maul"));
    assert!(!holds_words("Temple Maul", ""), "nothing isn't a base type");
}
