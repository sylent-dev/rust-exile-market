//! A section that opens or folds: from the list as it was at the click to the list at rest, without
//! a jump.

use super::*;

/// The height of a list that shows every title, Popular open.
const HEIGHT: f32 = 760.0;
/// Between two frames of a screen, in seconds.
const FRAME: f64 = 1.0 / 60.0;
/// The time from the click to a moment just before the end of the motion.
const ALMOST_OVER: f64 = 0.455;

impl Tab {
    /// Clicks the title `name`, the frames `step` apart from then on.
    fn click_slowly(&mut self, desk: &mut Desk, name: &str, step: f64) {
        let place = self.place(desk, name);
        self.step = step;
        self.click_at(desk, pos2(60.0, FIELD + place));
    }
}

/// Every text of `before` is in `after` too, at the same place.
#[track_caller]
fn assert_still(before: &[(String, f32)], after: &[(String, f32)]) {
    for (text, place) in before {
        let still = after
            .iter()
            .any(|(other, at)| other == text && (at - place).abs() < 1.5);
        assert!(still, "{text} at {place} in {after:?}");
    }
}

/// What is done in the market, then the title clicked.
type Case = (fn(&mut Tab, &mut Desk), &'static str);

/// The first clicks of a player, each before the click on a title.
const CASES: [Case; 6] = [
    // Popular open at the launch, over the title clicked, then under none.
    (|_, _| {}, "Abyss"),
    (|_, _| {}, "Popular"),
    // A section scrolled, whose title is held at the top, that folds, or for another under it.
    (
        |tab, desk| {
            let _ = tab.click(desk, "Currency");
            tab.scroll(desk, 200.0);
        },
        "Currency",
    ),
    (
        |tab, desk| {
            let _ = tab.click(desk, "Ritual");
            tab.scroll(desk, 700.0);
        },
        "Runes",
    ),
    // The section open is under the title clicked.
    (
        |tab, desk| {
            let _ = tab.click(desk, "Breach");
            tab.scroll(desk, -90.0);
        },
        "Abyss",
    ),
    // A currency is unfolded in the section left.
    (
        |tab, desk| {
            let _ = tab.click(desk, "Divine Orb");
        },
        "Currency",
    ),
];

#[test]
fn nothing_jumps_at_the_click_on_a_title() {
    for (prepare, title) in CASES {
        let mut player = player();
        let desk = &mut player.desk;
        let mut tab = Tab::new(HEIGHT);
        prepare(&mut tab, desk);
        let before = tab.frame(desk, Vec::new());

        tab.click_slowly(desk, title, 0.0001);

        assert!(desk.market_tab.moving().is_some(), "{title}");
        assert_still(&before, &tab.frame(desk, Vec::new()));
    }
}

#[test]
fn nothing_jumps_at_the_end_of_the_motion() {
    for (prepare, title) in CASES {
        let mut player = player();
        let desk = &mut player.desk;
        let mut tab = Tab::new(HEIGHT);
        prepare(&mut tab, desk);
        tab.click_slowly(desk, title, 0.0001);

        tab.step = ALMOST_OVER;
        let almost = tab.frame(desk, Vec::new());
        assert!(desk.market_tab.moving().is_some(), "{title}");
        let end = tab.frame(desk, Vec::new());
        assert!(desk.market_tab.moving().is_none(), "{title}");

        assert_still(&end, &almost);
        assert_eq!(tab.frame(desk, Vec::new()), end, "{title}");
    }
}

#[test]
fn the_title_goes_up_without_a_step_back_and_its_rows_come_after_it() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(HEIGHT);
    let _ = tab.click(desk, "Popular");
    let clicked = tab.place(desk, "Essences");

    tab.click_slowly(desk, "Essences", FRAME);

    let mut titles = vec![clicked];
    let mut rows = Vec::new();
    while desk.market_tab.moving().is_some() {
        let texts = tab.frame(desk, Vec::new());
        titles.push(texts.iter().find(|(text, _)| text == "Essences").unwrap().1);
        rows.push(
            texts
                .iter()
                .filter(|(text, _)| text.contains("Essence of"))
                .count(),
        );
    }
    assert!(titles.is_sorted_by(|one, next| one >= next), "{titles:?}");
    assert_close(*titles.last().unwrap(), AT_THE_TOP);
    assert!(rows.is_sorted(), "{rows:?}");
    assert!(rows[0] < 3 && *rows.last().unwrap() > 15, "{rows:?}");
}

/// Though the section left still folds over it, and it rises itself.
#[test]
fn a_row_clicked_during_the_motion_unfolds_under_the_pointer() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(HEIGHT);
    tab.click_slowly(desk, "Essences", 0.0001);
    tab.step = 0.12;
    let texts = tab.frame(desk, Vec::new());
    let is_row = |(text, _): &&(String, f32)| text.contains("Essence of");
    let (name, place) = texts.iter().find(is_row).expect("a row").clone();

    tab.step = 0.0001;
    tab.click_at(desk, pos2(60.0, FIELD + place));

    let open = desk.market_tab.open_currency.expect("a currency unfolded");
    assert_eq!(open.currency.name(Language::English), name);
    assert!(desk.market_tab.moving().is_none());
    assert_close(tab.place(desk, &name), place);
}

#[test]
fn a_click_that_starts_in_the_motion_and_ends_after_it_counts() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(HEIGHT);
    tab.click_slowly(desk, "Currency", 0.0001);
    tab.step = ALMOST_OVER;
    let row = tab.place(desk, "Divine Orb");

    tab.step = 0.0001;
    let [moved, pressed, released] = click_frames(pos2(60.0, FIELD + row));
    let _ = tab.frame(desk, moved);
    let _ = tab.frame(desk, pressed);
    assert!(desk.market_tab.moving().is_some());
    tab.step = 0.1;
    let _ = tab.frame(desk, Vec::new());
    assert!(desk.market_tab.moving().is_none());
    let _ = tab.frame(desk, released);

    let open = desk.market_tab.open_currency.expect("a currency unfolded");
    assert_eq!(open.currency.id, "divine");
}

#[test]
fn a_text_searched_during_the_motion_shows_its_results_at_once() {
    let mut player = player();
    let desk = &mut player.desk;
    let mut tab = Tab::new(HEIGHT);
    tab.click_slowly(desk, "Uncut Gems", 0.01);
    assert!(desk.market_tab.moving().is_some());

    tab.type_text(desk, "divine");

    assert!(desk.market_tab.moving().is_none());
    assert_close(tab.place(desk, "Divine Orb"), MARKET_ROW_HEIGHT / 2.0);
    tab.step = 0.5;
    tab.clear_search(desk);
    assert_close(tab.place(desk, "Uncut Gems"), AT_THE_TOP);
}
