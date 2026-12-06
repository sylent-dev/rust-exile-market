use super::*;

#[test]
fn the_gear_opens_the_settings_then_closes_them() {
    assert_eq!(View::Item.toggled(View::Settings), View::Settings);
    assert_eq!(View::Settings.toggled(View::Settings), View::Item);
}

#[test]
fn the_bug_opens_the_bug_report_and_the_gear_the_settings_in_its_place() {
    assert_eq!(View::Item.toggled(View::BugReport), View::BugReport);
    assert_eq!(View::BugReport.toggled(View::BugReport), View::Item);
    assert_eq!(View::BugReport.toggled(View::Settings), View::Settings);
    assert_eq!(View::Settings.toggled(View::BugReport), View::BugReport);
}

#[test]
fn a_copied_item_closes_the_bug_report() {
    let copied = ClipboardEvent::Copied {
        item: CopiedItem::from_text("Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring")
            .unwrap(),
        hotkey: None,
    };

    assert_eq!(View::BugReport.after(&copied), View::Item);
    assert_eq!(
        View::BugReport.after(&ClipboardEvent::Unreadable),
        View::BugReport
    );
}

#[test]
fn a_copied_item_closes_the_settings() {
    let copied = ClipboardEvent::Copied {
        item: CopiedItem::from_text("Item Class: Rings\nRarity: Rare\nWoe Loop\nRuby Ring")
            .unwrap(),
        hotkey: None,
    };

    assert_eq!(View::Settings.after(&copied), View::Item);
    assert_eq!(View::Item.after(&copied), View::Item);
}

#[test]
fn the_state_of_the_clipboard_keeps_the_view() {
    for event in [ClipboardEvent::Unreadable, ClipboardEvent::Readable] {
        assert_eq!(View::Settings.after(&event), View::Settings);
        assert_eq!(View::Item.after(&event), View::Item);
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
    assert!(!quits_with_the_game(
        &[Change::Closed, Change::Opened],
        &settings
    ));
    assert!(!quits_with_the_game(&[], &settings));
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
    let unavailable = PricesState::Unavailable(crate::market::Failure::Unreachable);

    for prices in [known, unavailable] {
        assert_eq!(
            next_quote(drawn.clone(), prices, Some(&standard), || 5),
            None
        );
    }
    let downloading = PricesState::Downloading { progress: 0.5 };
    assert_eq!(next_quote(drawn, downloading, None, || 5), None);
}
