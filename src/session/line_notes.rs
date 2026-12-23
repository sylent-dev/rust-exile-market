//! What the log tells of the modifier lines of a copied item that the trade site doesn't search
//! as the game data know them, the first measure of what the data lack after a patch of the
//! game.

use log::Level;

use crate::game_data::{self, LineMatch, StatSource, TradeGroup, TradeStats};
use crate::item::Item;
use crate::logging;

/// What the log tells of a modifier line the trade site doesn't search as the game data know
/// it: a modifier a patch of the game added, renumbered or took out, or a line the parser read
/// wrong.
#[derive(Debug, PartialEq)]
enum LineNote<'a> {
    /// No stat writes the line.
    NotFound,
    /// Its stat has `ids` in the group of the line that the trade site doesn't list, which no
    /// search sends; `is_searched` by another id of the stat.
    Unlisted {
        ids: Vec<&'a str>,
        is_searched: bool,
    },
    /// Its stat has no id in the group of the line.
    NoGroupId,
    /// Its stat is of the templates of the trade site.
    TradeSiteOnly,
}

impl<'a> LineNote<'a> {
    /// What the log tells of the lines of `found`; none for a line searched as the game data
    /// know it.
    fn of(found: &LineMatch<'a>) -> Option<Self> {
        let Some(stat) = &found.stat else {
            return Some(Self::NotFound);
        };
        let unlisted: Vec<&str> = stat.unlisted_ids().collect();
        if !unlisted.is_empty() {
            Some(Self::Unlisted {
                ids: unlisted,
                is_searched: stat.can_be_searched(),
            })
        } else if !stat.can_be_searched() {
            Some(Self::NoGroupId)
        } else if stat.source == StatSource::TradeSite {
            Some(Self::TradeSiteOnly)
        } else {
            None
        }
    }

    /// The level and the sentence the log writes for the note of `text`, the lines of a
    /// modifier of `group`.
    fn log_entry(&self, group: TradeGroup, text: &str) -> (Level, String) {
        match self {
            Self::NotFound => (Level::Warn, format!("Stat not found: {text}")),
            Self::Unlisted { ids, is_searched } => {
                let ids = ids.join(", ");
                let kept = if *is_searched {
                    ", the line searched by its other id"
                } else {
                    ""
                };
                let sentence = format!("Trade id the trade site doesn't list, {ids}{kept}: {text}");
                (Level::Warn, sentence)
            }
            Self::NoGroupId => (
                Level::Warn,
                format!("No {group:?} trade id for the stat: {text}"),
            ),
            Self::TradeSiteOnly => (
                Level::Info,
                format!("Stat known by the trade site only: {text}"),
            ),
        }
    }
}

/// Logs the modifier lines of `item` that have a [`LineNote`], as the item is copied: an item
/// copied before the trade site gave its stats isn't told again once they arrive.
pub(super) fn write_to_log(item: &Item, trade: Option<&TradeStats>) {
    for (level, sentence) in log_entries(item, trade) {
        log::log!(level, "{sentence}");
    }
}

/// The level and the sentence of the note of each run of lines of `item` that has one, in the
/// order of its lines: the lines of one stat joined by ` / `, made plain for the log.
fn log_entries(item: &Item, trade: Option<&TradeStats>) -> Vec<(Level, String)> {
    let mut entries = Vec::new();
    for modifier in item.modifiers() {
        let group = TradeGroup::of(modifier);
        for found in game_data::modifier_stats(item.language(), modifier, trade) {
            let Some(note) = LineNote::of(&found) else {
                continue;
            };
            let lines = modifier.lines.get(found.lines).unwrap_or_default();
            let text = lines.iter().map(|line| line.text.as_str());
            let text = logging::plain(&text.collect::<Vec<_>>().join(" / "));
            entries.push(note.log_entry(group, &text));
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::CopiedItem;

    /// What the log tells of `line`, the one modifier under `header` of a unique ring, with the
    /// stats of the trade site `trade`.
    fn line_note<'a>(
        header: &str,
        line: &str,
        trade: Option<&'a TradeStats>,
    ) -> Option<LineNote<'a>> {
        let text = format!(
            "Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring\n--------\n\
             Item Level: 80\n--------\n{{ {header} }}\n{line}"
        );
        let item = Item::parse(&CopiedItem::from_text(&text).expect("an item")).expect("read");
        let found = game_data::modifier_stats(item.language(), &item.modifiers()[0], trade);
        let [found] = found.as_slice() else {
            panic!("{found:?}");
        };
        LineNote::of(found)
    }

    #[test]
    fn the_log_tells_a_line_no_stat_writes_and_one_the_trade_site_alone_knows() {
        let trade = game_data::trade_stats();
        let patch = "20% reduced Damage per Patch";

        assert_eq!(
            line_note("Unique Modifier", patch, None),
            Some(LineNote::NotFound)
        );
        assert_eq!(
            line_note("Unique Modifier", patch, Some(&trade)),
            Some(LineNote::TradeSiteOnly)
        );
    }

    #[test]
    fn the_log_names_the_ids_the_trade_site_doesnt_list() {
        // The trade site lists the maximum Life and one of the two ids of the Accuracy Rating.
        let trade = game_data::english_trade_stats(&[
            ("explicit.stat_3299347043", "# to maximum Life"),
            ("explicit.stat_803737631", "# to Accuracy Rating"),
        ]);

        assert_eq!(
            line_note("Unique Modifier", "+30 to maximum Mana", Some(&trade)),
            Some(LineNote::Unlisted {
                ids: vec!["explicit.stat_1050105434"],
                is_searched: false
            })
        );
        assert_eq!(
            line_note("Unique Modifier", "+150 to Accuracy Rating", Some(&trade)),
            Some(LineNote::Unlisted {
                ids: vec!["explicit.stat_691932474"],
                is_searched: true
            })
        );
    }

    #[test]
    fn the_log_tells_a_stat_without_id_in_the_group_of_its_line() {
        // The Mark skills are a rune, in the game data and on the trade site.
        let trade = game_data::trade_stats();
        let marks = "+2 to Level of all Mark Skills";

        for trade in [None, Some(&trade)] {
            assert_eq!(
                line_note("Implicit Modifier", marks, trade),
                Some(LineNote::NoGroupId)
            );
        }
    }

    #[test]
    fn the_log_tells_nothing_of_a_line_searched_as_the_game_data_know_it() {
        let trade = game_data::trade_stats();

        for trade in [None, Some(&trade)] {
            assert_eq!(
                line_note("Unique Modifier", "+42 to maximum Life", trade),
                None
            );
        }
    }

    #[test]
    fn each_note_is_logged_at_its_level_with_its_sentence() {
        let entry = |note: LineNote, group| note.log_entry(group, "+30 to maximum Mana");
        let unlisted = |is_searched| LineNote::Unlisted {
            ids: vec!["explicit.stat_1", "explicit.stat_2"],
            is_searched,
        };
        let warn = |sentence: &str| (Level::Warn, sentence.to_owned());

        assert_eq!(
            [
                entry(LineNote::NotFound, TradeGroup::Explicit),
                entry(unlisted(false), TradeGroup::Explicit),
                entry(unlisted(true), TradeGroup::Explicit),
                entry(LineNote::NoGroupId, TradeGroup::Rune),
                entry(LineNote::TradeSiteOnly, TradeGroup::Explicit),
            ],
            [
                warn("Stat not found: +30 to maximum Mana"),
                warn(
                    "Trade id the trade site doesn't list, explicit.stat_1, explicit.stat_2: \
                     +30 to maximum Mana"
                ),
                warn(
                    "Trade id the trade site doesn't list, explicit.stat_1, explicit.stat_2, \
                     the line searched by its other id: +30 to maximum Mana"
                ),
                warn("No Rune trade id for the stat: +30 to maximum Mana"),
                (
                    Level::Info,
                    "Stat known by the trade site only: +30 to maximum Mana".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn the_lines_of_an_item_are_logged_by_their_notes_with_the_group_of_their_modifier() {
        // The trade site lists the maximum Life and the ordinary rarity, not the rarity of the
        // unique gloves and body armour, a stat on two lines of two ids.
        let trade = game_data::english_trade_stats(&[
            ("explicit.stat_3299347043", "# to maximum Life"),
            (
                "explicit.stat_3917489142",
                "#% increased Rarity of Items found",
            ),
        ]);
        let text = "Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring\n--------\n\
                    Item Level: 80\n--------\n\
                    { Implicit Modifier }\n+2 to Level of all Mark Skills\n--------\n\
                    { Unique Modifier }\n+42 to maximum Life\n\
                    { Unique Modifier }\n25% increased Rarity of Items found\n\
                    Your other Modifiers to Rarity of Items found do not apply";
        let item = Item::parse(&CopiedItem::from_text(text).expect("an item")).expect("read");

        assert_eq!(
            log_entries(&item, Some(&trade)),
            [
                (
                    Level::Warn,
                    "No Implicit trade id for the stat: +2 to Level of all Mark Skills".to_owned()
                ),
                (
                    Level::Warn,
                    "Trade id the trade site doesn't list, explicit.stat_2261942307, \
                     explicit.stat_1602191394: 25% increased Rarity of Items found / \
                     Your other Modifiers to Rarity of Items found do not apply"
                        .to_owned()
                ),
            ]
        );
    }
}
