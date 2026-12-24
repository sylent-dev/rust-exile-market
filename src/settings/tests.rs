use super::*;
use crate::files::TestDirectory;

impl TestDirectory {
    fn file(&self) -> SettingsFile {
        SettingsFile {
            directory: Some(self.0.clone()),
        }
    }

    fn write(&self, text: &str) {
        fs::create_dir_all(&self.0).unwrap();
        fs::write(self.0.join(FILE_NAME), text).unwrap();
    }
}

fn changed() -> Settings {
    let mut settings = Settings::default();
    settings.apply(SettingChange::Language(LanguageSetting::French));
    settings.apply(SettingChange::AlwaysOnTop(true));
    settings.apply(SettingChange::HotkeyOn(false));
    settings
}

#[test]
fn the_default_settings_follow_the_system_below_the_other_windows() {
    let settings = Settings::default();

    assert_eq!(settings.language(), LanguageSetting::System);
    assert!(!settings.always_on_top());
    assert_eq!(settings.window_level(), WindowLevel::Normal);
}

#[test]
fn close_with_the_game_is_off_by_default_and_saved_once_checked() {
    let directory = TestDirectory::new("close-with-game");
    let mut settings = Settings::default();
    assert!(!settings.close_with_game());

    assert!(settings.apply(SettingChange::CloseWithGame(true)));
    assert!(!settings.apply(SettingChange::CloseWithGame(true)));
    directory.file().save(&settings);

    assert!(directory.file().load().close_with_game());
}

#[test]
fn the_pseudo_totals_are_shown_by_default_and_saved_once_hidden() {
    let directory = TestDirectory::new("pseudo-totals");
    let mut settings = Settings::default();
    assert_eq!(settings.pseudo_totals(), PseudoTotals::Shown);

    assert!(settings.apply(SettingChange::PseudoTotals(PseudoTotals::Hidden)));
    assert!(!settings.apply(SettingChange::PseudoTotals(PseudoTotals::Hidden)));
    directory.file().save(&settings);

    assert_eq!(
        directory.file().load().pseudo_totals(),
        PseudoTotals::Hidden
    );
}

#[test]
fn the_sellers_are_instant_buyout_and_in_person_by_default_and_saved_once_changed() {
    let directory = TestDirectory::new("sellers");
    let mut settings = Settings::default();
    assert_eq!(settings.sellers(), Sellers::InstantBuyoutAndInPerson);

    assert!(settings.apply(SettingChange::Sellers(Sellers::InstantBuyout)));
    assert!(!settings.apply(SettingChange::Sellers(Sellers::InstantBuyout)));
    directory.file().save(&settings);

    assert_eq!(directory.file().load().sellers(), Sellers::InstantBuyout);
}

/// The ids of the file: a variant renamed in the code would bring the choice of every player
/// back to the default, without a word.
#[test]
fn each_choice_of_the_sellers_is_written_with_its_id() {
    let written = Sellers::ALL.map(|sellers| {
        let mut settings = Settings::default();
        settings.apply(SettingChange::Sellers(sellers));
        let text = toml::to_string(&settings).expect("TOML");
        let line = text.lines().find(|line| line.starts_with("sellers = "));
        line.expect("the sellers").to_owned()
    });

    assert_eq!(
        written,
        [
            "sellers = \"instant_buyout_and_in_person\"",
            "sellers = \"instant_buyout\"",
            "sellers = \"in_person\"",
        ]
    );
}

#[test]
fn the_filters_start_at_90_percent_by_default_and_the_share_chosen_is_saved() {
    let directory = TestDirectory::new("filter-start");
    let mut settings = Settings::default();
    assert_eq!(settings.filter_settings().start.percent(), 90);

    let exact = FilterStart::try_from(100).unwrap();
    assert!(settings.apply(SettingChange::FilterStart(exact)));
    assert!(!settings.apply(SettingChange::FilterStart(exact)));
    directory.file().save(&settings);

    assert_eq!(directory.file().load().filter_settings().start, exact);
}

#[test]
fn the_shares_go_from_70_to_100_percent_in_steps_of_5() {
    let percents = FilterStart::ALL.map(FilterStart::percent);

    assert_eq!(percents, [70, 75, 80, 85, 90, 95, 100]);
    assert_eq!(
        FilterStart::ALL.map(FilterStart::index),
        [0, 1, 2, 3, 4, 5, 6]
    );
    assert_eq!(
        FilterStart::try_from(92),
        Err("92 % isn't one of the shares".to_owned())
    );
}

#[test]
fn a_share_leaves_the_rest_of_the_value_as_its_margin() {
    let margins = FilterStart::ALL.map(FilterStart::margin);

    let expected = [0.3, 0.25, 0.2, 0.15, 0.1, 0.05, 0.0];
    for (margin, expected) in margins.into_iter().zip(expected) {
        assert!((margin - expected).abs() < 1e-12, "{margin} for {expected}");
    }
    // The rule before the setting, exactly: the limits of 90 % don't move by a rounding.
    assert_eq!(FilterStart::default().margin().to_bits(), 0.1_f64.to_bits());
}

/// The numbers of the file: a share written otherwise would bring the choice of every player
/// back to 90 %, without a word.
#[test]
fn each_share_is_written_as_its_whole_number_of_per_cent() {
    let written = FilterStart::ALL.map(|start| {
        let mut settings = Settings::default();
        settings.apply(SettingChange::FilterStart(start));
        let text = toml::to_string(&settings).unwrap();
        let line = text
            .lines()
            .find(|line| line.starts_with("filter_start = "));
        line.expect("the share").to_owned()
    });

    assert_eq!(
        written,
        [70, 75, 80, 85, 90, 95, 100].map(|percent| format!("filter_start = {percent}"))
    );
}

#[test]
fn no_tier_of_a_rare_is_checked_by_default_and_the_tiers_chosen_are_saved() {
    let directory = TestDirectory::new("checked-tiers");
    let mut settings = Settings::default();
    assert_eq!(settings.filter_settings().checked_tiers, CheckedTiers::None);

    let best_two = CheckedTiers::Tiers1And2;
    assert!(settings.apply(SettingChange::CheckedTiers(best_two)));
    assert!(!settings.apply(SettingChange::CheckedTiers(best_two)));
    directory.file().save(&settings);

    let loaded = directory.file().load().filter_settings();
    assert_eq!(loaded.checked_tiers, best_two);
}

#[test]
fn the_tiers_checked_are_the_best_ones_down_to_the_worst_chosen() {
    let held = CheckedTiers::ALL.map(|tiers| [1, 2, 3, 4].map(|tier| tiers.holds(tier)));

    assert_eq!(
        held,
        [
            [false, false, false, false],
            [true, false, false, false],
            [true, true, false, false],
            [true, true, true, false],
        ]
    );
    // No tier has the number 0: it would be among none of them.
    assert_eq!(CheckedTiers::ALL.map(|tiers| tiers.holds(0)), [false; 4]);
    assert_eq!(CheckedTiers::ALL.map(CheckedTiers::index), [0, 1, 2, 3]);
    assert_eq!(
        CheckedTiers::try_from(4),
        Err("4 isn't a number of tiers checked".to_owned())
    );
}

/// The numbers of the file: tiers written otherwise would bring the choice of every player
/// back to none, without a word.
#[test]
fn the_tiers_checked_are_written_as_the_worst_of_them() {
    let written = CheckedTiers::ALL.map(|tiers| {
        let mut settings = Settings::default();
        settings.apply(SettingChange::CheckedTiers(tiers));
        let text = toml::to_string(&settings).unwrap();
        let line = text
            .lines()
            .find(|line| line.starts_with("checked_tiers = "));
        line.expect("the tiers checked").to_owned()
    });

    assert_eq!(
        written,
        [0, 1, 2, 3].map(|worst| format!("checked_tiers = {worst}"))
    );
}

#[test]
fn the_hotkey_is_on_by_default_and_can_be_turned_off() {
    let mut settings = Settings::default();
    assert!(settings.hotkey().on);

    assert!(settings.apply(SettingChange::HotkeyOn(false)));
    assert!(!settings.apply(SettingChange::HotkeyOn(false)));
    assert!(!settings.hotkey().on);
}

#[test]
fn the_hotkey_searches_by_default_and_is_saved_once_turned_off() {
    let directory = TestDirectory::new("hotkey-searches");
    let mut settings = Settings::default();
    assert!(settings.hotkey().searches);

    assert!(settings.apply(SettingChange::HotkeySearches(false)));
    assert!(!settings.apply(SettingChange::HotkeySearches(false)));
    directory.file().save(&settings);

    let loaded = directory.file().load();
    assert!(!loaded.hotkey().searches);
    assert!(loaded.hotkey().on, "the hotkey itself stays on");
}

#[test]
fn its_window_closes_when_the_pointer_moves_away_by_default_and_is_saved_once_turned_off() {
    let directory = TestDirectory::new("hotkey-closes");
    let mut settings = Settings::default();
    assert!(settings.hotkey().closes_when_cursor_moves_away);

    assert!(settings.apply(SettingChange::ClosesWhenCursorMovesAway(false)));
    assert!(!settings.apply(SettingChange::ClosesWhenCursorMovesAway(false)));
    directory.file().save(&settings);

    let loaded = directory.file().load();
    assert!(!loaded.hotkey().closes_when_cursor_moves_away);
    assert!(loaded.hotkey().on, "the hotkey itself stays on");
    assert!(loaded.hotkey().searches, "and still searches");
}

#[test]
fn the_window_over_the_game_closes_as_its_setting_says() {
    use crate::overlay::Closing;
    let mut settings = Settings::default();
    assert_eq!(settings.overlay_closing(), Closing::ByMovingAway);

    settings.apply(SettingChange::ClosesWhenCursorMovesAway(false));

    assert_eq!(settings.overlay_closing(), Closing::OnClick);
}

#[test]
fn the_keys_chosen_are_kept_and_saved() {
    let directory = TestDirectory::new("hotkey-keys-chosen");
    let mut settings = Settings::default();
    let keys = Shortcut::CHOICES[2];

    assert!(settings.apply(SettingChange::HotkeyKeys(keys)));
    assert!(!settings.apply(SettingChange::HotkeyKeys(keys)));
    directory.file().save(&settings);

    assert_eq!(directory.file().load().hotkey().keys.to_string(), "Alt+G");
}

#[test]
fn a_change_says_whether_it_changed_something() {
    let mut settings = Settings::default();

    assert!(settings.apply(SettingChange::AlwaysOnTop(true)));
    assert!(!settings.apply(SettingChange::AlwaysOnTop(true)));
    assert!(settings.apply(SettingChange::Language(LanguageSetting::English)));
    assert!(!settings.apply(SettingChange::Language(LanguageSetting::English)));
    assert_eq!(settings.window_level(), WindowLevel::AlwaysOnTop);
}

#[test]
fn keeps_the_chosen_league_and_the_closed_bubbles() {
    let mut settings = Settings::default();
    let league = League::new("HC Forbidden Rites");

    assert_eq!(settings.league(), None);
    assert!(settings.set_league(&league));
    assert!(!settings.set_league(&league));
    assert!(settings.close_new_league(&league));
    assert!(!settings.close_new_league(&league));

    assert_eq!(settings.league(), Some(league.clone()));
    assert_eq!(settings.closed_new_leagues(), [league]);
}

#[test]
fn the_leagues_are_saved_with_the_other_settings() {
    let directory = TestDirectory::new("leagues");
    let file = directory.file();
    let mut settings = changed();
    settings.set_league(&League::new("Runes of Aldur"));
    settings.close_new_league(&League::new("HC Runes of Aldur"));

    file.save(&settings);

    assert_eq!(file.load(), settings);
}

fn release(version: &str) -> Release {
    Release {
        version: crate::update::Version::parse(version).expect("a version"),
        page: String::new(),
    }
}

#[test]
fn the_closed_update_is_saved_with_its_league() {
    let directory = TestDirectory::new("closed-update");
    let file = directory.file();
    let mut settings = Settings::default();

    let league = LeagueOfTheMoment::League("Rise of the Abyssal");
    assert!(settings.close_update(&release("0.2.0"), league));
    assert!(!settings.close_update(&release("0.2.0"), league));
    file.save(&settings);

    let table: toml::Table = toml::from_str(&toml::to_string(&settings).unwrap()).unwrap();
    assert_eq!(table["closed_update"]["version"].as_str(), Some("0.2.0"));
    assert_eq!(
        table["closed_update"]["league"].as_str(),
        Some("Rise of the Abyssal")
    );
    assert_eq!(file.load(), settings);
}

#[test]
fn an_update_closed_before_the_leagues_takes_the_league_of_the_moment() {
    let abyss = LeagueOfTheMoment::League("Rise of the Abyssal");
    let mut settings = Settings::default();
    assert!(!settings.settle_closed_update(abyss));

    settings.close_update(&release("0.2.0"), LeagueOfTheMoment::Unknown);

    assert!(!settings.settle_closed_update(LeagueOfTheMoment::Unknown));
    assert!(settings.settle_closed_update(abyss));
    assert!(!settings.settle_closed_update(LeagueOfTheMoment::League("Runes of Aldur")));
    assert_eq!(
        settings
            .closed_update()
            .and_then(|closed| closed.league.as_deref()),
        Some("Rise of the Abyssal")
    );
}

#[test]
fn an_update_closed_between_two_leagues_is_saved_with_an_empty_league() {
    let directory = TestDirectory::new("closed-update-between");
    let file = directory.file();
    let mut settings = Settings::default();

    settings.close_update(&release("0.2.0"), LeagueOfTheMoment::Between);
    file.save(&settings);

    let table: toml::Table = toml::from_str(&toml::to_string(&settings).unwrap()).unwrap();
    assert_eq!(table["closed_update"]["league"].as_str(), Some(""));
    assert_eq!(file.load(), settings);
}

#[test]
fn a_fixed_language_setting_gives_its_language() {
    assert_eq!(LanguageSetting::English.language(), Language::English);
    assert_eq!(LanguageSetting::French.language(), Language::French);
}

#[test]
fn the_file_is_readable_toml() {
    let text = toml::to_string(&changed()).unwrap();
    let table: toml::Table = toml::from_str(&text).unwrap();

    assert_eq!(table["language"].as_str(), Some("french"));
    assert_eq!(table["always_on_top"].as_bool(), Some(true));
    assert_eq!(table["hotkey"]["on"].as_bool(), Some(false));
    assert_eq!(table["hotkey"]["keys"].as_str(), Some("Ctrl+D"));
    assert_eq!(table["hotkey"]["searches"].as_bool(), Some(true));
    assert_eq!(
        table["hotkey"]["closes_when_cursor_moves_away"].as_bool(),
        Some(true)
    );
}

#[test]
fn the_keys_of_the_hotkey_are_read_from_the_file() {
    let directory = TestDirectory::new("hotkey-keys");
    directory.write("[hotkey]\nkeys = \"alt + d\"\n");

    let settings = directory.file().load();

    assert_eq!(settings.hotkey().keys.to_string(), "Alt+D");
    assert!(settings.hotkey().on);
}

#[test]
fn keys_that_cant_be_the_hotkey_give_ctrl_d_and_keep_the_other_settings() {
    for keys in [
        "\"Ctrl+C\"",
        "\"D\"",
        "\"Super+D\"",
        "\"\"",
        "5",
        "[\"Alt\", \"D\"]",
    ] {
        let directory = TestDirectory::new("hotkey-refused");
        directory.write(&format!(
            "always_on_top = true\n[hotkey]\non = false\nkeys = {keys}\n"
        ));

        let settings = directory.file().load();

        assert_eq!(settings.hotkey().keys, Shortcut::default(), "{keys}");
        assert!(!settings.hotkey().on, "{keys}");
        assert!(settings.always_on_top(), "{keys}");
    }
}

#[test]
fn saved_settings_load_back() {
    let directory = TestDirectory::new("round-trip");
    let file = directory.file();

    file.save(&changed());

    assert_eq!(file.load(), changed());
}

#[test]
fn a_new_save_replaces_the_previous_one() {
    let directory = TestDirectory::new("replace");
    let file = directory.file();

    file.save(&changed());
    file.save(&Settings::default());

    assert_eq!(file.load(), Settings::default());
}

#[test]
fn a_missing_file_gives_the_default_settings() {
    let directory = TestDirectory::new("missing");

    assert_eq!(directory.file().load(), Settings::default());
}

#[test]
fn a_missing_value_takes_its_default() {
    let directory = TestDirectory::new("partial");
    directory.write("always_on_top = true\nleague = \"Forbidden Rites\"\n");

    let settings = directory.file().load();

    assert_eq!(settings.language(), LanguageSetting::System);
    assert!(settings.always_on_top());
    // Written before the hotkey setting existed: the hotkey stays on, with Ctrl+D, searches,
    // and its window closes when the pointer moves away.
    assert_eq!(settings.hotkey(), HotkeySetting::default());
}

/// The core review of 2026-11-10: one value this version didn't know lost every
/// setting, the file being replaced by the default ones a few seconds later.
#[test]
fn a_value_that_cant_be_read_takes_its_default_and_the_others_are_kept() {
    let kept = "always_on_top = true\nleague = \"Forbidden Rites\"\n";
    for odd in [
        "language = \"german\"",
        "language = 5",
        "closed_new_leagues = \"none\"",
        "closed_update = { league = \"Forbidden Rites\" }",
        "hotkey = 5",
        "close_with_game = \"yes\"",
        "pseudo_totals = \"folded\"",
        "sellers = \"any\"",
        "checked_tiers = 4",
        "checked_tiers = -1",
        "checked_tiers = \"T1\"",
        "filter_start = 92",
        "filter_start = 300",
        "filter_start = -5",
        "filter_start = \"90\"",
        "[hotkey]\non = \"yes\"\nkeys = \"Alt+G\"",
        "[hotkey]\nsearches = \"yes\"\nkeys = \"Alt+G\"",
        "[hotkey]\nsearches = 0",
        "[hotkey]\ncloses_when_cursor_moves_away = \"no\"\nkeys = \"Alt+G\"",
        "[hotkey]\ncloses_when_cursor_moves_away = 0",
    ] {
        let directory = TestDirectory::new("odd-value");
        directory.write(&format!("{kept}{odd}\n"));

        let settings = directory.file().load();

        assert!(settings.always_on_top(), "{odd}");
        assert_eq!(
            settings.league(),
            Some(League::new("Forbidden Rites")),
            "{odd}"
        );
        assert_eq!(settings.language(), LanguageSetting::System, "{odd}");
        assert!(settings.hotkey().on, "{odd}");
        assert!(settings.hotkey().searches, "{odd}");
        assert!(settings.hotkey().closes_when_cursor_moves_away, "{odd}");
        assert!(!settings.close_with_game(), "{odd}");
        assert_eq!(
            settings.sellers(),
            Sellers::InstantBuyoutAndInPerson,
            "{odd}"
        );
        assert_eq!(
            settings.filter_settings(),
            FilterSettings::default(),
            "{odd}"
        );
        assert!(directory.0.join(FILE_NAME).exists(), "{odd}");
    }
    let directory = TestDirectory::new("odd-value-of-the-hotkey");
    for switch in ["on", "searches", "closes_when_cursor_moves_away"] {
        directory.write(&format!("[hotkey]\n{switch} = \"yes\"\nkeys = \"Alt+G\"\n"));
        assert_eq!(
            directory.file().load().hotkey().keys.to_string(),
            "Alt+G",
            "{switch}"
        );
    }
    directory.write("always_on_top = \"yes\"\nlanguage = \"french\"\n");
    assert_eq!(directory.file().load().language(), LanguageSetting::French);
}

#[test]
fn a_peek_reads_the_settings_and_leaves_a_broken_file_where_it_is() {
    let directory = TestDirectory::new("peek");
    directory.write("language = \"french\"\n");
    assert_eq!(directory.file().peek().language(), LanguageSetting::French);
    directory.write("not toml");
    assert_eq!(directory.file().peek(), Settings::default());
    assert_eq!(
        fs::read_to_string(directory.0.join(FILE_NAME)).unwrap(),
        "not toml"
    );
    assert!(!directory.0.join(INVALID_FILE_NAME).exists());
}

#[test]
fn a_file_that_isnt_toml_gives_the_default_settings_and_is_kept_aside() {
    let directory = TestDirectory::new("unreadable");
    directory.write("not toml");
    let file = directory.file();

    assert_eq!(file.load(), Settings::default());

    assert!(!directory.0.join(FILE_NAME).exists());
    let aside = fs::read_to_string(directory.0.join(INVALID_FILE_NAME)).unwrap();
    assert_eq!(aside, "not toml");
    // The default settings saved after it don't touch the file kept aside, and a second
    // unreadable file replaces the first one there.
    file.save(&changed());
    directory.write("still = not toml");
    assert_eq!(file.load(), Settings::default());
    let aside = fs::read_to_string(directory.0.join(INVALID_FILE_NAME)).unwrap();
    assert_eq!(aside, "still = not toml");
}

/// Not the settings of the application: no more of it is read, and it is kept as a file
/// that isn't TOML is.
#[test]
fn a_file_longer_than_its_bound_gives_the_default_settings_and_is_kept_aside() {
    const SETTING: &str = "language = \"french\"\n#";
    let directory = TestDirectory::new("longer-than-its-bound");
    let padded = |length: u64| {
        let length = usize::try_from(length).expect("a length");
        format!("{SETTING}{}", "a".repeat(length - SETTING.len()))
    };
    directory.write(&padded(MAX_BYTES));
    assert_eq!(directory.file().load().language(), LanguageSetting::French);

    directory.write(&padded(MAX_BYTES + 1));

    assert_eq!(directory.file().load(), Settings::default());
    assert!(!directory.0.join(FILE_NAME).exists());
    let aside = fs::read_to_string(directory.0.join(INVALID_FILE_NAME)).unwrap();
    assert_eq!(aside, padded(MAX_BYTES + 1));
}

/// Saved in another encoding (UTF-16, by a tool of Windows), it isn't TOML either.
#[test]
fn a_file_that_isnt_utf_8_gives_the_default_settings_and_is_kept_aside() {
    const UTF_16: [u8; 4] = [0xff, 0xfe, b'a', 0];
    let directory = TestDirectory::new("not-utf-8");
    fs::create_dir_all(&directory.0).unwrap();
    fs::write(directory.0.join(FILE_NAME), UTF_16).unwrap();

    assert_eq!(directory.file().load(), Settings::default());

    assert!(!directory.0.join(FILE_NAME).exists());
    assert_eq!(
        fs::read(directory.0.join(INVALID_FILE_NAME)).unwrap(),
        UTF_16
    );
}

/// What can't be read for another reason (here a folder in its place) may still be the
/// settings of the player: it stays where it is.
#[test]
fn a_file_that_cant_be_read_gives_the_default_settings_and_stays_in_place() {
    let directory = TestDirectory::new("cant-be-read");
    fs::create_dir_all(directory.0.join(FILE_NAME)).unwrap();

    assert_eq!(directory.file().load(), Settings::default());

    assert!(directory.0.join(FILE_NAME).is_dir());
    assert!(!directory.0.join(INVALID_FILE_NAME).exists());
}

#[test]
fn without_a_configuration_directory_nothing_is_written() {
    let file = SettingsFile { directory: None };

    file.save(&changed());

    assert_eq!(file.load(), Settings::default());
}

/// Every setting of the version 0.1.0, away from its default.
fn every_setting_of_0_1_0() -> Settings {
    let mut settings = changed();
    settings.apply(SettingChange::HotkeyKeys(Shortcut::CHOICES[2]));
    settings.set_league(&League::new("HC Forbidden Rites"));
    settings.close_new_league(&League::new("Runes of Aldur"));
    settings.close_new_league(&League::new("HC Runes of Aldur"));
    settings.close_update(
        &release("0.2.0"),
        LeagueOfTheMoment::League("Forbidden Rites"),
    );
    settings
}

/// The file the version 0.1.0 writes, every setting changed. Once that version is out,
/// this file no longer changes: the players have it. A version that changes the format
/// then adds its own file and test, and still reads this one.
const VERSION_0_1_0: &str = include_str!("settings-v0.1.0.toml");

/// The core review of 2026-11-10: nothing fixed the file of a released version.
#[test]
fn the_file_of_the_version_0_1_0_is_read_with_every_setting() {
    let directory = TestDirectory::new("version-0-1-0");
    directory.write(VERSION_0_1_0);

    let settings = directory.file().load();

    assert_eq!(settings, every_setting_of_0_1_0());
    assert!(!settings.close_with_game());
    assert_eq!(settings.pseudo_totals(), PseudoTotals::Shown);
    assert_eq!(settings.language(), LanguageSetting::French);
    assert!(settings.always_on_top());
    assert!(!settings.hotkey().on);
    assert_eq!(settings.hotkey().keys.to_string(), "Alt+G");
    assert_eq!(settings.league(), Some(League::new("HC Forbidden Rites")));
    assert_eq!(
        settings.closed_new_leagues(),
        ["Runes of Aldur", "HC Runes of Aldur"].map(League::new)
    );
    let closed = settings.closed_update().expect("a closed update");
    assert_eq!(closed.league.as_deref(), Some("Forbidden Rites"));
    assert!(directory.0.join(FILE_NAME).exists(), "not set aside");
}

/// Every setting changed, as the version 0.2.0 writes them: those of 0.1.0, Close with the
/// game and the pseudo totals hidden.
fn every_setting_of_0_2_0() -> Settings {
    let mut settings = every_setting_of_0_1_0();
    settings.apply(SettingChange::CloseWithGame(true));
    settings.apply(SettingChange::PseudoTotals(PseudoTotals::Hidden));
    settings
}

/// The file the version 0.2.0 writes, every setting changed: the file of 0.1.0 with Close with
/// the game and the pseudo totals hidden. It no longer changes once that version is out, as the
/// file of 0.1.0.
const VERSION_0_2_0: &str = include_str!("settings-v0.2.0.toml");

#[test]
fn the_file_of_the_version_0_2_0_is_read_with_every_setting() {
    let directory = TestDirectory::new("version-0-2-0");
    directory.write(VERSION_0_2_0);

    let settings = directory.file().load();

    assert_eq!(settings, every_setting_of_0_2_0());
    assert!(settings.close_with_game());
    assert_eq!(settings.pseudo_totals(), PseudoTotals::Hidden);
    assert_eq!(settings.sellers(), Sellers::InstantBuyoutAndInPerson);
}

/// Every setting changed, as the version 0.3.0 writes them: those of 0.2.0, and the sellers in
/// person alone.
fn every_setting_of_0_3_0() -> Settings {
    let mut settings = every_setting_of_0_2_0();
    settings.apply(SettingChange::Sellers(Sellers::InPerson));
    settings
}

/// The file the version 0.3.0 writes, every setting changed: the file of 0.2.0 with the sellers
/// in person alone. It no longer changes once that version is out, as the files before it.
const VERSION_0_3_0: &str = include_str!("settings-v0.3.0.toml");

#[test]
fn the_file_of_the_version_0_3_0_is_read_with_every_setting() {
    let directory = TestDirectory::new("version-0-3-0");
    directory.write(VERSION_0_3_0);

    let settings = directory.file().load();

    assert_eq!(settings, every_setting_of_0_3_0());
    assert_eq!(settings.sellers(), Sellers::InPerson);
    assert_eq!(settings.filter_settings().start, FilterStart::default());
    assert!(settings.hotkey().searches, "new with 0.4.0, on at first");
}

/// Every setting changed, as the version 0.4.0 writes them: those of 0.3.0, the filters
/// starting at 75 %, and the hotkey searching nothing.
fn every_setting_of_0_4_0() -> Settings {
    let mut settings = every_setting_of_0_3_0();
    let start = FilterStart::try_from(75).unwrap();
    settings.apply(SettingChange::FilterStart(start));
    settings.apply(SettingChange::HotkeySearches(false));
    settings
}

/// The file the version 0.4.0 writes, every setting changed: the file of 0.3.0 with the filters
/// starting at 75 % and the hotkey searching nothing. It no longer changes once that version is
/// out, as the files before it.
const VERSION_0_4_0: &str = include_str!("settings-v0.4.0.toml");

#[test]
fn the_file_of_the_version_0_4_0_is_read_with_every_setting() {
    let directory = TestDirectory::new("version-0-4-0");
    directory.write(VERSION_0_4_0);

    let settings = directory.file().load();

    assert_eq!(settings, every_setting_of_0_4_0());
    assert_eq!(settings.filter_settings().start.percent(), 75);
    assert!(!settings.hotkey().searches);
    assert!(
        settings.hotkey().closes_when_cursor_moves_away,
        "new with 0.5.0, on at first"
    );
    assert_eq!(
        settings.filter_settings().checked_tiers,
        CheckedTiers::None,
        "new with 0.5.0, none at first"
    );
}

/// Every setting changed, as the version 0.5.0 writes them: those of 0.4.0, the window over
/// the game left open when the pointer moves away, and the tiers 1 and 2 of a rare checked.
fn every_setting() -> Settings {
    let mut settings = every_setting_of_0_4_0();
    settings.apply(SettingChange::ClosesWhenCursorMovesAway(false));
    settings.apply(SettingChange::CheckedTiers(CheckedTiers::Tiers1And2));
    settings
}

/// The file the version 0.5.0 writes, every setting changed: the file of 0.4.0 with the
/// window over the game left open when the pointer moves away and the tiers 1 and 2 of a rare
/// checked. It may still change until that version is out, and no longer after, as the files
/// before it.
const VERSION_0_5_0: &str = include_str!("settings-v0.5.0.toml");

#[test]
fn the_file_of_the_version_0_5_0_is_read_with_every_setting() {
    let directory = TestDirectory::new("version-0-5-0");
    directory.write(VERSION_0_5_0);

    let settings = directory.file().load();

    assert_eq!(settings, every_setting());
    assert!(!settings.hotkey().closes_when_cursor_moves_away);
    assert_eq!(
        settings.filter_settings().checked_tiers,
        CheckedTiers::Tiers1And2
    );
}

/// Until a version changes the format on purpose, with its own file next to this one.
#[test]
fn this_version_writes_the_file_of_the_version_0_5_0() {
    let directory = TestDirectory::new("version-0-5-0-written");

    directory.file().save(&every_setting());

    let written = fs::read_to_string(directory.0.join(FILE_NAME)).unwrap();
    assert_eq!(written, VERSION_0_5_0);
}

/// The file of a later version, read by this one after a downgrade: what it doesn't
/// know is left out, at the root and in a table, and the rest is read. A
/// `deny_unknown_fields` added by mistake would lose every setting instead.
#[test]
fn the_settings_of_a_later_version_are_ignored_and_the_others_are_read() {
    let directory = TestDirectory::new("later-version");
    let later = VERSION_0_5_0
        .replacen("language", "future_setting = 1\nlanguage", 1)
        .replacen("[hotkey]", "[hotkey]\nsound = true", 1)
        .replacen("[closed_update]", "[closed_update]\nnotes = [1, 2]", 1);
    directory.write(&format!("{later}\n[overlay]\nopacity = 0.8\n"));

    let settings = directory.file().load();

    assert_eq!(settings, every_setting());
    assert!(directory.0.join(FILE_NAME).exists(), "not set aside");
}

/// A settings folder that can't be made, whatever the rights of the user running the
/// tests: its path goes through an ordinary file.
#[test]
fn a_failed_write_keeps_the_settings_of_the_session_without_a_panic() {
    let directory = TestDirectory::new("blocked");
    fs::create_dir_all(&directory.0).unwrap();
    fs::write(directory.0.join("blocked"), "").unwrap();
    let file = SettingsFile {
        directory: Some(directory.0.join("blocked").join("settings")),
    };

    file.save(&changed());

    assert_eq!(file.load(), Settings::default());
    assert_eq!(fs::read(directory.0.join("blocked")).unwrap(), b"");
}

#[test]
fn the_hotkey_searches_by_itself_only_turned_on_with_its_setting_where_it_works_with_the_game() {
    let mut settings = Settings::default();
    assert_eq!(settings.hotkey_searches(), crate::WORKS_WITH_THE_GAME);

    settings.apply(SettingChange::HotkeySearches(false));
    assert!(!settings.hotkey_searches());
    settings.apply(SettingChange::HotkeySearches(true));
    settings.apply(SettingChange::HotkeyOn(false));
    assert!(!settings.hotkey_searches(), "no hotkey copies anything");
    settings.apply(SettingChange::HotkeyOn(true));
    assert_eq!(settings.hotkey_searches(), crate::WORKS_WITH_THE_GAME);
}
