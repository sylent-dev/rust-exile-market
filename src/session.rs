//! What the window shows, built from what happened: the state of the application, without
//! the interface.

use std::time::{Duration, SystemTime};

use crate::clipboard::ClipboardEvent;
use crate::game_data::TradeStats;
use crate::item::{Item, Rarity};
use crate::item_names::ItemNames;
use crate::language::PerLanguage;
use crate::league::{League, Leagues};
use crate::logging;
use crate::market::{self, Failure, MarketEvent, Source};
use crate::price::currency_snapshot::CurrencySnapshot;
use crate::price::estimate::Worth;
use crate::price::fixed::{self, FixedPrice, FoundUnique, NoFixedPrice};
use crate::price::{CurrencyPrice, PriceList, Rates};

mod item_trade;
mod line_notes;
mod shown_item;

pub use item_trade::ItemTrade;
use shown_item::ServiceData;
pub use shown_item::ShownItem;

/// `prices` are those of `league`, the league shown.
fn is_of_league(prices: &PriceList, league: Option<&League>) -> bool {
    league == Some(&prices.league)
}

/// `prices` if they are those of `league`, the league shown: the borrows of the fields of the
/// session, apart, let it read them while it changes the item shown.
fn shown_prices<'a>(
    prices: Option<&'a LeaguePrices>,
    league: Option<&League>,
) -> Option<&'a LeaguePrices> {
    prices.filter(|prices| is_of_league(&prices.list, league))
}

/// What the window shows of the leagues, the prices, the names of the trade site and the
/// item copied, built from the events of the threads.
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
    /// Shown until another item is copied.
    item: Option<ShownItem>,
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
            item: None,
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
        // A unique copied from the in-game trade takes its ranges from them; the shape of its
        // modifiers never changes.
        if let Some(shown) = &mut self.item
            && shown.parsed().is_ok_and(Item::has_rolls_from_prices)
        {
            shown.read_lines(ServiceData::new(
                self.trade_stats.as_ref(),
                self.item_names.as_ref(),
                self.prices.as_ref(),
                self.league.as_ref(),
            ));
        }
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

    /// Takes in the names of the items given by the trade site. True when the modifiers of the
    /// item shown changed shape, read again with them: the filters the player changed on its
    /// lines no longer fall on the same lines.
    #[must_use]
    pub fn apply_item_names(&mut self, mut names: ItemNames) -> bool {
        // The names are already in the cache, with their templates.
        let PerLanguage { english, french } = names.take_stat_templates();
        self.trade_stats = Some(TradeStats::new(&english, &french));
        self.item_names = Some(names);
        // An item copied before them may have a line only the trade site knows, or be a
        // magic item whose base type they tell.
        let service_data = ServiceData::new(
            self.trade_stats.as_ref(),
            self.item_names.as_ref(),
            self.prices.as_ref(),
            self.league.as_ref(),
        );
        self.item
            .as_mut()
            .is_some_and(|shown| shown.read_lines(service_data))
    }

    /// Takes in what the clipboard watcher sent: the item copied, read with what the services
    /// gave so far, or a change of readability.
    pub fn apply(&mut self, event: ClipboardEvent) {
        match event {
            ClipboardEvent::Copied { item: copied, .. } => {
                let service_data = ServiceData::new(
                    self.trade_stats.as_ref(),
                    self.item_names.as_ref(),
                    self.prices.as_ref(),
                    self.league.as_ref(),
                );
                let shown = ShownItem::new(&copied, service_data);
                if let Ok(item) = shown.parsed() {
                    self.log_price(item);
                    line_notes::write_to_log(item, self.trade_stats.as_ref());
                }
                self.item = Some(shown);
            }
            ClipboardEvent::Unreadable => self.is_clipboard_readable = false,
            ClipboardEvent::Readable => self.is_clipboard_readable = true,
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

    /// Logs what the prices say of `item` when it is copied.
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

    /// Whether the prices of the league shown are those of an item copied at `copied_at`: complete,
    /// and not already due for new ones at the copy ([`market::REFRESH`]).
    #[must_use]
    pub fn has_prices_of_a_copy(&self, copied_at: SystemTime) -> bool {
        self.league_prices().is_some_and(|prices| {
            prices.downloading.is_none() && prices.list.age(copied_at) <= market::REFRESH
        })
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

    /// The prices of the league shown, complete or still downloading.
    fn league_prices(&self) -> Option<&LeaguePrices> {
        shown_prices(self.prices.as_ref(), self.league.as_ref())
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

    /// The item shown, until another item is copied.
    #[must_use]
    pub fn item(&self) -> Option<&ShownItem> {
        self.item.as_ref()
    }

    /// Whether the clipboard can be read, as its watcher last told.
    #[must_use]
    pub fn is_clipboard_readable(&self) -> bool {
        self.is_clipboard_readable
    }
}

#[cfg(test)]
mod tests;
