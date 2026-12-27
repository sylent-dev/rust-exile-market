//! The texts of the item block: its tags and its requirements.

use fluent_bundle::FluentArgs;

use super::ids::{
    GEM_LEVEL, GRANTED_SKILL, REQUIREMENT_DEXTERITY, REQUIREMENT_INTELLIGENCE, REQUIREMENT_LEVEL,
    REQUIREMENT_STRENGTH, REQUIRES, TAG_ITEM_LEVEL, TAG_QUALITY, TAG_SOCKETS, TAG_STACK,
};
use super::{CutSentence, Translator};

/// The tags of the item block with a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberTag {
    Quality,
    Sockets,
    ItemLevel,
}

/// The parts of the requirements line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Requirement {
    Level,
    Strength,
    Dexterity,
    Intelligence,
}

impl Translator {
    /// A tag of the item block with a number: the quality (`Q 20%`), the sockets, the item
    /// level.
    #[must_use]
    pub fn tag(&self, tag: NumberTag, value: u32) -> String {
        let id = match tag {
            NumberTag::Quality => TAG_QUALITY,
            NumberTag::Sockets => TAG_SOCKETS,
            NumberTag::ItemLevel => TAG_ITEM_LEVEL,
        };
        self.format_with(id, "value", value)
    }

    /// The level of a gem, after its item class under its name: "Level 2".
    #[must_use]
    pub fn gem_level(&self, level: u32) -> String {
        self.format_with(GEM_LEVEL, "value", level)
    }

    /// The stack tag of the item block: its size and its largest size.
    #[must_use]
    pub fn stack_tag(&self, size: u32, max: u32) -> String {
        let mut args = FluentArgs::new();
        args.set("size", size);
        args.set("max", max);
        self.format(TAG_STACK, Some(&args))
    }

    /// The summary of an item that grants skills, e.g. a staff, from the skills joined by
    /// the caller.
    #[must_use]
    pub fn granted_skill(&self, skill: &str) -> String {
        self.format_with(GRANTED_SKILL, "skill", skill)
    }

    /// The requirements line around its parts, which the caller writes each in its color:
    /// `"Requires "`, then the parts.
    #[must_use]
    pub fn requirements_line(&self) -> CutSentence {
        self.around(REQUIRES, "parts", FluentArgs::new())
    }

    /// A part of the requirements line: the level, or an attribute.
    #[must_use]
    pub fn requirement(&self, requirement: Requirement, value: u32) -> String {
        let id = match requirement {
            Requirement::Level => REQUIREMENT_LEVEL,
            Requirement::Strength => REQUIREMENT_STRENGTH,
            Requirement::Dexterity => REQUIREMENT_DEXTERITY,
            Requirement::Intelligence => REQUIREMENT_INTELLIGENCE,
        };
        self.format_with(id, "value", value)
    }
}
