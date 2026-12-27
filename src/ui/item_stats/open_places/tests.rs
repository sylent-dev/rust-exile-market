//! The filter of the open prefixes and suffixes: the items that have it and on which affix,
//! how it starts, its tags and what a click on each asks the search for, and how every filter
//! at once reaches it.

use super::*;
use crate::trade::query::{RulesOut, SearchFilters, StatFilter};
use crate::trade::stat_filters::LineStats;
use crate::ui::item_stats::Stats;
use crate::ui::item_stats::fixtures::{parse, rare_item, read_again, rows, stats_of};
use crate::ui::item_stats::model::Row;

const PREFIXES: FilterKey = FilterKey::OpenPlaces(Affix::Prefix);
const SUFFIXES: FilterKey = FilterKey::OpenPlaces(Affix::Suffix);

/// The filters of the open places of `item` as they start: the title of their group, and the
/// places they ask for at least, `Suffixes ≥1`.
fn open_filters(item: &Item) -> Vec<String> {
    rows(item)
        .into_iter()
        .filter_map(|row| {
            let Row::Group(group) = row else {
                return None;
            };
            let open = OpenPlaces::of_group(group)?;
            let title = match open.affix {
                Affix::Prefix => "Prefixes",
                Affix::Suffix => "Suffixes",
            };
            Some(format!("{title} ≥{}", open.most_asked()))
        })
        .collect()
}

/// A rare ring with one prefix and two suffixes, then its `states`: two prefixes and a suffix
/// open.
fn ring(states: &str) -> Item {
    parse(&format!(
        "Item Class: Rings\nRarity: Rare\nGale Loop\nRuby Ring\n--------\n\
         Item Level: 80\n--------\n\
         {{ Prefix Modifier \"Hale\" (Tier: 4) — Life }}\n+86(80-99) to maximum Life\n\
         {{ Suffix Modifier \"of the Brute\" (Tier: 7) — Attribute }}\n+12(9-12) to Strength\n\
         {{ Suffix Modifier \"of the Hare\" (Tier: 2) }}\n18(15-25)% reduced Movement Speed\
         {states}"
    ))
}

/// The filter of the open places of `key`, in the title of its group among the `stats`.
fn open_places(stats: &Stats<'_>, key: FilterKey) -> OpenPlaces {
    stats
        .rows
        .iter()
        .find_map(|row| {
            let Row::Group(group) = row else {
                return None;
            };
            OpenPlaces::of_group(*group).filter(|open| open.key() == key)
        })
        .unwrap_or_else(|| panic!("{key:?}: a filter of the item"))
}

/// The tags of the filter `key` of the `stats` as they are drawn: the places each asks for at
/// least, and whether it is lit.
fn tags(stats: &Stats<'_>, filters: &Filters, key: FilterKey) -> Vec<(u32, bool)> {
    let tags = open_places(stats, key).tags(filters);
    tags.iter().map(|tag| (tag.least, tag.is_lit)).collect()
}

/// A click on the tag of `least` open places or more of the filter `key` of the `stats`.
fn click(stats: &Stats<'_>, filters: &mut Filters, key: FilterKey, least: u32) {
    let open = open_places(stats, key);
    let tag = open
        .tags(filters)
        .into_iter()
        .find(|tag| tag.least == least)
        .unwrap_or_else(|| panic!("{key:?}: no tag of {least} open places drawn"));
    open.click(tag, filters);
}

/// The filter `key` of the `stats` lit for `least` open places or more, from the item as it
/// starts: a click on its tag, then on the one of `least` places when it is another.
fn lit(stats: &Stats<'_>, key: FilterKey, least: u32) -> Filters {
    let mut filters = Filters::default();
    let (first, _) = tags(stats, &filters, key)[0];
    click(stats, &mut filters, key, first);
    if least != first {
        click(stats, &mut filters, key, least);
    }
    filters
}

/// The search of the item of `stats` with the filters as the player set them.
fn search(stats: &Stats<'_>, filters: &Filters) -> SearchFilters {
    let item = stats.item();
    LineStats::new(item, item.modifiers(), None).search_filters(&stats.filters(filters))
}

/// The open places that search asks for, and its other stat filters.
fn open_and_others(stats: &Stats<'_>, filters: &Filters) -> (Vec<StatFilter>, Vec<StatFilter>) {
    let is_open = |stat: &StatFilter| {
        let ids = [Affix::Prefix, Affix::Suffix].map(crate::trade::pseudo::open_places_trade_id);
        stat.ids.iter().any(|id| ids.contains(&id.as_str()))
    };
    search(stats, filters).stats.into_iter().partition(is_open)
}

/// The open places the search of the item of `stats` asks for.
fn open_asked(stats: &Stats<'_>, filters: &Filters) -> Vec<StatFilter> {
    open_and_others(stats, filters).0
}

/// The filters of the open places among those of the `stats`, as the player set them.
fn open_choices(stats: &Stats<'_>, filters: &Filters) -> Vec<(FilterKey, Filter)> {
    let mut choices = stats.filters(filters);
    choices.retain(|(key, _)| matches!(key, FilterKey::OpenPlaces(_)));
    choices
}

/// The filter of the search that asks for `least` places open for the affix of `id`, or more.
fn open(id: &str, least: f64) -> StatFilter {
    StatFilter {
        ids: vec![id.to_owned()],
        minimum: Some(least),
        maximum: None,
        rules_out: RulesOut::Nothing,
    }
}

#[test]
fn each_affix_with_an_open_place_has_its_filter() {
    for (text, filters) in [
        // Three prefixes and two suffixes.
        (
            include_str!("../../../item/test-items/en-owner-1-0-rare-bow-fractured.txt"),
            vec!["Suffixes ≥1"],
        ),
        // Two prefixes and three suffixes.
        (
            include_str!("../../../item/test-items/en-owner-rare-helmet-amanamu.txt"),
            vec!["Prefixes ≥1"],
        ),
        // Its unrevealed prefix takes the last place of the prefixes.
        (
            include_str!("../../../item/test-items/en-owner-rare-focus-unrevealed.txt"),
            vec!["Suffixes ≥1"],
        ),
        // A prefix alone: the suffixes, without a modifier.
        (
            include_str!("../../../item/test-items/en-owner-magic-tablet.txt"),
            vec!["Suffixes ≥1"],
        ),
    ] {
        assert_eq!(open_filters(&parse(text)), filters, "{text}");
    }
    // As many places as the item has open, on both affixes.
    assert_eq!(open_filters(&ring("")), ["Prefixes ≥2", "Suffixes ≥1"]);
}

#[test]
fn an_item_that_cant_be_crafted_any_more_a_waystone_and_an_item_without_affixes_have_none() {
    for text in [
        // Corrupted.
        include_str!("../../../item/test-items/en-owner-rare-amulet-catalyst.txt"),
        include_str!("../../../item/test-items/en-owner-rare-sceptre-sanctified.txt"),
        include_str!("../../../item/test-items/en-owner-rare-waystone.txt"),
        include_str!("../../../item/test-items/en-normal-helmet.txt"),
        include_str!("../../../item/test-items/en-rare-wand-unidentified.txt"),
        include_str!("../../../item/test-items/en-unique-focus.txt"),
    ] {
        assert_eq!(open_filters(&parse(text)), [""; 0], "{text}");
    }
    // The ring above with a state that ends its crafting, each alone.
    for state in ["Corrupted", "Twice Corrupted", "Sanctified", "Mirrored"] {
        let ended = ring(&format!("\n--------\n{state}"));
        assert_eq!(open_filters(&ended), [""; 0], "{state}");
    }
    // A fractured item can still be crafted.
    let fractured = ring("\n--------\nFractured Item");
    assert_eq!(open_filters(&fractured), ["Prefixes ≥2", "Suffixes ≥1"]);
}

#[test]
fn the_filter_starts_off_for_as_many_places_as_the_item_has_open() {
    let ring = ring("");
    let stats = stats_of(&ring);
    let start = |most: &str, max: f64| Filter {
        checked: false,
        minimum: most.to_owned(),
        maximum: String::new(),
        bounds: Some(Range { min: 1.0, max }),
    };

    assert_eq!(
        open_choices(&stats, &Filters::default()),
        [(PREFIXES, start("2", 2.0)), (SUFFIXES, start("1", 1.0))]
    );
    // Off: the search asks for no open place.
    assert_eq!(open_asked(&stats, &Filters::default()), []);
}

#[test]
fn lit_it_asks_for_at_least_as_many_open_places_of_its_affix_alone() {
    let bow = parse(include_str!(
        "../../../item/test-items/en-owner-1-0-rare-bow-fractured.txt"
    ));
    let stats = stats_of(&bow);
    let before = search(&stats, &Filters::default()).stats;

    let (asked, others) = open_and_others(&stats, &lit(&stats, SUFFIXES, 1));

    // One open suffix or more, nothing of the prefixes; the stats it asked for already stay.
    assert_eq!(
        asked,
        [open("pseudo.pseudo_number_of_empty_suffix_mods", 1.0)]
    );
    assert_eq!(others, before);

    let helmet = parse(include_str!(
        "../../../item/test-items/en-owner-rare-helmet-amanamu.txt"
    ));
    let stats = stats_of(&helmet);
    assert_eq!(
        open_asked(&stats, &lit(&stats, PREFIXES, 1)),
        [open("pseudo.pseudo_number_of_empty_prefix_mods", 1.0)]
    );
}

#[test]
fn fewer_places_than_the_item_has_open_change_the_search_not_the_count_of_the_filters() {
    let ring = ring("");
    let stats = stats_of(&ring);
    let mut filters = Filters::default();
    let active = stats.active_filters(&filters);
    let asked = |filters: &Filters| open_asked(&stats, filters);

    // Off: "2 open" alone.
    assert_eq!(tags(&stats, &filters, PREFIXES), [(2, false)]);

    // "2 open" lit: two open prefixes or more, and "1 or more" beside it.
    click(&stats, &mut filters, PREFIXES, 2);
    assert_eq!(
        asked(&filters),
        [open("pseudo.pseudo_number_of_empty_prefix_mods", 2.0)]
    );
    assert_eq!(tags(&stats, &filters, PREFIXES), [(2, true), (1, false)]);
    assert_eq!(stats.active_filters(&filters), active + 1);

    // "1 or more", lit in its place.
    click(&stats, &mut filters, PREFIXES, 1);
    assert_eq!(
        asked(&filters),
        [open("pseudo.pseudo_number_of_empty_prefix_mods", 1.0)]
    );
    assert_eq!(tags(&stats, &filters, PREFIXES), [(2, false), (1, true)]);
    assert_eq!(stats.active_filters(&filters), active + 1);

    // One filter for each affix.
    click(&stats, &mut filters, SUFFIXES, 1);
    assert_eq!(
        asked(&filters),
        [
            open("pseudo.pseudo_number_of_empty_prefix_mods", 1.0),
            open("pseudo.pseudo_number_of_empty_suffix_mods", 1.0),
        ]
    );
    assert_eq!(tags(&stats, &filters, SUFFIXES), [(1, true)]);
    assert_eq!(stats.active_filters(&filters), active + 2);

    // A click on the tag lit turns its filter off, and its other tag goes.
    click(&stats, &mut filters, PREFIXES, 1);
    assert_eq!(
        asked(&filters),
        [open("pseudo.pseudo_number_of_empty_suffix_mods", 1.0)]
    );
    assert_eq!(tags(&stats, &filters, PREFIXES), [(2, false)]);
    assert_eq!(stats.active_filters(&filters), active + 1);
}

#[test]
fn three_open_places_bring_a_tag_for_two_and_for_one_once_one_is_lit() {
    // Suffixes alone: three open prefixes, the most a title has to hold.
    let ring = parse(
        "Item Class: Rings\nRarity: Rare\nGale Loop\nRuby Ring\n--------\n\
         Item Level: 80\n--------\n\
         { Suffix Modifier \"of the Brute\" (Tier: 7) — Attribute }\n+12(9-12) to Strength",
    );
    let stats = stats_of(&ring);
    let mut filters = Filters::default();
    assert_eq!(tags(&stats, &filters, PREFIXES), [(3, false)]);

    click(&stats, &mut filters, PREFIXES, 3);
    assert_eq!(
        tags(&stats, &filters, PREFIXES),
        [(3, true), (2, false), (1, false)]
    );

    click(&stats, &mut filters, PREFIXES, 2);
    assert_eq!(
        tags(&stats, &filters, PREFIXES),
        [(3, false), (2, true), (1, false)]
    );
    assert_eq!(
        open_asked(&stats, &filters),
        [open("pseudo.pseudo_number_of_empty_prefix_mods", 2.0)]
    );
}

#[test]
fn a_forged_number_of_open_places_brings_a_few_tags() {
    let ring = ring(
        "\n--------\n+2147483647 Prefix Modifiers allowed (rune)\n\
         +2147483647 Suffix Modifiers allowed (rune)",
    );
    let stats = stats_of(&ring);

    // Three places and the ten added at most, less the prefix and the two suffixes of the ring.
    for (key, open) in [(PREFIXES, 12), (SUFFIXES, 11)] {
        let mut expected = vec![(open, true)];
        expected.extend((1..open).rev().map(|least| (least, false)));
        assert_eq!(tags(&stats, &lit(&stats, key, open), key), expected);
    }
}

#[test]
fn in_doubt_it_asks_for_one_open_place_whatever_their_number() {
    let shield = "+69 to maximum Energy Shield";
    // Copied from the in-game trade, a line no modifier holds: two prefixes open at most, and
    // one suffix.
    let helmet = read_again(rare_item(
        "Ancestral Tiara",
        "Helmets",
        "",
        &[
            shield,
            "+38% to Fire Resistance\n+38% to Cold Resistance",
            "+99% to Lightning Resistance",
        ]
        .join("\n"),
    ));

    assert_eq!(open_filters(&helmet), ["Prefixes ≥1", "Suffixes ≥1"]);
    let stats = stats_of(&helmet);
    let filters = lit(&stats, PREFIXES, 1);
    assert_eq!(
        open_asked(&stats, &filters),
        [open("pseudo.pseudo_number_of_empty_prefix_mods", 1.0)]
    );
    // "up to 2 open": no other tag beside it.
    assert_eq!(tags(&stats, &filters, PREFIXES), [(1, true)]);

    // Once none can be open, no filter: three suffixes, and two lines in doubt that leave one
    // prefix open at most.
    let full = read_again(rare_item(
        "Ancestral Tiara",
        "Helmets",
        "",
        &[
            shield,
            "+38% to Fire Resistance\n+38% to Cold Resistance\n+38% to Lightning Resistance",
            "30% increased Energy Shield\n+30 to maximum Life",
        ]
        .join("\n"),
    ));
    assert_eq!(open_filters(&full), ["Prefixes ≥1"]);
}

#[test]
fn it_neither_compares_the_item_nor_narrows_its_search() {
    // Every filter of the ring unchecked, then its open prefixes alone lit.
    let ring = ring("");
    let stats = stats_of(&ring);
    let mut filters = Filters::default();
    for (key, filter) in stats.filters(&filters) {
        filters.uncheck(key, filter);
    }
    assert!(!search(&stats, &filters).narrows());

    click(&stats, &mut filters, PREFIXES, 2);

    let searched = search(&stats, &filters);
    assert_eq!(
        searched.stats,
        [open("pseudo.pseudo_number_of_empty_prefix_mods", 2.0)]
    );
    assert!(!searched.compares_stats());
    assert!(!searched.narrows());
}

#[test]
fn uncheck_all_and_reset_each_turn_it_off_as_the_item_started() {
    let ring = ring("");
    let stats = stats_of(&ring);
    let start = stats.filters(&Filters::default());
    let open_start = open_choices(&stats, &Filters::default());

    // "1 or more", another number than the one it starts with.
    let mut filters = lit(&stats, PREFIXES, 1);
    assert!(stats.has_checked_stats(&filters));
    assert!(stats.differs_from_start(&filters));
    stats.uncheck_stats(&mut filters);
    assert!(!stats.has_checked_stats(&filters));
    // A tag has no number to keep: nothing of it is left for "Reset" to bring back.
    assert_eq!(open_choices(&stats, &filters), open_start);

    let mut filters = lit(&stats, PREFIXES, 1);
    filters.reset();
    assert_eq!(stats.filters(&filters), start);
    assert!(!stats.differs_from_start(&filters));
}

#[test]
fn off_it_is_as_it_starts_whatever_number_the_filters_keep_of_it() {
    // Two prefixes open: it starts for two. Kept off for one, as nothing writes it today.
    let ring = ring("");
    let stats = stats_of(&ring);
    let open_start = open_choices(&stats, &Filters::default());
    let mut filters = Filters::default();
    let off_for_one = Filter {
        checked: false,
        minimum: "1".to_owned(),
        ..open_places(&stats, PREFIXES).choice(&filters)
    };
    filters.set(PREFIXES, off_for_one);

    assert_eq!(open_choices(&stats, &filters), open_start);
    // Nothing for "Reset" to bring back, and its one tag, for two places.
    assert!(!stats.differs_from_start(&filters));
    assert_eq!(tags(&stats, &filters, PREFIXES), [(2, false)]);
}

#[test]
fn a_choice_older_than_the_reading_of_the_item_stays_within_its_open_places() {
    // Lit for two open prefixes, then read with one more prefix: one place left open.
    let before = ring("");
    let filters = lit(&stats_of(&before), PREFIXES, 2);
    let after = parse(
        "Item Class: Rings\nRarity: Rare\nGale Loop\nRuby Ring\n--------\n\
         Item Level: 80\n--------\n\
         { Prefix Modifier \"Hale\" (Tier: 4) — Life }\n+86(80-99) to maximum Life\n\
         { Prefix Modifier \"Aqua\" (Tier: 7) — Mana }\n+76(65-79) to maximum Mana\n\
         { Suffix Modifier \"of the Brute\" (Tier: 7) — Attribute }\n+12(9-12) to Strength",
    );
    let stats = stats_of(&after);

    assert_eq!(
        open_asked(&stats, &filters),
        [open("pseudo.pseudo_number_of_empty_prefix_mods", 1.0)]
    );
    // Its tag is the one lit.
    assert_eq!(tags(&stats, &filters, PREFIXES), [(1, true)]);
}
