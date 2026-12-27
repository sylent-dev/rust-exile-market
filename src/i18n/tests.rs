use super::*;
use crate::item::{CopiedItem, Item};
use std::collections::{BTreeMap, BTreeSet};

fn file_ids(language: Language) -> BTreeSet<String> {
    let resource =
        FluentResource::try_new(messages(language).to_owned()).expect("the messages parse");
    resource
        .entries()
        .filter_map(|entry| match entry {
            fluent_syntax::ast::Entry::Message(message) => Some(message.id.name.to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
#[expect(clippy::too_many_lines, reason = "one line per message")]
fn the_code_and_every_file_have_the_same_messages() {
    let code_ids: BTreeSet<String> = Message::ALL
        .iter()
        .map(|message| message.id())
        .chain([
            STATUS_BAR,
            LEAGUE_TOOLTIP,
            STATUS_MADE_BY,
            NEW_LEAGUE,
            UPDATE_AVAILABLE,
            STATUS_UPDATE,
            HOTKEY_TAKEN,
            HOTKEY_TAKEN_SETTINGS,
            BUG_REPORT_JOIN_ITEM,
            BUG_REPORT_LOG_SESSION,
            SETTINGS_CHECKED_TIERS_SPOKEN,
            SETTINGS_FILTER_START_SHARE,
            SETTINGS_FILTER_START_SPOKEN,
            STATUS_PRICES,
            STATUS_PRICES_OFFLINE,
            STATUS_PRICES_UNREADABLE,
            PRICES_UNREACHABLE,
            PRICES_UNREADABLE,
            AGE_NOW,
            AGE_MINUTES,
            WAIT_SECONDS,
            WAIT_MINUTES,
            AGE_HOURS,
            AGE_DAYS,
            DOWNLOAD_TITLE,
            TAG_QUALITY,
            TAG_SOCKETS,
            TAG_ITEM_LEVEL,
            TAG_STACK,
            GEM_LEVEL,
            GRANTED_SKILL,
            REQUIRES,
            REQUIREMENT_LEVEL,
            REQUIREMENT_STRENGTH,
            REQUIREMENT_DEXTERITY,
            REQUIREMENT_INTELLIGENCE,
            SHOW_STATS,
            GROUP_COMPARED_QUALITY,
            GROUP_COMPARED_QUALITY_TOOLTIP,
            AFFIX_FILL,
            OPEN_PLACES,
            OPEN_PLACES_UP_TO,
            OPEN_PLACES_OR_MORE,
            OPEN_PREFIXES_OR_MORE,
            OPEN_SUFFIXES_OR_MORE,
            LORD_PREFIX,
            LORD_SUFFIX,
            ACTIVE_FILTERS,
            FILTER_ROLLS,
            FILTER_SHARE,
            HYBRID_WITH,
            HYBRID_LINES_AND,
            HYBRID_PART,
            FILTER_BASE_TYPE,
            FILTER_ITEM_CLASS,
            RARITY,
            FILTER_ITEM_LEVEL,
            FILTER_SOCKETS,
            FILTER_GEM_LEVEL,
            FILTER_QUALITY,
            FILTER_CATALYST_QUALITY,
            FILTER_REQUIRED_LEVEL,
            FILTER_PHYSICAL_DPS,
            FILTER_ELEMENTAL_DPS,
            FILTER_ARMOUR,
            FILTER_EVASION,
            FILTER_ENERGY_SHIELD,
            FILTER_BLOCK,
            FILTER_RUNIC_WARD,
            FILTER_WAYSTONE_TIER,
            FILTER_WAYSTONE_REVIVES,
            FILTER_WAYSTONE_ITEM_RARITY,
            FILTER_WAYSTONE_PACK_SIZE,
            FILTER_WAYSTONE_MONSTER_RARITY,
            FILTER_WAYSTONE_MONSTER_EFFECTIVENESS,
            FILTER_WAYSTONE_DROP_CHANCE,
            PSEUDO_ELEMENTAL_RESISTANCE,
            PSEUDO_CHAOS_RESISTANCE,
            PSEUDO_LIFE,
            PSEUDO_MANA,
            PSEUDO_STRENGTH,
            PSEUDO_DEXTERITY,
            PSEUDO_INTELLIGENCE,
            PSEUDO_ALL_ATTRIBUTES,
            PSEUDO_UNREVEALED_MODIFIERS,
            OFFERS,
            STACK_OF,
            UNIT_PRICE,
            ORB_RATE_IN_EXALTED,
            ORB_RATE_FOR_DIVINE,
            GOLD_FEE,
            TREND_RISE,
            TREND_FALL,
            TREND_STABLE,
            LOW_RELIABILITY_OFFERS,
            SIMILAR,
            LOW_RELIABILITY_SIMILAR,
            ESTIMATE_NOTE,
            ESTIMATE_NOTE_RANGE,
            MEDIAN.plain,
            MEDIAN.of_kind,
            MEDIAN_CHEAPEST.plain,
            MEDIAN_CHEAPEST.of_kind,
            QUALITY_OF_KIND,
            OFFER_QUALITY_KIND,
            PRICES_DOWNLOADING,
            NO_PRICE_FOUND,
            STATUS_TRADE,
            STATUS_TRADE_WAIT,
            OFFERS_SEARCHED,
            OFFERS_COUNT,
            OFFERS_COUNT_ONLINE,
            OFFERS_NEXT_SEARCH_TOOLTIP,
            OFFERS_LIMIT,
            OFFERS_FORBIDDEN,
            OFFERS_FORBIDDEN_HINT,
            OFFERS_REFUSED_HINT,
            OFFERS_UNREADABLE_HINT,
            OFFERS_REPORT,
            OFFERS_REPORT_START,
            LOW_RELIABILITY_TRADES,
        ])
        .chain(SYSTEM_DIALOG_IDS)
        .chain(DOWNLOAD_QUOTES)
        .map(str::to_owned)
        .collect();
    for language in Language::ALL {
        assert_eq!(file_ids(language), code_ids, "messages of {language:?}");
    }
}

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

/// The messages of the dialogs of the system: a window that can't open, a launch already open.
const SYSTEM_DIALOG_IDS: [&str; 10] = [
    WINDOW_ERROR_DISPLAY,
    WINDOW_ERROR_DISPLAY_FIX,
    WINDOW_ERROR_OPENGL,
    WINDOW_ERROR_OPENGL_FIX,
    WINDOW_ERROR_OTHER,
    WINDOW_ERROR_OTHER_FIX,
    WINDOW_ERROR_LOG,
    WINDOW_ERROR_DETAILS,
    ALREADY_OPEN,
    ALREADY_OPEN_WHERE,
];

#[test]
fn every_message_of_a_dialog_of_the_system_formats_without_errors() {
    // The errors fail the `debug_assert` of `format`.
    for language in Language::ALL {
        let translator = Translator::new(language);
        for cause in [Cause::Display, Cause::OpenGl, Cause::Other] {
            let [failed, fix] = translator.window_error(cause);
            assert!(
                failed.contains(crate::APP_NAME),
                "{cause:?} in {language:?}"
            );
            assert!(!fix.is_empty(), "{cause:?} in {language:?}");
        }
        assert!(translator.window_error_log("/log").contains("/log"));
        assert!(translator.window_error_details("failed").contains("failed"));
        let [open, place] = translator.already_open();
        assert!(open.contains(crate::APP_NAME), "{language:?}");
        assert!(!place.is_empty(), "{language:?}");
    }
}

/// The arguments each message of `file` names, a selector included. A message starts at the
/// start of a line, and the next lines of its text are indented, or close a selector.
fn named_arguments(file: &str) -> BTreeMap<&str, BTreeSet<&str>> {
    let mut arguments = BTreeMap::<_, BTreeSet<_>>::new();
    let mut id = "";
    for line in file.lines().filter(|line| !line.starts_with('#')) {
        if line.starts_with(|first: char| first.is_ascii_alphabetic()) {
            id = line.split([' ', '=']).next().unwrap_or(line);
        }
        let names = line.split('$').skip(1).filter_map(|rest| {
            rest.split(|end: char| !end.is_ascii_alphanumeric() && end != '-')
                .next()
        });
        arguments.entry(id).or_default().extend(names);
    }
    arguments
}

#[test]
fn the_arguments_of_a_message_are_read_in_its_selectors_and_not_in_the_comments() {
    let file = "\
# $other is in a comment.
rate = 1 = { $amount } { $count ->
    [one] orb of { $league }
   *[other] orbs
}
close = Close
";
    assert_eq!(
        named_arguments(file),
        BTreeMap::from([
            ("rate", BTreeSet::from(["amount", "count", "league"])),
            ("close", BTreeSet::new()),
        ])
    );
}

#[test]
fn a_message_names_the_same_arguments_in_every_language() {
    // With the calls below: an argument the code doesn't give is written "{$name}".
    let english = named_arguments(messages(Language::English));
    for language in Language::ALL {
        assert_eq!(named_arguments(messages(language)), english, "{language:?}");
    }
}

/// Checks that `text` holds each of `arguments`, the ones it was formatted with. An argument
/// its message names and the code doesn't give fails the `debug_assert` of `format` before.
#[track_caller]
fn assert_holds(text: &str, arguments: &[&str]) {
    for argument in arguments {
        assert!(text.contains(argument), "no {argument} in {text}");
    }
}

#[test]
fn every_message_of_the_window_formats_without_errors() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        for &message in Message::ALL {
            assert_ne!(translator.text(message), "", "{message:?} in {language:?}");
        }
        assert_holds(&translator.status_bar("A", "B"), &["A", "B"]);
        assert_holds(&translator.league_tooltip("Softcore"), &["Softcore"]);
        assert_holds(&translator.made_by(), &[crate::AUTHOR]);
        assert_holds(&translator.status_update("0.2.0"), &["0.2.0"]);
        assert_holds(&translator.hotkey_taken("Ctrl+D"), &["Ctrl+D"]);
        assert_holds(&translator.hotkey_taken_settings("Ctrl+C"), &["Ctrl+C"]);
        assert_holds(&translator.bug_report_log_session("Session"), &["Session"]);
        assert_holds(&translator.checked_tiers_spoken("T1"), &["T1"]);
        assert_holds(&translator.filter_start_share(90), &["90"]);
        assert_holds(&translator.filter_start_spoken(90), &["90"]);
        for age in [0, 60, 3600, 86_400] {
            assert_ne!(translator.age(Duration::from_secs(age)), "", "{language:?}");
        }
        for index in 0..DOWNLOAD_QUOTE_COUNT {
            assert_ne!(translator.download_quote(index), "", "{language:?}");
        }
    }
}

#[test]
fn every_message_of_an_item_formats_without_errors() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        for tag in [NumberTag::Quality, NumberTag::Sockets, NumberTag::ItemLevel] {
            for value in [0, 1, 2, 20] {
                assert_holds(&translator.tag(tag, value), &[&value.to_string()]);
            }
        }
        assert_holds(&translator.stack_tag(7, 20), &["7/20"]);
        assert_holds(&translator.granted_skill("Skill"), &["Skill"]);
        for requirement in [
            Requirement::Level,
            Requirement::Strength,
            Requirement::Dexterity,
            Requirement::Intelligence,
        ] {
            assert_holds(&translator.requirement(requirement, 65), &["65"]);
        }
        let lines = ["+38 to Armour", "+35 to Evasion"];
        assert_holds(&translator.hybrid_with(&lines), &lines);
        assert_holds(
            &translator.hybrid_part("75–79", "258% increased"),
            &["75–79", "258% increased"],
        );
        for count in [1, 6] {
            assert_holds(&translator.show_stats(count), &[&count.to_string()]);
        }
        assert_holds(&translator.affix_fill(2, 3), &["2", "3"]);
        assert_holds(&translator.open_places(4), &["4"]);
        assert_holds(&translator.open_places_up_to(4), &["4"]);
    }
}

#[test]
fn every_message_of_the_filters_formats_without_errors() {
    let properties = [
        Property::ItemLevel,
        Property::Sockets,
        Property::Quality,
        Property::RequiredLevel,
        Property::PhysicalDps,
        Property::ElementalDps,
        Property::WaystoneTier,
        Property::GemLevel,
        Property::GemSockets,
    ];
    let defences = [
        Defence::Armour,
        Defence::Evasion,
        Defence::EnergyShield,
        Defence::Block,
        Defence::RunicWard,
    ];
    let pseudos = [
        Pseudo::ElementalResistance,
        Pseudo::ChaosResistance,
        Pseudo::Life,
        Pseudo::Mana,
        Pseudo::Strength,
        Pseudo::Dexterity,
        Pseudo::Intelligence,
        Pseudo::AllAttributes,
        Pseudo::UnrevealedModifiers,
    ];
    for language in Language::ALL {
        let translator = Translator::new(language);
        for property in properties
            .into_iter()
            .chain(defences.map(Property::Defence))
            .chain(WaystoneProperty::ALL.map(Property::Waystone))
        {
            assert_holds(&translator.filter_property(property, "81"), &["81"]);
        }
        for pseudo in pseudos {
            assert_holds(&translator.filter_pseudo(pseudo, "83"), &["83"]);
        }
        assert_holds(&translator.filter_base_type("Gemini Bow"), &["Gemini Bow"]);
        assert_holds(&translator.filter_item_class("Bows"), &["Bows"]);
        assert_holds(&translator.filter_share(90, "76"), &["90", "76"]);
        assert_holds(&translator.filter_rolls("-7.5", "60"), &["-7.5", "60"]);
        assert_holds(&translator.compared_quality(20), &["20"]);
        assert_holds(&translator.compared_quality_tooltip(20), &["20"]);
        for count in [1, 3] {
            assert_holds(&translator.active_filters(count), &[&count.to_string()]);
        }
        assert_holds(&translator.open_places_or_more(4), &["4"]);
        for affix in [Affix::Prefix, Affix::Suffix] {
            assert_holds(&translator.open_affixes_or_more(affix, 4), &["4"]);
        }
    }
}

#[test]
fn every_message_of_the_prices_and_of_the_offers_formats_without_errors() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        for count in [0, 1, 4, 23] {
            assert_holds(&translator.offers(count), &[&count.to_string()]);
        }
        for count in [1, 4, 23] {
            let written = count.to_string();
            assert_holds(&translator.low_reliability_offers(count), &[&written]);
            assert_holds(&translator.low_reliability_trades(count), &[&written]);
        }
        for count in [1, 3, 5, 18] {
            assert_holds(&translator.similar(count), &[&count.to_string()]);
        }
        for count in [1, 4] {
            assert_holds(
                &translator.low_reliability_similar(count),
                &[&count.to_string()],
            );
            assert_ne!(translator.estimate_median(count, None, None), "");
        }
        assert_holds(&translator.estimate_median_cheapest(5, None, None), &["5"]);
        assert_holds(&translator.stack_of(7), &["7"]);
        assert_holds(&translator.unit_price("prices"), &["prices"]);
        for amount in ["1", "712", "4.1K"] {
            assert_holds(&translator.orb_rate_in_exalted(amount), &[amount]);
            assert_holds(&translator.orb_rate_for_divine(amount), &[amount]);
        }
        for direction in [Direction::Rise, Direction::Fall, Direction::Stable] {
            assert_holds(&translator.trend(direction, 4, 7), &["7"]);
        }
        assert_holds(&translator.prices_downloading("League"), &["League"]);
        assert_holds(&translator.no_price_found("League"), &["League"]);
        assert_holds(&translator.status_trade("age"), &["age"]);
        assert_holds(&translator.offers_searched("age"), &["age"]);
        for wait in [Duration::from_secs(8), Duration::from_mins(5)] {
            let written = translator.wait(wait);
            for sentence in [
                translator.status_trade_wait(wait),
                translator.offers_next_search_tooltip(wait),
                translator.offers_limit(wait),
                translator.offers_forbidden(wait),
            ] {
                assert_holds(&sentence, &[&written]);
            }
        }
    }
}

#[test]
fn the_state_of_the_prices_holds_their_age_in_every_language() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        for line in [
            translator.status_prices("age"),
            translator.status_prices_failed(Failure::Unreachable, "age"),
            translator.status_prices_failed(Failure::Unreadable, "age"),
            translator.prices_failed(Failure::Unreachable, "age"),
            translator.prices_failed(Failure::Unreadable, "age"),
        ] {
            assert!(line.contains("age"), "{line} in {language:?}");
        }
    }
}

#[test]
fn a_price_database_that_cant_be_read_is_told_apart_from_one_that_cant_be_reached() {
    let english = Translator::new(Language::English);
    let said = |failure| {
        [
            english.status_prices_failed(failure, "3h ago"),
            english.prices_failed(failure, "3h ago"),
            english.prices_unavailable(failure),
        ]
    };

    assert_eq!(
        said(Failure::Unreachable),
        [
            "poe2scout 3h ago (offline)",
            "The price database can't be reached. Last updated 3h ago.",
            "Prices unavailable, retrying…",
        ]
    );
    assert_eq!(
        said(Failure::Unreadable),
        [
            "poe2scout 3h ago (unreadable)",
            "The answer of the price database can't be read. Last updated 3h ago.",
            "Prices can't be read, retrying…",
        ]
    );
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
fn arguments_are_inserted_without_isolation_marks() {
    assert_eq!(
        Translator::new(Language::English).status_bar("A", "B"),
        "A · B"
    );
}

fn cut(before: &str, after: &str) -> CutSentence {
    CutSentence {
        before: before.to_owned(),
        after: after.to_owned(),
    }
}

#[test]
fn a_sentence_is_cut_around_its_argument() {
    let english = Translator::new(Language::English);

    assert_eq!(english.new_league(), cut("", " has started."));
    assert_eq!(
        english.update_available("App"),
        cut("App ", " is available.")
    );
    assert_eq!(
        english.download_title(),
        cut("Downloading the prices of ", "")
    );
    assert_eq!(english.requirements_line(), cut("Requires ", ""));
    assert_eq!(
        english.bug_report_join_item(),
        cut("Join the item shown: ", "")
    );
}

#[test]
fn every_sentence_cut_around_an_argument_holds_it_in_every_language() {
    // `Translator::around` also asserts that the translation holds the argument.
    for language in Language::ALL {
        let translator = Translator::new(language);
        for sentence in [
            translator.new_league(),
            translator.update_available("App"),
            translator.download_title(),
            translator.bug_report_join_item(),
            translator.requirements_line(),
        ] {
            assert!(
                !sentence.whole("").contains(PLACE),
                "{sentence:?} in {language:?}"
            );
        }
    }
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
fn the_gold_fee_of_an_offer_is_written_in_each_language() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);

    assert_eq!(english.gold_fee("15.1K"), "15.1K gold");
    assert_eq!(french.gold_fee("15.1K"), "15.1K or");
}

/// The marks of `line`, a line of a translation file, that don't follow a non-breaking
/// space (ordinary or narrow): the code between braces and the address of a link aside.
fn marks_without_their_space(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut depth = 0_u32;
    let mut previous = None;
    for (index, character) in line.char_indices() {
        match character {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ':' | ';' | '?' | '!' if depth == 0 => {
                let address = line[index..].starts_with("://");
                if !address && !matches!(previous, Some('\u{a0}' | '\u{202f}')) {
                    found.push(format!("{character} in \"{line}\""));
                }
            }
            _ => {}
        }
        previous = Some(character);
    }
    found
}

#[test]
fn a_french_punctuation_mark_follows_a_non_breaking_space() {
    // egui breaks a line at an ordinary space only: a wrapped text never starts a line with
    // ":". The interface review of 2026-11-10: a mark right after its word passed too.
    // A quote in English keeps the typography of English.
    const ENGLISH_QUOTES: [&str; 1] = ["still available?"];
    let mut found = Vec::new();
    for line in messages(Language::French)
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter(|line| !ENGLISH_QUOTES.iter().any(|quote| line.contains(quote)))
    {
        found.extend(marks_without_their_space(line));
    }

    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn a_mark_right_after_its_word_or_after_an_ordinary_space_is_found() {
    let none = Vec::<String>::new();
    assert_eq!(marks_without_their_space("base = Base: { $base }").len(), 1);
    assert_eq!(
        marks_without_their_space("base = Base : { $base }").len(),
        1
    );
    assert_eq!(
        marks_without_their_space("base = Base\u{a0}: { $base }"),
        none
    );
    assert_eq!(marks_without_their_space("base = Prêt\u{202f}?"), none);
    // The code of Fluent and the address of a link.
    assert_eq!(
        marks_without_their_space("a = { $count -> [one] b; *[other] c! }"),
        none
    );
    assert_eq!(
        marks_without_their_space("site = https://example.org"),
        none
    );
}

#[test]
fn a_low_reliability_says_what_the_price_stands_on_and_no_offer_has_its_own_words() {
    // In French, the plural category "one" covers 0 too.
    let french = Translator::new(Language::French);
    let english = Translator::new(Language::English);

    assert_eq!(
        [0, 1, 4].map(|count| french.low_reliability_offers(count)),
        [
            "Fiabilité faible\u{a0}: aucune offre récente",
            "Fiabilité faible\u{a0}: 1 offre",
            "Fiabilité faible\u{a0}: 4 offres",
        ]
    );
    assert_eq!(
        [0, 1, 3].map(|count| french.low_reliability_trades(count)),
        [
            "Fiabilité faible\u{a0}: aucun échange récent",
            "Fiabilité faible\u{a0}: 1 échange",
            "Fiabilité faible\u{a0}: 3 échanges",
        ]
    );
    assert_eq!(
        [1, 3].map(|counted| french.low_reliability_similar(counted)),
        [
            "Fiabilité faible\u{a0}: 1 offre similaire",
            "Fiabilité faible\u{a0}: 3 offres similaires",
        ]
    );
    assert_eq!(
        [0, 1, 4].map(|count| english.low_reliability_offers(count)),
        [
            "Low reliability: no offer lately",
            "Low reliability: 1 offer",
            "Low reliability: 4 offers",
        ]
    );
    assert_eq!(
        [0, 1, 3].map(|count| english.low_reliability_trades(count)),
        [
            "Low reliability: no trade lately",
            "Low reliability: 1 trade",
            "Low reliability: 3 trades",
        ]
    );
    assert_eq!(
        [1, 3].map(|counted| english.low_reliability_similar(counted)),
        [
            "Low reliability: 1 similar offer",
            "Low reliability: 3 similar offers",
        ]
    );
}

#[test]
fn an_estimate_from_one_offer_is_its_price() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        assert!(
            !translator.estimate_median(1, None, None).contains('1'),
            "{language:?}"
        );
        assert!(translator.estimate_median(3, None, None).contains('3'));
    }
}

#[test]
fn the_note_of_an_estimate_ends_with_the_range_of_its_offers() {
    let range = |cheapest: &str, dearest: &str, currency| WrittenRange {
        cheapest: cheapest.to_owned(),
        dearest: dearest.to_owned(),
        currency,
    };
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);

    assert_eq!(
        english.estimate_median(3, None, Some(&range("40", "300", "ex"))),
        "Median of the 3 similar offers, 40 to 300 ex."
    );
    assert_eq!(
        english.estimate_median_cheapest(5, Some(Catalyst::Mana), Some(&range("2", "3", "div"))),
        "Median of the 5 cheapest similar offers of mana quality, 2 to 3 div."
    );
    assert_eq!(
        french.estimate_median_cheapest(5, None, Some(&range("2", "3", "div"))),
        "Médiane des 5 offres similaires les moins chères, de 2 à 3 div."
    );
    assert_eq!(
        french.estimate_median(3, None, Some(&range("40", "300", "ex"))),
        "Médiane des 3 offres similaires, de 40 à 300 ex."
    );
}

#[test]
fn an_age_is_rounded_down_to_its_largest_unit() {
    let english = Translator::new(Language::English);
    let age = |seconds| english.age(Duration::from_secs(seconds));

    assert_eq!(age(59), "just now");
    assert_eq!(age(12 * 60 + 59), "12m ago");
    assert_eq!(age(3 * 3600 + 59 * 60), "3h ago");
    assert_eq!(age(2 * 86_400 + 3600), "2d ago");
    // Glued to the unit in French too.
    let french = Translator::new(Language::French);
    assert_eq!(french.age(Duration::from_secs(59)), "à l'instant");
    assert_eq!(french.age(Duration::from_mins(12)), "il y a 12m");
}

#[test]
fn the_countdown_tells_the_number_of_the_sentence_over_its_unit() {
    let english = Translator::new(Language::English);
    let countdown = |millis| english.countdown(Duration::from_millis(millis));
    let (sec, min) = ("sec".to_owned(), "min".to_owned());

    assert_eq!(countdown(8_200), (9, sec.clone()));
    assert_eq!(countdown(59_000), (59, sec.clone()));
    assert_eq!(countdown(60_000), (1, min.clone()));
    assert_eq!(countdown(181_000), (4, min.clone()));
    // The same three letters in every language.
    for language in Language::ALL {
        let i18n = Translator::new(language);
        assert_eq!(i18n.countdown(Duration::from_secs(52)), (52, sec.clone()));
        assert_eq!(i18n.countdown(Duration::from_mins(28)), (28, min.clone()));
    }
}

#[test]
fn a_wait_is_rounded_up_so_that_it_never_ends_too_soon() {
    let english = Translator::new(Language::English);
    assert_eq!(english.wait(Duration::from_millis(8_200)), "9s");
    assert_eq!(english.wait(Duration::from_secs(8)), "8s");
    assert_eq!(english.wait(Duration::from_secs(59)), "59s");
    assert_eq!(english.wait(Duration::from_secs(60)), "1m");
    assert_eq!(english.wait(Duration::from_secs(181)), "4m");
    // The same wait in each sentence that tells it.
    assert_eq!(
        english.status_trade_wait(Duration::from_secs(181)),
        "GGG trade: next search in 4m"
    );
    assert_eq!(
        english.offers_next_search_tooltip(Duration::from_secs(8)),
        "Next search in 8s"
    );
    let french = Translator::new(Language::French);
    assert_eq!(
        french.offers_limit(Duration::from_secs(240)),
        "Limite du site atteinte\u{a0}: prochaine recherche dans 4m."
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
fn the_note_of_an_estimate_names_the_kind_of_quality_searched() {
    let english = Translator::new(Language::English);
    let french = Translator::new(Language::French);

    assert_eq!(
        english.estimate_median_cheapest(5, Some(Catalyst::Mana), None),
        "Median of the 5 cheapest similar offers of mana quality."
    );
    assert_eq!(
        english.estimate_median_cheapest(5, None, None),
        "Median of the 5 cheapest similar offers."
    );
    assert_eq!(
        english.estimate_median(1, Some(Catalyst::Attack), None),
        "Price of the only similar offer of attack quality."
    );
    assert_eq!(
        french.estimate_median_cheapest(5, Some(Catalyst::Mana), None),
        "Médiane des 5 offres similaires les moins chères de qualité de mana."
    );
    assert_eq!(
        french.estimate_median(3, Some(Catalyst::Attack), None),
        "Médiane des 3 offres similaires de qualité d'attaque."
    );
    assert_eq!(
        french.offer_quality_kind(Catalyst::Caster),
        "Qualité de sorts"
    );
}

#[test]
fn every_kind_of_catalyst_has_its_text_in_every_language() {
    for language in [Language::English, Language::French] {
        let translator = Translator::new(language);
        for catalyst in Catalyst::ALL {
            let kind = QualityKind {
                catalyst: Some(catalyst),
                words: "the words of the game".to_owned(),
            };
            let text = translator.filter_catalyst_quality(&kind, "40");
            // Not the fallback with the words of the game.
            assert!(
                !text.contains("the words") && text.contains("40%"),
                "{catalyst:?} in {language:?}: {text}"
            );
            // Not the default variants.
            let note = translator.estimate_median(3, Some(catalyst), None);
            let word = translator.offer_quality_kind(catalyst);
            assert!(
                !["Other quality", "Autre qualité"].contains(&word.as_str())
                    && !note.ends_with(" of quality.")
                    && !note.ends_with(" de qualité."),
                "{catalyst:?} in {language:?}: {word}, {note}"
            );
        }
    }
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

#[test]
fn the_hint_of_a_failed_search_holds_its_link_in_each_language() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        for (hint, words) in [
            (translator.offers_forbidden_hint(), OFFERS_REPORT),
            (translator.offers_refused_hint(), OFFERS_REPORT),
            (translator.offers_unreadable_hint(), OFFERS_REPORT_START),
        ] {
            let words = translator.format(words, None);
            assert_eq!(
                hint.text.get(hint.link.clone()),
                Some(words.as_str()),
                "{hint:?} in {language:?}"
            );
        }
    }
    let english = Translator::new(Language::English).offers_unreadable_hint();
    assert_eq!(english.text.get(english.link), Some("Report it"));
}

#[test]
fn the_count_and_no_offer_say_online_only_among_the_sellers_in_person() {
    use crate::trade::query::Sellers;

    for (language, count, online, none, none_online) in [
        (
            Language::English,
            "10 of 3797",
            "10 of 3797 online",
            "No offer with these filters.",
            "No offer online with these filters.",
        ),
        (
            Language::French,
            "10 sur 3797",
            "10 sur 3797 en ligne",
            "Aucune offre avec ces filtres.",
            "Aucune offre en ligne avec ces filtres.",
        ),
    ] {
        let i18n = Translator::new(language);
        assert_eq!(
            Sellers::ALL.map(|sellers| i18n.offers_count(10, 3797, sellers)),
            [count, count, online],
            "{language:?}"
        );
        assert_eq!(
            Sellers::ALL.map(|sellers| i18n.offers_none(sellers)),
            [none, none, none_online],
            "{language:?}"
        );
    }
}
