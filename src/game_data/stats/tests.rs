use super::*;

#[test]
fn a_stat_that_cant_be_read_is_left_out() {
    let stats = Stats::read(concat!(
        r##"{"ref":"# to maximum Life","better":1,"matchers":[{"string":"# to maximum Life"}]}"##,
        "\n",
        r##"{"ref":"# to Strength","better":2,"matchers":[]}"##,
        "\n",
        "not a stat\n",
    ));

    assert_eq!(stats.len(), 1);
    assert_eq!(stats.find("# to maximum Life").count(), 1);
    assert!(Better::try_from(2).is_err());
}

#[test]
fn a_string_written_twice_once_normalized_is_found_once() {
    let stats = Stats::read(
        r##"{"ref":"# to all Attributes","better":1,"matchers":[{"string":"#\u00a0à tous les Attributs"},{"string":"# à tous les Attributs"}]}"##,
    );

    assert_eq!(stats.find("# à tous les Attributs").count(), 1);
}

#[test]
fn the_twin_of_a_string_is_the_english_string_at_its_place() {
    let english = Stats::read(concat!(
        r##"{"ref":"#% increased Armour","id":"armour","better":1,"matchers":[{"string":"#% increased Armour"},{"string":"#% reduced Armour","negate":true}]}"##,
        "\n",
        r##"{"ref":"# to Strength","id":"strength","better":1,"matchers":[{"string":"# to Strength"}]}"##,
    ));
    let french = Stats::read(concat!(
        r##"{"ref":"#% increased Armour","id":"armour","better":1,"matchers":[{"string":"#% d'Augmentation de l'Armure"},{"string":"#% de Réduction de l'Armure","negate":true}]}"##,
        "\n",
        r##"{"ref":"# to Strength","id":"strength","better":1,"matchers":[{"string":"# à la Force","negate":true}]}"##,
        "\n",
        r##"{"ref":"# to Dexterity","id":"dexterity","better":1,"matchers":[{"string":"# à la Dextérité"}]}"##,
    ));
    let twin = |string| {
        let (stat, index) = french.find(string).next().unwrap();
        english
            .twin(stat, index)
            .map(|matcher| matcher.string.as_str())
    };

    assert_eq!(
        twin("#% de Réduction de l'Armure"),
        Some("#% reduced Armour")
    );
    assert_eq!(
        twin("#% d'Augmentation de l'Armure"),
        Some("#% increased Armour")
    );
    assert_eq!(twin("# à la Force"), None, "the strings don't line up");
    assert_eq!(twin("# à la Dextérité"), None, "no such stat in English");
}

#[test]
fn two_stats_with_the_same_template_and_id_have_no_twin() {
    let english = Stats::read(concat!(
        r##"{"ref":"# to Strength","id":"strength","better":1,"matchers":[{"string":"# to Strength"}]}"##,
        "\n",
        r##"{"ref":"# to Strength","id":"strength","better":1,"matchers":[{"string":"# to Strength of the other"}]}"##,
    ));
    let french = Stats::read(
        r##"{"ref":"# to Strength","id":"strength","better":1,"matchers":[{"string":"# à la Force"}]}"##,
    );

    let (stat, index) = french.find("# à la Force").next().unwrap();

    assert!(english.twin(stat, index).is_none());
}

/// `# to all Attributes` as the generator merges it: local on a weapon, global elsewhere.
const ATTRIBUTES: &str = r##"{"ref":"# to all Attributes","id":"base_all_attributes","merged_game_ids":["additional_all_attributes"],"better":1,"matchers":[{"string":"# to all Attributes"}],"ids":{"explicit":["explicit.stat_2897413282","explicit.stat_1379411836"]}}"##;

#[test]
fn a_merged_stat_may_be_each_of_its_game_stats() {
    let stats = Stats::read(&[
        ATTRIBUTES,
        r##"{"ref":"# to Strength","id":"additional_strength","better":1,"matchers":[{"string":"# to Strength"}]}"##,
        r##"{"ref":"# total Strength","better":1,"matchers":[{"string":"# total Strength"}]}"##,
    ].join("\n"));
    let game_ids = |string| -> Vec<&str> {
        let (stat, _) = stats.find(string).next().unwrap();
        stat.game_ids().collect()
    };
    let found_by = |id| stats.by_id(id).map(|stat| stat.reference.as_str());

    assert_eq!(
        game_ids("# to all Attributes"),
        ["base_all_attributes", "additional_all_attributes"]
    );
    assert_eq!(game_ids("# to Strength"), ["additional_strength"]);
    assert_eq!(game_ids("# total Strength"), [""; 0]);
    assert_eq!(found_by("base_all_attributes"), Some("# to all Attributes"));
    assert_eq!(
        found_by("additional_all_attributes"),
        Some("# to all Attributes")
    );
    assert_eq!(found_by("additional_strength"), Some("# to Strength"));
    assert_eq!(found_by("additional_dexterity"), None);
}

#[test]
fn the_twin_of_a_merged_stat_is_merged_from_the_same_stats() {
    let english = Stats::read(ATTRIBUTES);
    let french = |id: &str, merged: &str| {
        Stats::read(&format!(
            r##"{{"ref":"# to all Attributes","id":"{id}","merged_game_ids":[{merged}],"better":1,"matchers":[{{"string":"# à tous les Attributs"}}]}}"##
        ))
    };
    let twin = |french: &Stats| {
        let (stat, index) = french.find("# à tous les Attributs").next().unwrap();
        english
            .twin(stat, index)
            .map(|matcher| matcher.string.as_str())
    };

    assert_eq!(
        twin(&french(
            "base_all_attributes",
            r#""additional_all_attributes""#
        )),
        Some("# to all Attributes")
    );
    // One of its stats alone, as a language that writes them with two texts has it; other
    // stats; the same stats, the other one first: their strings may not line up.
    assert_eq!(twin(&french("base_all_attributes", "")), None);
    assert_eq!(
        twin(&french("base_all_attributes", r#""local_all_attributes""#)),
        None
    );
    assert_eq!(
        twin(&french(
            "additional_all_attributes",
            r#""base_all_attributes""#
        )),
        None
    );
}

#[test]
fn a_stat_has_the_template_of_the_english_stat_that_may_be_one_of_its_game_stats() {
    // In English, the rarity of the items is one stat with that of a tablet; two stats written
    // apart follow it. None has an explicit id: the game ids alone link them.
    let english = Stats::read(&[
        r##"{"ref":"#% increased Rarity of Items found in Map","id":"map_item_drop_rarity_+%","merged_game_ids":["base_item_found_rarity_+%"],"better":1,"matchers":[{"string":"#% increased Rarity of Items found"}]}"##,
        r##"{"ref":"# to Strength","id":"additional_strength","better":1,"matchers":[{"string":"# to Strength"}]}"##,
        r##"{"ref":"# to Dexterity","id":"additional_dexterity","better":1,"matchers":[{"string":"# to Dexterity"}]}"##,
    ].join("\n"));
    let references = |french: &str| -> Vec<String> {
        let french = Stats::read(french);
        let stat = french.all().next().unwrap();
        english
            .references_of(stat)
            .into_iter()
            .map(str::to_owned)
            .collect()
    };

    // A stat French writes apart, the second of the English one.
    assert_eq!(
        references(
            r##"{"ref":"#% increased Rarity of Items found","id":"base_item_found_rarity_+%","better":1,"matchers":[{"string":"#% d'Augmentation de la Rareté des Objets cédés"}]}"##
        ),
        ["#% increased Rarity of Items found in Map"]
    );
    // Two English stats French writes as one, under the template of the second: its own.
    assert_eq!(
        references(
            r##"{"ref":"# to Dexterity","id":"additional_strength","merged_game_ids":["additional_dexterity"],"better":1,"matchers":[{"string":"# à la Force"}]}"##
        ),
        ["# to Dexterity"]
    );
    // The same under a template of its own: that of the first English stat it may be.
    assert_eq!(
        references(
            r##"{"ref":"# to Might","id":"might","merged_game_ids":["additional_dexterity","additional_strength"],"better":1,"matchers":[{"string":"# à la Force"}]}"##
        ),
        ["# to Strength"]
    );
    // No English stat may be it: its own template.
    assert_eq!(
        references(
            r##"{"ref":"# to Might","id":"might","better":1,"matchers":[{"string":"# à la Force"}]}"##
        ),
        ["# to Might"]
    );
}

#[test]
fn the_no_break_spaces_and_the_spaces_around_the_lines_are_normalized() {
    assert_eq!(
        normalize("#\u{a0}à tous les Attributs "),
        "# à tous les Attributs"
    );
    assert_eq!(
        normalize("#\u{202f}% d'Augmentation de l'Armure"),
        "# % d'Augmentation de l'Armure"
    );
    assert_eq!(
        normalize("Increases and Reductions to\n Fire Damage"),
        "Increases and Reductions to\nFire Damage"
    );
}
