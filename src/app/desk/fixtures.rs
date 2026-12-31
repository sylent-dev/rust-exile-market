//! What the tests of the desk share: the league they show, prices, a few items, a player who copies
//! and searches them, and what a window draws.

use std::time::{Duration, Instant, SystemTime};

use egui::accesskit::Role;
use egui::{Event, Rect, Vec2, pos2, vec2};

use super::*;
use crate::game_data::UniqueModifiers;
use crate::hotkey::Shortcut;
use crate::language::Language;
use crate::offers_state::OffersState;
use crate::offers_state::fixtures::{answer, refusal_kept_until};
use crate::price::fixtures::{history, price_list};
use crate::price::{CurrencyPrice, Price, PriceList, Rates, UniquePrice};
use crate::trade::offers::fixtures::item_offer;
use crate::trade::search::{Outcome, Rest, WaitsAtLaunch};
use crate::ui::fixtures::{click_frames, drawn_bands, drawn_text_shapes, run_frame};

/// The league the desks of the tests show.
pub(super) fn league() -> League {
    League::new("Standard")
}

/// Prices of the league in which `item` has a fixed price whatever it is: as a unique, and as
/// an item of the currency exchange, `quantity` units of it exchanged in the hour.
pub(super) fn prices_of(item: &Item, quantity: u32) -> PriceList {
    let price = Price {
        exalted: 1234.5,
        quantity,
        history: history(&[Some(1200.0), None, Some(0.001), Some(98_765.4)]),
    };
    PriceList {
        league: league(),
        updated: SystemTime::now(),
        rates: Rates {
            chaos: 70.0,
            divine: 700.0,
        },
        uniques: vec![UniquePrice {
            name: item.name().unwrap_or_default().to_owned(),
            base_type: item.base_type().to_owned(),
            price: price.clone(),
            modifiers: UniqueModifiers::default(),
        }],
        currencies: vec![CurrencyPrice {
            name: item.base_type().to_owned(),
            exchange_id: "divine".to_owned(),
            price,
        }],
    }
}

/// A rare ring named `name`, with one modifier.
pub(super) fn rare_ring(name: &str) -> CopiedItem {
    rare_ring_with(name, "+30 to maximum Life")
}

/// A rare ring named `name`, with `modifier` alone.
pub(super) fn rare_ring_with(name: &str, modifier: &str) -> CopiedItem {
    CopiedItem::from_text(&format!(
        "Item Class: Rings\nRarity: Rare\n{name}\nRuby Ring\n--------\nItem Level: 80\n\
         --------\n{modifier}"
    ))
    .expect("an item")
}

/// `item` copied with Ctrl+C.
pub(super) fn copied(item: &CopiedItem) -> ClipboardEvent {
    ClipboardEvent::Copied {
        item: item.clone(),
        hotkey: None,
    }
}

/// A player of Standard: the desk their copies and their clicks reach, with their `settings`.
pub(super) struct Player {
    pub(super) desk: Desk,
    pub(super) settings: Settings,
}

impl Player {
    pub(super) fn new() -> Self {
        Self {
            desk: Desk::new(Some(league())),
            settings: Settings::default(),
        }
    }

    /// The order sent by itself when the hotkey copies `item` at `at`.
    pub(super) fn press(&mut self, item: &CopiedItem, at: Instant) -> Option<Order> {
        let copied = ClipboardEvent::Copied {
            item: item.clone(),
            hotkey: Some(at),
        };
        self.desk.apply_clipboard_event(copied, at, &self.settings)
    }

    /// The order sent by itself when `item` is copied with Ctrl+C at `at`.
    pub(super) fn ctrl_c(&mut self, item: &CopiedItem, at: Instant) -> Option<Order> {
        self.desk
            .apply_clipboard_event(copied(item), at, &self.settings)
    }

    /// The search a click on the search block of the item shown would send.
    pub(super) fn clicked_search(&self) -> Option<Search> {
        self.desk.shown_search(
            Window::OverTheGame,
            self.settings.filter_settings(),
            self.settings.sellers(),
        )
    }

    /// The order sent when the search block of the item shown is clicked at `at`.
    pub(super) fn click(&mut self, at: Instant) -> Option<Order> {
        let search = self.clicked_search()?;
        self.desk.search(Window::OverTheGame, search, at)
    }

    /// The trade site answers the order awaited with `outcome`, the next search allowed at
    /// `next`.
    pub(super) fn site_answers(&mut self, outcome: Outcome, next: Instant) {
        let answered = SearchEvent::Answered(answer(outcome, next));
        self.desk.apply_search_event(answered, SystemTime::now());
    }

    /// The thread of the searches starts, and tells that the limits kept from the last
    /// launch hold every search back until `until`.
    pub(super) fn launched_during_limit(until: Instant) -> Self {
        Self::launched_with(WaitsAtLaunch {
            next_search: until,
            refusal_wait_runs: false,
        })
    }

    /// The thread of the searches starts, and tells that the wait of a refusal kept from the
    /// last launch runs until `until`.
    pub(super) fn launched_during_refusal(until: Instant) -> Self {
        Self::launched_with(refusal_kept_until(until))
    }

    /// The thread of the searches starts, and tells `waits`.
    pub(super) fn launched_with(waits: WaitsAtLaunch) -> Self {
        let mut player = Self::new();
        player
            .desk
            .apply_search_event(SearchEvent::Started(waits), SystemTime::now());
        player
    }

    /// The application quits, and is launched again, without any price yet.
    pub(super) fn launches_again(&self) -> Self {
        let mut player = Self::new();
        let kept = self.desk.history_to_keep();
        player.desk.restore_history(kept, SystemTime::now());
        player
    }

    pub(super) fn offers(&self) -> &OffersState {
        &self
            .desk
            .history
            .shown_in(Window::OverTheGame)
            .expect("an item copied")
            .offers
    }

    /// The price database gives the prices where a Vaal Orb is worth `exalted`, `age` old at
    /// `clock`.
    pub(super) fn prices(&mut self, exalted: f64, clock: SystemTime, age: Duration) {
        let prices = market_of(&league(), exalted, clock - age);
        let _ = self.desk.apply_market(MarketEvent::Prices(prices), &[]);
    }

    /// Copies `item` with Ctrl+C at `clock`.
    pub(super) fn copies(&mut self, item: &CopiedItem, clock: SystemTime) {
        self.desk.take_in(copied(item), Instant::now(), clock);
    }
}

/// The answer to a search of items that found nothing.
pub(super) fn no_offers() -> Outcome {
    Outcome::Found {
        offers: Vec::new(),
        total: 0,
        rest: Rest::new(Language::English, "Q1", &[]),
    }
}

/// A Vaal Orb.
pub(super) fn vaal_orb() -> CopiedItem {
    CopiedItem::from_text("Item Class: Stackable Currency\nRarity: Currency\nVaal Orb")
        .expect("an item")
}

/// The unique Andvarius.
pub(super) fn andvarius() -> CopiedItem {
    CopiedItem::from_text("Item Class: Rings\nRarity: Unique\nAndvarius\nGold Ring")
        .expect("an item")
}

/// The prices of `league` given at `updated`, where a Vaal Orb and an Andvarius are worth
/// `exalted`, and a Divine Orb 400 ex.
pub(super) fn market_of(league: &League, exalted: f64, updated: SystemTime) -> PriceList {
    let mut prices = price_list(&[("vaal", exalted), ("divine", 400.0)]);
    prices.league = league.clone();
    prices.updated = updated;
    prices.uniques.push(UniquePrice {
        name: "Andvarius".to_owned(),
        base_type: "Gold Ring".to_owned(),
        price: prices.currencies[0].price.clone(),
        modifiers: UniqueModifiers::default(),
    });
    prices
}

/// An answer of offers at `amounts` Divine Orbs.
pub(super) fn found_at(amounts: &[f64]) -> Outcome {
    Outcome::Found {
        offers: amounts
            .iter()
            .map(|&amount| item_offer(amount, "divine"))
            .collect(),
        total: 18,
        rest: Rest::new(Language::English, "Q1", &[]),
    }
}

/// The texts `window` draws for `desk`, 900 points high, from top to bottom.
pub(super) fn drawn_texts(desk: &mut Desk, window: Window) -> Vec<String> {
    let mut texts: Vec<(f32, String)> = drawn_in_place(desk, window)
        .into_iter()
        .map(|(text, room)| (room.center().y, text))
        .collect();
    texts.sort_by(|(one, _), (other, _)| one.total_cmp(other));
    texts.into_iter().map(|(_, text)| text).collect()
}

/// The texts `window` draws for `desk`, each with the room it takes, in the order they are drawn.
pub(super) fn drawn_in_place(desk: &mut Desk, window: Window) -> Vec<(String, Rect)> {
    DrawnWindow::new(window, vec2(420.0, 900.0)).frame(desk, Vec::new())
}

/// A window drawn frame after frame without a screen.
pub(super) struct DrawnWindow {
    ctx: egui::Context,
    i18n: Translator,
    window: Window,
    size: Vec2,
    time: f64,
    /// What the last frame that asked something asked of the application.
    request: Option<DeskRequest>,
}

impl DrawnWindow {
    pub(super) fn new(window: Window, size: Vec2) -> Self {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        Self {
            ctx,
            i18n: Translator::new(Language::English),
            window,
            size,
            time: 0.0,
            request: None,
        }
    }

    /// The texts of the frame after `events`, each with the room it takes, in the order they are
    /// drawn.
    pub(super) fn frame(&mut self, desk: &mut Desk, events: Vec<Event>) -> Vec<(String, Rect)> {
        let output = self.run(desk, events);
        drawn_text_shapes(&output.shapes)
            .into_iter()
            .map(|shape| (shape.galley.text().to_owned(), shape.visual_bounding_rect()))
            .collect()
    }

    /// The bands the blocks of the items are drawn on, from top to bottom.
    pub(super) fn bands(&mut self, desk: &mut Desk) -> Vec<Rect> {
        drawn_bands(&self.run(desk, Vec::new()).shapes, self.size.x)
    }

    /// The frame after `events`.
    fn run(&mut self, desk: &mut Desk, events: Vec<Event>) -> egui::FullOutput {
        // Short of the longest click.
        self.time += 0.1;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let around = Surroundings {
            to_top: desk.take_scroll_to_top(),
            ..around(self.window)
        };
        run_frame(&self.ctx, input, |ui| {
            let drawn = desk.show(ui, &self.i18n, around);
            if let Some(request) = drawn.and_then(|drawn| drawn.request) {
                self.request = Some(request);
            }
        })
    }

    /// Clicks at `at`; the texts of the frame after it.
    pub(super) fn click(&mut self, desk: &mut Desk, at: egui::Pos2) -> Vec<(String, Rect)> {
        for events in click_frames(at) {
            let _ = self.frame(desk, events);
        }
        self.frame(desk, Vec::new())
    }

    /// Clicks the control the screen readers know by its `role` and its `label`; what this click
    /// asks of the application.
    pub(super) fn click_control(
        &mut self,
        desk: &mut Desk,
        role: Role,
        label: &str,
    ) -> Option<DeskRequest> {
        self.request = None;
        let controls = self.controls(desk, role);
        let control = controls.iter().find(|(other, _)| other == label);
        let (_, room) = control.unwrap_or_else(|| panic!("{label} in {controls:?}"));
        let _ = self.click(desk, room.center());
        self.request.take()
    }

    /// The controls of `role` the screen readers are told of, each with its label and its room, from
    /// top to bottom.
    pub(super) fn controls(&mut self, desk: &mut Desk, role: Role) -> Vec<(String, Rect)> {
        self.ctx.enable_accesskit();
        let update = self
            .run(desk, Vec::new())
            .platform_output
            .accesskit_update
            .expect("what the screen readers are told");
        let of_role = update.nodes.iter().filter(|(_, node)| node.role() == role);
        #[expect(clippy::cast_possible_truncation, reason = "the points of a window")]
        let mut controls: Vec<(String, Rect)> = of_role
            .filter_map(|(_, node)| {
                let room = node.bounds()?;
                let min = pos2(room.x0 as f32, room.y0 as f32);
                let max = pos2(room.x1 as f32, room.y1 as f32);
                let label = node.label().unwrap_or_default().to_owned();
                Some((label, Rect::from_min_max(min, max)))
            })
            .collect();
        controls.sort_by(|(_, one), (_, other)| one.top().total_cmp(&other.top()));
        controls
    }

    /// Whether a field has the caret.
    pub(super) fn is_typing(&self) -> bool {
        self.ctx.text_edit_focused()
    }
}

/// What `window` draws the items with, the prices known.
pub(super) fn around(window: Window) -> Surroundings {
    Surroundings {
        prices: PricesState::Known {
            age: Duration::from_mins(10),
            failure: None,
        },
        to_top: false,
        window,
        filter_settings: FilterSettings::default(),
        sellers: Sellers::default(),
        hotkey_searches: false,
        copy_keys: CopyKeys::Hotkey(Shortcut::default()),
    }
}
