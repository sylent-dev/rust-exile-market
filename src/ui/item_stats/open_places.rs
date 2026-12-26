//! The open prefixes and suffixes of an item as filters of its search, for a player who crafts
//! (`specs.md`, The open prefixes and suffixes): which items have them, how each starts, and
//! the tags the player lights it with. The offers found have at least as many places open as
//! the filter asks for.

use super::model::{Group, Limit, OpenCount, StatFilter};
use crate::filters::{Filter, FilterKey, Filters, Half};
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
    /// The places the item has open for it.
    open: OpenCount,
}

impl OpenPlaces {
    /// The filter of the title of `group`: of the prefixes or of the suffixes, when the search
    /// can ask for their open places and one is open, or may be.
    pub(super) fn of_group(group: Group) -> Option<Self> {
        let (affix, fill) = match group {
            Group::Prefixes(fill) => (Affix::Prefix, fill),
            Group::Suffixes(fill) => (Affix::Suffix, fill),
            Group::Item
            | Group::Weapon { .. }
            | Group::Defences { .. }
            | Group::Waystone
            | Group::Gem
            | Group::Pseudo
            | Group::Enchant
            | Group::Runes
            | Group::Implicit
            | Group::Explicit
            | Group::Unique => return None,
        };
        let open = fill.open().filter(|_| fill.can_search_open)?;
        Some(Self { affix, open })
    }

    /// The affix whose open places it asks for.
    pub(super) fn affix(self) -> Affix {
        self.affix
    }

    /// The places the item has open for that affix: the words of its first tag.
    pub(super) fn open_count(self) -> OpenCount {
        self.open
    }

    /// The most places it asks for, which it asks for at first: those the item has open; one
    /// while they are a most ("up to 2 open"), the application being unable to tell more.
    fn most_asked(self) -> u32 {
        match self.open {
            OpenCount::Exactly(open) => open,
            OpenCount::AtMost(_) => 1,
        }
    }

    /// The key of the filter.
    pub(super) fn key(self) -> FilterKey {
        FilterKey::OpenPlaces(self.affix)
    }

    /// The filter as it starts: off, for as many places as it asks for at most.
    pub(super) fn start(self) -> StatFilter {
        let most = f64::from(self.most_asked());
        StatFilter {
            checked: false,
            limit: Some(Limit::minimum(most).within(Range {
                min: 1.0,
                max: most,
            })),
        }
    }

    /// The filter as the player lit it in `filters`, within the places of the item as it is
    /// read now, should a choice be older than its reading; off, it is as it starts, whatever
    /// `filters` keeps of it: a tag has no number to keep, and nothing to bring back.
    pub(super) fn choice(self, filters: &Filters) -> Filter {
        let start = self.start().default_choice();
        let chosen = filters.get(self.key(), || start.clone());
        if chosen.checked {
            Filter {
                bounds: start.bounds,
                ..chosen
            }
        } else {
            start
        }
    }

    /// Its tags, as the player set the filter in `filters`: one while it is off, for the most
    /// places it asks for; once one is lit, one more for each smaller number, down to one
    /// place, so that the player can ask for fewer places than the item has.
    pub(super) fn tags(self, filters: &Filters) -> Vec<OpenTag> {
        let lit = self.lit(filters);
        let fewest = if lit.is_some() { 1 } else { self.most_asked() };
        (fewest..=self.most_asked())
            .rev()
            .map(|least| OpenTag {
                least,
                is_lit: lit == Some(least),
            })
            .collect()
    }

    /// A click on `tag`: lit, it turns the filter off; otherwise it lights it, alone, and the
    /// search asks for its places.
    pub(super) fn click(self, tag: OpenTag, filters: &mut Filters) {
        let choice = self.choice(filters);
        if tag.is_lit {
            filters.uncheck(self.key(), choice);
        } else {
            let lit = Filter {
                checked: true,
                minimum: tag.least.to_string(),
                ..choice
            };
            filters.set(self.key(), lit);
        }
    }

    /// The places the tag lit asks for, as the player set the filter in `filters`; none while
    /// it is off.
    fn lit(self, filters: &Filters) -> Option<u32> {
        let choice = self.choice(filters);
        let searched = choice
            .checked
            .then(|| choice.searched(Half::Minimum))
            .flatten()?;
        // The number searched is one of the tags, the choice staying within their places.
        (1..=self.most_asked()).find(|least| f64::from(*least) >= searched)
    }
}

/// A tag of the open places of an affix, in the title of its group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct OpenTag {
    /// The fewest open places of the offers found once it is lit.
    pub(super) least: u32,
    /// Whether it is the one lit: what the search asks for.
    pub(super) is_lit: bool,
}

#[cfg(test)]
mod tests;
