use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use super::ids::*;
use super::*;
use crate::dates::Day;
use crate::filters::Property;
use crate::item::{Affix, Defence, QualityKind, WaystoneProperty};
use crate::price::Direction;
use crate::trade::pseudo::Pseudo;
use crate::window_error::Cause;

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
            HOTKEY_TAKEN_WARNING,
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
            SHORT_AGE_NOW,
            SHORT_AGE_MINUTES,
            SHORT_AGE_HOURS,
            SHORT_AGE_DAYS,
            HISTORY_COUNT,
            HISTORY_CLEARED,
            LOW_RELIABILITY_EXCHANGED,
            POSSIBLE_COUNT,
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
            PSEUDO_ITEM_RARITY,
            PSEUDO_UNREVEALED_MODIFIERS,
            OFFERS,
            STACK_OF,
            PRICE_EACH,
            DATE,
            PRICE_ON_DATE,
            NO_CURRENCY_FOUND,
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
            OFFERS_FORGOTTEN,
            OFFERS_COUNT,
            OFFERS_COUNT_ONLINE,
            OFFERS_NEXT_SEARCH_TOOLTIP,
            OFFERS_LIMIT,
            OFFERS_FORBIDDEN,
            OFFERS_REPORT_HINT,
            OFFERS_REFUSED_HINT,
            OFFERS_UNREADABLE_HINT,
            OFFERS_REPORT,
            OFFERS_REPORT_START,
        ])
        .chain(SYSTEM_DIALOG_IDS)
        .chain(DOWNLOAD_QUOTES)
        .map(str::to_owned)
        .collect();
    for language in Language::ALL {
        assert_eq!(file_ids(language), code_ids, "messages of {language:?}");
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
        assert_holds(&translator.hotkey_taken_warning("Ctrl+D"), &["Ctrl+D"]);
        assert_holds(&translator.hotkey_taken_settings("Ctrl+C"), &["Ctrl+C"]);
        assert_holds(&translator.bug_report_log_session("Session"), &["Session"]);
        assert_holds(&translator.checked_tiers_spoken("T1"), &["T1"]);
        assert_holds(&translator.filter_start_share(90), &["90"]);
        assert_holds(&translator.filter_start_spoken(90), &["90"]);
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
    }
}

#[test]
fn every_message_of_the_stats_and_of_the_filters_formats_without_errors() {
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
        Pseudo::ItemRarity,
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
        assert_holds(&translator.open_places_or_more(4), &["4"]);
        for affix in [Affix::Prefix, Affix::Suffix] {
            assert_holds(&translator.open_affixes_or_more(affix, 4), &["4"]);
        }
    }
}

/// The texts of `specs.md`, which the trade site has no stat to take them from.
#[test]
fn the_total_of_the_item_rarity_has_its_text_in_every_language() {
    let text = |language| Translator::new(language).filter_pseudo(Pseudo::ItemRarity, "32");
    assert_eq!(
        text(Language::English),
        "32% total increased Rarity of Items found"
    );
    assert_eq!(
        text(Language::French),
        "32% de Rareté des Objets cédés au total"
    );
}

#[test]
fn every_message_of_the_prices_and_of_the_offers_formats_without_errors() {
    for language in Language::ALL {
        let translator = Translator::new(language);
        for age in [0, 60, 3600, 86_400] {
            assert_ne!(translator.age(Duration::from_secs(age)), "", "{language:?}");
        }
        for index in 0..DOWNLOAD_QUOTE_COUNT {
            assert_ne!(translator.download_quote(index), "", "{language:?}");
        }
        for count in [0, 1, 4, 23] {
            assert_holds(&translator.offers(count), &[&count.to_string()]);
        }
        for count in [1, 4, 23] {
            let written = count.to_string();
            assert_holds(&translator.low_reliability_offers(count), &[&written]);
            assert_holds(&translator.low_reliability_exchanged(count), &[&written]);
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
        assert_holds(&translator.price_each("price"), &["price"]);
        assert_holds(&translator.no_currency_found("anul"), &["anul"]);
        for month in 0..12 {
            // A day of each month of 2026.
            let day = Day::parse("2026-01-15").expect("a day").after(month * 30);
            let written = translator.price_on_date(day, "price");
            let (_, date) = day.month_and_date();
            assert_holds(&written, &[&date.to_string(), "price"]);
        }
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
        for count in [1, 24] {
            let count_text = count.to_string();
            assert_holds(&translator.history_count(count), &[&count_text]);
            assert_holds(&translator.history_cleared(count), &[&count_text]);
            assert_holds(&translator.possible_count(count), &[&count_text]);
        }
        assert_holds(&translator.offers_forgotten("age"), &["age"]);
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
    assert_eq!(english.bug_report_join_item(), cut("Join the item: ", ""));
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
