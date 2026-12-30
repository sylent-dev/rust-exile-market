//! What the window shows, built from what happened: the state of the application, without
//! the interface.

use std::time::{Duration, SystemTime};

use crate::game_data::TradeStats;
use crate::item::{CopiedItem, Item, ParseError, Rarity};
use crate::item_names::ItemNames;
use crate::language::PerLanguage;
use crate::league::{League, Leagues};
use crate::logging;
use crate::market::{self, Failure, MarketEvent, Source};
use crate::price::currency_snapshot::CurrencySnapshot;
use crate::price::estimate::Worth;
use crate::price::fixed::{self, FixedPrice, FoundUnique, NoFixedPrice};
use crate::price::{CurrencyPrice, PriceList, Rates};
use crate::trade::currency_offers;
use crate::trade::search::Search;

mod item_trade;
mod line_notes;
mod read_item;

pub use item_trade::ItemTrade;
pub use read_item::ReadItem;
use read_item::ServiceData;

/// `prices` are those of `league`, the league shown.
fn is_of_league(prices: &PriceList, league: Option<&League>) -> bool {
    league == Some(&prices.league)
}

/// What the window knows of the leagues, the prices, the names of the trade site and the
/// clipboard, built from the events of the threads: what the items copied are read and priced
/// with.
#[derive(Debug)]
pub struct Session {
    /// The leagues of the price database, once they arrived.
    leagues: Option<Leagues>,
    /// The league shown: the one of the last session until the leagues arrive.
    league: Option<League>,
    /// The new league offered to a player on a permanent league.
    new_league: Option<League>,
    /// The prices of the league shown, from the cache or the price database.
    prices: Option<LeaguePrices>,
    /// Why the last request for the leagues failed; none when it succeeded.
    leagues_failure: Option<Failure>,
    /// The league whose last download of the prices failed, and why, if any.
    prices_failure: Option<(League, Failure)>,
    /// The names of the items of the trade site, which find the prices of a French item.
    item_names: Option<ItemNames>,
    /// The stats of the trade site, from the templates given with the names: the stats of
    /// a modifier line the game data don't know yet, and the ids it lists, by which alone a
    /// line is searched.
    trade_stats: Option<TradeStats>,
    /// The clipboard can be read, as its watcher last told.
    is_clipboard_readable: bool,
}

/// The prices of a league, complete or still downloading.
#[derive(Debug)]
struct LeaguePrices {
    list: PriceList,
    /// The share downloaded, from 0 to 1, while a part of the prices is known; `None` once
    /// they are complete.
    downloading: Option<f32>,
}

impl LeaguePrices {
    /// The search in their league of the offers of the item of the currency exchange `id`
    /// ([`currency_offers::search`]): once its price is downloaded, or all the prices without
    /// one for it. Before, its cheapest offers, bait most often, would come first.
    fn currency_search(&self, id: &str) -> Option<Search> {
        if self.downloading.is_some() && self.list.currency(id).is_none() {
            return None;
        }
        currency_offers::search(&self.list.league, id, &self.list)
    }
}

/// The state of the prices of the league shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PricesState {
    /// Not complete yet: `progress` of them are downloaded (from 0 to 1), or the league isn't
    /// known yet.
    Downloading { progress: f32 },
    /// Not complete, and the price database can't be read for this reason.
    Unavailable(Failure),
    /// Given by the price database `age` ago; `failure` while it can't be read.
    Known {
        age: Duration,
        failure: Option<Failure>,
    },
}

/// What changed in the leagues, for the settings to keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeagueChange {
    /// The league shown is another one: chosen by default, or because the last one ended.
    Shown(League),
}

impl Session {
    /// A session showing `league`, the one of the last session, until the leagues arrive.
    #[must_use]
    pub fn new(league: Option<League>) -> Self {
        Self {
            leagues: None,
            league,
            new_league: None,
            prices: None,
            leagues_failure: None,
            prices_failure: None,
            item_names: None,
            trade_stats: None,
            is_clipboard_readable: true,
        }
    }

    /// Takes in what the price database sent; `closed` are the new leagues whose bubble the
    /// player closed.
    pub fn apply_market(&mut self, event: MarketEvent, closed: &[League]) -> Option<LeagueChange> {
        match event {
            MarketEvent::Leagues(leagues) => {
                self.leagues_failure = None;
                return self.apply_leagues(leagues, closed);
            }
            MarketEvent::CachedPrices(prices) => self.keep_prices(prices, None),
            MarketEvent::PartialPrices { prices, progress } => {
                self.downloaded(&prices.league);
                self.keep_prices(prices, Some(progress));
            }
            MarketEvent::Prices(prices) => {
                self.downloaded(&prices.league);
                self.keep_prices(prices, None);
            }
            MarketEvent::Failed(Source::Leagues, failure) => {
                self.leagues_failure = Some(failure);
                // Newer than a failure of the prices, which aren't read again before the
                // leagues are: the last failure received tells why.
                self.prices_failure = None;
            }
            MarketEvent::Failed(Source::Prices(league), failure) => {
                self.prices_failure = Some((league, failure));
            }
        }
        None
    }

    /// Keeps the `leagues` that arrived, and the league shown chosen among them (written to the
    /// log when the last one ended), with the new league to offer but those whose bubble the
    /// player `closed`; the change of the league shown, if any.
    fn apply_leagues(&mut self, leagues: Leagues, closed: &[League]) -> Option<LeagueChange> {
        let choice = leagues.choose(self.league.as_ref());
        if let Some(ended) = &choice.ended {
            log::info!(
                "{} has ended: switched to {}",
                logging::plain(ended.id()),
                logging::plain(choice.league.id())
            );
        }
        let change = (self.league.as_ref() != Some(&choice.league))
            .then(|| LeagueChange::Shown(choice.league.clone()));
        self.new_league = leagues.new_league(&choice.league, closed);
        self.league = Some(choice.league);
        self.leagues = Some(leagues);
        change
    }

    /// The prices of `league` were downloaded: an earlier failure of its download is over.
    fn downloaded(&mut self, league: &League) {
        if self
            .prices_failure
            .as_ref()
            .is_some_and(|(failed, _)| failed == league)
        {
            self.prices_failure = None;
        }
    }

    /// Keeps `prices` if they are those of the league shown, `downloading` while they are
    /// partial: the prices of a league left meanwhile are dropped.
    fn keep_prices(&mut self, list: PriceList, downloading: Option<f32>) {
        if !is_of_league(&list, self.league.as_ref()) {
            return;
        }
        self.prices = Some(LeaguePrices { list, downloading });
    }

    /// Shows `league`, chosen by the player.
    pub fn choose_league(&mut self, league: League) {
        self.new_league = None;
        self.league = Some(league);
    }

    /// Closes the bubble of the new league; the league it offered.
    pub fn close_new_league(&mut self) -> Option<League> {
        self.new_league.take()
    }

    /// Takes in the names of the items given by the trade site: an item read before them may have
    /// a line only the trade site knows, or be a magic item whose base type they tell
    /// ([`Self::read_again`]).
    pub fn apply_item_names(&mut self, mut names: ItemNames) {
        // The names are already in the cache, with their templates.
        let PerLanguage { english, french } = names.take_stat_templates();
        self.trade_stats = Some(TradeStats::new(&english, &french));
        self.item_names = Some(names);
    }

    /// Takes in whether the clipboard can be read, as its watcher tells.
    pub fn set_clipboard_readable(&mut self, is_readable: bool) {
        self.is_clipboard_readable = is_readable;
    }

    /// Reads the item `copied` with what the services gave so far, or tells why it can't be read.
    pub fn read(&self, copied: &CopiedItem) -> Result<ReadItem, ParseError> {
        Ok(ReadItem::new(Item::parse(copied)?, self.service_data()))
    }

    /// Reads the lines of `item` again with what the services gave since. True when its modifiers
    /// changed shape: the filters the player changed on its lines no longer fall on the same lines.
    #[must_use]
    pub fn read_again(&self, item: &mut ReadItem) -> bool {
        item.read_lines(self.service_data())
    }

    /// What the services gave so far.
    fn service_data(&self) -> ServiceData<'_> {
        ServiceData {
            trade_stats: self.trade_stats.as_ref(),
            names: self.item_names.as_ref(),
            prices: self.league_prices().map(|prices| &prices.list),
        }
    }

    /// The league shown; none before the leagues arrive at the first session.
    #[must_use]
    pub fn league(&self) -> Option<&League> {
        self.league.as_ref()
    }

    /// The leagues of the price database, once they arrived.
    #[must_use]
    pub fn leagues(&self) -> Option<&Leagues> {
        self.leagues.as_ref()
    }

    /// Logs what was read of `item`, just copied, and what the prices say of it.
    pub fn log_copy(&self, item: &ReadItem) {
        let item = item.item();
        log::debug!("{item:#?}");
        for warning in item.warnings() {
            log::warn!("A part of a copied item couldn't be read: {warning}");
        }
        self.log_price(item);
        line_notes::write_to_log(item, self.trade_stats.as_ref());
    }

    /// Logs what the prices say of `item`.
    fn log_price(&self, item: &Item) {
        let names = self.item_names.as_ref();
        if item.rarity() == Rarity::Magic
            && let Some(base_type) =
                names.and_then(|names| names.magic_base_type(item.language(), item.base_type()))
        {
            log::info!("Base type of the magic item: {}", logging::plain(base_type));
        }
        match self.fixed_price(item).map(|(price, _)| price) {
            Ok(FixedPrice::Currency(currency)) => {
                log::info!(
                    "Price of {}: {:.2} ex",
                    logging::plain(&currency.name),
                    currency.price.exalted
                );
            }
            Ok(FixedPrice::Unique(FoundUnique::Known(unique))) => {
                log::info!(
                    "Price of {}: {:.2} ex",
                    logging::plain(&unique.name),
                    unique.price.exalted
                );
            }
            Ok(FixedPrice::Unique(FoundUnique::OneOf(candidates))) => {
                let with_price = candidates.iter().filter(|unique| unique.price.is_some());
                log::info!(
                    "An unidentified unique, one of {} uniques ({} priced)",
                    candidates.len(),
                    with_price.count()
                );
            }
            Err(NoFixedPrice::NotPriced) => log::info!("No price found for this item"),
            Err(NoFixedPrice::PricesUnknown) => log::info!("No price yet: the prices aren't known"),
            Err(NoFixedPrice::NamesUnknown) => {
                log::info!("No price yet: the item names of the trade site aren't known");
            }
            Err(NoFixedPrice::NotFixedName) => {}
        }
    }

    /// The fixed price of `item` among the prices of the league shown known so far, with the
    /// rates of the currencies of these prices.
    pub fn fixed_price(&self, item: &Item) -> Result<(FixedPrice<'_>, Rates), NoFixedPrice> {
        let prices = self.league_prices().map(|prices| &prices.list);
        let price = fixed::price_of(item, prices, self.item_names.as_ref())?;
        // A price comes from the prices, which have their rates.
        let rates = prices.ok_or(NoFixedPrice::PricesUnknown)?.rates;
        Ok((price, rates))
    }

    /// The price of `currency`, an item of the currency exchange, with what its block tells of the
    /// prices of the league shown, those it comes from.
    #[must_use]
    pub fn snapshot(&self, currency: &CurrencyPrice) -> Option<CurrencySnapshot> {
        let prices = self.league_prices()?;
        Some(CurrencySnapshot::of(currency, &prices.list))
    }

    /// The price of the currency `exchange_id` now, in the league shown; none before its prices, nor
    /// when nobody exchanged it lately.
    #[must_use]
    pub fn currency_snapshot(&self, exchange_id: &str) -> Option<CurrencySnapshot> {
        self.snapshot(self.league_prices()?.list.currency(exchange_id)?)
    }

    /// The search of the offers of the currency `exchange_id` in the league shown, without an item
    /// copied: that of an item copied which is this currency ([`ItemTrade::search`]). None before
    /// its price, nor for one that can't be searched.
    #[must_use]
    pub fn currency_search(&self, exchange_id: &str) -> Option<Search> {
        self.league_prices()?.currency_search(exchange_id)
    }

    /// Whether the prices of the league shown are those of an item copied at `copied_at`: complete,
    /// and not already due for new ones at the copy ([`market::REFRESH`]).
    #[must_use]
    pub fn has_prices_of_a_copy(&self, copied_at: SystemTime) -> bool {
        self.complete_prices()
            .is_some_and(|prices| prices.age(copied_at) <= market::REFRESH)
    }

    /// What the currencies are worth with the prices of the league shown, once known.
    #[must_use]
    pub fn worth(&self) -> Option<Worth<'_>> {
        self.league_prices().map(|prices| Worth::of(&prices.list))
    }

    /// What the trade site can do with `item` in the league shown, its target worked out once
    /// for the questions the window asks of it at each frame.
    #[must_use]
    pub fn trade<'a>(&'a self, item: &'a Item) -> ItemTrade<'a> {
        ItemTrade::new(
            item,
            self.league.as_ref(),
            self.league_prices(),
            self.item_names.as_ref(),
        )
    }

    /// Whether some prices of the league shown are known, complete or still downloading.
    #[must_use]
    pub fn has_prices(&self) -> bool {
        self.league_prices().is_some()
    }

    /// The prices of the league shown, complete or still downloading.
    fn league_prices(&self) -> Option<&LeaguePrices> {
        self.prices
            .as_ref()
            .filter(|prices| is_of_league(&prices.list, self.league.as_ref()))
    }

    /// The prices of the league shown, once they are complete.
    #[must_use]
    pub fn complete_prices(&self) -> Option<&PriceList> {
        self.league_prices()
            .filter(|prices| prices.downloading.is_none())
            .map(|prices| &prices.list)
    }

    /// The state of the prices of the league shown, at `now`.
    #[must_use]
    pub fn prices_state(&self, now: SystemTime) -> PricesState {
        // A failed download of another league says nothing of this one. The prices are read only
        // after the leagues: a failure of the prices is newer than the leagues read.
        let prices_failure = self
            .prices_failure
            .as_ref()
            .filter(|(league, _)| self.league.as_ref() == Some(league))
            .map(|&(_, failure)| failure);
        let failure = prices_failure.or(self.leagues_failure);
        match (self.league_prices(), failure) {
            (
                Some(LeaguePrices {
                    list,
                    downloading: None,
                }),
                failure,
            ) => PricesState::Known {
                age: list.age(now),
                failure,
            },
            (_, Some(failure)) => PricesState::Unavailable(failure),
            (prices, None) => PricesState::Downloading {
                progress: prices.and_then(|prices| prices.downloading).unwrap_or(0.0),
            },
        }
    }

    /// The new league offered to a player on a permanent league.
    #[must_use]
    pub fn new_league(&self) -> Option<&League> {
        self.new_league.as_ref()
    }

    /// Whether the clipboard can be read, as its watcher last told.
    #[must_use]
    pub fn is_clipboard_readable(&self) -> bool {
        self.is_clipboard_readable
    }
}

#[cfg(test)]
mod tests;
