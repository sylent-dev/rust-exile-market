use super::*;
use crate::i18n::Message;
use crate::item::{Catalyst, CopiedItem, Item};
use crate::language::Language;

#[test]
fn the_affix_of_a_lord_names_him_in_each_language() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        for lord in [Lord::Amanamu, Lord::Kurgal, Lord::Ulaman] {
            for affix in [Affix::Prefix, Affix::Suffix] {
                let text = translator.lord_affix(affix, lord);
                assert!(text.contains(lord.name()), "{text} in {language:?}");
            }
        }
    }
    let english = Translator::new(Language::English);
    assert_eq!(
        english.lord_affix(Affix::Prefix, Lord::Amanamu),
        "Amanamu Prefix"
    );
    // The elision of the French: "de Kurgal", "d'Amanamu".
    let french = Translator::new(Language::French);
    assert_eq!(
        french.lord_affix(Affix::Prefix, Lord::Kurgal),
        "Préfixe de Kurgal"
    );
    assert_eq!(
        french.lord_affix(Affix::Suffix, Lord::Amanamu),
        "Suffixe d'Amanamu"
    );
}

#[test]
fn every_rarity_is_named_as_the_game_writes_it() {
    // The parser of the copies reads each name back: the words of `src/item/labels.rs`
    // and of `locales/` can't drift apart.
    for (language, header) in [
        (Language::English, "Item Class: Rings\nRarity: "),
        (Language::French, "Classe d'objet: Anneaux\nRareté: "),
    ] {
        let translator = Translator::new(language);
        for rarity in [
            Rarity::Normal,
            Rarity::Magic,
            Rarity::Rare,
            Rarity::Unique,
            Rarity::Currency,
            Rarity::Gem,
        ] {
            let name = translator.rarity(rarity);
            let text = format!("{header}{name}\nSome Name\nGold Ring");
            let copied = CopiedItem::from_text(&text).expect("an item");
            let item = Item::parse(&copied).expect("read");
            assert_eq!(item.rarity(), rarity, "{language:?}: {name}");
        }
    }
}

#[test]
fn the_open_places_agree_in_number_in_french() {
    let french = Translator::new(Language::French);

    assert_eq!(french.open_places(1), "1 libre");
    assert_eq!(french.open_places(2), "2 libres");
    assert_eq!(french.open_places_up_to(1), "jusqu'à 1 libre");
    assert_eq!(french.open_places_up_to(2), "jusqu'à 2 libres");
}

#[test]
fn the_fill_of_the_affixes_and_their_open_places_are_written_in_each_language() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);

    assert_eq!(english.affix_fill(2, 3), "2 of 3");
    assert_eq!(french.affix_fill(2, 3), "2 sur 3");
    assert_eq!(english.open_places(1), "1 open");
    assert_eq!(english.open_places(2), "2 open");
    // While modifiers without affix known take places unseen: a most.
    assert_eq!(english.open_places_up_to(2), "up to 2 open");
    // The tag of fewer places than the item has.
    assert_eq!(english.open_places_or_more(1), "1 or more");
    assert_eq!(french.open_places_or_more(1), "1 ou plus");
}

#[test]
fn a_tag_of_the_open_places_says_what_it_searches_of_its_affix() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);
    let said = |translator: &Translator, least| {
        [Affix::Prefix, Affix::Suffix].map(|affix| translator.open_affixes_or_more(affix, least))
    };

    assert_eq!(
        said(&english, 1),
        ["1 open prefix or more", "1 open suffix or more"]
    );
    assert_eq!(
        said(&english, 2),
        ["2 open prefixes or more", "2 open suffixes or more"]
    );
    assert_eq!(
        said(&french, 1),
        ["1 préfixe libre ou plus", "1 suffixe libre ou plus"]
    );
    assert_eq!(
        said(&french, 2),
        ["2 préfixes libres ou plus", "2 suffixes libres ou plus"]
    );
    // Off: the offers with or without one.
    let off = [Message::OpenPrefixOrNot, Message::OpenSuffixOrNot];
    assert_eq!(
        off.map(|message| english.text(message)),
        ["With an open prefix or not", "With an open suffix or not"]
    );
    assert_eq!(
        off.map(|message| french.text(message)),
        [
            "Avec un préfixe libre ou non",
            "Avec un suffixe libre ou non"
        ]
    );
}

#[test]
fn the_quality_of_a_catalyst_is_short_with_its_kind() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);
    let known = |catalyst| QualityKind {
        catalyst: Some(catalyst),
        words: String::new(),
    };
    let mana = known(Catalyst::Mana);
    let attack = known(Catalyst::Attack);
    let unknown = QualityKind {
        catalyst: None,
        words: "Speedy Modifiers".to_owned(),
    };

    assert_eq!(
        english.filter_catalyst_quality(&mana, "40"),
        "Mana quality: 40%"
    );
    assert_eq!(
        french.filter_catalyst_quality(&mana, "40"),
        "Qualité de mana\u{a0}: 40%"
    );
    assert_eq!(
        french.filter_catalyst_quality(&attack, "20"),
        "Qualité d'attaque\u{a0}: 20%"
    );
    // A kind the application doesn't know keeps the words of the game.
    assert_eq!(
        english.filter_catalyst_quality(&unknown, "20"),
        "Quality (Speedy Modifiers): 20%"
    );
}

#[test]
fn the_level_and_the_sockets_of_a_gem_are_named_in_each_language() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);
    assert_eq!(english.filter_property(Property::GemLevel, "2"), "Level: 2");
    assert_eq!(
        french.filter_property(Property::GemLevel, "2"),
        "Niveau\u{a0}: 2"
    );
    // The same words as the sockets of another item.
    assert_eq!(
        english.filter_property(Property::GemSockets, "5"),
        "Sockets: 5"
    );
    assert_eq!(
        french.filter_property(Property::GemSockets, "5"),
        "Châsses\u{a0}: 5"
    );
    assert_eq!(english.gem_level(21), "Level\u{a0}21");
    assert_eq!(french.gem_level(21), "Niveau\u{a0}21");
}

#[test]
fn the_tier_of_a_waystone_is_named_in_each_language() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);
    assert_eq!(
        english.filter_property(Property::WaystoneTier, "12"),
        "Tier: 12"
    );
    assert_eq!(
        french.filter_property(Property::WaystoneTier, "12"),
        "Palier\u{a0}: 12"
    );
}
