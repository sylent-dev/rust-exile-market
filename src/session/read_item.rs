//! An item read from its copy with what the services gave so far: its modifiers, their
//! stats on the trade site and their tiers.

use crate::game_data::{self, ItemBase, TradeItem, TradeStats};
use crate::item::{Item, ItemState, Modifier, RollsSource};
use crate::item_names::ItemNames;
use crate::price::PriceList;
use crate::price::fixed::{self, FixedPrice, FoundUnique, NoFixedPrice};
use crate::roll_difference::CopiedLines;
use crate::tier_rolls::TierRolls;
use crate::trade::link;
use crate::trade::stat_filters::LineStats;

/// An item copied in the game, as the parser read it.
#[derive(Debug)]
pub struct ReadItem {
    /// For a rare or magic item copied from the in-game trade, with the affixes and tiers found
    /// from the values of its lines once its base is known.
    item: Item,
    /// The modifiers of an item copied from the in-game trade as the parser read them, without
    /// affix, tier nor range: each reading starts from them, when the item is copied and each
    /// time the names of the trade site arrive (they tell the base of a magic item, and their
    /// stats the affixes a rune or an implicit allows), and for a unique when the prices arrive
    /// (they write the ranges of its modifiers).
    trade_copy: Option<TradeCopy>,
    /// Its modifier lines, which the offers are compared with.
    lines: CopiedLines,
    /// The stat of each modifier line on the trade site, which searches it.
    line_stats: LineStats,
    /// The rolls of each line of a prefix or suffix over every tier of its modifier.
    tiers: TierRolls,
}

/// The modifiers of an item copied from the in-game trade as the parser read them, by where
/// their rolls come from.
#[derive(Debug)]
enum TradeCopy {
    /// A rare or magic item, its tiers found from its values in the modifier tables.
    Values(Vec<Modifier>),
    /// A unique, its ranges taken from its modifiers in the price database.
    Prices(Vec<Modifier>),
}

impl TradeCopy {
    /// The modifiers of `item` copied from the in-game trade; none for an item copied
    /// otherwise.
    fn of(item: &Item) -> Option<Self> {
        match item.rolls_source() {
            RollsSource::Values => Some(Self::Values(item.modifiers().to_vec())),
            RollsSource::Prices => Some(Self::Prices(item.modifiers().to_vec())),
            RollsSource::Headers | RollsSource::Nowhere => None,
        }
    }
}

/// What the services gave so far, which the lines of an item are read with.
#[derive(Debug, Clone, Copy)]
pub(super) struct ServiceData<'a> {
    /// The stats of the trade site, once it gave them.
    pub(super) trade_stats: Option<&'a TradeStats>,
    /// The names of the items of the trade site, once it gave them.
    pub(super) names: Option<&'a ItemNames>,
    /// The prices of the league shown known so far.
    pub(super) prices: Option<&'a PriceList>,
}

impl ReadItem {
    /// The `item` of a copy, its lines read with what the services gave so far.
    pub(super) fn new(item: Item, service_data: ServiceData) -> Self {
        let mut read = Self {
            trade_copy: TradeCopy::of(&item),
            item,
            lines: CopiedLines::default(),
            line_stats: LineStats::default(),
            tiers: TierRolls::default(),
        };
        read.read_lines(service_data);
        read
    }

    /// Reads the modifier lines of the item, with the stats of the trade site, and their tiers
    /// on its base, found among the names of the trade site for a magic item; from their
    /// values for a rare or magic item copied from the in-game trade, and for a unique copied
    /// that way their ranges from its modifiers among the prices, from its modifiers as the
    /// parser read them. True when its modifiers changed shape (the lines of a hybrid joined
    /// once the names tell the base of a magic item): the keys of their filters moved.
    pub(super) fn read_lines(&mut self, service_data: ServiceData) -> bool {
        let trade = service_data.trade_stats;
        let item = &mut self.item;
        let base_type = link::target(item, service_data.names, None)
            .and_then(|target| target.base_type())
            .map(str::to_owned);
        let mut reshaped = false;
        if let Some(trade_copy) = &self.trade_copy {
            let modifiers = match (trade_copy, &base_type) {
                (TradeCopy::Prices(copied), _) => unique_rolls(item, copied, service_data),
                (TradeCopy::Values(copied), Some(base_type)) => {
                    value_tiers(item, copied, base_type, trade)
                }
                // A magic item before the names of the trade site tell its base.
                (TradeCopy::Values(copied), None) => copied.clone(),
            };
            reshaped = shape(item.modifiers()) != shape(&modifiers);
            item.set_modifiers(modifiers);
        }
        self.line_stats = LineStats::new(item, item.modifiers(), trade);
        self.lines = CopiedLines::new(item.language(), item.modifiers(), &self.line_stats, trade);
        self.tiers = TierRolls::new(
            item.language(),
            item.modifiers(),
            base_type.as_deref(),
            item.item_level(),
        );
        reshaped
    }

    /// The item itself.
    #[must_use]
    pub fn item(&self) -> &Item {
        &self.item
    }

    /// The number of lines of each of its modifiers: the filter of a line is kept by its place.
    #[must_use]
    pub fn shape(&self) -> Vec<usize> {
        shape(self.item.modifiers())
    }

    /// Its modifier lines, which the offers are compared with.
    #[must_use]
    pub fn lines(&self) -> &CopiedLines {
        &self.lines
    }

    /// The stat of each of its modifier lines on the trade site.
    #[must_use]
    pub fn line_stats(&self) -> &LineStats {
        &self.line_stats
    }

    /// The rolls of each line of a prefix or suffix over every tier of its modifier.
    #[must_use]
    pub fn tiers(&self) -> &TierRolls {
        &self.tiers
    }
}

/// The modifiers `copied` of `item`, a rare or magic item copied from the in-game trade whose
/// base is `base_type`, with the tiers found from their values in the modifier tables, the
/// stats of the trade site `trade` telling the affixes its runes and implicits allow.
fn value_tiers(
    item: &Item,
    copied: &[Modifier],
    base_type: &str,
    trade: Option<&TradeStats>,
) -> Vec<Modifier> {
    // The runes and the implicits, which tell the room, are never read again.
    let stats = LineStats::new(item, copied, trade);
    let trade_item = TradeItem {
        base: ItemBase {
            language: item.language(),
            base_type,
            item_level: item.item_level(),
        },
        limits: stats.affix_limits(item),
        is_sanctified: item.has_state(ItemState::Sanctified),
    };
    game_data::with_trade_tiers(&trade_item, copied)
}

/// The modifiers `copied` of `item`, a unique copied from the in-game trade, with the ranges of
/// its modifiers and of those of its base among the prices of `service_data`, found by its
/// English name (through the names of the trade site for a French copy); as copied while they
/// don't hold it.
fn unique_rolls(item: &Item, copied: &[Modifier], service_data: ServiceData) -> Vec<Modifier> {
    let price = fixed::price_of(item, service_data.prices, service_data.names);
    match price {
        Ok(FixedPrice::Unique(FoundUnique::Known(unique))) => game_data::with_unique_rolls(
            item.language(),
            copied,
            &unique.modifiers,
            service_data.trade_stats,
        ),
        Ok(FixedPrice::Currency(_) | FixedPrice::Unique(FoundUnique::OneOf(_)))
        | Err(
            NoFixedPrice::NotFixedName
            | NoFixedPrice::PricesUnknown
            | NoFixedPrice::NotPriced
            | NoFixedPrice::NamesUnknown,
        ) => copied.to_vec(),
    }
}

/// The number of lines of each of the `modifiers`.
fn shape(modifiers: &[Modifier]) -> Vec<usize> {
    modifiers
        .iter()
        .map(|modifier| modifier.lines.len())
        .collect()
}
