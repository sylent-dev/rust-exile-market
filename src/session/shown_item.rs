//! The item shown, read from its copy with what the services gave so far: its modifiers, their
//! stats on the trade site and their tiers.

use super::{LeaguePrices, shown_prices};
use crate::game_data::{self, ItemBase, TradeItem, TradeStats};
use crate::item::{CopiedItem, Item, ItemState, Modifier, ParseError, RollsSource};
use crate::item_names::ItemNames;
use crate::league::League;
use crate::price::PriceList;
use crate::price::fixed::{self, FixedPrice, FoundUnique, NoFixedPrice};
use crate::roll_difference::CopiedLines;
use crate::tier_rolls::TierRolls;
use crate::trade::link;
use crate::trade::stat_filters::LineStats;

/// What the parser read from the last item copied in the game.
#[derive(Debug)]
pub struct ShownItem {
    /// For a rare or magic item copied from the in-game trade, with the affixes and tiers found
    /// from the values of its lines once its base is known.
    parsed: Result<Item, ParseError>,
    /// The modifiers of an item copied from the in-game trade as the parser read them, without
    /// affix, tier nor range: each reading starts from them, when the item is copied and each
    /// time the names of the trade site arrive (they tell the base of a magic item, and their
    /// stats the affixes a rune or an implicit allows), and for a unique when the prices arrive
    /// (they write the ranges of its modifiers).
    trade_copy: Option<TradeCopy>,
    /// Its modifier lines, which the offers are compared with; none for an unreadable item.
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
    trade_stats: Option<&'a TradeStats>,
    /// The names of the items of the trade site, once it gave them.
    names: Option<&'a ItemNames>,
    /// The prices of the league shown known so far.
    prices: Option<&'a PriceList>,
}

impl<'a> ServiceData<'a> {
    /// What the services gave so far, with `prices` only if they are those of `league`, the
    /// league shown.
    pub(super) fn new(
        trade_stats: Option<&'a TradeStats>,
        names: Option<&'a ItemNames>,
        prices: Option<&'a LeaguePrices>,
        league: Option<&League>,
    ) -> Self {
        Self {
            trade_stats,
            names,
            prices: shown_prices(prices, league).map(|prices| &prices.list),
        }
    }
}

impl ShownItem {
    /// The item `copied`, read with what the services gave so far.
    pub(super) fn new(copied: &CopiedItem, service_data: ServiceData) -> Self {
        // An item that can't be read shows its message in the window.
        let parsed = Item::parse(copied);
        match &parsed {
            Ok(item) => {
                log::debug!("{item:#?}");
                for warning in item.warnings() {
                    log::warn!("A part of a copied item couldn't be read: {warning}");
                }
            }
            Err(error) => log::warn!("A copied item couldn't be read: {error}"),
        }
        let trade_copy = parsed.as_ref().ok().and_then(TradeCopy::of);
        let mut shown = Self {
            parsed,
            trade_copy,
            lines: CopiedLines::default(),
            line_stats: LineStats::default(),
            tiers: TierRolls::default(),
        };
        shown.read_lines(service_data);
        shown
    }

    /// Reads the modifier lines of the item, with the stats of the trade site, and their tiers
    /// on its base, found among the names of the trade site for a magic item; from their
    /// values for a rare or magic item copied from the in-game trade, and for a unique copied
    /// that way their ranges from its modifiers among the prices, from its modifiers as the
    /// parser read them. True when its modifiers changed shape (the lines of a hybrid joined
    /// once the names tell the base of a magic item): the keys of their filters moved.
    pub(super) fn read_lines(&mut self, service_data: ServiceData) -> bool {
        let trade = service_data.trade_stats;
        let Ok(item) = &mut self.parsed else {
            return false;
        };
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

    /// The number of lines of each of its modifiers, none for an item that can't be read: the
    /// filters of its lines are kept by their places.
    #[must_use]
    pub fn shape(&self) -> Vec<usize> {
        self.parsed
            .as_ref()
            .map(|item| shape(item.modifiers()))
            .unwrap_or_default()
    }

    /// The item read from its copy, or why it can't be read.
    pub fn parsed(&self) -> Result<&Item, ParseError> {
        self.parsed.as_ref().map_err(|&error| error)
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

/// The number of lines of each modifier: the filter of a line is kept by its place.
fn shape(modifiers: &[Modifier]) -> Vec<usize> {
    modifiers
        .iter()
        .map(|modifier| modifier.lines.len())
        .collect()
}
