//! The last downloaded prices of each league, in the cache directory of the user: the prices
//! show at once at startup, and while the price database can't be reached.

use std::path::PathBuf;

use crate::files;
use crate::league::League;
use crate::logging;
use crate::price::PriceList;

/// Changed with the shape of [`PriceList`]: a file of another version is downloaded again.
const VERSION: u32 = 7;
/// The longest file read: the prices of a league weigh about 560 KB with the quantities of the
/// days (worked out on those of 2026-12-29).
const MAX_BYTES: u64 = 8 * 1024 * 1024;

/// The files of the cache.
pub struct PriceCache {
    /// `None` without a cache directory: the prices are then downloaded at each launch.
    directory: Option<PathBuf>,
}

impl PriceCache {
    /// The cache in the cache directory of the user.
    #[must_use]
    pub fn in_cache_directory() -> Self {
        let directory = files::cache_directory();
        if directory.is_none() {
            log::warn!("No cache directory: the prices will be downloaded at each launch");
        }
        Self { directory }
    }

    /// The cache in `directory`, for the tests.
    #[cfg(test)]
    pub fn in_directory(directory: PathBuf) -> Self {
        Self {
            directory: Some(directory),
        }
    }

    /// The prices of `league` downloaded last, if the cache has them. Those of a file changed by
    /// hand or damaged are left: the prices are divided by one another.
    #[must_use]
    pub fn load(&self, league: &League) -> Option<PriceList> {
        let path = self.directory.as_ref()?.join(file_name(league));
        match files::read_versioned_json::<PriceList>(&path, VERSION, MAX_BYTES) {
            Ok(Some(prices)) if prices.league != *league => None,
            Ok(Some(prices)) if prices.is_sound() => Some(prices),
            Ok(Some(_)) => {
                log::info!(
                    "{} has a price that isn't one, the prices will be downloaded again",
                    logging::without_home(&path).display()
                );
                None
            }
            Ok(None) => None,
            Err(error) => {
                log::info!(
                    "{} can't be read, the prices will be downloaded again: {error}",
                    logging::without_home(&path).display()
                );
                None
            }
        }
    }

    /// Keeps `prices` for the next launches. A failure is logged: the prices still show in
    /// this session.
    pub fn save(&self, prices: &PriceList) {
        let Some(directory) = &self.directory else {
            return;
        };
        let name = file_name(&prices.league);
        if let Err(error) = files::write_versioned_json(directory, &name, VERSION, prices) {
            log::warn!(
                "The prices couldn't be saved in {}: {error}",
                logging::without_home(directory).display()
            );
        }
    }
}

/// The file of the prices of `league`: its id, with only letters, digits and `-` (e.g.
/// `prices-HC-Forbidden-Rites.json`), valid on every system.
fn file_name(league: &League) -> String {
    let id: String = league
        .id()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect();
    format!("prices-{id}.json")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::TestDirectory;
    use crate::game_data::UniqueModifiers;
    use crate::price::fixtures::history;
    use crate::price::{CurrencyPrice, Price, Rates, UniquePrice};
    use std::fs;
    use std::time::{Duration, SystemTime};

    fn prices(league: &str) -> PriceList {
        PriceList {
            league: League::new(league),
            updated: SystemTime::UNIX_EPOCH + Duration::from_secs(1_761_400_000),
            rates: Rates {
                chaos: 75.4,
                divine: 754.0,
            },
            uniques: vec![UniquePrice {
                name: "Soul Tether".to_owned(),
                base_type: "Long Belt".to_owned(),
                price: Price {
                    exalted: 12.0,
                    quantity: 40,
                    history: None,
                },
                modifiers: UniqueModifiers {
                    implicit: vec!["(15-20)% increased Charm Effect Duration".to_owned()],
                    explicit: vec![
                        "You lose (5-5)% of maximum Energy Shield per second".to_owned(),
                    ],
                },
            }],
            currencies: vec![CurrencyPrice {
                name: "Divine Orb".to_owned(),
                exchange_id: "divine".to_owned(),
                price: Price {
                    exalted: 754.0,
                    quantity: 3000,
                    history: history(&[Some(750.0), None, Some(748.5)]),
                },
            }],
        }
    }

    #[test]
    fn saved_prices_load_back_for_their_league_only() {
        let directory = TestDirectory::new("price-cache");
        let cache = PriceCache::in_directory(directory.0.clone());

        cache.save(&prices("HC Forbidden Rites"));

        assert_eq!(
            cache.load(&League::new("HC Forbidden Rites")),
            Some(prices("HC Forbidden Rites"))
        );
        assert_eq!(cache.load(&League::new("Forbidden Rites")), None);
    }

    #[test]
    fn a_file_of_another_version_or_unreadable_is_ignored() {
        let directory = TestDirectory::new("price-cache-version");
        let cache = PriceCache::in_directory(directory.0.clone());
        let league = League::new("Standard");
        fs::create_dir_all(&directory.0).unwrap();

        fs::write(directory.0.join(file_name(&league)), r#"{"version": 0}"#).unwrap();
        assert_eq!(cache.load(&league), None);

        fs::write(directory.0.join(file_name(&league)), "{").unwrap();
        assert_eq!(cache.load(&league), None);
    }

    /// A file changed by hand or damaged.
    #[test]
    fn a_file_with_a_price_that_isnt_one_is_downloaded_again() {
        let directory = TestDirectory::new("price-cache-zero");
        let cache = PriceCache::in_directory(directory.0.clone());
        let league = League::new("Standard");
        let loads = |change: fn(&mut PriceList)| {
            let mut prices = prices("Standard");
            change(&mut prices);
            cache.save(&prices);
            cache.load(&league).is_some()
        };

        assert!(loads(|_| ()));
        assert!(!loads(|prices| prices.rates.chaos = 0.0));
        assert!(!loads(|prices| prices.rates.divine = -1.0));
        assert!(!loads(|prices| prices.uniques[0].price.exalted = 0.0));
        assert!(!loads(|prices| prices.currencies[0].price.exalted = 0.0));
        assert!(!loads(|prices| {
            prices.currencies[0].price.history = history(&[Some(750.0), Some(0.0)]);
        }));
    }

    #[test]
    fn the_file_name_keeps_only_letters_and_digits() {
        assert_eq!(
            file_name(&League::new("HC Forbidden Rites")),
            "prices-HC-Forbidden-Rites.json"
        );
    }
}
