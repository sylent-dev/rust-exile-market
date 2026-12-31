//! The filters of the offers search, as the player sets them: whether each stat of the item,
//! or each of its other filters ([`FilterKey`]: its base type, its rarity, its properties, its
//! pseudo totals, its open prefixes and suffixes), is searched, its minimum and its maximum, and
//! the state tags the player lit.
//! They belong to the item copied, and are remembered with it when another item is copied
//! ([`crate::item_history`]); a stat the player didn't touch keeps the choice made for it by
//! default.
//!
//! The minimum and the maximum searched stay within the range of the stat, whatever the
//! player is typing ([`Filter::searched`]).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::format;
use crate::item::{Affix, Defence, Item, ItemState, Range, WaystoneProperty};
use crate::trade::pseudo::Pseudo;

/// A line of a modifier of the item: the index of its modifier among the modifiers of the
/// item, and of the line in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StatKey {
    pub modifier: usize,
    pub line: usize,
}

/// What a filter searches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FilterKey {
    /// A line of a modifier.
    Stat(StatKey),
    /// The base type of the item: unchecked, the offers may have any base.
    BaseType,
    /// The rarity of a normal, magic or rare item: unchecked, the offers may have any rarity
    /// that isn't unique.
    Rarity,
    Property(Property),
    /// A total the trade site adds up from several lines.
    Pseudo(Pseudo),
    /// The places the offers have open for a prefix, or for a suffix, with a minimum: a tag in
    /// the title of the prefixes or of the suffixes, off at first, without range field.
    OpenPlaces(Affix),
}

impl FilterKey {
    /// The filter tells what the item is, not one of its stats: the filters of its group
    /// **Item** (its base, its rarity, its item level, its sockets, its quality, its required
    /// level, the number of its unrevealed modifiers), the tier of a waystone, which is its base
    /// for the search, and those of a skill gem.
    #[must_use]
    pub fn tells_what_the_item_is(self) -> bool {
        match self {
            Self::BaseType | Self::Rarity => true,
            Self::Stat(_) | Self::OpenPlaces(_) => false,
            Self::Pseudo(pseudo) => !pseudo.is_total(),
            Self::Property(property) => match property {
                Property::ItemLevel
                | Property::Sockets
                | Property::Quality
                | Property::RequiredLevel
                | Property::WaystoneTier
                | Property::GemLevel
                | Property::GemSockets => true,
                Property::PhysicalDps
                | Property::ElementalDps
                | Property::Defence(_)
                | Property::Waystone(_) => false,
            },
        }
    }
}

/// A property of the item the trade site searches with a minimum and a maximum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Property {
    ItemLevel,
    /// The augmentable sockets, empty or not.
    Sockets,
    /// The quality, in percent.
    Quality,
    /// The level a character needs, searched with a maximum.
    RequiredLevel,
    PhysicalDps,
    /// Fire, cold and lightning together.
    ElementalDps,
    /// A defence of an armour piece or a shield, at the quality the trade site compares it at
    /// ([`crate::trade::quality::ComparedQuality`]).
    Defence(Defence),
    /// The tier of a waystone, searched between a minimum and a maximum.
    WaystoneTier,
    Waystone(WaystoneProperty),
    /// The level of a gem.
    GemLevel,
    /// The sockets of a gem, for its support gems.
    GemSockets,
}

/// A half of the range field of a filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Half {
    Minimum,
    Maximum,
}

impl Half {
    /// The other half of the range field.
    fn other(self) -> Self {
        match self {
            Self::Minimum => Self::Maximum,
            Self::Maximum => Self::Minimum,
        }
    }
}

/// A filter as the player set it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Filter {
    pub checked: bool,
    /// The text of the minimum: a number, or empty for no minimum.
    pub minimum: String,
    /// The text of the maximum: a number, or empty for no maximum.
    pub maximum: String,
    /// The range the minimum and the maximum stay in, when known: that of the data of today, never
    /// written with what the player set.
    #[serde(skip)]
    pub bounds: Option<Range>,
}

impl Filter {
    /// The player set it like `other`: its checkbox and its numbers, not its bounds, which follow
    /// the data.
    #[must_use]
    pub fn is_set_like(&self, other: &Self) -> bool {
        self.checked == other.checked
            && self.minimum == other.minimum
            && self.maximum == other.maximum
    }

    /// The number written in `half`, brought back within the range of the stat; `None` when
    /// the half holds no number (empty, `-` or `.` alone).
    #[must_use]
    pub fn searched(&self, half: Half) -> Option<f64> {
        let value: f64 = self
            .text(half)
            .parse()
            .ok()
            .filter(|value: &f64| value.is_finite())?;
        Some(self.bounds.map_or(value, |bounds| bounds.clamp(value)))
    }

    /// The minimum and the maximum searched, within the range of the stat; a minimum above
    /// the maximum brings the maximum to it, even while the player is still in a half
    /// ([`Filter::settle`] runs only when they leave it), so that a search never asks for
    /// nothing.
    #[must_use]
    pub fn limits(&self) -> (Option<f64>, Option<f64>) {
        let minimum = self.searched(Half::Minimum);
        let maximum = self.searched(Half::Maximum);
        match (minimum, maximum) {
            (Some(low), Some(high)) if low > high => (minimum, minimum),
            _ => (minimum, maximum),
        }
    }

    /// The text of `half`, the minimum or the maximum.
    #[must_use]
    pub fn text(&self, half: Half) -> &str {
        match half {
            Half::Minimum => &self.minimum,
            Half::Maximum => &self.maximum,
        }
    }

    /// The text of `half`, for the player to type in.
    pub fn text_mut(&mut self, half: Half) -> &mut String {
        match half {
            Half::Minimum => &mut self.minimum,
            Half::Maximum => &mut self.maximum,
        }
    }

    /// The player leaves `half`: its number is brought back within the range of the stat, the
    /// half emptied when it holds no number; a minimum above the maximum brings the other
    /// half to the same number. Settling it again changes nothing, so that a half may be
    /// settled twice (its field left, then settled once no field is edited).
    pub fn settle(&mut self, half: Half) {
        *self.text_mut(half) = self.searched(half).map(limit_text).unwrap_or_default();
        let (Some(value), Some(other)) = (self.searched(half), self.searched(half.other())) else {
            return;
        };
        let crossed = match half {
            Half::Minimum => value > other,
            Half::Maximum => value < other,
        };
        if crossed {
            *self.text_mut(half.other()) = self.text(half).to_owned();
        }
    }
}

/// A window the filters are drawn in, each with its own field edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    Main,
    OverTheGame,
}

/// The filters the player changed, for one item.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Filters {
    #[serde(with = "as_pairs")]
    changed: HashMap<FilterKey, Filter>,
    /// The state tags lit: the offers of these states only.
    lit: Vec<ItemState>,
    /// The half of a range field the player is in, in each window: settled when its field
    /// disappears before they leave it (the window over the game closed, another item copied).
    #[serde(skip)]
    edited: Edited,
}

/// The filters changed, written as a list of pairs: a key of JSON is a text alone.
mod as_pairs {
    use std::collections::HashMap;

    use serde::{Deserialize, Deserializer, Serializer};

    use super::{Filter, FilterKey};

    /// Writes `changed` as the list of its keys, each with its filter.
    pub fn serialize<S: Serializer>(
        changed: &HashMap<FilterKey, Filter>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(changed)
    }

    /// Reads the filters written as such a list.
    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<HashMap<FilterKey, Filter>, D::Error> {
        let pairs = Vec::<(FilterKey, Filter)>::deserialize(deserializer)?;
        Ok(pairs.into_iter().collect())
    }
}

/// The half of a range field the player is in, in each window.
#[derive(Debug, Clone, PartialEq, Default)]
struct Edited {
    main: Option<(FilterKey, Half)>,
    over_the_game: Option<(FilterKey, Half)>,
}

impl Edited {
    /// The half the player is in, in `window`.
    fn of(&mut self, window: Window) -> &mut Option<(FilterKey, Half)> {
        match window {
            Window::Main => &mut self.main,
            Window::OverTheGame => &mut self.over_the_game,
        }
    }

    /// The player is in a half of the range field of `key`, in one window or the other.
    fn is_in(&self, key: FilterKey) -> bool {
        let edited = [&self.main, &self.over_the_game];
        edited.into_iter().flatten().any(|(field, _)| *field == key)
    }
}

impl Filters {
    /// The filter of `key` as the player set it, settled within the bounds of `default`, the filter
    /// the item starts with, unless they are typing in its field: these bounds may have changed
    /// since, and its field shows the numbers searched. That one when they didn't set it.
    #[must_use]
    pub fn get(&self, key: FilterKey, default: impl FnOnce() -> Filter) -> Filter {
        let default = default();
        let Some(changed) = self.changed.get(&key) else {
            return default;
        };
        let mut filter = Filter {
            bounds: default.bounds,
            ..changed.clone()
        };
        if !self.edited.is_in(key) {
            filter.settle(Half::Minimum);
            filter.settle(Half::Maximum);
        }
        filter
    }

    /// Keeps `filter` as the player set it for `key`.
    pub fn set(&mut self, key: FilterKey, filter: Filter) {
        self.changed.insert(key, filter);
    }

    /// Unchecks the filter of `key`, `filter` as the player set it, whose numbers stay.
    pub fn uncheck(&mut self, key: FilterKey, filter: Filter) {
        let unchecked = Filter {
            checked: false,
            ..filter
        };
        self.set(key, unchecked);
    }

    /// The states of `item` whose tag the player lit: those searched, and counted among the
    /// active filters.
    pub fn lit_states_of<'a>(&'a self, item: &'a Item) -> impl Iterator<Item = ItemState> + 'a {
        self.lit
            .iter()
            .copied()
            .filter(|&state| item.has_state(state))
    }

    /// Whether the player lit the tag of `state`.
    #[must_use]
    pub fn is_lit(&self, state: ItemState) -> bool {
        self.lit.contains(&state)
    }

    /// Lights the tag of `state`, or turns it gray again.
    pub fn toggle_state(&mut self, state: ItemState) {
        if self.is_lit(state) {
            self.lit.retain(|&lit| lit != state);
        } else {
            self.lit.push(state);
        }
    }

    /// Forgets the choices of the player on the lines of the modifiers, whose keys moved: the
    /// item shown was read again. Every other choice stays, its key naming the same filter of
    /// the item read again: what the item is, its properties, its totals, and the tag of its
    /// open prefixes or suffixes, which then asks for the places of the new reading at most.
    pub fn forget_stats(&mut self) {
        self.changed.retain(|key, _| match key {
            FilterKey::Stat(_) => false,
            FilterKey::BaseType
            | FilterKey::Rarity
            | FilterKey::Property(_)
            | FilterKey::Pseudo(_)
            | FilterKey::OpenPlaces(_) => true,
        });
    }

    /// Every filter back to how the item started, its numbers and its state tags too; a number
    /// being typed is dropped, not settled.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// The filters as the player set them, without the halves they are in: to keep them once they
    /// left.
    #[must_use]
    pub fn not_edited(&self) -> Self {
        Self {
            edited: Edited::default(),
            ..self.clone()
        }
    }

    /// The player is in `half` of the range field of `key`, in `window`.
    pub fn edit(&mut self, window: Window, key: FilterKey, half: Half) {
        *self.edited.of(window) = Some((key, half));
    }

    /// No half of a field of `window` is edited any more.
    pub fn forget_edited(&mut self, window: Window) {
        *self.edited.of(window) = None;
    }

    /// Settles the half the player was in, in `window`, as leaving it does, when its field
    /// disappears before they leave it (the window over the game closed, another item copied):
    /// a widget no longer drawn never sees its focus lost.
    pub fn settle_edited(&mut self, window: Window) {
        if let Some((key, half)) = self.edited.of(window).take()
            && let Some(filter) = self.changed.get_mut(&key)
        {
            filter.settle(half);
        }
    }
}

/// The text of a minimum or a maximum, e.g. `40`, `7.5`, `-15`.
#[must_use]
pub fn limit_text(value: f64) -> String {
    format::number(value)
}

#[cfg(test)]
mod tests;
