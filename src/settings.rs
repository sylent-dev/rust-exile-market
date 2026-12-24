//! The settings of the player, and the file that keeps them between the launches.
//!
//! They are saved in `settings.toml`, in the configuration directory of the user, as soon as
//! they change. The size and the position of the window are kept by eframe, in `window.ron`
//! next to it.

use std::error::Error;
use std::fs;
use std::io;
use std::mem;
use std::path::{Path, PathBuf};

use egui::WindowLevel;
use serde::{Deserialize, Serialize};

use crate::files;
use crate::hotkey::Shortcut;
use crate::language::Language;
use crate::league::League;
use crate::logging;
use crate::overlay::Closing;
use crate::trade::query::Sellers;
use crate::update::{ClosedUpdate, LeagueOfTheMoment, Release};

/// The file of the settings, in the configuration directory.
const FILE_NAME: &str = "settings.toml";
/// The longest file of the settings read: they weighed 239 bytes on 2026-11-21.
const MAX_BYTES: u64 = 64 * 1024;
/// The file of the size and the position of the window, written by eframe next to the settings.
const WINDOW_FILE_NAME: &str = "window.ron";
/// Where a settings file that isn't TOML, or longer than the settings can be, is moved before
/// the default settings replace it.
const INVALID_FILE_NAME: &str = "settings.invalid.toml";

/// The language chosen for the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LanguageSetting {
    /// The language of the system, when the interface has it.
    #[default]
    System,
    English,
    French,
}

impl LanguageSetting {
    /// Every choice, in the order of the settings panel.
    pub const ALL: [Self; 3] = [Self::System, Self::English, Self::French];

    /// The language of the interface.
    #[must_use]
    pub fn language(self) -> Language {
        match self {
            Self::System => Language::of_system(),
            Self::English => Language::English,
            Self::French => Language::French,
        }
    }
}

/// Whether the pseudo totals of a rare or magic item are among its filters (`specs.md`,
/// Settings): shown by default, so that nothing changes for whoever leaves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PseudoTotals {
    #[default]
    Shown,
    /// Neither shown nor searched: the lines a total would count start as when none counts them.
    Hidden,
}

/// The share of the values of a rare, magic or normal item and of a jewel its filters start at
/// (`specs.md`, Settings, Filters start at): one of [`Self::ALL`], written in the file as a whole
/// number of per cent; 90 % by default, the rule before the setting, and for a number of the
/// file that isn't among them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct FilterStart(u8);

impl FilterStart {
    /// Every share, in the order of the settings panel: from 70 % to 100 % in steps of 5 %
    /// (owner, 2026-12-14).
    pub const ALL: [Self; 7] = [
        Self(70),
        Self(75),
        Self(80),
        Self(85),
        Self(90),
        Self(95),
        Self(100),
    ];

    /// Its place in [`Self::ALL`], from 0 for 70 % to 6 for 100 %.
    #[must_use]
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|&start| start == self)
            .expect("a share is built from one of `ALL` only")
    }

    /// The share in per cent: `90`.
    #[must_use]
    pub fn percent(self) -> u8 {
        self.0
    }

    /// The filters start at the values of the item themselves: 100 %.
    #[must_use]
    pub fn is_exact(self) -> bool {
        self.0 == 100
    }

    /// What a filter leaves below the value of the item for a minimum, above it for a maximum,
    /// as a fraction of that value: `0.1` at 90 %, none at 100 %.
    #[must_use]
    pub fn margin(self) -> f64 {
        f64::from(100 - self.0) / 100.0
    }
}

impl Default for FilterStart {
    fn default() -> Self {
        Self(90)
    }
}

impl TryFrom<u8> for FilterStart {
    type Error = String;

    fn try_from(percent: u8) -> Result<Self, Self::Error> {
        Self::ALL
            .into_iter()
            .find(|start| start.0 == percent)
            .ok_or_else(|| format!("{percent} % isn't one of the shares"))
    }
}

impl From<FilterStart> for u8 {
    fn from(start: FilterStart) -> Self {
        start.0
    }
}

/// The tiers of the modifiers of a rare item that start checked (`specs.md`, Settings, Check the
/// modifiers of a rare item): none by default, the rule before the setting, or the best ones.
/// Written in the file as the worst tier checked, which is how many of the best are, 0 for none;
/// a number of the file that isn't among them takes none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum CheckedTiers {
    /// Every modifier of a rare item starts unchecked.
    #[default]
    None,
    Tier1,
    Tiers1And2,
    Tiers1To3,
}

impl CheckedTiers {
    /// Every choice, in the order of the settings panel (owner, 2026-12-24: the tiers stop at
    /// 3, past which half of the rare test items started with four stat filters or more, by the
    /// measure of that day in `specs.md`, Rare and magic items; a test of the stat rows records
    /// what each choice checks with the rule as it is written).
    pub const ALL: [Self; 4] = [Self::None, Self::Tier1, Self::Tiers1And2, Self::Tiers1To3];

    /// How many of the best tiers start checked, which is the worst of them: 0 for none.
    #[must_use]
    pub fn count(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Tier1 => 1,
            Self::Tiers1And2 => 2,
            Self::Tiers1To3 => 3,
        }
    }

    /// Its place in [`Self::ALL`], from 0 for none to 3 for the tiers 1 to 3.
    #[must_use]
    pub fn index(self) -> usize {
        usize::from(self.count())
    }

    /// Whether a modifier of `tier` starts checked, 1 being the best tier.
    #[must_use]
    pub fn holds(self, tier: u32) -> bool {
        (1..=u32::from(self.count())).contains(&tier)
    }
}

impl TryFrom<u8> for CheckedTiers {
    type Error = String;

    fn try_from(count: u8) -> Result<Self, Self::Error> {
        Self::ALL
            .into_iter()
            .find(|tiers| tiers.count() == count)
            .ok_or_else(|| format!("{count} isn't a number of tiers checked"))
    }
}

impl From<CheckedTiers> for u8 {
    fn from(tiers: CheckedTiers) -> Self {
        tiers.count()
    }
}

/// The settings that shape the filters of an item, read at each frame by its stats and by its
/// search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FilterSettings {
    pub pseudo_totals: PseudoTotals,
    /// The tiers of the modifiers of a rare item that start checked.
    pub checked_tiers: CheckedTiers,
    /// The share of the values of the item its filters start at.
    pub start: FilterStart,
}

/// The price-check hotkey (`specs.md`, Settings): on, searching, and its window closed when the
/// pointer moves away by default, so that a file written before any of them existed takes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeySetting {
    /// Whether the hotkey copies in the game; off, its key is left to the game and to the other
    /// applications.
    #[serde(deserialize_with = "or_on")]
    pub on: bool,
    /// Its keys, written joined (`keys = "Alt+D"`): Ctrl+D by default, and for keys that can't be
    /// read or can't be the hotkey, written to the log, so that the other settings still read.
    #[serde(
        serialize_with = "serialize_shortcut",
        deserialize_with = "deserialize_shortcut"
    )]
    pub keys: Shortcut,
    /// Whether it starts the first search of an item to estimate it copies (`specs.md`, The
    /// first search started by the hotkey); off, a search runs on a click only.
    #[serde(deserialize_with = "or_searching")]
    pub searches: bool,
    /// Whether the window over the game closes when the pointer moves away (`specs.md`, Closing
    /// by moving away); off, it stays until a click outside it. Named after the cursor, the
    /// word of the interface, as its key of the settings file; the code says pointer for what
    /// the system reads.
    #[serde(deserialize_with = "or_closing")]
    pub closes_when_cursor_moves_away: bool,
}

impl Default for HotkeySetting {
    fn default() -> Self {
        Self {
            on: true,
            keys: Shortcut::default(),
            searches: true,
            closes_when_cursor_moves_away: true,
        }
    }
}

/// Writes the keys of the hotkey joined (`Alt+D`).
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "the signature serde asks for"
)]
fn serialize_shortcut<S: serde::Serializer>(
    shortcut: &Shortcut,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_str(shortcut)
}

/// The keys of the file, or Ctrl+D when they can't be the hotkey, or aren't text (`keys = 5`).
fn deserialize_shortcut<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Shortcut, D::Error> {
    /// The hotkey as the file holds it: a text, or any other value, which is ignored.
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Keys {
        Text(String),
        Other(serde::de::IgnoredAny),
    }

    let shortcut = Shortcut::default();
    Ok(match Keys::deserialize(deserializer)? {
        Keys::Text(text) => text.parse().unwrap_or_else(|error| {
            log::warn!("The hotkey \"{text}\" can't be used ({error}): {shortcut} instead");
            shortcut
        }),
        Keys::Other(_) => {
            log::warn!("The hotkey of the settings isn't text: {shortcut} instead");
            shortcut
        }
    })
}

/// The value of the key `key` of the file, or its default when this version can't read it
/// (`language = "german"`, written by a later version or by hand), so that the other settings
/// still read: a file read as a whole lost them all for one value.
fn or_else<'de, D, T>(
    deserializer: D,
    key: &str,
    default: impl FnOnce() -> T,
) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = toml::Value::deserialize(deserializer)?;
    Ok(value.try_into().unwrap_or_else(|error: toml::de::Error| {
        log::warn!(
            "The setting `{key}` can't be read ({}): its default instead",
            logging::plain(error.message())
        );
        default()
    }))
}

/// A function for `deserialize_with` that reads the key `$key` with [`or_else`] and its
/// default: serde gives such a function no argument, so each key has its own, to be named in
/// the log.
macro_rules! or_default {
    ($name:ident, $key:literal) => {
        fn $name<'de, D, T>(deserializer: D) -> Result<T, D::Error>
        where
            D: serde::Deserializer<'de>,
            T: serde::de::DeserializeOwned + Default,
        {
            or_else(deserializer, $key, T::default)
        }
    };
}

or_default!(language_or_default, "language");
or_default!(always_on_top_or_default, "always_on_top");
or_default!(close_with_game_or_default, "close_with_game");
or_default!(hotkey_or_default, "hotkey");
or_default!(pseudo_totals_or_default, "pseudo_totals");
or_default!(sellers_or_default, "sellers");
or_default!(checked_tiers_or_default, "checked_tiers");
or_default!(filter_start_or_default, "filter_start");
or_default!(league_or_default, "league");
or_default!(closed_new_leagues_or_default, "closed_new_leagues");
or_default!(closed_update_or_default, "closed_update");

/// Whether the hotkey is on: on when the file doesn't say it readably.
fn or_on<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    or_else(deserializer, "hotkey.on", || HotkeySetting::default().on)
}

/// Whether the hotkey searches: it does when the file doesn't say it readably.
fn or_searching<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    or_else(deserializer, "hotkey.searches", || {
        HotkeySetting::default().searches
    })
}

/// Whether the window over the game closes when the pointer moves away: it does when the file
/// doesn't say it readably.
fn or_closing<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    or_else(deserializer, "hotkey.closes_when_cursor_moves_away", || {
        HotkeySetting::default().closes_when_cursor_moves_away
    })
}

/// A change the player makes in the settings panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingChange {
    Language(LanguageSetting),
    AlwaysOnTop(bool),
    CloseWithGame(bool),
    /// The price-check hotkey turned on or off.
    HotkeyOn(bool),
    /// The keys of the price-check hotkey chosen.
    HotkeyKeys(Shortcut),
    /// The first search of an item to estimate started by the hotkey, or left to a click.
    HotkeySearches(bool),
    /// The window over the game closed when the pointer moves away, or on a click outside it.
    ClosesWhenCursorMovesAway(bool),
    PseudoTotals(PseudoTotals),
    Sellers(Sellers),
    CheckedTiers(CheckedTiers),
    FilterStart(FilterStart),
}

/// The settings of the player. A missing value takes its default, so that a file written by
/// an older version still reads; so does a value this version can't read ([`or_else`]),
/// and a value it doesn't know is ignored, so that a file written by a later version reads
/// too.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(deserialize_with = "language_or_default")]
    language: LanguageSetting,
    #[serde(deserialize_with = "always_on_top_or_default")]
    always_on_top: bool,
    #[serde(deserialize_with = "close_with_game_or_default")]
    close_with_game: bool,
    #[serde(deserialize_with = "hotkey_or_default")]
    hotkey: HotkeySetting,
    #[serde(deserialize_with = "pseudo_totals_or_default")]
    pseudo_totals: PseudoTotals,
    #[serde(deserialize_with = "sellers_or_default")]
    sellers: Sellers,
    #[serde(deserialize_with = "checked_tiers_or_default")]
    checked_tiers: CheckedTiers,
    #[serde(deserialize_with = "filter_start_or_default")]
    filter_start: FilterStart,
    /// The chosen league; none until the player or the default chooses one.
    #[serde(deserialize_with = "league_or_default")]
    league: Option<League>,
    /// The new leagues whose bubble the player closed, or answered by choosing a league.
    #[serde(deserialize_with = "closed_new_leagues_or_default")]
    closed_new_leagues: Vec<League>,
    /// The last update whose bubble the player closed, and the league of the moment then.
    #[serde(deserialize_with = "closed_update_or_default")]
    closed_update: Option<ClosedUpdate>,
}

impl Settings {
    /// The language chosen for the interface.
    #[must_use]
    pub fn language(&self) -> LanguageSetting {
        self.language
    }

    /// Whether the window stays above the other windows.
    #[must_use]
    pub fn always_on_top(&self) -> bool {
        self.always_on_top
    }

    /// Whether the application quits when Path of Exile 2, seen running, closes.
    #[must_use]
    pub fn close_with_game(&self) -> bool {
        self.close_with_game
    }

    /// The price-check hotkey: on or off, its keys, whether it searches, and whether its window
    /// closes when the pointer moves away.
    #[must_use]
    pub fn hotkey(&self) -> HotkeySetting {
        self.hotkey
    }

    /// Whether the price-check hotkey starts by itself the first search of the items it will
    /// copy: where the application works with the game, turned on, with its setting.
    #[must_use]
    pub fn hotkey_searches(&self) -> bool {
        crate::WORKS_WITH_THE_GAME && self.hotkey.on && self.hotkey.searches
    }

    /// What closes the window over the game that opens: the pointer moving away, with its
    /// setting, or a click outside it.
    #[must_use]
    pub fn overlay_closing(&self) -> Closing {
        if self.hotkey.closes_when_cursor_moves_away {
            Closing::ByMovingAway
        } else {
            Closing::OnClick
        }
    }

    /// Whether the pseudo totals are among the filters of a rare or magic item.
    #[must_use]
    pub fn pseudo_totals(&self) -> PseudoTotals {
        self.pseudo_totals
    }

    /// The sellers whose offers the searches of items ask for.
    #[must_use]
    pub fn sellers(&self) -> Sellers {
        self.sellers
    }

    /// The settings that shape the filters of an item: its pseudo totals shown or hidden, the
    /// tiers of a rare checked at first, and the share of its values they start at.
    #[must_use]
    pub fn filter_settings(&self) -> FilterSettings {
        FilterSettings {
            pseudo_totals: self.pseudo_totals,
            checked_tiers: self.checked_tiers,
            start: self.filter_start,
        }
    }

    /// The league chosen at the last session, if any.
    #[must_use]
    pub fn league(&self) -> Option<League> {
        self.league.clone()
    }

    /// Keeps `league` as the chosen one; `false` when it already was.
    pub fn set_league(&mut self, league: &League) -> bool {
        if self.league.as_ref() == Some(league) {
            return false;
        }
        self.league = Some(league.clone());
        true
    }

    /// The new leagues whose bubble the player closed, or answered by choosing a league.
    #[must_use]
    pub fn closed_new_leagues(&self) -> &[League] {
        &self.closed_new_leagues
    }

    /// Remembers that the player closed the bubble of `league`; `false` when it already was.
    pub fn close_new_league(&mut self, league: &League) -> bool {
        if self.closed_new_leagues.contains(league) {
            return false;
        }
        self.closed_new_leagues.push(league.clone());
        true
    }

    /// The last update whose bubble the player closed.
    #[must_use]
    pub fn closed_update(&self) -> Option<&ClosedUpdate> {
        self.closed_update.as_ref()
    }

    /// Closes the bubble of `release` during `league`, the league of the moment; whether it
    /// changed.
    pub fn close_update(&mut self, release: &Release, league: LeagueOfTheMoment) -> bool {
        let closed = Some(ClosedUpdate::new(release, league));
        if self.closed_update == closed {
            return false;
        }
        self.closed_update = closed;
        true
    }

    /// Gives `league`, the league of the moment once known, to the update closed before the
    /// leagues were known; whether it changed.
    pub fn settle_closed_update(&mut self, league: LeagueOfTheMoment) -> bool {
        self.closed_update
            .as_mut()
            .is_some_and(|closed| closed.settle(league))
    }

    /// The level of the window: above the other windows when it is always on top.
    #[must_use]
    pub fn window_level(&self) -> WindowLevel {
        if self.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        }
    }

    /// Applies `change`; `false` when the setting already had this value.
    pub fn apply(&mut self, change: SettingChange) -> bool {
        match change {
            SettingChange::Language(language) => {
                mem::replace(&mut self.language, language) != language
            }
            SettingChange::AlwaysOnTop(always_on_top) => {
                mem::replace(&mut self.always_on_top, always_on_top) != always_on_top
            }
            SettingChange::CloseWithGame(close) => {
                mem::replace(&mut self.close_with_game, close) != close
            }
            SettingChange::HotkeyOn(on) => mem::replace(&mut self.hotkey.on, on) != on,
            SettingChange::HotkeyKeys(keys) => mem::replace(&mut self.hotkey.keys, keys) != keys,
            SettingChange::HotkeySearches(searches) => {
                mem::replace(&mut self.hotkey.searches, searches) != searches
            }
            SettingChange::ClosesWhenCursorMovesAway(closes) => {
                mem::replace(&mut self.hotkey.closes_when_cursor_moves_away, closes) != closes
            }
            SettingChange::PseudoTotals(pseudo_totals) => {
                mem::replace(&mut self.pseudo_totals, pseudo_totals) != pseudo_totals
            }
            SettingChange::Sellers(sellers) => mem::replace(&mut self.sellers, sellers) != sellers,
            SettingChange::CheckedTiers(tiers) => {
                mem::replace(&mut self.checked_tiers, tiers) != tiers
            }
            SettingChange::FilterStart(start) => {
                mem::replace(&mut self.filter_start, start) != start
            }
        }
    }
}

/// The file of the settings.
pub struct SettingsFile {
    /// `None` without a configuration directory: the settings then last only one session.
    directory: Option<PathBuf>,
}

impl SettingsFile {
    /// The file in the configuration directory of the user.
    #[must_use]
    pub fn in_config_directory() -> Self {
        Self {
            directory: config_directory(),
        }
    }

    /// The file where eframe keeps the size and the position of the window, next to the
    /// settings.
    #[must_use]
    pub fn window_file(&self) -> Option<PathBuf> {
        self.directory
            .as_ref()
            .map(|directory| directory.join(WINDOW_FILE_NAME))
    }

    /// The settings of the file, or the default ones when it is missing or can't be read:
    /// the next change then writes it again. A file that isn't TOML, or longer than the
    /// settings can be, is first moved aside (`settings.invalid.toml`): the default league is
    /// saved a few seconds after the launch, which replaced it before the player could see
    /// what was wrong in it.
    #[must_use]
    pub fn load(&self) -> Settings {
        let Some(directory) = &self.directory else {
            log::warn!("No configuration directory: the settings won't be saved");
            return Settings::default();
        };
        let path = directory.join(FILE_NAME);
        log::info!("Settings file: {}", logging::without_home(&path).display());
        match read(&path) {
            Ok(Some(settings)) => {
                log::info!("Settings: {settings:?}");
                settings
            }
            Ok(None) => {
                log::info!("No settings file yet: the default settings are used");
                Settings::default()
            }
            Err(error) => {
                log::warn!(
                    "{} can't be read, the default settings are used: {error}",
                    logging::without_home(&path).display()
                );
                let isnt_settings = matches!(
                    error.kind(),
                    io::ErrorKind::InvalidData | io::ErrorKind::FileTooLarge
                );
                if isnt_settings {
                    set_aside(directory, &path);
                }
                Settings::default()
            }
        }
    }

    /// The settings as the file holds them, read without a log and without setting a broken
    /// file aside: for a launch while the application already runs, which leaves its files to
    /// it. The default settings when the file can't be read.
    #[must_use]
    pub fn peek(&self) -> Settings {
        self.directory
            .as_ref()
            .and_then(|directory| read(&directory.join(FILE_NAME)).ok().flatten())
            .unwrap_or_default()
    }

    /// Writes `settings` to the file. A failure is logged: the settings still apply to this
    /// session.
    pub fn save(&self, settings: &Settings) {
        let Some(directory) = &self.directory else {
            return;
        };
        match write(directory, settings) {
            Ok(()) => log::info!("Settings saved: {settings:?}"),
            Err(error) => log::warn!(
                "The settings couldn't be saved in {}: {error}",
                logging::without_home(directory).display()
            ),
        }
    }
}

/// The configuration directory of the application; none when the system gives no home
/// directory.
fn config_directory() -> Option<PathBuf> {
    files::project_directories().map(|directories| directories.config_dir().to_path_buf())
}

/// The settings of the file at `path`; `None` when there is no file. Read as the files of
/// the cache are ([`files::read_bounded`]): what has taken its place can't hold the launch.
fn read(path: &Path) -> io::Result<Option<Settings>> {
    let Some(bytes) = files::read_bounded(path, MAX_BYTES)? else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes).map_err(invalid)?;
    toml::from_str(&text).map(Some).map_err(invalid)
}

/// The error of a file that isn't the TOML of the settings: one of the two kinds that set it
/// aside ([`SettingsFile::load`]).
fn invalid(error: impl Into<Box<dyn Error + Send + Sync>>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error)
}

/// Moves the file at `path`, which isn't the settings, next to itself, in place of the one moved
/// there before; a failure is logged, and the file is then replaced at the next change.
fn set_aside(directory: &Path, path: &Path) {
    let aside = directory.join(INVALID_FILE_NAME);
    match fs::rename(path, &aside) {
        Ok(()) => log::warn!("It is kept as {}", logging::without_home(&aside).display()),
        Err(error) => log::warn!("It couldn't be kept aside: {error}"),
    }
}

/// Writes `settings` to the file of `directory`, atomically.
fn write(directory: &Path, settings: &Settings) -> io::Result<()> {
    let text = toml::to_string(settings).map_err(io::Error::other)?;
    files::write_atomically(directory, FILE_NAME, text.as_bytes())
}

#[cfg(test)]
mod tests;
