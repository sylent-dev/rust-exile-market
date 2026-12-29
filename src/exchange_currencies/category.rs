//! The categories of the currency exchange of the game, which the Market tab lists.
//!
//! The trade site sorts its items in groups of its own: a category is read from them, but for
//! the items the game puts elsewhere, listed by hand ([`moved`]).

use serde::Deserialize;

/// A group of the static data of the trade site, by its id in `currencies.ndjson`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub(super) enum Group {
    Currency,
    Fragments,
    /// The materials of the Conquerors.
    Forgemarks,
    Verisium,
    Runes,
    Expedition,
    Vaal,
    Delirium,
    Breach,
    Ritual,
    Abyss,
    Essences,
    UncutGems,
    LineageSupportGems,
    Waystones,
}

/// A category of the currency exchange of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Currency,
    Abyss,
    AtzirisTemple,
    Breach,
    Conquerors,
    Delirium,
    Essences,
    Expedition,
    Fragments,
    Idols,
    LineageGems,
    Ritual,
    Runes,
    SoulCores,
    UncutGems,
}

impl Category {
    /// The categories, in the order of their declaration.
    pub const ALL: [Self; 15] = [
        Self::Currency,
        Self::Abyss,
        Self::AtzirisTemple,
        Self::Breach,
        Self::Conquerors,
        Self::Delirium,
        Self::Essences,
        Self::Expedition,
        Self::Fragments,
        Self::Idols,
        Self::LineageGems,
        Self::Ritual,
        Self::Runes,
        Self::SoulCores,
        Self::UncutGems,
    ];

    /// The category of the item `id` of `group`, named `english`; none for a waystone, which the
    /// game doesn't exchange.
    pub(super) fn of(id: &str, group: Group, english: &str) -> Option<Self> {
        moved(id).or_else(|| Self::of_group(group, english))
    }

    /// The category that holds most items of `group`, or those named like `english` in it.
    pub(super) fn of_group(group: Group, english: &str) -> Option<Self> {
        Some(match group {
            Group::Currency => Self::Currency,
            Group::Fragments => Self::Fragments,
            Group::Forgemarks => Self::Conquerors,
            Group::Verisium | Group::Expedition => Self::Expedition,
            Group::Runes => Self::Runes,
            Group::Vaal if english.contains("Soul Core") => Self::SoulCores,
            Group::Vaal => Self::AtzirisTemple,
            Group::Delirium => Self::Delirium,
            Group::Breach => Self::Breach,
            Group::Ritual if english.contains("Idol") => Self::Idols,
            Group::Ritual => Self::Ritual,
            Group::Abyss => Self::Abyss,
            Group::Essences => Self::Essences,
            Group::UncutGems => Self::UncutGems,
            Group::LineageSupportGems => Self::LineageGems,
            Group::Waystones => return None,
        })
    }
}

/// The category of the items the game puts elsewhere than their group on the trade site: 27 of
/// the 730 listed by both, compared one by one on 2026-12-29 with the page of the currency
/// exchange of poe2db (`https://poe2db.tw/us/Currency_Exchange`).
pub(super) fn moved(id: &str) -> Option<Category> {
    Some(match id {
        "kulemaks-invitation"
        | "omen-of-abyssal-echoes"
        | "omen-of-dextral-necromancy"
        | "omen-of-light"
        | "omen-of-putrefaction"
        | "omen-of-sinistral-necromancy"
        | "omen-of-the-blackblooded"
        | "omen-of-the-liege"
        | "omen-of-the-sovereign" => Category::Abyss,
        "breachlord-sac" => Category::Breach,
        "mark-of-silas"
        | "seviras-first-signet"
        | "seviras-second-signet"
        | "seviras-third-signet" => Category::Conquerors,
        "raven-touched-shard" | "ravens-reflection" => Category::Delirium,
        "shattered-triskelion" | "the-triskelion-reforged" => Category::Expedition,
        "call-of-the-shadows" => Category::Fragments,
        "carved-cunning" | "carved-majesty" | "carved-mischief" | "carved-tenacity" => {
            Category::Idols
        }
        "emergent-instinct"
        | "emergent-possibility"
        | "emergent-protection"
        | "emergent-vigour" => Category::Runes,
        _ => return None,
    })
}
