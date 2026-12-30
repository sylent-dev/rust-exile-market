use egui::{Color32, CursorIcon, vec2};

use super::*;
use crate::filters::{Filter, FilterKey, Filters};
use crate::i18n::Translator;
use crate::item::CopiedItem;
use crate::language::Language;
use crate::roll_difference::CopiedLines;
use crate::settings::{FilterSettings, PseudoTotals};
use crate::tier_rolls::TierRolls;
use crate::trade::pseudo::Pseudo;
use crate::trade::stat_filters::LineStats;
use crate::ui::LineFacts;
use crate::ui::fixtures::{click_frames, drawn_text_shapes};
use crate::ui::item_block::fixtures::bare_stats;
use crate::ui::item_stats::Stats;
use crate::ui::theme::size;

/// The item block draws the stats it is given, which the search reads too: their pseudo totals
/// hidden by the settings, it draws neither their group nor their filters, and doesn't count
/// them among the active filters (20b).
#[test]
fn the_item_block_draws_the_pseudo_totals_of_its_stats_only_when_they_are_shown() {
    let ring = Item::parse(
        &CopiedItem::from_text(include_str!(
            "../../../item/test-items/en-owner-rare-ring-breach.txt"
        ))
        .expect("an item"),
    )
    .expect("read");
    let line_stats = LineStats::new(&ring, ring.modifiers(), None);
    let i18n = Translator::new(Language::English);
    let drawn = |pseudo_totals| {
        let stats = Stats::new(
            &ring,
            LineFacts {
                copied_lines: &CopiedLines::default(),
                line_stats: &line_stats,
                tier_rolls: &TierRolls::default(),
            },
            None,
            FilterSettings {
                pseudo_totals,
                ..FilterSettings::default()
            },
        );
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let mut filters = Filters::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(420.0, 2000.0),
            )),
            ..Default::default()
        };
        let output = crate::ui::fixtures::run_frame(&ctx, input, |ui| {
            ItemBlock::new(&stats, &mut filters, &i18n)
                .stats_open(true)
                .show(ui);
        });
        crate::ui::fixtures::drawn_texts(&output.shapes)
    };

    let mut shown = drawn(PseudoTotals::Shown);
    let index = |text| shown.iter().position(|drawn| drawn == text).expect(text);
    let (count, totals, implicit) = (index("4 filters"), index("PSEUDO"), index("IMPLICIT"));
    // The group of the totals, each with its minimum and an empty maximum.
    let totals: Vec<_> = shown.drain(totals..implicit).collect();
    assert_eq!(
        totals,
        [
            "PSEUDO",
            "+18% total to Chaos Resistance",
            "16",
            "–",
            "",
            "+76 total maximum Mana",
            "68",
            "–",
            "",
            "+20 total to Dexterity",
            "18",
            "–",
            "",
        ]
    );
    // The totals were the only filters checked with the rarity: without them, no stat is left
    // for "Uncheck all", drawn after the number of filters.
    shown[count] = "1 filter".to_owned();
    assert_eq!(shown.remove(count + 1), "Uncheck all");
    assert_eq!(shown, drawn(PseudoTotals::Hidden));
}

/// The item block of an item, its stats unfolded, drawn frame after frame without a screen.
struct UnfoldedBlock {
    ctx: egui::Context,
    item: Item,
    language: Language,
    filters: Filters,
    width: f32,
    time: f64,
}

impl UnfoldedBlock {
    /// The block of the item copied as `text`, `width` across, with the interface in `language`.
    fn new(text: &str, language: Language, width: f32) -> Self {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        Self {
            ctx,
            item: Item::parse(&CopiedItem::from_text(text).expect("an item")).expect("read"),
            language,
            filters: Filters::default(),
            width,
            time: 0.0,
        }
    }

    /// Runs `read` on the stats of the item and its filters, its lines searched on the trade site.
    fn with_stats<R>(&mut self, read: impl FnOnce(&Stats<'_>, &mut Filters) -> R) -> R {
        let line_stats = LineStats::new(&self.item, self.item.modifiers(), None);
        let base_type =
            (self.item.rarity() != crate::item::Rarity::Unique).then(|| self.item.base_type());
        let stats = Stats::new(
            &self.item,
            LineFacts {
                copied_lines: &CopiedLines::default(),
                line_stats: &line_stats,
                tier_rolls: &TierRolls::default(),
            },
            base_type,
            FilterSettings::default(),
        );
        read(&stats, &mut self.filters)
    }

    /// One frame after `events`, and all it gave.
    fn run(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        // Short of the longest click.
        self.time += 0.1;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(self.width, 2000.0),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let ctx = self.ctx.clone();
        let i18n = Translator::new(self.language);
        self.with_stats(|stats, filters| {
            crate::ui::fixtures::run_frame(&ctx, input, |ui| {
                ItemBlock::new(stats, filters, &i18n)
                    .stats_open(true)
                    .show(ui);
            })
        })
    }

    /// One frame after `events`: the texts drawn, each with its place and its color, the one
    /// its first words hold or else the one it is painted in.
    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<(String, egui::Rect, Color32)> {
        let output = self.run(events);
        drawn_text_shapes(&output.shapes)
            .into_iter()
            .map(|shape| {
                let own = shape.galley.job.sections.first();
                let tint = own
                    .map(|section| section.format.color)
                    .filter(|tint| *tint != Color32::PLACEHOLDER)
                    .unwrap_or(shape.fallback_color);
                (
                    shape.galley.text().to_owned(),
                    shape.visual_bounding_rect(),
                    tint,
                )
            })
            .collect()
    }

    /// The place and the color of the text `label`, drawn by a frame without events; none when it
    /// isn't drawn.
    fn find(&mut self, label: &str) -> Option<(egui::Rect, Color32)> {
        self.frame(vec![])
            .into_iter()
            .find(|(text, ..)| text == label)
            .map(|(_, rect, tint)| (rect, tint))
    }

    /// The color of the text `label`, as [`Self::find`] finds it.
    fn color_of(&mut self, label: &str) -> Option<Color32> {
        self.find(label).map(|(_, tint)| tint)
    }

    /// Presses `key`, then releases it.
    fn press(&mut self, key: egui::Key) {
        for pressed in [true, false] {
            self.frame(vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
    }

    /// Clicks at `at`, pressed then released in two frames, or in one for a quick click between
    /// two frames; the pointer then away.
    fn click_at(&mut self, at: egui::Pos2, in_one_frame: bool) {
        let [moved, pressed, released] = click_frames(at);
        self.frame(moved);
        if in_one_frame {
            self.frame([pressed, released].concat());
        } else {
            self.frame(pressed);
            self.frame(released);
        }
        self.frame(vec![egui::Event::PointerGone]);
    }

    /// Clicks the text `label`.
    fn click(&mut self, label: &str) {
        let (rect, _) = self.find(label).expect(label);
        self.click_at(rect.center(), false);
    }

    /// The number of filters checked.
    fn active_filters(&mut self) -> u32 {
        self.with_stats(|stats, filters| stats.active_filters(filters))
    }

    /// What the screen readers are told after a frame without events.
    fn screen_reader_tree(&mut self) -> egui::accesskit::TreeUpdate {
        self.ctx.enable_accesskit();
        let update = self.run(vec![]).platform_output.accesskit_update;
        update.expect("what the screen readers are told")
    }

    /// Whether the checkbox of the filter `label` is checked, as the screen readers are told.
    fn is_checked(&mut self, label: &str) -> bool {
        let tree = self.screen_reader_tree();
        let (_, checkbox) = tree
            .nodes
            .iter()
            .find(|(_, node)| node.role() == Role::CheckBox && node.label() == Some(label))
            .expect(label);
        checkbox.toggled() == Some(egui::accesskit::Toggled::True)
    }

    /// What has the keyboard, as the screen readers are told: its role and its label.
    fn focused(&mut self) -> (Role, String) {
        let tree = self.screen_reader_tree();
        let (_, node) = tree
            .nodes
            .iter()
            .find(|(id, _)| *id == tree.focus)
            .expect("the widget with the keyboard");
        (node.role(), node.label().unwrap_or_default().to_owned())
    }

    /// The pointer moved to `at`, then left there for `seconds`.
    fn hover(&mut self, at: egui::Pos2, seconds: f64) -> egui::FullOutput {
        let mut output = self.run(vec![egui::Event::PointerMoved(at)]);
        let start = self.time;
        while self.time - start < seconds {
            output = self.run(vec![]);
        }
        output
    }
}

/// A suffix of the owner's ring, unchecked at first, its tier and its ranges under it.
const LIFE_PER_KILL: &str = "Gain 35 Life per enemy killed";

/// The owner's ring, three totals and its rarity checked at first with its base.
const BREACH_RING: &str = include_str!("../../../item/test-items/en-owner-rare-ring-breach.txt");

/// A rare ring with a prefix and two suffixes: two prefixes and a suffix open.
const OPEN_RING: &str = "Item Class: Rings\nRarity: Rare\nGale Loop\nRuby Ring\n--------\n\
    Item Level: 80\n--------\n\
    { Prefix Modifier \"Hale\" (Tier: 4) — Life }\n+86(80-99) to maximum Life\n\
    { Suffix Modifier \"of the Brute\" (Tier: 7) — Attribute }\n+12(9-12) to Strength\n\
    { Suffix Modifier \"of the Hare\" (Tier: 2) }\n18(15-25)% reduced Movement Speed";

#[test]
fn a_click_lights_a_tag_of_the_open_places_and_another_turns_its_filter_off() {
    let mut ring = UnfoldedBlock::new(OPEN_RING, Language::English, 420.0);
    let active = ring.active_filters();
    // Off: the fill in gray, then the open places of the item as a tag.
    assert_eq!(ring.color_of("1 of 3 ·"), Some(color::WEAK));
    assert_eq!(ring.color_of("2 open"), Some(color::ACCENT));
    assert_eq!(ring.find("1 or more"), None);
    assert!(!ring.is_checked("2 open prefixes or more"));

    ring.click("2 open");
    assert_eq!(ring.color_of("2 open"), Some(color::ON_ACCENT));
    assert_eq!(ring.color_of("1 or more"), Some(color::ACCENT));
    assert!(ring.is_checked("2 open prefixes or more"));
    assert!(!ring.is_checked("1 open prefix or more"));
    assert_eq!(ring.active_filters(), active + 1);

    // One lit at a time.
    ring.click("1 or more");
    assert_eq!(ring.color_of("2 open"), Some(color::ACCENT));
    assert_eq!(ring.color_of("1 or more"), Some(color::ON_ACCENT));
    assert_eq!(ring.active_filters(), active + 1);

    // The tag lit, clicked: off, its other tag gone; the tag of the suffixes never moved.
    ring.click("1 or more");
    assert_eq!(ring.color_of("2 open"), Some(color::ACCENT));
    assert_eq!(ring.find("1 or more"), None);
    assert_eq!(ring.color_of("1 open"), Some(color::ACCENT));
    assert_eq!(ring.active_filters(), active);
}

#[test]
fn an_item_that_cant_be_crafted_any_more_keeps_the_words_of_its_open_places() {
    let corrupted = format!("{OPEN_RING}\n--------\nCorrupted");
    let mut ring = UnfoldedBlock::new(&corrupted, Language::English, 420.0);

    // One text after its title, lighter while a place is open: nothing to click.
    assert_eq!(ring.color_of("1 of 3 · 2 open"), Some(color::ACCENT));
    assert_eq!(ring.find("2 open"), None);
    let active = ring.active_filters();
    ring.click("1 of 3 · 2 open");
    assert_eq!(ring.active_filters(), active);
}

#[test]
fn the_keyboard_stays_on_the_first_tag_when_the_one_of_fewer_places_turns_the_filter_off() {
    let mut ring = UnfoldedBlock::new(OPEN_RING, Language::English, 420.0);
    let first = (Role::CheckBox, "2 open prefixes or more".to_owned());
    let fewer = (Role::CheckBox, "1 open prefix or more".to_owned());
    ring.screen_reader_tree();
    for _ in 0..40 {
        ring.press(egui::Key::Tab);
        if ring.focused() == first {
            break;
        }
    }
    assert_eq!(ring.focused(), first);

    // Lit with the keyboard, then the tag beside it.
    ring.press(egui::Key::Enter);
    ring.press(egui::Key::Tab);
    assert_eq!(ring.focused(), fewer);
    ring.press(egui::Key::Enter);
    assert!(ring.is_checked("1 open prefix or more"));

    // Off: its tag goes, and the keyboard with it to the one left.
    ring.press(egui::Key::Enter);
    assert_eq!(ring.find("1 or more"), None);
    assert_eq!(ring.focused(), first);
}

/// Unchecks the first stat checked of the item of `block`, so that both buttons of its filters
/// have something to do.
fn uncheck_one_stat(block: &mut UnfoldedBlock) {
    block.with_stats(|stats, filters| {
        let (key, filter) = stats
            .checked(filters)
            .into_iter()
            .find(|(key, _)| !key.tells_what_the_item_is())
            .expect("a stat checked");
        filters.uncheck(key, filter);
    });
}

#[test]
fn a_click_unchecks_every_stat_and_another_brings_the_filters_back() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    assert_eq!(ring.active_filters(), 5);
    // As the item starts: nothing to bring back.
    assert!(ring.find("Uncheck all").is_some());
    assert_eq!(ring.find("Reset"), None);

    ring.click("Uncheck all");
    // The base and the rarity.
    assert_eq!(ring.active_filters(), 2);
    assert_eq!(ring.find("Uncheck all"), None);

    ring.click("Reset");
    assert_eq!(ring.active_filters(), 5);
    assert!(ring.find("Uncheck all").is_some());
    assert_eq!(ring.find("Reset"), None);
}

#[test]
fn both_buttons_show_once_a_stat_is_unchecked_while_others_stay_checked() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    uncheck_one_stat(&mut ring);
    assert_eq!(ring.active_filters(), 4);
    assert!(ring.find("Uncheck all").is_some());
    assert!(ring.find("Reset").is_some());

    ring.click("Reset");
    assert_eq!(ring.active_filters(), 5);
    assert_eq!(ring.find("Reset"), None);
}

#[test]
fn a_button_of_the_filters_is_a_pill_lit_under_the_pointer() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    uncheck_one_stat(&mut ring);
    for label in ["Uncheck all", "Reset"] {
        // As the pill of the stats beside it.
        assert_eq!(ring.color_of(label), ring.color_of("Hide stats"), "{label}");
        assert_eq!(ring.color_of(label), Some(color::TEXT), "{label}");
        let (pill, _) = ring.find(label).expect(label);
        ring.frame(vec![egui::Event::PointerMoved(pill.center())]);
        assert_eq!(ring.color_of(label), Some(color::ACCENT), "{label}");
    }
}

#[test]
fn the_second_click_of_a_double_click_leaves_the_button_that_took_its_place() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    let (uncheck, _) = ring.find("Uncheck all").expect("Uncheck all");
    let [moved, pressed, released] = click_frames(uncheck.center());
    ring.frame(moved);
    ring.frame(pressed.clone());
    ring.frame(released.clone());
    assert_eq!(ring.active_filters(), 2);

    // "Reset" is under the pointer by then: the second click must not undo the first.
    ring.frame(pressed);
    ring.frame(released);
    assert_eq!(ring.active_filters(), 2);
    let (reset, _) = ring.find("Reset").expect("Reset");
    assert!(reset.x_range().contains(uncheck.center().x));

    // A click of its own brings the filters back.
    ring.click("Reset");
    assert_eq!(ring.active_filters(), 5);
}

#[test]
fn the_tooltip_of_uncheck_all_says_what_stays_on_the_item() {
    for (text, tooltip) in [
        (
            include_str!("../../../item/test-items/en-owner-rare-waystone.txt"),
            Message::UncheckAllWaystoneTooltip,
        ),
        (BREACH_RING, Message::UncheckAllTooltip),
    ] {
        let item = Item::parse(&CopiedItem::from_text(text).expect("an item")).expect("read");
        assert_eq!(uncheck_all_tooltip(&item), tooltip);
    }
}

#[test]
fn enter_pressed_again_on_uncheck_all_leaves_the_stats_of_a_unique_unchecked() {
    let unique = include_str!("../../../item/test-items/en-unique-focus.txt");
    let mut unique = UnfoldedBlock::new(unique, Language::English, 420.0);
    assert_ne!(unique.active_filters(), 0);
    // The pill of the stats, then the one that unchecks them.
    unique.press(egui::Key::Tab);
    unique.press(egui::Key::Tab);
    assert_eq!(unique.color_of("Uncheck all"), Some(color::ACCENT));

    // Neither the number of filters, gone at 0, nor "Uncheck all", gone once done, must hand
    // the keyboard to "Reset", drawn in its place.
    for _ in 0..2 {
        unique.press(egui::Key::Enter);
        assert_eq!(unique.active_filters(), 0);
    }
}

#[test]
fn the_number_of_filters_is_told_to_the_screen_readers() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    ring.ctx.enable_accesskit();
    let update = ring.run(vec![]).platform_output.accesskit_update;
    let nodes = update.expect("what the screen readers are told").nodes;
    assert!(
        nodes
            .iter()
            .any(|(_, node)| node.role() == Role::Label && node.value() == Some("5 filters"))
    );
}

#[test]
fn a_number_being_typed_is_dropped_by_reset_and_kept_by_uncheck_all() {
    let mana = |ring: &mut UnfoldedBlock| {
        let key = FilterKey::Pseudo(Pseudo::Mana);
        ring.with_stats(|stats, filters| stats.filters(filters))
            .into_iter()
            .find(|(found, _)| *found == key)
            .map(|(_, filter)| filter)
            .expect("the total of mana")
    };
    let start = mana(&mut UnfoldedBlock::new(
        BREACH_RING,
        Language::English,
        420.0,
    ));
    assert_eq!((start.checked, start.minimum.as_str()), (true, "68"));
    for in_one_frame in [false, true] {
        let typed_then_clicked = |label| {
            let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
            // The total of mana, the first field at 68; the caret at the end of its minimum.
            let (field, _) = ring.find("68").expect("its minimum");
            ring.click_at(field.right_center(), false);
            ring.frame(vec![egui::Event::Text("5".to_owned())]);
            assert!(ring.ctx.text_edit_focused());
            assert_ne!(mana(&mut ring), start, "typed in");
            let (pill, _) = ring.find(label).expect(label);
            ring.click_at(pill.center(), in_one_frame);
            assert!(!ring.ctx.text_edit_focused());
            ring
        };

        let mut reset = typed_then_clicked("Reset");
        assert_eq!(mana(&mut reset), start);
        assert!(!reset.with_stats(|stats, filters| stats.differs_from_start(filters)));

        let mut unchecked = typed_then_clicked("Uncheck all");
        assert_eq!(
            mana(&mut unchecked),
            Filter {
                checked: false,
                minimum: "685".to_owned(),
                ..start.clone()
            }
        );
        assert_eq!(unchecked.active_filters(), 2);
    }
}

#[test]
fn the_buttons_show_with_the_stats_unfolded_and_something_to_do() {
    // A skill gem as it starts: neither.
    let gem = include_str!("../../../item/test-items/en-owner-skill-gem.txt");
    let mut gem = UnfoldedBlock::new(gem, Language::English, 420.0);
    assert_eq!(gem.find("Uncheck all"), None);
    assert_eq!(gem.find("Reset"), None);
    // One of its filters changed: "Reset" comes; "Uncheck all" never, which could reach
    // nothing of a gem.
    gem.with_stats(|stats, filters| {
        let (key, filter) = stats.filters(filters).swap_remove(0);
        let changed = Filter {
            checked: !filter.checked,
            ..filter
        };
        filters.set(key, changed);
    });
    assert_eq!(gem.find("Uncheck all"), None);
    assert!(gem.find("Reset").is_some());

    // Folded: the pill and the number of filters alone.
    let item = Item::parse(&CopiedItem::from_text(BREACH_RING).expect("an item")).expect("read");
    let stats = bare_stats(&item, None);
    let i18n = Translator::new(Language::English);
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut filters = Filters::default();
    let output = crate::ui::fixtures::run_frame(&ctx, egui::RawInput::default(), |ui| {
        ItemBlock::new(&stats, &mut filters, &i18n).show(ui);
    });
    let texts = crate::ui::fixtures::drawn_texts(&output.shapes);
    assert!(
        !texts
            .iter()
            .any(|text| text == "Uncheck all" || text == "Reset"),
        "{texts:?}"
    );
}

/// Where the words of the row of the pill of the stats are drawn, both buttons of the filters
/// having something to do.
struct FiltersRow {
    /// The words of the pill of the stats.
    stats_pill: egui::Rect,
    /// The number of active filters, when it is drawn.
    count: Option<egui::Rect>,
    /// The words of **Reset**.
    reset: egui::Rect,
    /// The words of **Uncheck all**.
    uncheck: egui::Rect,
}

impl FiltersRow {
    /// The row of the item copied as `text`, a stat unchecked, in a window `width` across with
    /// the interface in `language`.
    fn of(text: &str, language: Language, width: f32) -> Self {
        let mut block = UnfoldedBlock::new(text, language, width);
        uncheck_one_stat(&mut block);
        let drawn = block.frame(vec![]);
        let place = |label: &str| {
            drawn
                .iter()
                .find(|(text, ..)| text.ends_with(label))
                .map(|(_, rect, _)| *rect)
        };
        let [stats_pill, count, reset, uncheck] = match language {
            Language::English => ["Hide stats", "filters", "Reset", "Uncheck all"],
            Language::French => ["Masquer les stats", "filtres", "Rétablir", "Tout décocher"],
        };
        Self {
            stats_pill: place(stats_pill).expect("the pill of the stats"),
            count: place(count),
            reset: place(reset).expect("Reset"),
            uncheck: place(uncheck).expect("Uncheck all"),
        }
    }
}

/// The space on the left and on the right of the words of a pill.
const PILL_SIDE: f32 = widgets::PILL_PADDING.x;

#[test]
fn the_buttons_end_at_the_right_edge_and_the_number_of_filters_leaves_them_its_room() {
    let french_focus = include_str!("../../../item/test-items/fr-rare-focus-kurgal.txt");
    for (text, language, width, has_room) in [
        (BREACH_RING, Language::English, crate::WINDOW_SIZE[0], true),
        (french_focus, Language::French, crate::WINDOW_SIZE[0], true),
        // The narrowest window: the number of filters isn't drawn, the pills are whole.
        (
            french_focus,
            Language::French,
            crate::MIN_WINDOW_SIZE[0],
            false,
        ),
    ] {
        let row = FiltersRow::of(text, language, width);
        let edge = width - size::BAND_PADDING;
        assert!(
            (row.uncheck.right() + PILL_SIDE - edge).abs() < 1.5,
            "{width}"
        );
        let between = row.uncheck.left() - row.reset.right() - 2.0 * PILL_SIDE;
        assert!((between - FILTER_BUTTONS_GAP).abs() < 1.5, "{width}");
        assert_eq!(row.count.is_some(), has_room, "{width}");
        if let Some(count) = row.count {
            assert!(count.right() + FILTERS_GAP <= row.reset.left() - PILL_SIDE + 1.5);
        }
        // Nothing runs over the pill of the stats.
        let after_pill = row
            .count
            .map_or(row.reset.left() - PILL_SIDE, |count| count.left());
        assert!(row.stats_pill.right() + PILL_SIDE < after_pill, "{width}");
    }
}

#[test]
fn the_number_of_filters_is_drawn_while_it_stays_as_far_from_the_buttons_as_from_the_pill() {
    let french_focus = include_str!("../../../item/test-items/fr-rare-focus-kurgal.txt");
    let wide = FiltersRow::of(french_focus, Language::French, crate::WINDOW_SIZE[0]);
    let count = wide.count.expect("room for the number in this window");
    // The narrowest window whose row holds the pill of the stats, the number and both
    // buttons, the number as far from the buttons as from the pill.
    let buttons = wide.uncheck.right() - wide.reset.left() + 2.0 * PILL_SIDE;
    let narrowest = wide.stats_pill.right()
        + PILL_SIDE
        + FILTERS_GAP
        + count.width()
        + FILTERS_GAP
        + buttons
        + size::BAND_PADDING;

    for (width, has_room) in [
        (narrowest + 1.0, true),
        // A pixel short of it: not drawn, though it would fit closer to the buttons.
        (narrowest - 1.0, false),
        // Half the gap short of it: the number 5 px from **Reset**, were it drawn.
        (narrowest - FILTERS_GAP / 2.0, false),
    ] {
        let row = FiltersRow::of(french_focus, Language::French, width);
        assert_eq!(row.count.is_some(), has_room, "{width} for {narrowest}");
    }
}

#[test]
fn a_click_on_the_text_of_a_filter_or_on_its_roll_checks_it_as_its_checkbox_does() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    assert!(!ring.is_checked(LIFE_PER_KILL));
    assert_eq!(ring.active_filters(), 5);

    ring.click(LIFE_PER_KILL);
    assert!(ring.is_checked(LIFE_PER_KILL));
    assert_eq!(ring.active_filters(), 6);
    // Its tier, then its ranges, under the text.
    ring.click("T2");
    assert!(!ring.is_checked(LIFE_PER_KILL));
    ring.click("29–40");
    assert!(ring.is_checked(LIFE_PER_KILL));
    assert_eq!(ring.active_filters(), 6);
}

#[test]
fn a_click_after_a_short_text_in_its_column_checks_its_filter() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    let rarity = "Rarity: Rare";
    assert!(ring.is_checked(rarity));
    let (text, _) = ring.find(rarity).expect("the rarity");
    // Its row has no range field: its column runs to the right edge of the block.
    ring.click_at(egui::pos2(text.right() + 40.0, text.center().y), false);
    assert!(!ring.is_checked(rarity));
}

#[test]
fn a_click_on_the_range_field_of_a_filter_edits_it_and_checks_nothing() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    // The minimum of the life per enemy killed.
    ring.click("32");
    assert!(ring.ctx.text_edit_focused());
    assert!(!ring.is_checked(LIFE_PER_KILL));
}

#[test]
fn a_click_on_the_base_type_shows_the_class_searched_in_the_same_frame() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    let (base, class) = ("Base: Breach Ring", "Class searched: Rings");
    assert!(ring.find(class).is_none());
    let (text, _) = ring.find(base).expect("the base");
    let [moved, pressed, released] = click_frames(text.center());
    ring.frame(moved);
    ring.frame(pressed);
    let drawn = ring.frame(released);
    assert!(drawn.iter().any(|(text, ..)| text == class), "{drawn:?}");

    // The class searched, under the base, checks it again.
    ring.click(class);
    assert!(ring.is_checked(base));
    assert!(ring.find(class).is_none());
}

#[test]
fn the_pointer_is_a_hand_over_the_text_of_a_filter() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    let (text, _) = ring.find(LIFE_PER_KILL).expect("the line");
    let over = ring.run(vec![egui::Event::PointerMoved(text.center())]);
    assert_eq!(over.platform_output.cursor_icon, CursorIcon::PointingHand);
    // Not over the title of its group, which checks nothing.
    let (title, _) = ring.find("SUFFIXES").expect("the group");
    let over = ring.run(vec![egui::Event::PointerMoved(title.center())]);
    assert_eq!(over.platform_output.cursor_icon, CursorIcon::Default);
}

#[test]
fn the_text_of_a_line_the_trade_site_cant_search_checks_nothing() {
    let boots = "Item Class: Boots\nRarity: Unique\nStormtread\nLattice Sandals\n--------\n\
                 Item Level: 72\n--------\n\
                 { Unique Modifier }\n+52(40-60) to maximum Life\n\
                 { Unique Modifier }\nGain 3(2-4) Thunder Charges when you Dodge Roll";
    let mut boots = UnfoldedBlock::new(boots, Language::English, 420.0);
    let line = "Gain 3 Thunder Charges when you Dodge Roll";
    let (text, _) = boots.find(line).expect("the line");
    let over = boots.run(vec![egui::Event::PointerMoved(text.center())]);
    // Not a filter: its text can still be selected.
    assert_ne!(over.platform_output.cursor_icon, CursorIcon::PointingHand);
    let checked = boots.active_filters();
    boots.click(line);
    assert_eq!(boots.active_filters(), checked);
}

#[test]
fn the_tooltip_of_the_text_of_a_filter_still_shows_under_the_pointer() {
    let ring = include_str!("../../../item/test-items/en-owner-rare-ring-catalyst.txt");
    let mut ring = UnfoldedBlock::new(ring, Language::English, 420.0);
    let (quality, _) = ring.find("Cold quality: 20%").expect("the quality filter");
    let tooltip = Translator::new(Language::English).text(Message::FilterAnyQualityKind);
    assert!(ring.find(&tooltip).is_none());

    let output = ring.hover(quality.center(), 1.0);
    let texts = crate::ui::fixtures::drawn_texts(&output.shapes);
    assert!(texts.contains(&tooltip), "{texts:?}");
}

#[test]
fn the_title_of_the_defences_and_of_a_weapon_says_the_quality_compared_and_its_tooltip_why() {
    // The owner's crown and mace, without quality: their numbers were brought to 20 %.
    let crown = include_str!("../../../item/test-items/en-owner-rare-helmet-amanamu.txt");
    let mace = include_str!("../../../item/test-items/en-owner-rare-two-hand-mace-fractured.txt");
    let said = [
        (
            Language::English,
            "at 20% quality",
            "The trade site compares every offer at 20% quality, or at its own when higher.",
        ),
        (
            Language::French,
            "à 20% de qualité",
            "Le site d'échange compare chaque offre à 20% de qualité, ou à la sienne si elle \
             est plus haute.",
        ),
    ];
    for item in [crown, mace] {
        for (language, words, tooltip) in said {
            let mut block = UnfoldedBlock::new(item, language, 420.0);
            let (place, tint) = block.find(words).expect(words);
            // In the style of the fill of the prefixes.
            assert_eq!(tint, color::WEAK);
            assert!(block.find(tooltip).is_none());

            let output = block.hover(place.center(), 1.0);
            let texts = crate::ui::fixtures::drawn_texts(&output.shapes);
            assert!(texts.iter().any(|text| text == tooltip), "{texts:?}");
        }
    }
    assert!(
        UnfoldedBlock::new(mace, Language::English, 420.0)
            .find("Physical DPS: 193")
            .is_some()
    );
    // A tiara and a bow at 20 % of quality show their own numbers: their title alone.
    let tiara = include_str!("../../../item/test-items/en-owner-trade-rare-helmet-fractured.txt");
    let bow = include_str!("../../../item/test-items/en-owner-1-0-rare-bow-fractured.txt");
    for (item, title, number) in [
        (tiara, "DEFENCES", "Energy Shield: 511"),
        (bow, "WEAPON", "Physical DPS: 99"),
    ] {
        let mut block = UnfoldedBlock::new(item, Language::English, 420.0);
        assert!(block.find(title).is_some(), "{title}");
        assert!(block.find(number).is_some(), "{number}");
        assert!(block.find("at 20% quality").is_none(), "{title}");
    }
}

#[test]
fn each_filter_is_one_stop_of_the_keyboard_its_checkbox() {
    let mut ring = UnfoldedBlock::new(BREACH_RING, Language::English, 420.0);
    let checkbox = |label: &str| (Role::CheckBox, label.to_owned());
    // Tab up to the checkbox of the first filter, past what the block shows above it.
    let first = checkbox("Base: Breach Ring");
    let mut presses = 0;
    while ring.focused() != first {
        assert!(presses < 10, "no checkbox of the base");
        ring.press(egui::Key::Tab);
        presses += 1;
    }
    let mut stops = Vec::new();
    for _ in 0..5 {
        ring.press(egui::Key::Tab);
        stops.push(ring.focused());
    }
    let field = (Role::TextInput, String::new());
    assert_eq!(
        stops,
        [
            checkbox("Rarity: Rare"),
            checkbox("Item level: 77"),
            // Its minimum and its maximum.
            field.clone(),
            field,
            checkbox("+18% total to Chaos Resistance"),
        ]
    );
}

/// Where the pills of the item copied as `text` are drawn under its row of the item history, `width`
/// across, its stats unfolded or not: each with its label.
fn pills_under_its_row(
    text: &str,
    language: Language,
    (width, stats_open): (f32, bool),
) -> Vec<(String, egui::Rect)> {
    let mut block = UnfoldedBlock::new(text, language, width);
    uncheck_one_stat(&mut block);
    let i18n = Translator::new(language);
    let labels = [
        Message::HideStats,
        Message::ResetFilters,
        Message::UncheckAll,
        Message::CheckOnTrade,
    ]
    .map(|message| i18n.text(message));
    let ctx = block.ctx.clone();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            vec2(width, 2000.0),
        )),
        ..Default::default()
    };
    let output = block.with_stats(|stats, filters| {
        crate::ui::fixtures::run_frame(&ctx, input, |ui| {
            ItemBlock::new(stats, filters, &i18n)
                .tradable(true)
                .stats_open(stats_open)
                .title_place(TitlePlace::Row)
                .show(ui);
        })
    });
    let texts = drawn_text_shapes(&output.shapes);
    assert!(
        !texts
            .iter()
            .any(|shape| shape.galley.text() == block.item.title()),
        "its row writes its name"
    );
    texts
        .into_iter()
        .filter(|shape| labels.iter().any(|label| label == shape.galley.text()))
        .map(|shape| (shape.galley.text().to_owned(), shape.visual_bounding_rect()))
        .collect()
}

#[test]
fn check_on_trade_ends_the_row_of_the_stats_under_the_row_of_the_item() {
    let edge = |width: f32| width - size::BAND_PADDING - PILL_SIDE;
    let labels = |pills: &[(String, egui::Rect)]| -> Vec<String> {
        pills.iter().map(|(label, _)| label.clone()).collect()
    };
    let french_focus = include_str!("../../../item/test-items/fr-rare-focus-kurgal.txt");

    // Folded: at the right edge.
    let folded = pills_under_its_row(BREACH_RING, Language::English, (420.0, false));
    assert_eq!(labels(&folded), ["Check on trade"]);
    assert!((folded[0].1.right() - edge(420.0)).abs() < 1.5);

    // Unfolded: the buttons of the filters before it on the same row.
    let wide = pills_under_its_row(BREACH_RING, Language::English, (420.0, true));
    assert_eq!(
        labels(&wide),
        ["Hide stats", "Reset", "Uncheck all", "Check on trade"]
    );
    for pair in wide.windows(2) {
        assert!((pair[0].1.center().y - pair[1].1.center().y).abs() < 1.5);
        assert!(pair[0].1.right() + 2.0 * PILL_SIDE < pair[1].1.left());
    }
    assert!((wide[3].1.right() - edge(420.0)).abs() < 1.5);

    // No room for the four: these buttons on a row of their own, at the right edge too.
    for (text, language, width) in [
        (BREACH_RING, Language::English, 360.0),
        (french_focus, Language::French, 420.0),
    ] {
        let narrow = pills_under_its_row(text, language, (width, true));
        let [stats, trade, reset, uncheck] = &narrow[..] else {
            panic!("four pills in {narrow:?}");
        };
        assert!((stats.1.center().y - trade.1.center().y).abs() < 1.5);
        assert!(reset.1.top() > trade.1.bottom() && uncheck.1.top() > trade.1.bottom());
        for pill in [trade, uncheck] {
            assert!((pill.1.right() - edge(width)).abs() < 1.5, "{narrow:?}");
        }
    }
}
