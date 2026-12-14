//! The properties of an offered item as `/fetch` gives them: its quality, the level of a gem,
//! the properties of a waystone and the requirements. Tested through the answers of `/fetch`,
//! in `fetch/tests.rs`.

use serde::Deserialize;
use serde_json::Value;

use super::OfferQuality;
use super::markup::plain_text;
use crate::item::{
    Requirements, WaystonePropertyError, WaystoneValue, read_gem_level, read_quality,
    waystone_property,
};
use crate::language::Language;

/// The type of the quality among the properties of `/fetch`, whatever its kind or its language
/// (seen on 2026-10-31, as in the API of Path of Exile 1).
const QUALITY_PROPERTY: u64 = 6;
/// The type of the level of a gem among the properties of `/fetch`, `Level` (French `Niveau`),
/// seen on 2026-11-01.
const GEM_LEVEL_PROPERTY: u64 = 5;
/// The type of the level of the monsters among the properties of a waystone of `/fetch`,
/// `Monster Level` on the English and on the French trade site, first seen on 2026-12-14 (Path
/// of Exile 2 1.0; 65 for a tier 1).
const MONSTER_LEVEL_PROPERTY: u64 = 30;
// The types of the requirements of `/fetch`, the same in English and in French.
/// The required level, seen on 2026-11-01.
const REQUIRED_LEVEL: u64 = 62;
/// The required strength, first seen on 2026-12-14 (no offer read before then required any),
/// also told by its name (`[Strength|Str]`, French `[Strength|For]`).
const REQUIRED_STRENGTH: u64 = 63;
/// The required dexterity, seen on 2026-11-01.
const REQUIRED_DEXTERITY: u64 = 64;
/// The required intelligence, seen on 2026-11-01.
const REQUIRED_INTELLIGENCE: u64 = 65;

/// A property as `/fetch` gives it: its values are pairs of a text and a display mode, only
/// the text is read.
#[derive(Debug, Deserialize)]
pub(super) struct ApiProperty {
    #[serde(default)]
    name: String,
    #[serde(default)]
    values: Vec<Value>,
    /// 6 for the quality, 5 for the level of a gem, 30 for the level of the monsters of a
    /// waystone, 62 to 65 for the requirements; the others carry one the application doesn't
    /// read (16 for the armour, 98 for the revives of a waystone) or none (the keywords of a
    /// gem). Read loosely: a type of another form mustn't fail the whole answer.
    #[serde(rename = "type", default)]
    property_type: Value,
}

impl ApiProperty {
    /// The property of a waystone, named as the game writes it in `language`:
    /// `[ItemRarity|Item Rarity]`, `+11%`; what can't be read of another one.
    fn waystone(&self, language: Language) -> Result<WaystoneValue, UnreadProperty> {
        let name = plain_text(&self.name);
        waystone_property(language, &name, self.first_value()).map_err(|error| match error {
            WaystonePropertyError::UnknownName => UnreadProperty::Name(name),
            WaystonePropertyError::InvalidValue => UnreadProperty::Value(self.line()),
        })
    }

    /// Its name without the markup of the trade site and its first value: `Item Rarity: +11%`.
    fn line(&self) -> String {
        format!("{}: {}", plain_text(&self.name), self.first_value())
    }

    /// The text of its first value: `+11%`; empty without value.
    fn first_value(&self) -> &str {
        self.values
            .first()
            .and_then(|value| value.get(0))
            .and_then(Value::as_str)
            .unwrap_or_default()
    }

    /// The quality, read as the game writes it in `language`: `Quality (Attack Modifiers):
    /// +20%`; the line of a quality that can't be read, its value or its name, as an error;
    /// `None` for another property.
    fn quality(&self, language: Language) -> Option<Result<OfferQuality, String>> {
        let line = self.line();
        match read_quality(&line, language) {
            Some((kind, Some(value))) => Some(Ok(OfferQuality { value, kind })),
            Some((_, None)) => Some(Err(line)),
            None => self.is_quality().then_some(Err(line)),
        }
    }

    /// Whether its type is that of the quality, `6` or `"6"`.
    fn is_quality(&self) -> bool {
        self.property_type() == Some(QUALITY_PROPERTY)
    }

    /// Whether it is the level of the monsters of a waystone, by its type.
    fn is_monster_level(&self) -> bool {
        self.property_type() == Some(MONSTER_LEVEL_PROPERTY)
    }

    /// Its type, a number or a text: `6`, `"6"`.
    fn property_type(&self) -> Option<u64> {
        self.property_type
            .as_u64()
            .or_else(|| self.property_type.as_str()?.parse().ok())
    }

    /// The level of a gem: `Level`, `21`; `None` for another property.
    pub(super) fn gem_level(&self) -> Option<u32> {
        (self.property_type() == Some(GEM_LEVEL_PROPERTY))
            .then(|| read_gem_level(self.first_value()))
            .flatten()
    }

    /// Its first value as a whole number: `90`.
    fn number(&self) -> Option<u32> {
        self.first_value().trim().parse().ok()
    }
}

/// The quality among the `properties` of an item, read as the game writes it in `language`,
/// and the line of a quality that can't be read, its value or its name, to log; at most one
/// of the two.
pub(super) fn quality(
    properties: &[ApiProperty],
    language: Language,
) -> (Option<OfferQuality>, Option<String>) {
    match properties
        .iter()
        .find_map(|property| property.quality(language))
    {
        Some(Ok(quality)) => (Some(quality), None),
        Some(Err(line)) => (None, Some(line)),
        None => (None, None),
    }
}

/// The properties of a waystone among its `properties`, named as the game writes them in
/// `language`, and those that can't be read, to log. The level of its monsters is neither: it
/// follows the tier, as far as measured (65 for a tier 1, the only tier seen;
/// `docs/game-data.md`, Checks on the copied items).
pub(super) fn waystone_properties(
    properties: &[ApiProperty],
    language: Language,
) -> (Vec<WaystoneValue>, Vec<UnreadProperty>) {
    let mut read = Vec::new();
    let mut unread = Vec::new();
    for property in properties
        .iter()
        .filter(|property| !property.is_monster_level())
    {
        match property.waystone(language) {
            Ok(value) => read.push(value),
            Err(error) => unread.push(error),
        }
    }
    (read, unread)
}

/// The level and the attributes of the `requirements` of `/fetch`, by their types, or by the
/// name of the attribute in their markup, the same in every language (`[Dexterity|Dex]`).
pub(super) fn requirements(requirements: &[ApiProperty]) -> Requirements {
    let mut read = Requirements::default();
    for requirement in requirements {
        let key = requirement
            .name
            .strip_prefix('[')
            .and_then(|name| name.split(['|', ']']).next());
        let slot = match (requirement.property_type(), key) {
            (Some(REQUIRED_LEVEL), _) => &mut read.level,
            (Some(REQUIRED_STRENGTH), _) | (_, Some("Strength")) => &mut read.strength,
            (Some(REQUIRED_DEXTERITY), _) | (_, Some("Dexterity")) => &mut read.dexterity,
            (Some(REQUIRED_INTELLIGENCE), _) | (_, Some("Intelligence")) => &mut read.intelligence,
            _ => continue,
        };
        *slot = requirement.number();
    }
    read
}

/// A property of an offer of waystone that can't be read.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum UnreadProperty {
    /// A name the application doesn't know: `Monster Quantity`.
    Name(String),
    /// A value that can't be read, with its name: `Item Rarity: +1.5%`.
    Value(String),
}
