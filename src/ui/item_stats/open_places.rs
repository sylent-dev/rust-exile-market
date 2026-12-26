//! The open prefixes and suffixes of an item as filters of its search, for a player who crafts
//! (`specs.md`, The open prefixes and suffixes): which items have them, and how each starts.
//! The offers found have at least as many places open as the filter asks for.

use super::model::{AffixFill, AffixRoom, Group, Limit, StatFilter};
use crate::filters::{Filter, FilterKey, Filters};
use crate::item::{Affix, Item, ItemState, Range, Rarity};

/// Whether the search of `item` can ask for open prefixes and suffixes: a rare or magic item,
/// a jewel too, identified, that can still be crafted. Not a waystone, searched by its tier
/// and its properties; nor a normal item, an unidentified one or a unique, which have no
/// prefixes nor suffixes to count.
pub(super) fn are_searched_on(item: &Item) -> bool {
    let has_affixes = match item.rarity() {
        Rarity::Magic | Rarity::Rare => true,
        Rarity::Normal | Rarity::Unique | Rarity::Currency | Rarity::Gem => false,
    };
    has_affixes
        && item.can_be_crafted()
        && !item.has_state(ItemState::Unidentified)
        && !item.is_waystone()
}

/// The places open for the prefixes of an item, or for its suffixes, as a filter of its
/// search: the tag in the title of their group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct OpenPlaces {
    affix: Affix,
    /// The most places it asks for, which it asks for at first: those the item has open; one
    /// while they are a most ("up to 2 open"), the application being unable to tell more.
    most: u32,
}

impl OpenPlaces {
    /// The filter of the title of `group`: of the prefixes or of the suffixes, when the search
    /// can ask for their open places and one is open, or may be.
    pub(super) fn of_group(group: Group) -> Option<Self> {
        let (affix, fill) = match group {
            Group::Prefixes(fill) => (Affix::Prefix, fill),
            Group::Suffixes(fill) => (Affix::Suffix, fill),
            Group::Item
            | Group::Weapon
            | Group::Waystone
            | Group::Gem
            | Group::Pseudo
            | Group::Enchant
            | Group::Runes
            | Group::Implicit
            | Group::Explicit
            | Group::Unique => return None,
        };
        let AffixFill {
            filled,
            room,
            can_search_open,
        } = fill;
        let AffixRoom { max, open_at_most } = room.filter(|_| can_search_open)?;
        let most = match open_at_most {
            Some(open) => open.min(1),
            None => max.saturating_sub(filled),
        };
        (most > 0).then_some(Self { affix, most })
    }

    /// The key of the filter.
    pub(super) fn key(self) -> FilterKey {
        FilterKey::OpenPlaces(self.affix)
    }

    /// The filter as it starts: off, for as many places as it asks for at most.
    pub(super) fn start(self) -> StatFilter {
        let most = f64::from(self.most);
        StatFilter {
            checked: false,
            limit: Some(Limit::minimum(most).within(Range {
                min: 1.0,
                max: most,
            })),
        }
    }

    /// The filter as the player set it in `filters`, or else as it starts; within the places
    /// of the item as it is read now, should a choice be older than its reading.
    pub(super) fn choice(self, filters: &Filters) -> Filter {
        let start = self.start().default_choice();
        let bounds = start.bounds;
        Filter {
            bounds,
            ..filters.get(self.key(), || start)
        }
    }
}

#[cfg(test)]
mod tests;
