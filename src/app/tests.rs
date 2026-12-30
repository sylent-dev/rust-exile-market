use super::*;
use crate::bug_report::fixtures::report_of_two_sessions;
use crate::language::Language;
use crate::market::Failure;

/// The preview of a bug report.
fn bug_report() -> View {
    View::BugReport(Box::new(report_of_two_sessions()))
}

/// An item copied from the game.
fn copied() -> ClipboardEvent {
    ClipboardEvent::Copied {
        item: CopiedItem::from_text("Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring")
            .unwrap(),
        hotkey: None,
    }
}

#[test]
fn the_gear_opens_the_settings_in_place_of_any_view_then_closes_them() {
    for mut view in [View::Item, bug_report()] {
        view.toggle_settings();
        assert!(matches!(view, View::Settings), "{view:?}");
        view.toggle_settings();
        assert!(matches!(view, View::Item), "{view:?}");
    }
}

#[test]
fn a_copied_item_closes_the_settings_and_the_bug_report_and_brings_its_tab_back() {
    for mut view in [View::Item, View::Settings, bug_report()] {
        let mut tab = MainTab::Market;
        view.take_in(&copied(), &mut tab);
        assert!(matches!(view, View::Item), "{view:?}");
        assert_eq!(tab, MainTab::ItemHistory);
    }
}

#[test]
fn the_state_of_the_clipboard_keeps_the_view_and_the_tab() {
    let mut tab = MainTab::Market;
    for event in [ClipboardEvent::Unreadable, ClipboardEvent::Readable] {
        let mut item = View::Item;
        item.take_in(&event, &mut tab);
        assert!(matches!(item, View::Item), "{item:?}");

        let mut settings = View::Settings;
        settings.take_in(&event, &mut tab);
        assert!(matches!(settings, View::Settings), "{settings:?}");

        let mut report = bug_report();
        report.take_in(&event, &mut tab);
        assert!(matches!(report, View::BugReport(_)), "{report:?}");
    }
    assert_eq!(tab, MainTab::Market);
}

/// The item is that of another tab; the window over the game shows its own, whatever the tab.
#[test]
fn a_bug_report_opened_from_the_market_leaves_the_item_out() {
    assert!(!joins_item(Window::Main, MainTab::Market));
    assert!(joins_item(Window::Main, MainTab::ItemHistory));
    for tab in [MainTab::ItemHistory, MainTab::Market] {
        assert!(joins_item(Window::OverTheGame, tab), "{tab:?}");
    }
}

#[test]
fn the_application_quits_when_the_game_closes_once_close_with_the_game_is_checked() {
    use game_window::Change;
    let mut settings = Settings::default();

    assert!(!quits_with_the_game(&[Change::Closed], &settings));
    settings.apply(SettingChange::CloseWithGame(true));
    assert!(quits_with_the_game(&[Change::Closed], &settings));
    assert!(quits_with_the_game(
        &[Change::Opened, Change::Closed],
        &settings
    ));
    assert!(!quits_with_the_game(&[Change::Opened], &settings));
    // Its windows gone, not long enough: the game may make its window again.
    assert!(!quits_with_the_game(
        &[Change::Opened, Change::Gone],
        &settings
    ));
    assert!(quits_with_the_game(
        &[Change::Gone, Change::Closed],
        &settings
    ));
    assert!(!quits_with_the_game(
        &[Change::Closed, Change::Opened],
        &settings
    ));
    assert!(!quits_with_the_game(&[], &settings));
}

#[test]
fn the_window_over_the_game_closes_once_the_windows_of_the_game_are_gone() {
    use game_window::Change;

    assert!(closes_the_window_over_the_game(&[Change::Gone]));
    assert!(closes_the_window_over_the_game(&[
        Change::Opened,
        Change::Gone
    ]));
    // Gone five seconds without a frame: told closed in the same reading.
    assert!(closes_the_window_over_the_game(&[
        Change::Gone,
        Change::Closed
    ]));
    assert!(!closes_the_window_over_the_game(&[Change::Opened]));
    // The window closed when they went, five seconds before.
    assert!(!closes_the_window_over_the_game(&[Change::Closed]));
    assert!(!closes_the_window_over_the_game(&[]));
}

#[test]
fn a_download_keeps_its_sentence_and_another_league_draws_a_new_one() {
    let standard = League::new("Standard");
    let hardcore = League::new("Hardcore");
    let downloading = |progress| PricesState::Downloading { progress };
    let drawn = Some((standard.clone(), 3));

    assert_eq!(
        next_quote(None, downloading(0.0), Some(&standard), || 3),
        drawn
    );
    assert_eq!(
        next_quote(drawn.clone(), downloading(0.5), Some(&standard), || {
            unreachable!("the sentence of the download is kept")
        }),
        drawn
    );
    assert_eq!(
        next_quote(drawn, downloading(0.5), Some(&hardcore), || 5),
        Some((hardcore, 5))
    );
}

#[test]
fn no_sentence_once_the_prices_are_known_or_unavailable_nor_without_a_league() {
    let standard = League::new("Standard");
    let drawn = Some((standard.clone(), 3));
    let known = PricesState::Known {
        age: Duration::ZERO,
        failure: None,
    };
    let unavailable = PricesState::Unavailable(Failure::Unreachable);

    for prices in [known, unavailable] {
        assert_eq!(
            next_quote(drawn.clone(), prices, Some(&standard), || 5),
            None
        );
    }
    let downloading = PricesState::Downloading { progress: 0.5 };
    assert_eq!(next_quote(drawn, downloading, None, || 5), None);
}

#[test]
fn the_market_shows_the_download_of_the_prices_or_why_there_are_none_until_they_are_known() {
    let i18n = Translator::new(Language::English);
    let quote = (League::new("Standard"), 3);
    let missing = |prices, quote| missing_prices(prices, quote, &i18n);
    let why = |text: &str| Some(MissingPrices::Why(text.to_owned()));

    let downloading = PricesState::Downloading { progress: 0.4 };
    let download = PriceDownload {
        league: "Standard",
        progress: 0.4,
        quote: 3,
    };
    assert_eq!(
        missing(downloading, Some(&quote)),
        Some(MissingPrices::Downloading(download))
    );
    // The league itself isn't known yet.
    assert_eq!(missing(downloading, None), why("Downloading the prices…"));
    assert_eq!(
        missing(PricesState::Unavailable(Failure::Unreachable), None),
        why("Prices unavailable, retrying…")
    );
    // An outage keeps the prices known.
    let known = PricesState::Known {
        age: Duration::from_secs(60),
        failure: Some(Failure::Unreachable),
    };
    assert_eq!(missing(known, None), None);
}
