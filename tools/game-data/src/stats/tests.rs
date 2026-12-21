use serde_json::{Value, json};

use super::*;

// Lines of `renderer/public/data/<language>/stats.ndjson` of Exiled Exchange 2, copied at its
// commit `a025aeb` of 2026-12-17, the first with the groups of Path of Exile 2 1.0.

/// The armour, local on an armour and global elsewhere (English, line 3067).
const ARMOUR: &str = r##"{"resolve": {"strat": "select", "test": ["ARMOUR", null]}, "stats": [{"ref": "# to Armour", "better": 1, "matchers": [{"string": "# to Armour"}], "trade": {"ids": {"explicit": ["explicit.stat_3484657501"], "fractured": ["fractured.stat_3484657501"], "rune": ["rune.stat_3484657501"], "desecrated": ["desecrated.stat_3484657501"]}}, "id": "local_base_physical_damage_reduction_rating"}, {"ref": "# to Armour", "better": 1, "matchers": [{"string": "# to Armour"}], "trade": {"ids": {"explicit": ["explicit.stat_809229260"], "implicit": ["implicit.stat_809229260"], "fractured": ["fractured.stat_809229260"], "desecrated": ["desecrated.stat_809229260"]}}, "id": "base_physical_damage_reduction_rating"}]}"##;

/// The spirit, of a rune on a body armour or of anything else (English, line 3064).
const SPIRIT: &str = r##"{"resolve": {"strat": "only-type", "test": [{"rune": "Body Armour"}, null]}, "stats": [{"ref": "# to Spirit", "better": 1, "matchers": [{"string": "# to Spirit"}], "trade": {"ids": {"explicit": ["explicit.stat_2704225257"], "fractured": ["fractured.stat_2704225257"], "rune": ["rune.stat_2704225257"], "desecrated": ["desecrated.stat_2704225257"]}}, "id": "base_spirit"}, {"ref": "# to Spirit", "better": 1, "matchers": [{"string": "# to Spirit"}], "trade": {"ids": {"explicit": ["explicit.stat_3981240776"], "implicit": ["implicit.stat_3981240776"], "fractured": ["fractured.stat_3981240776"], "enchant": ["enchant.stat_3981240776"], "rune": ["rune.stat_3981240776"], "desecrated": ["desecrated.stat_3981240776"], "crafted": ["crafted.stat_3981240776"]}}, "id": "base_spirit_from_equipment"}]}"##;

/// The blinding presence of two uniques, told apart by their names (English, line 3109).
const BLINDED: &str = r#"{"resolve": {"strat": "with-ref", "test": ["Sandstorm Visage", "Vestige of Darkness"]}, "stats": [{"ref": "Enemies in your Presence are Blinded", "better": 1, "matchers": [{"string": "Enemies in your Presence are Blinded"}], "trade": {"ids": {"explicit": ["explicit.stat_1464727508"]}}, "id": "enemies_in_presence_are_blinded"}, {"ref": "Enemies in your Presence are Blinded", "better": 1, "matchers": [{"string": "Enemies in your Presence are Blinded"}], "trade": {"ids": {"explicit": ["explicit.stat_2080373320"]}}, "id": "enemies_in_presence_are_blinded_by_the_wendigo"}]}"#;

/// The maximum life, of the Sanctum first, then of the items (English, line 3102).
const LIFE: &str = r##"{"resolve": {"strat": "trivial-merge"}, "stats": [{"ref": "#% increased maximum Life", "better": 1, "matchers": [{"string": "#% increased maximum Life"}, {"string": "#% reduced maximum Life", "negate": true}], "trade": {"ids": {"sanctum": ["sanctum.stat_1200789871"]}}, "id": "map_player_maximum_life_+%"}, {"ref": "#% increased maximum Life", "better": 1, "matchers": [{"string": "#% increased maximum Life"}, {"string": "#% reduced maximum Life", "negate": true}], "trade": {"ids": {"explicit": ["explicit.stat_983749596"], "implicit": ["implicit.stat_983749596"], "fractured": ["fractured.stat_983749596"], "rune": ["rune.stat_983749596"], "desecrated": ["desecrated.stat_983749596"], "crafted": ["crafted.stat_983749596"]}}, "id": "maximum_life_+%"}]}"##;

/// The stun threshold of a character stunned recently, and of one who wasn't: two texts in one
/// group (French, line 3070).
const STUN_THRESHOLD: &str = r##"{"resolve": {"strat": "trivial-merge"}, "stats": [{"ref": "#% increased Stun Threshold if you've been Stunned Recently", "better": 1, "matchers": [{"string": "#% d'Augmentation de Seuil d'Étourdissement si vous avez été Étourdi Récemment"}, {"string": "#% de Réduction de Seuil d'Étourdissement si vous avez été Étourdi Récemment", "negate": true}], "trade": {"ids": {"rune": ["rune.stat_751944209"]}}, "id": "stun_threshold_+%_if_stunned_recently"}, {"ref": "#% increased Stun Threshold if you haven't been Stunned Recently", "better": 1, "matchers": [{"string": "#% d'Augmentation de Seuil d'Étourdissement si vous n'avez pas été Étourdi Récemment"}, {"string": "#% de Réduction de Seuil d'Étourdissement si vous n'avez pas été Étourdi Récemment", "negate": true}], "trade": {"ids": {"explicit": ["explicit.stat_1405298142"], "fractured": ["fractured.stat_1405298142"], "desecrated": ["desecrated.stat_1405298142"]}}, "id": "stun_threshold_+%_when_not_stunned_recently"}]}"##;

/// The attributes, whose first member alone writes a no-break space, here `<nbsp>` (French,
/// line 3066).
const ATTRIBUTES: &str = r##"{"resolve": {"strat": "select", "test": ["WEAPON", null]}, "stats": [{"ref": "# to all Attributes", "better": 1, "matchers": [{"string": "#<nbsp>à tous les Attributs"}], "trade": {"ids": {"explicit": ["explicit.stat_2897413282"], "fractured": ["fractured.stat_2897413282"], "rune": ["rune.stat_2897413282"], "crafted": ["crafted.stat_2897413282"]}}, "id": "base_all_attributes"}, {"ref": "# to all Attributes", "better": 1, "matchers": [{"string": "# à tous les Attributs"}], "trade": {"ids": {"explicit": ["explicit.stat_1379411836"], "implicit": ["implicit.stat_1379411836"], "fractured": ["fractured.stat_1379411836"], "rune": ["rune.stat_1379411836"], "desecrated": ["desecrated.stat_1379411836"]}}, "id": "additional_all_attributes"}]}"##;

/// The keystone a unique jewel gives at random, and the keystones themselves: cut to two of
/// its 38 keystones and to two of its 12 other members (English, line 3063).
const KEYSTONES: &str = r##"{"resolve": {"strat": "filter", "test": ["Jewel", null, null]}, "stats": [{"ref": "#(Ancestral Bond-Zealot's Oath)", "better": 1, "matchers": [{"string": "Vaal Pact", "advanced": "Vaal Pact(Ancestral Bond-Zealot's Oath)", "value": 20}, {"string": "Blood Magic", "advanced": "Blood Magic(Ancestral Bond-Zealot's Oath)", "value": 5}], "trade": {"ids": {"explicit": ["explicit.stat_3831171903"]}, "option": true}, "id": "local_vivisection_random_keystone_index"}, {"ref": "Blood Magic", "better": 1, "matchers": [{"string": "Blood Magic"}], "trade": {"ids": {"explicit": ["explicit.stat_2801937280"]}}, "id": "keystone_blood_magic"}, {"ref": "Vaal Pact", "better": 1, "matchers": [{"string": "Vaal Pact"}], "trade": {"ids": {"explicit": ["explicit.stat_2257118425"]}}, "id": "keystone_vaal_pact"}]}"##;

/// The physical damage reduction, of the items then of the Sanctum, written the same (English,
/// line 3097).
const PHYSICAL_REDUCTION: &str = r##"{"resolve": {"strat": "trivial-merge"}, "stats": [{"ref": "#% additional Physical Damage Reduction", "better": 1, "matchers": [{"string": "#% additional Physical Damage Reduction"}], "trade": {"ids": {"explicit": ["explicit.stat_3771516363"], "fractured": ["fractured.stat_3771516363"], "enchant": ["enchant.stat_3771516363"], "desecrated": ["desecrated.stat_3771516363"]}}, "id": "base_additional_physical_damage_reduction_%"}, {"ref": "#% additional Physical Damage Reduction", "better": 1, "matchers": [{"string": "#% additional Physical Damage Reduction"}], "trade": {"ids": {"sanctum": ["sanctum.stat_3470883829"]}}, "id": "map_player_base_additional_physical_damage_reduction_%"}]}"##;

/// The same in French, where the member of the Sanctum writes another capital (`Dégâts
/// physiques`): a text of its own (line 3074).
const PHYSICAL_REDUCTION_FRENCH: &str = r##"{"resolve": {"strat": "trivial-merge"}, "stats": [{"ref": "#% additional Physical Damage Reduction", "better": 1, "matchers": [{"string": "Vous gagnez une Réduction supplémentaire des Dégâts Physiques de #%"}], "trade": {"ids": {"explicit": ["explicit.stat_3771516363"], "fractured": ["fractured.stat_3771516363"], "enchant": ["enchant.stat_3771516363"], "desecrated": ["desecrated.stat_3771516363"]}}, "id": "base_additional_physical_damage_reduction_%"}, {"ref": "#% additional Physical Damage Reduction", "better": 1, "matchers": [{"string": "Vous gagnez une Réduction supplémentaire des Dégâts physiques de #%"}], "trade": {"ids": {"sanctum": ["sanctum.stat_3470883829"]}}, "id": "map_player_base_additional_physical_damage_reduction_%"}]}"##;

/// The movement speed, of the items then of the Sanctum, which writes it with other words
/// (English, line 3099).
const MOVEMENT_SPEED: &str = r##"{"resolve": {"strat": "trivial-merge"}, "stats": [{"ref": "#% increased Movement Speed", "better": 1, "matchers": [{"string": "#% increased Movement Speed"}, {"string": "#% reduced Movement Speed", "negate": true}], "trade": {"ids": {"explicit": ["explicit.stat_2250533757"], "implicit": ["implicit.stat_2250533757"], "fractured": ["fractured.stat_2250533757"], "enchant": ["enchant.stat_2250533757"], "rune": ["rune.stat_2250533757"], "desecrated": ["desecrated.stat_2250533757"], "crafted": ["crafted.stat_2250533757"], "pseudo": ["pseudo.pseudo_increased_movement_speed"]}}, "id": "base_movement_velocity_+%"}, {"ref": "#% increased Movement Speed", "better": 1, "matchers": [{"string": "Players have #% increased Movement Speed"}, {"string": "Players have #% reduced Movement Speed", "negate": true}], "trade": {"ids": {"sanctum": ["sanctum.stat_1416455556"]}}, "id": "map_players_movement_speed_+%"}]}"##;

/// The slowing potency, better lower on an item and higher in the Sanctum (English, line
/// 3100).
const SLOWING_POTENCY: &str = r##"{"resolve": {"strat": "trivial-merge"}, "stats": [{"ref": "#% increased Slowing Potency of Debuffs on You", "better": -1, "matchers": [{"string": "#% increased Slowing Potency of Debuffs on You"}, {"string": "#% reduced Slowing Potency of Debuffs on You", "negate": true}], "trade": {"ids": {"explicit": ["explicit.stat_924253255"], "implicit": ["implicit.stat_924253255"], "fractured": ["fractured.stat_924253255"], "enchant": ["enchant.stat_924253255"], "rune": ["rune.stat_924253255"], "desecrated": ["desecrated.stat_924253255"], "crafted": ["crafted.stat_924253255"]}}, "id": "base_slow_potency_+%"}, {"ref": "#% increased Slowing Potency of Debuffs on You", "better": 1, "matchers": [{"string": "#% increased Slowing Potency of Debuffs on You"}, {"string": "#% reduced Slowing Potency of Debuffs on You", "negate": true}], "trade": {"ids": {"sanctum": ["sanctum.stat_978111083"]}}, "id": "map_player_base_slow_potency_+%"}]}"##;

/// The stats of `lines` as the application reads them.
fn reduced(lines: &[&str]) -> Vec<Value> {
    reduce(&lines.join("\n"))
        .expect("read")
        .iter()
        .map(|stat| serde_json::to_value(stat).expect("written"))
        .collect()
}

/// The error that stops the generator on `lines`.
fn error(lines: &[&str]) -> String {
    reduce(&lines.join("\n"))
        .err()
        .expect("an error")
        .to_string()
}

/// What the report notes of the stats of `english` and of `french`, its sections whole; empty
/// when it notes nothing.
fn differences(english: &[&str], french: &[&str]) -> String {
    let read = |lines: &[&str]| reduce(&lines.join("\n")).expect("read");
    let mut report = Report::default();
    report_differences(&read(english), &read(french), &mut report);
    let text = report.to_markdown("a commit");
    text.split_once("\n## ")
        .map_or_else(String::new, |(_, sections)| sections.to_owned())
}

/// A stat written `strings`, each with what it gives (`"value": 1`, `"negate": true` or
/// nothing), of the game id `id` and of the explicit id `explicit` on the trade site, none
/// when it is empty.
fn stat(id: &str, strings: &[(&str, &str)], explicit: &str) -> String {
    let matchers: Vec<String> = strings
        .iter()
        .map(|(string, gives)| {
            let gives = if gives.is_empty() {
                String::new()
            } else {
                format!(", {gives}")
            };
            format!(r#"{{"string": "{string}"{gives}}}"#)
        })
        .collect();
    let ids = if explicit.is_empty() {
        String::new()
    } else {
        format!(r#""explicit": ["{explicit}"]"#)
    };
    format!(
        r#"{{"ref": "{id}", "better": 1, "matchers": [{}], "trade": {{"ids": {{{ids}}}}}, "id": "{id}"}}"#,
        matchers.join(", ")
    )
}

/// A group of `members` told apart by `strategy`.
fn group(strategy: &str, members: &[String]) -> String {
    format!(
        r#"{{"resolve": {{"strat": "{strategy}"}}, "stats": [{}]}}"#,
        members.join(", ")
    )
}

#[test]
fn a_stat_keeps_the_fields_and_the_groups_the_application_reads() {
    // English, lines 1 and 184: the second one a stat of the Sanctum alone.
    let stats = reduced(&[
        r##"{"ref": "# Charm Slot", "better": 1, "matchers": [{"string": "# Charm Slots"}, {"string": "# Charm Slot", "value": 1}], "trade": {"ids": {"explicit": ["explicit.stat_554899692"], "fractured": ["fractured.stat_554899692"], "rune": ["rune.stat_554899692"]}}, "id": "num_charm_slots"}"##,
        "",
        r##"{"ref": "#% chance to Avoid Honour loss from Enemy Hits if you've been Hit Recently", "better": 1, "matchers": [{"string": "#% chance to Avoid Honour loss from Enemy Hits if you've been Hit Recently"}], "trade": {"ids": {"sanctum": ["sanctum.stat_2284543592"]}}, "id": "map_sanctum_avoid_resolve_damage_if_hit_recently_chance_%"}"##,
    ]);

    assert_eq!(
        stats,
        [
            json!({"ref": "# Charm Slot", "id": "num_charm_slots", "better": 1,
                "matchers": [{"string": "# Charm Slots"}, {"string": "# Charm Slot", "value": 1}],
                "ids": {
                    "explicit": ["explicit.stat_554899692"],
                    "fractured": ["fractured.stat_554899692"],
                    "rune": ["rune.stat_554899692"]}}),
            json!({"ref": "#% chance to Avoid Honour loss from Enemy Hits if you've been Hit Recently",
                "id": "map_sanctum_avoid_resolve_damage_if_hit_recently_chance_%", "better": 1,
                "matchers": [{"string": "#% chance to Avoid Honour loss from Enemy Hits if you've been Hit Recently"}]}),
        ]
    );
}

#[test]
fn the_members_of_a_group_written_the_same_are_one_stat_with_the_ids_of_them_all() {
    assert_eq!(
        reduced(&[ARMOUR]),
        [
            json!({"ref": "# to Armour", "id": "local_base_physical_damage_reduction_rating",
                "merged_game_ids": ["base_physical_damage_reduction_rating"],
                "better": 1, "matchers": [{"string": "# to Armour"}],
                "ids": {
                    "desecrated": ["desecrated.stat_3484657501", "desecrated.stat_809229260"],
                    "explicit": ["explicit.stat_3484657501", "explicit.stat_809229260"],
                    "fractured": ["fractured.stat_3484657501", "fractured.stat_809229260"],
                    "implicit": ["implicit.stat_809229260"],
                    "rune": ["rune.stat_3484657501"]}})
        ]
    );
}

#[test]
fn every_strategy_but_the_filter_merges_the_members_written_the_same() {
    let explicit_ids = |line: &str| -> Vec<Value> {
        reduced(&[line])
            .iter()
            .map(|stat| stat["ids"]["explicit"].clone())
            .collect()
    };

    // `select`, `only-type`, `with-ref` and `trivial-merge`.
    assert_eq!(
        explicit_ids(ARMOUR),
        [json!([
            "explicit.stat_3484657501",
            "explicit.stat_809229260"
        ])]
    );
    assert_eq!(
        explicit_ids(SPIRIT),
        [json!([
            "explicit.stat_2704225257",
            "explicit.stat_3981240776"
        ])]
    );
    assert_eq!(
        explicit_ids(BLINDED),
        [json!([
            "explicit.stat_1464727508",
            "explicit.stat_2080373320"
        ])]
    );
    assert_eq!(
        explicit_ids(&group(
            "trivial-merge",
            &[
                stat("first", &[("# to Armour", "")], "explicit.stat_1"),
                stat("second", &[("# to Armour", "")], "explicit.stat_2"),
            ]
        )),
        [json!(["explicit.stat_1", "explicit.stat_2"])]
    );
}

#[test]
fn the_members_of_a_filter_stay_stats_of_their_own_in_their_order() {
    let stats = reduced(&[KEYSTONES]);

    assert_eq!(
        stats,
        [
            json!({"ref": "#(Ancestral Bond-Zealot's Oath)",
                "id": "local_vivisection_random_keystone_index", "better": 1,
                "matchers": [
                    {"string": "Vaal Pact", "value": 20},
                    {"string": "Vaal Pact(Ancestral Bond-Zealot's Oath)", "value": 20},
                    {"string": "Blood Magic", "value": 5},
                    {"string": "Blood Magic(Ancestral Bond-Zealot's Oath)", "value": 5}],
                "ids": {"explicit": ["explicit.stat_3831171903"]}, "option": true}),
            json!({"ref": "Blood Magic", "id": "keystone_blood_magic", "better": 1,
                "matchers": [{"string": "Blood Magic"}],
                "ids": {"explicit": ["explicit.stat_2801937280"]}}),
            json!({"ref": "Vaal Pact", "id": "keystone_vaal_pact", "better": 1,
                "matchers": [{"string": "Vaal Pact"}],
                "ids": {"explicit": ["explicit.stat_2257118425"]}}),
        ]
    );
}

#[test]
fn a_member_written_as_no_other_stays_a_stat_of_its_own() {
    let stats = reduced(&[STUN_THRESHOLD]);

    assert_eq!(
        stats,
        [
            json!({"ref": "#% increased Stun Threshold if you've been Stunned Recently",
                "id": "stun_threshold_+%_if_stunned_recently", "better": 1,
                "matchers": [
                    {"string": "#% d'Augmentation de Seuil d'Étourdissement si vous avez été Étourdi Récemment"},
                    {"string": "#% de Réduction de Seuil d'Étourdissement si vous avez été Étourdi Récemment", "negate": true}],
                "ids": {"rune": ["rune.stat_751944209"]}}),
            json!({"ref": "#% increased Stun Threshold if you haven't been Stunned Recently",
                "id": "stun_threshold_+%_when_not_stunned_recently", "better": 1,
                "matchers": [
                    {"string": "#% d'Augmentation de Seuil d'Étourdissement si vous n'avez pas été Étourdi Récemment"},
                    {"string": "#% de Réduction de Seuil d'Étourdissement si vous n'avez pas été Étourdi Récemment", "negate": true}],
                "ids": {
                    "desecrated": ["desecrated.stat_1405298142"],
                    "explicit": ["explicit.stat_1405298142"],
                    "fractured": ["fractured.stat_1405298142"]}}),
        ]
    );
}

#[test]
fn two_strings_the_same_but_for_a_no_break_space_are_written_the_same() {
    let stats = reduced(&[&ATTRIBUTES.replace("<nbsp>", "\u{a0}")]);

    // Both strings are kept: a copied line may write either.
    assert_eq!(
        stats,
        [
            json!({"ref": "# to all Attributes", "id": "base_all_attributes",
                "merged_game_ids": ["additional_all_attributes"], "better": 1,
                "matchers": [
                    {"string": "#\u{a0}à tous les Attributs"},
                    {"string": "# à tous les Attributs"}],
                "ids": {
                    "crafted": ["crafted.stat_2897413282"],
                    "desecrated": ["desecrated.stat_1379411836"],
                    "explicit": ["explicit.stat_2897413282", "explicit.stat_1379411836"],
                    "fractured": ["fractured.stat_2897413282", "fractured.stat_1379411836"],
                    "implicit": ["implicit.stat_1379411836"],
                    "rune": ["rune.stat_2897413282", "rune.stat_1379411836"]}})
        ]
    );
}

/// The code review of 1.0d1: a third member written as the second was compared with the first
/// alone, and its string written twice. Written by hand: no group has three such members.
#[test]
fn a_string_two_members_write_to_the_letter_is_kept_once_beside_its_no_break_space() {
    let three = group(
        "trivial-merge",
        &[
            stat("first", &[("#\u{a0}à la Force", "")], "explicit.stat_1"),
            stat("second", &[("# à la Force", "")], "explicit.stat_2"),
            stat("third", &[("# à la Force", "")], "explicit.stat_3"),
        ],
    );

    assert_eq!(
        reduced(&[&three]),
        [
            json!({"ref": "first", "id": "first", "merged_game_ids": ["second", "third"],
            "better": 1,
            "matchers": [{"string": "#\u{a0}à la Force"}, {"string": "# à la Force"}],
            "ids": {"explicit": ["explicit.stat_1", "explicit.stat_2", "explicit.stat_3"]}})
        ]
    );
}

#[test]
fn a_member_of_the_sanctum_alone_gives_its_strings_only() {
    // The Sanctum first: the stat is the one of the items, without the game id of the other.
    assert_eq!(
        reduced(&[LIFE]),
        [
            json!({"ref": "#% increased maximum Life", "id": "maximum_life_+%", "better": 1,
                "matchers": [
                    {"string": "#% increased maximum Life"},
                    {"string": "#% reduced maximum Life", "negate": true}],
                "ids": {
                    "crafted": ["crafted.stat_983749596"],
                    "desecrated": ["desecrated.stat_983749596"],
                    "explicit": ["explicit.stat_983749596"],
                    "fractured": ["fractured.stat_983749596"],
                    "implicit": ["implicit.stat_983749596"],
                    "rune": ["rune.stat_983749596"]}})
        ]
    );

    // The Sanctum last, with another better side: the one of the items is kept.
    assert_eq!(
        reduced(&[SLOWING_POTENCY]),
        [
            json!({"ref": "#% increased Slowing Potency of Debuffs on You",
                "id": "base_slow_potency_+%", "better": -1,
                "matchers": [
                    {"string": "#% increased Slowing Potency of Debuffs on You"},
                    {"string": "#% reduced Slowing Potency of Debuffs on You", "negate": true}],
                "ids": {
                    "crafted": ["crafted.stat_924253255"],
                    "desecrated": ["desecrated.stat_924253255"],
                    "enchant": ["enchant.stat_924253255"],
                    "explicit": ["explicit.stat_924253255"],
                    "fractured": ["fractured.stat_924253255"],
                    "implicit": ["implicit.stat_924253255"],
                    "rune": ["rune.stat_924253255"]}})
        ]
    );

    // Written by hand, a shape no group of Exiled Exchange 2 has at `a025aeb`: a string of its
    // own beside the shared one joins the stat too.
    let speed = group(
        "trivial-merge",
        &[
            stat("speed", &[("# Speed", "")], "explicit.stat_1"),
            stat(
                "sanctum",
                &[("# Speed", ""), ("Players have # Speed", "")],
                "",
            )
            .replace(r#""better": 1"#, r#""better": -1"#),
        ],
    );
    assert_eq!(
        reduced(&[&speed]),
        [json!({"ref": "speed", "id": "speed", "better": 1,
            "matchers": [{"string": "# Speed"}, {"string": "Players have # Speed"}],
            "ids": {"explicit": ["explicit.stat_1"]}})]
    );
}

#[test]
fn a_member_of_the_sanctum_alone_written_as_no_other_stays_a_stat_without_trade_id() {
    let stats = reduced(&[MOVEMENT_SPEED]);

    assert_eq!(stats.len(), 2);
    assert_eq!(stats[0]["id"], "base_movement_velocity_+%");
    assert_eq!(
        stats[0]["ids"]["explicit"],
        json!(["explicit.stat_2250533757"])
    );
    assert_eq!(stats[0].get("merged_game_ids"), None);
    assert_eq!(
        stats[1],
        json!({"ref": "#% increased Movement Speed", "id": "map_players_movement_speed_+%",
            "better": 1,
            "matchers": [
                {"string": "Players have #% increased Movement Speed"},
                {"string": "Players have #% reduced Movement Speed", "negate": true}]})
    );
}

#[test]
fn a_member_written_as_two_stats_that_share_no_string_joins_them() {
    let joined = group(
        "trivial-merge",
        &[
            stat("first", &[("first string", "")], "explicit.stat_1"),
            stat("apart", &[("another string", "")], "explicit.stat_2"),
            stat("second", &[("second string", "")], "explicit.stat_3"),
            stat("second too", &[("second string", "")], "explicit.stat_3"),
            stat(
                "both",
                &[("second string", ""), ("first string", "")],
                "explicit.stat_4",
            ),
        ],
    );

    // Each game id and each trade id once, in the order of the members.
    assert_eq!(
        reduced(&[&joined]),
        [
            json!({"ref": "first", "id": "first",
                "merged_game_ids": ["second", "second too", "both"], "better": 1,
                "matchers": [{"string": "first string"}, {"string": "second string"}],
                "ids": {"explicit": ["explicit.stat_1", "explicit.stat_3", "explicit.stat_4"]}}),
            json!({"ref": "apart", "id": "apart", "better": 1,
                "matchers": [{"string": "another string"}],
                "ids": {"explicit": ["explicit.stat_2"]}}),
        ]
    );
}

#[test]
fn a_strategy_nobody_decided_stops_the_generator() {
    // `percent-merge` is declared by Exiled Exchange 2 (`StatGroupResolver` in
    // `renderer/src/assets/data/interfaces.ts`) and used by no group on 2026-12-21.
    let undecided = group(
        "percent-merge",
        &[stat("first", &[("# to Armour", "")], "explicit.stat_1")],
    );

    let error = error(&[ARMOUR, &undecided]);

    assert!(
        error.starts_with("line 2: unknown variant `percent-merge`"),
        "{error}"
    );
}

#[test]
fn members_the_application_cant_read_as_one_stat_stop_the_generator() {
    let armour = |explicit: &str| stat("armour", &[("# to Armour", "")], explicit);
    let other = |field: &str, changed: &str| {
        let second = stat("other", &[("# to Armour", "")], "explicit.stat_2");
        group(
            "select",
            &[armour("explicit.stat_1"), second.replace(field, changed)],
        )
    };
    let read_another_way = "line 1: other is written as armour with another better side, option \
                            or sign";

    assert_eq!(
        error(&[&other(r#""better": 1"#, r#""better": -1"#)]),
        read_another_way
    );
    assert_eq!(
        error(&[&other(r#""trade": {"#, r#""trade": {"option": true, "#)]),
        read_another_way
    );
    assert_eq!(
        error(&[&other(r#""trade": {"#, r#""trade": {"inverted": true, "#)]),
        read_another_way
    );
}

#[test]
fn a_string_two_members_read_another_way_stops_the_generator() {
    let daze = |gives: &'static str, explicit: &str| {
        stat(
            "daze",
            &[("Dazes on Hit", gives), ("#% chance to Daze", "")],
            explicit,
        )
    };
    let read_by = |gives| {
        group(
            "select",
            &[
                daze(r#""value": 100"#, "explicit.stat_1"),
                daze(gives, "explicit.stat_2"),
            ],
        )
    };
    let read_two_ways = "line 1: Dazes on Hit is read two ways by the stats written as daze";

    assert_eq!(reduced(&[&read_by(r#""value": 100"#)]).len(), 1);
    assert_eq!(error(&[&read_by(r#""value": 1"#)]), read_two_ways);
    assert_eq!(error(&[&read_by("")]), read_two_ways);
    assert_eq!(
        error(&[&read_by(r#""value": 100, "negate": true"#)]),
        read_two_ways
    );
}

#[test]
fn the_error_of_a_line_is_the_one_of_its_kind() {
    let stat_without_template = r#"{"better": 1, "matchers": [], "trade": {"ids": {}}}"#;
    let group_without_stats = r#"{"resolve": {"strat": "select"}}"#;
    let new_group = r##"{"ref": "# to Armour", "better": 1, "matchers": [{"string": "# to Armour"}], "trade": {"ids": {"heist": ["heist.stat_1"]}}}"##;

    assert!(
        error(&[stat_without_template]).starts_with("line 1: missing field `ref`"),
        "{}",
        error(&[stat_without_template])
    );
    assert!(
        error(&[ARMOUR, group_without_stats]).starts_with("line 2: missing field `stats`"),
        "{}",
        error(&[ARMOUR, group_without_stats])
    );
    assert_eq!(
        error(&[new_group]),
        "line 1: unknown group heist in # to Armour"
    );
}

#[test]
fn the_stats_of_one_language_and_those_of_other_trade_ids_are_noted() {
    let english = [
        stat("both", &[("both", "")], "explicit.stat_1"),
        stat("other ids", &[("other ids", "")], "explicit.stat_2"),
        stat("english", &[("english", "")], "explicit.stat_4"),
        stat("two stats", &[("two stats", "")], "explicit.stat_6"),
        stat("two stats", &[("the second", "")], "explicit.stat_7"),
    ];
    // A second stat of a template, with the ids of the English one, hides no difference, and
    // the two stats of a template in another order are none.
    let french = [
        stat("both", &[("les deux", "")], "explicit.stat_1"),
        stat("other ids", &[("autres ids", "")], "explicit.stat_3"),
        stat("other ids", &[("les mêmes ids", "")], "explicit.stat_2"),
        stat("french", &[("français", "")], "explicit.stat_5"),
        stat("two stats", &[("la seconde", "")], "explicit.stat_7"),
        stat("two stats", &[("deux stats", "")], "explicit.stat_6"),
    ];
    let english: Vec<&str> = english.iter().map(String::as_str).collect();
    let french: Vec<&str> = french.iter().map(String::as_str).collect();

    assert_eq!(
        differences(&english, &french),
        "Stats in English only\n\n- `english`\n\
         \n## Stats in French only\n\n- `french`\n\
         \n## Stats with other trade ids in French\n\n- `other ids`\n"
    );
}

/// The code review of 1.0d1: the last stat of a template hid the others, and the stat of the
/// Sanctum French keeps apart, without id, made a difference of the same ids.
#[test]
fn a_stat_of_the_sanctum_kept_apart_in_one_language_isnt_a_difference() {
    assert_eq!(
        differences(&[PHYSICAL_REDUCTION], &[PHYSICAL_REDUCTION_FRENCH]),
        ""
    );
    // The stats the report compares: one in English, two in French, the second without id.
    assert_eq!(reduced(&[PHYSICAL_REDUCTION]).len(), 1);
    let french = reduced(&[PHYSICAL_REDUCTION_FRENCH]);
    assert_eq!(french.len(), 2);
    assert_eq!(french[1].get("ids"), None);
}
