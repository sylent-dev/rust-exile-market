//! Real answers of `/fetch` in the league of Path of Exile 2 1.0 (2026-12-14, step 1.0c1),
//! shortened, without the accounts of their sellers: what the application reads of them, and
//! what the trade site writes that it doesn't read.

use super::*;

/// Offers of `/fetch` on 2026-12-14, in the league of Path of Exile 2 1.0, shortened: three
/// corrupted body armours with an enchantment and a rune socketed. The trade site writes among
/// the lines of a rune those it grants once bonded (`[ShamanOnlyMods|Bonded]:`), tells each
/// modifier with its domain and its tiers (`domain`, `mods`, which the application doesn't
/// read), keeps a fractured line among the explicit ones, with its flags and the hash of its own
/// group, and gives the required strength its type, 63.
pub const RUNES_AND_ENCHANTMENTS: &str = r#"{"result": [
    {"id": "e1", "listing": {"account": {}}, "item": {
        "sockets": [{"group": 0, "type": "rune"}, {"group": 1, "type": "rune"}],
        "name": "Hypnotic Shroud", "typeLine": "Full Plate", "baseType": "Full Plate", "rarity": "Rare", "ilvl": 35,
        "corrupted": true, "frameType": 2,
        "properties": [
            {"name": "Body Armour", "values": [], "displayMode": 0, "type": 109},
            {"name": "[Armour]", "values": [["420", 1]], "displayMode": 0, "type": 16}
        ],
        "requirements": [
            {"name": "Level", "values": [["33", 0]], "displayMode": 0, "type": 62},
            {"name": "[Strength|Str]", "values": [["54", 0]], "displayMode": 1, "type": 63}
        ],
        "enchantMods": [
            {"description": "12% of Damage taken [Recoup|Recouped] as Mana", "domain": "enchant",
             "hash": "stat.enchant.stat_472520716", "mods": [{"magnitudes": [{"min": "10", "max": "20"}]}]}
        ],
        "runeMods": [
            {"description": "+36% to [Resistances|Lightning Resistance]", "domain": "rune", "hash": "stat.rune.stat_1671376347"},
            {"description": "[ShamanOnlyMods|Bonded]: +40 to maximum Life", "domain": "rune", "hash": "stat.rune.stat_2280525771"},
            {"description": "[ShamanOnlyMods|Bonded]: +40 to maximum Mana", "domain": "rune", "hash": "stat.rune.stat_2926029365"}
        ],
        "explicitMods": [
            {"description": "+92 to [Armour|Armour]", "domain": "explicit", "hash": "stat.explicit.stat_3484657501",
             "mods": [{"name": "Fortified", "tier": "P8", "level": 25, "magnitudes": [{"min": "78", "max": "98"}]}]}
        ]
    }},
    {"id": "e2", "listing": {"account": {}}, "item": {
        "fractured": true, "forgemarked": true, "sockets": [{"group": 0, "type": "rune"}, {"group": 1, "type": "rune"}],
        "name": "Plague Suit", "typeLine": "Full Plate", "baseType": "Full Plate", "rarity": "Rare", "ilvl": 35,
        "corrupted": true, "frameType": 2,
        "requirements": [
            {"name": "Level", "values": [["33", 0]], "displayMode": 0, "type": 62},
            {"name": "[Strength|Str]", "values": [["45", 1]], "displayMode": 1, "type": 63}
        ],
        "enchantMods": [
            {"description": "+1% to all [MaximumResistances|Maximum Elemental Resistances]", "domain": "enchant",
             "hash": "stat.enchant.stat_1978899297", "mods": [{"magnitudes": [{"min": "1", "max": "1"}]}]}
        ],
        "runeMods": [
            {"description": "+6 to [Intelligence|Intelligence]", "domain": "rune", "hash": "stat.rune.stat_328541901"},
            {"description": "[ShamanOnlyMods|Bonded]: +20 to maximum Life", "domain": "rune", "hash": "stat.rune.stat_2280525771"},
            {"description": "[ShamanOnlyMods|Bonded]: +20 to maximum Mana", "domain": "rune", "hash": "stat.rune.stat_2926029365"}
        ],
        "explicitMods": [
            {"description": "+37 to [Spirit|Spirit]", "flags": {"fractured": true, "forgemarked": true}, "domain": "fractured",
             "hash": "stat.fractured.stat_3981240776",
             "mods": [{"name": "Baronness'", "tier": "P7", "level": 25, "magnitudes": [{"min": "34", "max": "37"}]}]},
            {"description": "+36 to [Armour|Armour]", "domain": "explicit", "hash": "stat.explicit.stat_3484657501",
             "mods": [{"name": "Tortoise's", "tier": "P4", "level": 33, "magnitudes": [{"min": "30", "max": "41"}]}]},
            {"description": "15% reduced [Attributes|Attribute] Requirements", "domain": "explicit",
             "hash": "stat.explicit.stat_3639275092",
             "mods": [{"name": "of the Worthy", "tier": "S5", "level": 24, "magnitudes": [{"min": "-15", "max": "-15"}]}]}
        ]
    }},
    {"id": "e3", "listing": {"account": {}}, "item": {
        "sockets": [{"group": 0, "type": "rune"}, {"group": 1, "type": "rune"}],
        "name": "", "typeLine": "Superior Colosseum Plate", "baseType": "Colosseum Plate", "rarity": "Normal", "ilvl": 56,
        "corrupted": true, "frameType": 0,
        "properties": [
            {"name": "Body Armour", "values": [], "displayMode": 0, "type": 109},
            {"name": "[Quality]", "values": [["+10%", 1]], "displayMode": 0, "type": 6},
            {"name": "[Armour]", "values": [["460", 1]], "displayMode": 0, "type": 16}
        ],
        "requirements": [
            {"name": "Level", "values": [["54", 0]], "displayMode": 0, "type": 62},
            {"name": "[Strength|Str]", "values": [["86", 0]], "displayMode": 1, "type": 63}
        ],
        "enchantMods": [
            {"description": "49% increased [Thorns|Thorns] damage", "domain": "enchant",
             "hash": "stat.enchant.stat_1315743832", "mods": [{"magnitudes": [{"min": "40", "max": "50"}]}]}
        ],
        "runeMods": [
            {"description": "+28% to [Resistances|Fire Resistance]", "domain": "rune", "hash": "stat.rune.stat_3372524247"},
            {"description": "[ShamanOnlyMods|Bonded]: +40 to maximum Life", "domain": "rune", "hash": "stat.rune.stat_2280525771"},
            {"description": "[ShamanOnlyMods|Bonded]: +40 to maximum Mana", "domain": "rune", "hash": "stat.rune.stat_2926029365"}
        ],
        "implicitMods": [
            {"description": "Cannot be [LightStun|Light Stunned]", "domain": "implicit", "hash": "stat.implicit.stat_1000739259",
             "mods": [{"magnitudes": [{"min": "1", "max": "1"}]}]}
        ]
    }}
]}"#;

#[test]
fn the_lines_of_an_enchantment_and_of_runes_are_read_with_their_kinds() {
    use ModifierKind::{Enchant, Explicit, Implicit, Rune};

    let offers = serde_json::from_str::<ApiFetch>(RUNES_AND_ENCHANTMENTS)
        .expect("read")
        .offers(Language::English);
    let lines = |offer: &ItemOffer| {
        offer
            .item
            .modifiers
            .iter()
            .map(|line| (line.kind, line.text.clone(), line.stat.clone()))
            .collect::<Vec<_>>()
    };
    let line = |kind, text: &str, stat: &str| (kind, text.to_owned(), Some(stat.to_owned()));

    assert_eq!(
        lines(&offers[0]),
        [
            line(
                Enchant,
                "12% of Damage taken Recouped as Mana",
                "enchant.stat_472520716"
            ),
            line(Rune, "+36% to Lightning Resistance", "rune.stat_1671376347"),
            line(Rune, "Bonded: +40 to maximum Life", "rune.stat_2280525771"),
            line(Rune, "Bonded: +40 to maximum Mana", "rune.stat_2926029365"),
            line(Explicit, "+92 to Armour", "explicit.stat_3484657501"),
        ]
    );
    // A fractured line, among the explicit ones, keeps the id of its own group.
    assert_eq!(
        lines(&offers[1])[4..],
        [
            line(Explicit, "+37 to Spirit", "fractured.stat_3981240776"),
            line(Explicit, "+36 to Armour", "explicit.stat_3484657501"),
            line(
                Explicit,
                "15% reduced Attribute Requirements",
                "explicit.stat_3639275092"
            ),
        ]
    );
    // The implicit line comes after the enchantment and the runes, as in the game.
    assert_eq!(
        lines(&offers[2])
            .iter()
            .map(|(kind, ..)| *kind)
            .collect::<Vec<_>>(),
        [Enchant, Rune, Rune, Rune, Implicit]
    );
}

#[test]
fn a_superior_base_is_read_by_its_base_type_with_its_quality() {
    let offers = serde_json::from_str::<ApiFetch>(RUNES_AND_ENCHANTMENTS)
        .expect("read")
        .offers(Language::English);
    let item = &offers[2].item;

    // Its `typeLine` is "Superior Colosseum Plate".
    assert_eq!(item.base_type, "Colosseum Plate");
    assert_eq!(item.quality.as_ref().map(|quality| quality.value), Some(10));
}

#[test]
fn the_strength_an_offer_requires_is_read_as_the_trade_site_gives_it() {
    let offers = serde_json::from_str::<ApiFetch>(RUNES_AND_ENCHANTMENTS)
        .expect("read")
        .offers(Language::English);
    let strength = |offer: &ItemOffer| {
        (
            offer.item.requirements.level,
            offer.item.requirements.strength,
        )
    };

    assert_eq!(strength(&offers[0]), (Some(33), Some(54)));
    // Lowered by a modifier of the item ("15% reduced Attribute Requirements"), its value written
    // in another color.
    assert_eq!(strength(&offers[1]), (Some(33), Some(45)));
    assert_eq!(strength(&offers[2]), (Some(54), Some(86)));
}

#[test]
fn the_strength_an_offer_requires_is_told_by_its_type_alone() {
    // The same answer, the name of the strength without the markup that tells it too.
    let unnamed = RUNES_AND_ENCHANTMENTS.replace("[Strength|Str]", "Str");
    assert_ne!(unnamed, RUNES_AND_ENCHANTMENTS);
    let offers = serde_json::from_str::<ApiFetch>(&unnamed)
        .expect("read")
        .offers(Language::English);

    assert_eq!(offers[0].item.requirements.strength, Some(54));
}

/// Offers of `/fetch` on 2026-12-14, in the league of Path of Exile 2 1.0, shortened: a Sunder
/// of level 18 corrupted, as the English and the French trade sites give it, and a Bloodied Blade
/// without quality. A gem requires its strength with the type 63, and names the weapons of its
/// skill apart (`weaponRequirements`, which the application doesn't read).
pub const GEMS_OF_STRENGTH: &str = r#"{"result": [
    {"id": "s1", "listing": {"account": {}}, "item": {
        "support": false, "gemSockets": ["W", "W", "W", "W"], "name": "", "typeLine": "Sunder", "baseType": "Sunder",
        "ilvl": 0, "corrupted": true, "frameType": 4,
        "properties": [
            {"name": "[Attack], [Melee], [Slam], [AoESkill|AoE], [DurationSkill|Duration], [Payoff]", "values": [], "displayMode": 0},
            {"name": "Level", "values": [["18", 0]], "displayMode": 0, "type": 5},
            {"name": "[Quality]", "values": [["+23%", 1]], "displayMode": 0, "type": 6},
            {"name": "Cost", "values": [["90 Mana", 0]], "displayMode": 0}
        ],
        "requirements": [
            {"name": "Level", "values": [["78", 0]], "displayMode": 0, "type": 62},
            {"name": "[Strength|Str]", "values": [["137", 0]], "displayMode": 1, "type": 63}
        ],
        "weaponRequirements": [{"name": "", "values": [["[Mace|One Hand Mace]", 0]], "displayMode": 0, "type": 96}]
    }},
    {"id": "s2", "listing": {"account": {}}, "item": {
        "support": false, "gemSockets": ["W", "W", "W", "W"], "name": "", "typeLine": "Déferlement tellurique",
        "baseType": "Déferlement tellurique", "ilvl": 0, "corrupted": true, "frameType": 4,
        "properties": [
            {"name": "[Attack|Attaque], [Melee|Mêlée], [Slam|Fracas], [AoESkill|Zone d'effet], [DurationSkill|Durée], [Payoff|Apothéose]",
             "values": [], "displayMode": 0},
            {"name": "Niveau", "values": [["18", 0]], "displayMode": 0, "type": 5},
            {"name": "[Quality|Qualité]", "values": [["+23%", 1]], "displayMode": 0, "type": 6},
            {"name": "Coût", "values": [["90 de Mana", 0]], "displayMode": 0}
        ],
        "requirements": [
            {"name": "Niveau", "values": [["78", 0]], "displayMode": 0, "type": 62},
            {"name": "[Strength|For]", "values": [["137", 0]], "displayMode": 1, "type": 63}
        ],
        "weaponRequirements": [{"name": "", "values": [["[Mace|Masse à une main]", 0]], "displayMode": 0, "type": 96}]
    }},
    {"id": "s3", "listing": {"account": {}}, "item": {
        "support": false, "gemSockets": ["W", "W", "W"], "name": "", "typeLine": "Bloodied Blade", "baseType": "Bloodied Blade",
        "ilvl": 0, "frameType": 4,
        "properties": [
            {"name": "Level", "values": [["17", 0]], "displayMode": 0, "type": 5},
            {"name": "Cost", "values": [["49 Mana", 0]], "displayMode": 0}
        ],
        "requirements": [
            {"name": "Level", "values": [["72", 0]], "displayMode": 0, "type": 62},
            {"name": "[Strength|Str]", "values": [["70", 0]], "displayMode": 1, "type": 63},
            {"name": "[Dexterity|Dex]", "values": [["70", 0]], "displayMode": 1, "type": 64}
        ]
    }}
]}"#;

#[test]
fn a_gem_of_strength_is_read_with_its_requirements_in_both_languages() {
    let fetch = || serde_json::from_str::<ApiFetch>(GEMS_OF_STRENGTH).expect("read");
    let gem = |offer: &ItemOffer| {
        let item = &offer.item;
        (
            item.gem_level,
            item.quality.as_ref().map(|quality| quality.value),
            item.gem_sockets,
            item.corrupted,
        )
    };
    let sunder = Requirements {
        level: Some(78),
        strength: Some(137),
        ..Requirements::default()
    };

    let english = fetch().offers(Language::English);
    assert_eq!(gem(&english[0]), (Some(18), Some(23), Some(4), true));
    assert_eq!(english[0].item.requirements, sunder);
    assert_eq!(gem(&english[2]), (Some(17), None, Some(3), false));
    assert_eq!(
        english[2].item.requirements,
        Requirements {
            level: Some(72),
            strength: Some(70),
            dexterity: Some(70),
            intelligence: None,
        }
    );
    let french = fetch().offers(Language::French);
    assert_eq!(gem(&french[1]), (Some(18), Some(23), Some(4), true));
    assert_eq!(french[1].item.requirements, sunder);
}

/// An offer of `/fetch` on 2026-12-14, in the league of Path of Exile 2 1.0, shortened, as the
/// English and the French trade sites give it: a waystone lists the level of its monsters first,
/// a property that the answers of 2026-10-31 didn't have and that both trade sites name in
/// English.
pub const WAYSTONES_OF_1_0: &str = r#"{"result": [
    {"id": "m1", "listing": {"account": {}}, "item": {
        "name": "Rugged Compass", "typeLine": "Waystone (Tier 1)", "baseType": "Waystone (Tier 1)", "rarity": "Rare",
        "ilvl": 67, "frameType": 2,
        "properties": [
            {"name": "Monster Level", "values": [["65", 0]], "displayMode": 0, "type": 30},
            {"name": "[LimitedRespawn|Revives Available]", "values": [["1", 1]], "displayMode": 0, "type": 98},
            {"name": "[ItemRarity|Item Rarity]", "values": [["+12%", 1]], "displayMode": 0, "type": 3},
            {"name": "[Pack|Pack Size]", "values": [["+7%", 1]], "displayMode": 0, "type": 4},
            {"name": "[MonsterRarity|Monster Rarity]", "values": [["+48%", 1]], "displayMode": 0, "type": 103},
            {"name": "[MonsterEffectiveness|Monster Effectiveness]", "values": [["+13%", 1]], "displayMode": 0, "type": 102},
            {"name": "Waystone Drop Chance", "values": [["+75%", 1]], "displayMode": 0, "type": 66}
        ],
        "explicitMods": [
            {"description": "Area has patches of [ChilledGround|Chilled Ground]", "domain": "explicit",
             "hash": "stat.explicit.stat_349586058",
             "mods": [{"name": "of Sleet", "tier": "S1", "magnitudes": [{"min": "30", "max": "30"}]}]}
        ]
    }},
    {"id": "m2", "listing": {"account": {}}, "item": {
        "name": " Boussole accidentée", "typeLine": "Pierre de téléportation (Palier 1)",
        "baseType": "Pierre de téléportation (Palier 1)", "rarity": "Rare", "ilvl": 67, "frameType": 2,
        "properties": [
            {"name": "Monster Level", "values": [["65", 0]], "displayMode": 0, "type": 30},
            {"name": "[LimitedRespawn|Résurrections disponibles]", "values": [["1", 1]], "displayMode": 0, "type": 98},
            {"name": "[ItemRarity|Rareté des objets]", "values": [["+12%", 1]], "displayMode": 0, "type": 3},
            {"name": "[Pack|Taille des Groupes]", "values": [["+7%", 1]], "displayMode": 0, "type": 4},
            {"name": "[MonsterRarity|Rareté des Monstres]", "values": [["+48%", 1]], "displayMode": 0, "type": 103},
            {"name": "[MonsterEffectiveness|Efficacité des Monstres]", "values": [["+13%", 1]], "displayMode": 0, "type": 102},
            {"name": "Chances de trouver des Pierres de téléportation", "values": [["+75%", 1]], "displayMode": 0, "type": 66}
        ],
        "explicitMods": [
            {"description": "La Zone contient des surfaces de [ChilledGround|Sol frigorifiant]", "domain": "explicit",
             "hash": "stat.explicit.stat_349586058",
             "mods": [{"name": "du Grésil", "tier": "S1", "magnitudes": [{"min": "30", "max": "30"}]}]}
        ]
    }}
]}"#;

#[test]
fn a_waystone_of_1_0_is_read_in_both_languages_without_the_level_of_its_monsters() {
    use crate::item::WaystoneProperty::{
        DropChance, ItemRarity, MonsterEffectiveness, MonsterRarity, PackSize, Revives,
    };
    let read = |language, index: usize| {
        let fetch: ApiFetch = serde_json::from_str(WAYSTONES_OF_1_0).expect("read");
        let (offer, unreadable) = fetch
            .result
            .into_iter()
            .nth(index)
            .expect("an offer")
            .offer(language);
        let properties: Vec<_> = offer
            .item
            .waystone_properties
            .iter()
            .map(|found| (found.property, found.value))
            .collect();
        (
            properties,
            offer.item.waystone_unread,
            unreadable.waystone_properties,
        )
    };
    let known = vec![
        (Revives, 1),
        (ItemRarity, 12),
        (PackSize, 7),
        (MonsterRarity, 48),
        (MonsterEffectiveness, 13),
        (DropChance, 75),
    ];
    // The level of the monsters is left out, not told as a property that couldn't be read.
    assert_eq!(read(Language::English, 0), (known.clone(), false, vec![]));
    assert_eq!(read(Language::French, 1), (known, false, vec![]));
}

#[test]
fn the_level_of_the_monsters_of_a_waystone_is_told_by_its_type_alone() {
    let unread = |answer: &str| {
        let fetch: ApiFetch = serde_json::from_str(answer).expect("read");
        let listed = fetch.result.into_iter().next().expect("an offer");
        listed.offer(Language::English).1.waystone_properties
    };

    // The same answer, the level of the monsters under another name: left out all the same.
    let renamed = WAYSTONES_OF_1_0.replace("Monster Level", "Area Level");
    assert_ne!(renamed, WAYSTONES_OF_1_0);
    assert_eq!(unread(&renamed), vec![]);

    // The same answer, its type changed: a property the application doesn't know, to log.
    let retyped = WAYSTONES_OF_1_0.replace(r#""type": 30"#, r#""type": 31"#);
    assert_ne!(retyped, WAYSTONES_OF_1_0);
    assert_eq!(
        unread(&retyped),
        vec![UnreadProperty::Name("Monster Level".to_owned())]
    );
}
