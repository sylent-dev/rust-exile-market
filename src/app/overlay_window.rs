//! The window over the game, drawn by the application beside the main one: when it shows and
//! where, the clicks and the moves of the pointer that close it, the keyboard it takes, and the
//! rules of its frames; the item in it is drawn by the application.

use std::time::Instant;

use egui::{
    Context, Key, Modifiers, Ui, ViewportBuilder, ViewportCommand, ViewportId, WindowLevel,
    X11WindowType, pos2, vec2,
};

use super::desk::{Desk, DeskRequest, DrawnItem};
use crate::filters::Window;
use crate::hotkey::PriceCheckHotkey;
use crate::overlay::{
    self, Activation, Closing, KeyboardFocus, Overlay, PointerEvent, PointerWatch, ScreenRect,
    Target, Veil,
};
use crate::ui::{self, KeyboardOwner};

// Probe 26a2, throwaway: the search of the market.
mod probe;
// The window of the veil of Windows; its builder is tested on Linux too.
#[cfg(any(target_os = "windows", test))]
mod veil_viewport;

/// The window over the game: when it shows and where, the clicks in the game that close it, and
/// the keyboard it takes from the game.
pub(super) struct OverlayWindow {
    /// When it shows, and where.
    overlay: Overlay,
    /// The clicks in the game and the moves of the pointer, which close it.
    pointer: PointerWatch,
    /// Where it was last drawn, in physical pixels, while it is open: its presses are judged
    /// there, and its veil is around it.
    place: Option<ScreenRect>,
    /// Where it shows at the next frame, as high as the item drawn last: the moves of the
    /// pointer are judged there ([`judged_at`]).
    next_place: Option<ScreenRect>,
    /// The height of the item in it at the last frame, without the status bar, in points; none
    /// until it is laid out once.
    item_height: Option<f32>,
    /// The keyboard, given to it while one of its fields is edited.
    keyboard: KeyboardFocus,
    /// It is made the active window while the game holds the pointer (a single screen, on
    /// Linux).
    activation: Activation,
    /// The veil over the game while it is pinned: on Linux, a window of its own that takes the
    /// click that closes it; on Windows, a window the application draws (`veil_viewport`).
    veil: Veil,
    /// Probe 26a2, throwaway: the search of the market, shown when a hotkey copied nothing.
    probe: probe::Probe,
    /// Probe 26a2: whether winit last told the window has the keyboard ([`loses_focus`]).
    window_focused: bool,
}

impl OverlayWindow {
    /// The window, closed, with the thread of the pointer; `wake` is called after each click and
    /// each move it tells.
    pub(super) fn start(wake: impl Fn() + Send + 'static) -> Self {
        Self {
            overlay: Overlay::default(),
            pointer: PointerWatch::start(wake),
            place: None,
            next_place: None,
            item_height: None,
            keyboard: KeyboardFocus::new(),
            activation: Activation::new(),
            veil: Veil::new(),
            probe: probe::Probe::new(),
            window_focused: false,
        }
    }

    /// Takes in what the hotkey tells of the game, in its order, then the clicks and the moves
    /// of the pointer, in theirs, at `now`: each press is told before its keys, so before its
    /// item; the game left for another window closes the window, and forgets the press told
    /// before it; and the clicks and the moves, older than the items not taken in yet, close
    /// the window as it was, not the one these items open.
    pub(super) fn receive(&mut self, hotkey: &mut PriceCheckHotkey, now: Instant) {
        let mut pressed = false;
        hotkey.receive(|event| pressed |= self.overlay.told(event, now));
        if pressed {
            self.activation.hotkey();
        }
        let (drawn, next) = (self.place, self.next_place);
        let clicks_read = self.pointer.receive(|event| {
            self.overlay
                .pointer_told(event, judged_at(event, drawn, next), now);
        });
        // Without its clicks, the window couldn't close: it no longer opens.
        if !clicks_read && self.overlay.turn_off() {
            log::warn!(
                "The window over the game is turned off: the clicks that close it can't be read"
            );
        }
    }

    /// The game is left, its windows gone: the window closes at once, and gives nothing back to
    /// a game that is no longer there. Left for another window, it is told with the presses of
    /// the hotkey ([`Self::receive`]).
    pub(super) fn game_left(&mut self) {
        self.overlay.game_left();
    }

    /// An item arrived, which the hotkey that prepared the clipboard at `hotkey` copied, if any:
    /// the window opens on the item of the last hotkey, and closes on any other. The window
    /// that opens closes as `closing` says, its setting then.
    pub(super) fn copied(&mut self, hotkey: Option<Instant>, closing: Closing) {
        let was_open = self.overlay.shown().is_some();
        // A window that opens is laid out once before it shows; an open one keeps its height
        // until the next frame, without blinking.
        if self.overlay.copied(hotkey, closing) && !was_open {
            self.item_height = None;
        }
    }

    /// Follows the window once the items are taken in, at `now`: forgets a hotkey that copied
    /// nothing, closes the window the pointer left, makes the window the active one while the
    /// game holds the pointer and the game once the player left the window without a click
    /// that the desktop sees, shows the veil over the game while it is pinned and takes Esc
    /// from the game then, watches the pointer while it is open, with where the veil is, and
    /// asks for the frames it waits for and for those drawn while the main window is hidden.
    pub(super) fn follow(&mut self, ctx: &Context, hotkey: &mut PriceCheckHotkey, now: Instant) {
        // Probe 26a2: the market opens once the hotkey has waited for its item; a window that
        // opens is laid out once before it shows.
        let was_open = self.overlay.shown().is_some();
        if let Some(left) = self.overlay.open_market_after(self.probe.wait(), now) {
            ctx.request_repaint_after(left);
        }
        if !was_open && self.overlay.market_opening().is_some() {
            self.item_height = None;
            ctx.request_repaint();
        }
        if let Some(left) = self.overlay.expire(now) {
            ctx.request_repaint_after(left);
        }
        if let Some(left) = self.overlay.close_once_left(now) {
            ctx.request_repaint_after(left);
        }
        // Asked again soon while it waits for the window to show, the desktop to activate it, or
        // the game to hold the pointer. A press on its way, not received yet, is pending too: its
        // copy makes the game the active window before it is told.
        let waiting = self.overlay.waiting();
        if let Some(after) = self.activation.follow_overlay(
            &mut self.overlay,
            || waiting || hotkey.on_its_way(),
            now,
        ) {
            ctx.request_repaint_after(after);
        }
        // Before the application draws the veil on Windows ([`Self::show`]): made translucent
        // while it is still hidden.
        if let Some(after) = self.veil.follow_overlay(&self.overlay, self.place, now) {
            ctx.request_repaint_after(after);
        }
        // After the veil, which the copy of a press on a pinned window waits for.
        hotkey.follow_escape(takes_escape(
            self.overlay.is_pinned(),
            self.keyboard.held(),
            self.activation.holds(),
        ));
        let shown = self.overlay.shown().is_some();
        self.pointer.watch(self.overlay.watched(self.place));
        let main_visible = ctx.input(|input| input.viewport().visible());
        if paint_while_hidden(shown, main_visible) {
            ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
        }
    }

    /// Draws the window at every frame, shown while it is open: `content` draws its status bar
    /// and the item of `desk` on it, without the title bar, beside the panel of the game the item
    /// is in, as high as its content. What the item asks of the application, if anything.
    ///
    /// Two rules make the window once, hidden with the first frame, and never again: it is
    /// called at every frame of `ui`, since egui destroys a window left out of a frame; and its
    /// builder never changes what eframe can only set by creating the window again
    /// ([`viewport_builder`]). A window created while the main one was minimized panicked up to
    /// eframe 0.37 (fixed in 0.38.0); a window created again at each opening is untried since.
    /// While one of its fields is edited, it has the keyboard through X11 (`SetInputFocus`,
    /// [`KeyboardFocus`]), not through `with_active`. On Windows, always on top, and shown
    /// without activation; a click in it activates it all the same, and it gives the focus back
    /// to the game, unless the click opens a link, the browser then coming to the front, or goes
    /// to a field, which keeps it until it is left.
    pub(super) fn show(
        &mut self,
        ctx: &Context,
        desk: &mut Desk,
        mut content: impl FnMut(&mut Ui, &mut Desk, KeyboardOwner) -> DrawnItem,
    ) -> Option<DeskRequest> {
        if !crate::WORKS_WITH_THE_GAME {
            return None;
        }
        // Before the window over the game, so that its window, made first, is under it.
        #[cfg(target_os = "windows")]
        veil_viewport::draw(
            ctx,
            self.overlay.shown().map(|target| target.game),
            self.veil.is_shown(),
        );
        let id = ViewportId::from_hash_of("window-over-the-game");
        let scale = viewport_scale(ctx, id);
        let place = place(self.overlay.shown(), self.item_height, scale);
        // The thread of the pointer is told where the window is by the next frame
        // ([`Self::follow`]), which nothing else may ask for.
        if self.place != place {
            ctx.request_repaint();
        }
        self.place = place;
        self.next_place = place;
        let builder = viewport_builder(place, self.item_height.is_some(), scale);
        let held = self.keyboard.held();
        // Drawn at every frame, hidden while it is closed (see above).
        let drawn = ctx.show_viewport_immediate(id, builder, |ui, _| {
            self.leave_field_without_keyboard(ui, desk);
            place?;
            Some(self.draw(ui, desk, &mut content))
        });
        let editing = drawn.as_ref().is_some_and(|(_, editing)| *editing);
        self.activation.editing(editing);
        if !editing {
            desk.forget_edited(Window::OverTheGame);
        }
        // The status bar, drawn before the fields, says it at the next frame: on Windows, the
        // window took the keyboard during the frame already. On a single screen, the window
        // already has the keyboard while it is the active window.
        // Probe 26a2: the search of the market is edited before its window shows, which has no
        // keyboard to take yet.
        let is_laid_out = self.item_height.is_some();
        if self
            .keyboard
            .follow(editing && is_laid_out && !self.activation.holds())
            != held
        {
            ctx.request_repaint();
        }
        let (drawn, _) = drawn?;
        if self.item_height != Some(drawn.height) {
            self.item_height = Some(drawn.height);
            self.next_place = self::place(self.overlay.shown(), self.item_height, scale);
            ctx.request_repaint();
        }
        drawn.request
    }

    /// Draws a frame of the open window, `content` drawing its status bar and the item of `desk`:
    /// what was drawn, and whether one of its fields is edited. The turn of the wheel in it pins
    /// it, and Esc closes it where the keys come to it.
    fn draw(
        &mut self,
        ui: &mut Ui,
        desk: &mut Desk,
        content: &mut impl FnMut(&mut Ui, &mut Desk, KeyboardOwner) -> DrawnItem,
    ) -> (DrawnItem, bool) {
        if let Some(opening) = self.overlay.market_opening() {
            return self.draw_probe(ui, opening);
        }
        // On a single screen, where the window is the active one, the keys are the game's
        // (Tab its map, Space its dodge, 1 to 5 its flasks and charms) unless a field is
        // edited: only Esc does something, below, so that they neither move the keyboard
        // in the window nor press its buttons nor type in its fields.
        if self.activation.escape_closes() {
            keep_only_esc(ui);
        }
        // The thread of the pointer tells its presses and its moves, not its wheel. The
        // veil of a window it pins shows at the next frame, asked for.
        if wheel_turned(ui) {
            self.overlay.scrolled();
            ui.ctx().request_repaint();
        }
        let keyboard = KeyboardOwner {
            window_holds_it: self.keyboard.held(),
            window_is_active: self.activation.holds(),
            moving_away_closes: self.overlay.moving_away_closes(),
        };
        // Its own ids: the scroll and the panels of the main window are its own.
        let drawn = ui
            .push_id("window-over-the-game", |ui| content(ui, desk, keyboard))
            .inner;
        let editing = ui.ctx().text_edit_focused();
        // On a single screen, where the window is the active one, Esc closes it, after what
        // is on top of it (the tooltip of an offer, which takes the key), and unless it
        // leaves a field: edited at the last frame, since egui takes the keyboard away at
        // Esc before this one.
        if self.activation.escape_closes()
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.overlay.escaped();
            ui.ctx().request_repaint();
        }
        // A click in it took the focus of the game: given back once it is released,
        // after the content, which may open a link with this click; kept while a field is
        // edited.
        #[cfg(target_os = "windows")]
        self.keyboard.give_back(overlay_frame(ui, editing));
        (drawn, editing)
    }

    /// Probe 26a2: draws the search of the market in place of an item; its search edited takes
    /// the keyboard as a min or max field does, at its opening or at a click by its switch, and
    /// Esc or its Close button closes the window, the keyboard back to the game.
    fn draw_probe(&mut self, ui: &mut Ui, opening: u64) -> (DrawnItem, bool) {
        if self.activation.escape_closes() {
            keep_only_esc(ui);
        }
        let status = probe::Status {
            visible: self.item_height.is_some(),
            place: self.place,
            window_holds: self.keyboard.held(),
            window_active: self.activation.holds(),
        };
        let drawn = self.probe.show(ui, opening, &status);
        let editing = ui.ctx().text_edit_focused();
        if drawn.close {
            self.overlay.escaped();
            ui.ctx().request_repaint();
        }
        // Under X11, the keyboard is asked for again until the window shows.
        if cfg!(target_os = "linux") && editing && !self.keyboard.held() && !self.activation.holds()
        {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(20));
        }
        #[cfg(target_os = "windows")]
        self.keyboard.give_back(overlay_frame(ui, editing));
        let drawn = DrawnItem {
            height: drawn.height,
            request: None,
        };
        (drawn, editing)
    }

    /// Leaves the field edited, if any, once the window no longer has the keyboard: closed, the
    /// hotkey gave it back to the game, or the window lost it (Alt+Tab, which egui doesn't take
    /// for leaving the field; on Windows, whatever took the focus, even while no field had it;
    /// only a window that had it loses it; on a single screen, as soon as it is no longer the
    /// active window, before winit tells it). No field is edited then, so that the status bar
    /// doesn't say the keys go to the window, and a window that opens again doesn't take the
    /// keyboard; the number typed in `desk` is settled, as leaving its field does. On Windows,
    /// the window closed no longer counts as holding the keyboard; nothing is given back to the
    /// game.
    fn leave_field_without_keyboard(&mut self, ui: &Ui, desk: &mut Desk) {
        let is_closed = self.place.is_none();
        let given_back = self.overlay.take_leave_field();
        let (lost_focus, focused) =
            ui.input(|input| loses_focus(self.window_focused, &input.events));
        self.window_focused = focused;
        // Probe 26a2: on a single screen, the desktop takes the keyboard to the helper while it
        // activates it, and the window gets it back; the activation tells when it is lost.
        let lost = self.activation.lost() || (lost_focus && !self.activation.holds());
        if (is_closed || given_back || lost) && ui.ctx().text_edit_focused() {
            desk.settle_edited(Window::OverTheGame);
            ui.ctx().memory_mut(egui::Memory::stop_text_input);
        }
        #[cfg(target_os = "windows")]
        if is_closed {
            self.keyboard.give_back(overlay::Frame::HIDDEN);
        }
    }
}

/// The pixels per point of the window `id` of the application. The pointer and the game come in
/// the physical pixels of the screen; the points of a window are scaled by its own screen, which
/// egui-winit converts them back with (on Windows, each screen has its own scale), the main
/// window's until it exists, and by the zoom of the player (Ctrl + plus).
fn viewport_scale(ctx: &Context, id: ViewportId) -> f32 {
    let native = ctx
        .input_for(id, |input| input.viewport().native_pixels_per_point)
        .or_else(|| ctx.input(|input| input.viewport().native_pixels_per_point));
    native.unwrap_or(1.0) * ctx.zoom_factor()
}

/// The place of the window over the game opened by `target`, in the physical pixels of a screen
/// of `scale` pixels per point: as high as its content once it is laid out, the item
/// `item_height` points high and the status bar under it, and as high as the game until then;
/// none while it is closed.
fn place(target: Option<Target>, item_height: Option<f32>, scale: f32) -> Option<ScreenRect> {
    let target = target?;
    let content_height = item_height.map_or(target.game.height, |height| {
        to_pixels(height + ui::STATUS_BAR_HEIGHT, scale)
    });
    Some(target.place(to_pixels(overlay::WIDTH, scale), content_height))
}

/// Where the window is for `event`: a press aims at the window the player sees, as `drawn`; a
/// move is judged where the item is about to show, `next`, never as high as the item before.
fn judged_at(
    event: PointerEvent,
    drawn: Option<ScreenRect>,
    next: Option<ScreenRect>,
) -> Option<ScreenRect> {
    match event {
        PointerEvent::Press(_) => drawn,
        PointerEvent::Move(_) => next,
    }
}

/// The builder of the window over the game: shown at `place` once it `is_laid_out`, on a screen
/// of `scale` pixels per point, and hidden where it was while it is closed, so that it doesn't
/// move before it hides. Only its visibility, its position and its size depend on them, which
/// eframe changes by a command: the fields it can only set by creating the window again (its
/// type, override-redirect, active, taskbar: those `ViewportBuilder::patch` has no command for)
/// never change, so that the window is never destroyed ([`OverlayWindow::show`]).
fn viewport_builder(place: Option<ScreenRect>, is_laid_out: bool, scale: f32) -> ViewportBuilder {
    let mut builder = ViewportBuilder::default()
        .with_title(crate::APP_NAME)
        // Out of the hands of the window manager: above the game, which keeps the focus.
        .with_override_redirect(true)
        .with_window_type(X11WindowType::Tooltip)
        .with_decorations(false)
        .with_active(false)
        .with_taskbar(false)
        .with_resizable(false)
        .with_visible(place.is_some() && is_laid_out);
    // Windows has no override-redirect: the window stays above the game by its level.
    if cfg!(target_os = "windows") {
        builder = builder.with_window_level(WindowLevel::AlwaysOnTop);
    }
    if let Some(place) = place {
        builder = builder
            .with_position(pos2(to_points(place.x, scale), to_points(place.y, scale)))
            .with_inner_size(vec2(overlay::WIDTH, to_points(place.height, scale)));
    }
    builder
}

/// Probe 26a2: whether a window, `focused` or not before these `events`, loses the keyboard in
/// them, and whether it has it after them. Only a window that had it loses it: under X11, winit
/// tells the focus again each time a window is mapped (`map_notify` of winit 0.30.13), so that
/// a window that shows is told it has no keyboard, which the search of the market, edited
/// before its window shows, must not take for a keyboard lost.
fn loses_focus(mut focused: bool, events: &[egui::Event]) -> (bool, bool) {
    let mut lost = false;
    for event in events {
        if let egui::Event::WindowFocused(now) = event {
            lost |= focused && !now;
            focused = *now;
        }
    }
    (lost, focused)
}

/// Whether Esc is taken from the game: while the window is `pinned` and the keyboard is the
/// game's (two screens on Linux, and on Windows). Not while a field of the window is edited
/// (`field_edited`), nor while the window is the active one (`window_active`, a single screen
/// on Linux): Esc then comes to the window itself, where it leaves the field, closes the
/// tooltip of an offer or closes the window (`specs.md`, Closing by moving away).
fn takes_escape(pinned: bool, field_edited: bool, window_active: bool) -> bool {
    pinned && !field_edited && !window_active
}

/// Whether the interface must run while the main window is hidden: while the window over the
/// game shows, which eframe only draws with the main one. Not while the main window shows: the
/// command also asks for the next frame, which would redraw both windows at every frame.
fn paint_while_hidden(overlay_shown: bool, main_visible: Option<bool>) -> bool {
    overlay_shown && main_visible == Some(false)
}

/// Leaves only Esc to the frame of the window over the game, before its content: the keys of the
/// game neither move the keyboard in it (Tab, the arrows, which egui takes in before the frame),
/// nor press what has it (Space, Enter), nor type.
fn keep_only_esc(ui: &Ui) {
    ui.ctx()
        .memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    ui.input_mut(|input| {
        input.events.retain(|event| match event {
            egui::Event::Key { key, .. } => *key == Key::Escape,
            egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Copy | egui::Event::Cut => {
                false
            }
            _ => true,
        });
    });
}

/// Whether the wheel turned in the frame of the window over the game: over it, where the system
/// sends its turns.
fn wheel_turned(ui: &Ui) -> bool {
    ui.input(|input| {
        input
            .events
            .iter()
            .any(|event| matches!(event, egui::Event::MouseWheel { .. }))
    })
}

/// What a frame of the window over the game saw once its content is drawn, for the focus given
/// back to the game on Windows: the content may open a link with the click (Check on trade), the
/// browser then coming to the front instead; `editing`, whether one of its fields is edited.
#[cfg(target_os = "windows")]
fn overlay_frame(ui: &Ui, editing: bool) -> overlay::Frame {
    let (focused, pressed) = ui.input(|input| {
        (
            input.viewport().focused == Some(true),
            input.pointer.any_down(),
        )
    });
    let opens_link = ui.ctx().output(|output| {
        output
            .commands
            .iter()
            .any(|command| matches!(command, egui::OutputCommand::OpenUrl(_)))
    });
    overlay::Frame {
        focused: Some(focused),
        pressed,
        opens_link,
        editing,
    }
}

/// `points` in the physical pixels of a screen of `scale` pixels per point.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a size of the screen, far within i32"
)]
fn to_pixels(points: f32, scale: f32) -> i32 {
    (points * scale).ceil() as i32
}

/// `pixels` of the screen in points, for a screen of `scale` pixels per point.
#[expect(
    clippy::cast_precision_loss,
    reason = "a position of the screen, far within f32"
)]
fn to_points(pixels: i32, scale: f32) -> f32 {
    pixels as f32 / scale
}

#[cfg(test)]
mod tests;
