//! The stats of the game as the embedded files hold them: what the application expects of
//! them, to look at again when the game data are generated again.

use super::*;

#[test]
fn every_stat_of_the_embedded_files_is_read() {
    for (language, text) in [
        (
            Language::English,
            include_str!("../../../assets/game-data/stats-en.ndjson"),
        ),
        (
            Language::French,
            include_str!("../../../assets/game-data/stats-fr.ndjson"),
        ),
    ] {
        assert_eq!(
            Stats::of(language).len(),
            text.lines().count(),
            "{language:?}"
        );
    }
}

#[test]
fn only_the_listed_french_stats_have_other_english_templates() {
    let english: Vec<&str> = Stats::of(Language::English)
        .all()
        .map(|stat| stat.reference.as_str())
        .collect();
    let mut others = Vec::new();
    for stat in Stats::of(Language::French).all() {
        let references = Stats::english_references(stat);
        assert!(
            references
                .iter()
                .all(|reference| english.contains(reference)),
            "{}",
            stat.reference
        );
        if references != [stat.reference.as_str()] {
            others.push((stat.reference.as_str(), references));
        }
    }

    // Checked on 2026-12-23, on the data of Path of Exile 2 1.0: a new one is to look at before
    // adding it here.
    assert_eq!(
        others,
        [
            (
                "#% increased Rarity of Items found",
                vec!["#% increased Rarity of Items found in Map"]
            ),
            (
                "#% chance to inflict Bleeding",
                vec![
                    "#% chance to inflict Bleeding",
                    "#% chance to inflict Bleeding on Hit"
                ]
            ),
            (
                "Cannot be Chilled",
                vec!["Cannot be Chilled", "Immune to Chill"]
            ),
        ]
    );
    // An English stat keeps its own.
    let life = Stats::of(Language::English)
        .by_id("base_maximum_life")
        .expect("a stat");
    assert_eq!(Stats::english_references(life), ["# to maximum Life"]);
}

/// When two stats write the same string, each with an id in the group of the line, the
/// first of the file that a search may send is taken: the first of the file until the trade
/// site gave its stats, then the first with an id it lists (`Lookup::find` in `lines.rs`, which
/// also tells the case where neither has one). The strings listed are the keystones a unique
/// grants, each also written by one stat of that unique. A new string would change in silence
/// the id a line is searched with.
#[test]
fn only_the_listed_strings_are_written_by_two_stats_of_one_group() {
    let shared = |language| {
        let stats = Stats::of(language);
        let mut shared: Vec<&str> = stats
            .by_string
            .iter()
            .filter(|(_, entries)| {
                let stats: Vec<&Stat> = entries
                    .iter()
                    .filter_map(|&(stat, _)| stats.list.get(stat))
                    .collect();
                stats.iter().enumerate().any(|(index, stat)| {
                    stats.iter().skip(index + 1).any(|other| {
                        !std::ptr::eq(*stat, *other)
                            && stat.ids.keys().any(|group| other.ids.contains_key(group))
                    })
                })
            })
            .map(|(string, _)| string.as_str())
            .collect();
        shared.sort_unstable();
        shared
    };

    // Checked on 2026-12-23, on the data of Path of Exile 2 1.0, which bring three of them (the
    // Ancestral Bond, the Avatar of Fire, the Whispers of Doom): a new one is to look at before
    // adding it here.
    assert_eq!(
        shared(Language::English),
        [
            "Ancestral Bond",
            "Avatar of Fire",
            "Blood Magic",
            "Eldritch Battery",
            "Giant's Blood",
            "Glancing Blows",
            "Iron Reflexes",
            "Pain Attunement",
            "Unwavering Stance",
            "Vaal Pact",
            "Whispers of Doom",
            "Zealot's Oath",
        ]
    );
    assert_eq!(shared(Language::French), [] as [&str; 0]);
}

/// A desecrated or a fractured line is searched by its explicit id ([`TradeGroup::of`]):
/// without one, it couldn't be searched at all.
#[test]
fn every_desecrated_or_fractured_stat_has_an_explicit_id() {
    for language in [Language::English, Language::French] {
        let checked: Vec<&Stat> = Stats::of(language)
            .list
            .iter()
            .filter(|stat| {
                [TradeGroup::Desecrated, TradeGroup::Fractured]
                    .into_iter()
                    .any(|group| !stat.trade_ids(group).is_empty())
            })
            .collect();
        assert!(!checked.is_empty(), "{language:?}: no stat to check");
        let missing: Vec<&str> = checked
            .iter()
            .filter(|stat| stat.trade_ids(TradeGroup::Explicit).is_empty())
            .map(|stat| stat.reference.as_str())
            .collect();
        assert!(missing.is_empty(), "{language:?}: {missing:#?}");
    }
}

#[test]
fn a_stat_has_its_ids_in_each_group() {
    let (stat, matcher_index) = Stats::of(Language::English)
        .find("# to maximum Life")
        .next()
        .unwrap();
    let matcher = &stat.matchers[matcher_index];

    assert_eq!(stat.id.as_deref(), Some("base_maximum_life"));
    assert_eq!(stat.better, Better::Higher);
    assert_eq!(
        stat.trade_ids(TradeGroup::Explicit),
        ["explicit.stat_3299347043"]
    );
    assert_eq!(
        stat.trade_ids(TradeGroup::Fractured),
        ["fractured.stat_3299347043"]
    );
    assert_eq!(stat.trade_ids(TradeGroup::Skill), [] as [String; 0]);
    assert!(!matcher.negate);
}
