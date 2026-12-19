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

#[test]
fn the_no_break_spaces_and_the_spaces_around_the_lines_are_normalized() {
    assert_eq!(
        normalize("#\u{a0}à tous les Attributs "),
        "# à tous les Attributs"
    );
    assert_eq!(
        normalize("Increases and Reductions to\n Fire Damage"),
        "Increases and Reductions to\nFire Damage"
    );
}
