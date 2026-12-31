//! The blocks of an item drawn without a screen, with every copied test item: nothing is
//! checked but that the drawing ends. A panic while drawing (an index past the end, a slice
//! inside a character) closes the application in the middle of a game, and the tests of the
//! models never run the drawing.

use std::time::Duration;

use egui::{Context, Event, RawInput, Rect, pos2, vec2};

use super::fixtures::{league, prices_of};
use super::*;
use crate::i18n::Message;
use crate::item::{Item, test_items};
use crate::language::Language;
use crate::market::{self, MarketEvent};
use crate::offers_state::OffersState;
use crate::trade::offers::fixtures::{every_currency_offer, every_item_offer};
use crate::trade::query::{Query, SearchKind, Sellers};
use crate::trade::search::{Answer, Failure, Order, Outcome, Rest, WaitCause};

/// The window over the game, and the main one at the narrowest the player can give it (`main.rs`),
/// each with its width.
const WINDOWS: [(Window, f32); 2] = [(Window::OverTheGame, 420.0), (Window::Main, 360.0)];
/// Tall enough for every block to be drawn whole, and for the pointer to reach the last row of
/// offers: each frame checks it.
const HEIGHT: f32 = 2400.0;
/// Between two places of the pointer going down the window: less than a row of offers.
const POINTER_STEP: f32 = 18.0;

/// Copies the item `text` with Ctrl+C on `desk`.
fn copy(desk: &mut Desk, text: &str) {
    let copied = ClipboardEvent::Copied {
        item: CopiedItem::from_text(text).expect("an item"),
        hotkey: None,
    };
    desk.take_in(copied, Instant::now(), SystemTime::now());
}

/// A desk showing the copied item `text`.
fn desk_showing(text: &str) -> Desk {
    let mut desk = Desk::new(Some(league()));
    copy(&mut desk, text);
    desk
}

/// The answer of the trade site to a search of `kind`, with offers of every kind the tests
/// have and more to fetch.
fn answer(kind: SearchKind, language: Language) -> Answer {
    let now = Instant::now();
    let offers = match kind {
        SearchKind::Items => every_item_offer(language),
        SearchKind::Currency => every_currency_offer(),
    };
    Answer {
        outcome: Outcome::Found {
            offers,
            total: 1234,
            rest: Rest::new(language, "Q1", &["k"]),
        },
        next_search: now,
        unread_limits: crate::trade::UnreadLimits::default(),
    }
}

/// What the trade site may answer to a search, the limits letting the next one wait.
fn failure(outcome: Outcome) -> Answer {
    let later = Instant::now() + Duration::from_mins(5);
    Answer {
        outcome,
        next_search: later,
        unread_limits: crate::trade::UnreadLimits::default(),
    }
}

/// The interface as the application sets it up, without a screen.
fn context() -> Context {
    let ctx = Context::default();
    ui::install(&ctx);
    ctx
}

/// What was drawn, so that the test tells when it no longer draws what it is for.
#[derive(Default)]
struct Drawn {
    frames: usize,
    /// The time of egui, which goes on at each frame, whatever the item.
    time: f64,
    /// The frames with a layer above the blocks: the tooltip of an offer.
    with_a_tooltip: usize,
    with_a_fixed_price: usize,
    with_offers_of_items: usize,
    with_offers_of_a_currency: usize,
    /// The frames whose price block wrote an estimated price, those where it wrote the
    /// dashes of an item to estimate, and those where it wrote the line that asks for a
    /// modifier to be checked.
    with_an_estimate: usize,
    with_dashes: usize,
    with_a_check_hint: usize,
}

/// How a frame is drawn.
#[derive(Clone, Copy)]
struct FrameSetup {
    window: Window,
    width: f32,
    /// The height of the pointer, in points, in the middle of the window; none without a
    /// pointer.
    pointer_height: Option<f32>,
    stats_open: bool,
    prices: PricesState,
}

/// An item shown on a desk, and the language of the interface.
struct Scene {
    desk: Desk,
    i18n: Translator,
}

impl Scene {
    fn new(text: &str, interface: Language) -> Self {
        Self {
            desk: desk_showing(text),
            i18n: Translator::new(interface),
        }
    }

    /// The item shown, read: every test item is.
    fn item(&self) -> &Item {
        self.desk.reported_item().expect("an item the parser reads")
    }

    /// The kind of the search of the item, when it can be searched.
    fn search_kind(&self) -> Option<SearchKind> {
        self.desk.session.trade(self.item()).search_kind()
    }

    /// Draws one frame as `setup` says; the height of the blocks.
    fn draw(&mut self, ctx: &Context, drawn: &mut Drawn, setup: FrameSetup) -> f32 {
        let FrameSetup {
            window,
            width,
            pointer_height,
            stats_open,
            prices,
        } = setup;
        drawn.time += 0.1;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, HEIGHT))),
            time: Some(drawn.time),
            events: pointer_height
                .map(|y| Event::PointerMoved(pos2(width * 0.5, y)))
                .into_iter()
                .collect(),
            ..Default::default()
        };
        let around = Surroundings {
            prices,
            to_top: false,
            window,
            filter_settings: FilterSettings::default(),
            sellers: Sellers::default(),
            hotkey_searches: true,
            copy_keys: CopyKeys::Game,
        };
        self.desk.stats_open = stats_open;
        let mut shown = None;
        let output = ui::fixtures::run_frame(ctx, input, |ui| {
            shown = self.desk.show(ui, &self.i18n, around);
        });
        let shown = shown.expect("an item shown");
        assert_eq!(
            shown.request, None,
            "a pointer that only moves asks for nothing"
        );
        assert!(
            shown.height <= HEIGHT,
            "blocks {} points tall, their last rows out of a window of {HEIGHT}",
            shown.height
        );
        drawn.frames += 1;
        let above = ctx.memory(|memory| {
            let layers = memory.areas().visible_layer_ids();
            layers.iter().any(|layer| layer.order > egui::Order::Middle)
        });
        drawn.with_a_tooltip += usize::from(above);
        drawn.with_a_fixed_price += usize::from(self.desk.session.fixed_price(self.item()).is_ok());
        // By what the price block wrote, not by its rule told again.
        let texts = crate::ui::fixtures::drawn_texts(&output.shapes);
        let wrote = |text: &str| usize::from(texts.iter().any(|drawn| drawn == text));
        // The note of an estimate, which only an estimated price writes: from its only offer,
        // as the answers of this test give it.
        let note = self.i18n.estimate_median(1, None, None);
        drawn.with_an_estimate += wrote(&note);
        drawn.with_dashes += wrote("—");
        let check = self.i18n.text(Message::CheckToEstimate);
        drawn.with_a_check_hint += wrote(&check);
        match &self
            .desk
            .history
            .shown_in(Window::OverTheGame)
            .expect("an item shown")
            .offers
        {
            OffersState::Found(items) => match items.search.query {
                Query::Items(_) => drawn.with_offers_of_items += 1,
                Query::Currency(_) => drawn.with_offers_of_a_currency += 1,
            },
            OffersState::Idle
            | OffersState::Searching(_)
            | OffersState::Failed(_)
            | OffersState::Limited(_)
            | OffersState::Forgotten(_) => {}
        }
        shown.height
    }

    /// Draws the item at both widths, its stats open then closed, in each state of the
    /// prices.
    fn draw_each_way(&mut self, ctx: &Context, drawn: &mut Drawn) {
        let states = [
            PricesState::Downloading { progress: 0.4 },
            PricesState::Unavailable(market::Failure::Unreachable),
            PricesState::Unavailable(market::Failure::Unreadable),
            PricesState::Known {
                age: Duration::from_mins(10),
                failure: None,
            },
            PricesState::Known {
                age: Duration::from_hours(30),
                failure: Some(market::Failure::Unreachable),
            },
            PricesState::Known {
                age: Duration::from_hours(30),
                failure: Some(market::Failure::Unreadable),
            },
        ];
        for (window, width) in WINDOWS {
            for (prices, stats_open) in states.into_iter().zip([true, false].into_iter().cycle()) {
                let setup = FrameSetup {
                    window,
                    width,
                    pointer_height: None,
                    stats_open,
                    prices,
                };
                self.draw(ctx, drawn, setup);
            }
        }
    }

    /// Draws the item with the pointer going down its blocks, over each row.
    fn draw_under_the_pointer(&mut self, ctx: &Context, drawn: &mut Drawn) {
        let known = PricesState::Known {
            age: Duration::from_mins(10),
            failure: None,
        };
        let setup = FrameSetup {
            // At its default width.
            window: Window::Main,
            width: crate::WINDOW_SIZE[0],
            pointer_height: None,
            stats_open: true,
            prices: known,
        };
        let height = self.draw(ctx, drawn, setup);
        let mut pointer_height = 0.0;
        while pointer_height < height {
            let under_the_pointer = FrameSetup {
                pointer_height: Some(pointer_height),
                ..setup
            };
            self.draw(ctx, drawn, under_the_pointer);
            pointer_height += POINTER_STEP;
        }
    }

    /// Searches the offers of the item, as a click on the search block does, and takes
    /// `answer` in.
    fn search_answered(&mut self, answer: Answer) {
        let search = self
            .desk
            .shown_search(Window::Main, FilterSettings::default(), Sellers::default())
            .expect("a search for an item with a kind");
        assert!(matches!(
            (&search.query, self.search_kind()),
            (Query::Items(_), Some(SearchKind::Items))
                | (Query::Currency(_), Some(SearchKind::Currency))
        ));
        assert!(self.click(search).is_some(), "the search is allowed");
        self.answered(answer);
    }

    /// Sends `search`, as a click on the search block does.
    fn click(&mut self, search: Search) -> Option<Order> {
        self.desk.search(Window::Main, search, Instant::now())
    }

    /// Asks the next offers, as a click on the double chevron does.
    fn more(&mut self) -> Option<Order> {
        self.desk.more(Window::Main)
    }

    /// Takes `answer` in, that of the order awaited.
    fn answered(&mut self, answer: Answer) {
        self.desk
            .apply_search_event(SearchEvent::Answered(answer), SystemTime::now());
    }
}

/// Every state of the offers of the item of `scene`, drawn.
fn draw_the_offers(scene: &mut Scene, ctx: &Context, drawn: &mut Drawn, kind: SearchKind) {
    let interface = scene.i18n.language();
    // Searching.
    let search = scene
        .desk
        .shown_search(Window::Main, FilterSettings::default(), Sellers::default())
        .expect("a search for an item with a kind");
    let _ = scene.click(search);
    scene.draw_each_way(ctx, drawn);
    // Its offers, then the next ones asked, which don't come.
    scene.answered(answer(kind, interface));
    scene.draw_each_way(ctx, drawn);
    scene.draw_under_the_pointer(ctx, drawn);
    let _ = scene.more();
    scene.draw_each_way(ctx, drawn);
    if scene.desk.gate.is_busy() {
        scene.answered(Answer {
            outcome: Outcome::Failed(Failure::Unreadable),
            ..answer(kind, interface)
        });
        scene.draw_each_way(ctx, drawn);
    }
    // No offer at all.
    let none = Outcome::Found {
        offers: Vec::new(),
        total: 0,
        rest: Rest::new(interface, "Q2", &[]),
    };
    scene.search_answered(Answer {
        outcome: none,
        ..answer(kind, interface)
    });
    scene.draw_each_way(ctx, drawn);
    // The trade site can't be reached, turns the search down, asks for an account, can't be
    // read, then refuses, with a long wait: without naming a limit, whose line has a hint under
    // it too (the wait allows no other search).
    for failure in [
        Failure::Unreachable,
        Failure::Refused,
        Failure::AccountNeeded,
        Failure::Unreadable,
    ] {
        scene.search_answered(Answer {
            outcome: Outcome::Failed(failure),
            ..answer(kind, interface)
        });
        scene.draw_each_way(ctx, drawn);
    }
    scene.search_answered(failure(Outcome::Limited {
        until: Instant::now() + Duration::from_mins(5),
        cause: WaitCause::Forbidden,
    }));
    scene.draw_each_way(ctx, drawn);
}

/// The interface review of 2026-11-10: the five `show` of the item view were never run by a
/// test.
#[test]
fn every_test_item_is_drawn_in_english_without_a_panic() {
    draw_every_test_item(Language::English);
}

/// A test for each language of the interface, so that they run side by side.
#[test]
fn every_test_item_is_drawn_in_french_without_a_panic() {
    draw_every_test_item(Language::French);
}

/// Draws every test item, of both languages of the game, with the interface in `interface`.
fn draw_every_test_item(interface: Language) {
    let ctx = context();
    let mut drawn = Drawn::default();
    for (file, text) in test_items::ALL {
        let mut scene = Scene::new(text, interface);
        // Without the prices of the league, nor a search.
        scene.draw_each_way(&ctx, &mut drawn);
        scene.draw_under_the_pointer(&ctx, &mut drawn);
        // With prices, on one offer or unit exchanged, then on many.
        for quantity in [1, 5000] {
            let prices = prices_of(scene.item(), quantity);
            let _ = scene.desk.apply_market(MarketEvent::Prices(prices), &[]);
            // Copied again: it keeps the price of its copy.
            copy(&mut scene.desk, text);
            scene.draw_each_way(&ctx, &mut drawn);
        }
        if let Some(kind) = scene.search_kind() {
            assert!(
                scene
                    .desk
                    .shown_search(Window::Main, FilterSettings::default(), Sellers::default())
                    .is_some(),
                "{file}: a search of {kind:?}"
            );
            draw_the_offers(&mut scene, &ctx, &mut drawn, kind);
        }
    }

    // Not vacuous: each part of the view was drawn many times.
    let items = test_items::ALL.len();
    assert!(drawn.frames > items * 50, "{} frames", drawn.frames);
    assert!(
        drawn.with_a_fixed_price > items,
        "{}",
        drawn.with_a_fixed_price
    );
    assert!(
        drawn.with_offers_of_items > items,
        "{}",
        drawn.with_offers_of_items
    );
    assert!(
        drawn.with_offers_of_a_currency > 0,
        "an item of the currency exchange among the test items"
    );
    assert!(drawn.with_a_tooltip > items, "{}", drawn.with_a_tooltip);
    assert!(drawn.with_an_estimate > items, "{}", drawn.with_an_estimate);
    assert!(drawn.with_dashes > items, "{}", drawn.with_dashes);
    assert!(
        drawn.with_a_check_hint > items,
        "{}",
        drawn.with_a_check_hint
    );
}
