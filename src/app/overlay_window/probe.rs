//! Probe 26a2, throwaway, never merged (`roadmap.md`): the search of the market in the window
//! over the game, opened by a hotkey that copied nothing, to try the keyboard taken at the
//! opening. Its texts are hard-coded, its switches aren't saved, and each launch writes a log
//! of its own, `probe-<seconds>.log`, beside the log of the application.

use std::collections::VecDeque;
use std::fs::File;
use std::io::Write as _;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use egui::{Event, Key, RichText, TextEdit, Ui, ViewportCommand};

use crate::overlay::{ProbeDesktop, ScreenRect};
use crate::ui;

/// When the window takes the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Take {
    AtOpening,
    AtClick,
}

/// What becomes of the keys held at the opening.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeldKeys {
    Typed,
    Ignored,
}

/// How Windows is asked for the foreground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// `SetForegroundWindow` alone.
    Plain,
    /// The focus of winit: it taps Alt, then `SetForegroundWindow`.
    WithAlt,
}

/// The waits before the market opens, in milliseconds.
const WAITS: [(&str, u64); 4] = [("none", 0), ("0.25 s", 250), ("0.5 s", 500), ("1 s", 1000)];

/// When who has the keyboard is written to the log, in milliseconds after the window shows.
const REPORTS: [u64; 3] = [100, 500, 1500];

/// How many events the window lists.
const EVENTS_SHOWN: usize = 8;

/// The probe: its switches, and the opening of the market it follows.
pub(super) struct Probe {
    take: Take,
    held_keys: HeldKeys,
    way: Way,
    wait: u64,
    desktop: ProbeDesktop,
    log: Option<File>,
    launched: Instant,
    opening: Option<Opening>,
}

/// An opening of the market.
struct Opening {
    number: u64,
    at: Instant,
    /// Since when its window shows.
    shown_at: Option<Instant>,
    visible_frames: u32,
    /// The search asks for the keyboard at its next frame.
    focus_wanted: bool,
    /// Windows was asked for the foreground.
    asked: bool,
    /// The keys held at the opening that are still held.
    held: Vec<String>,
    held_first: usize,
    search: String,
    events: VecDeque<String>,
    reports_done: usize,
}

/// What the frame of the window tells the probe.
pub(super) struct Status {
    /// The window shows at this frame, laid out before.
    pub(super) visible: bool,
    /// Where it was last drawn.
    pub(super) place: Option<ScreenRect>,
    /// It has the keyboard as for a field edited.
    pub(super) window_holds: bool,
    /// It is the active window (a single screen on Linux).
    pub(super) window_active: bool,
}

/// What the probe drew.
pub(super) struct Drawn {
    pub(super) height: f32,
    /// Esc or its Close button: the window closes, the keyboard back to the game.
    pub(super) close: bool,
}

impl Probe {
    /// The probe, its log opened.
    pub(super) fn new() -> Self {
        let mut probe = Self {
            take: Take::AtOpening,
            held_keys: HeldKeys::Typed,
            way: Way::Plain,
            wait: 250,
            desktop: ProbeDesktop::new(),
            log: open_log(),
            launched: Instant::now(),
            opening: None,
        };
        probe.line(&format!(
            "Probe 26a2 of {} {} on {}",
            crate::APP_NAME,
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS
        ));
        probe
    }

    /// How long a hotkey waits for its item before the market opens.
    pub(super) fn wait(&self) -> Duration {
        Duration::from_millis(self.wait)
    }

    /// Writes `text` to the log of the probe and to the one of the application.
    fn line(&mut self, text: &str) {
        log::info!("Probe: {text}");
        if let Some(file) = &mut self.log {
            let seconds = self.launched.elapsed().as_secs_f64();
            if writeln!(file, "{seconds:>9.3} {text}").is_err() {
                self.log = None;
            }
        }
    }

    /// The switches, on one line of the log.
    fn switches(&self) -> String {
        format!(
            "keyboard {:?}, held keys {:?}, wait {} ms, way {:?}",
            self.take, self.held_keys, self.wait, self.way
        )
    }

    /// Draws the market of the opening `number`, and takes in its keys.
    pub(super) fn show(&mut self, ui: &mut Ui, number: u64, status: &Status) -> Drawn {
        let now = Instant::now();
        let mut opening = match self.opening.take() {
            Some(opening) if opening.number == number => opening,
            _ => self.open(number, now),
        };
        if status.visible {
            opening.visible_frames += 1;
            opening.shown_at.get_or_insert(now);
        }
        self.ask_for_foreground(ui, &mut opening, status);
        let ignoring = self.follow_held_keys(ui, &mut opening);
        let close_key = self.take_in_events(ui, &mut opening, ignoring);
        let switches = self.switches();
        let (close_button, height) = ui::content(ui, false, |ui| {
            egui::Frame::NONE
                .inner_margin(12.0)
                .show(ui, |ui| self.draw(ui, &mut opening, ignoring))
                .inner
        });
        if switches != self.switches() {
            self.line(&format!("Switches: {}", self.switches()));
        }
        self.report(ui, &mut opening, status);
        // Until the window shows and Windows is asked.
        if opening.visible_frames < 3 {
            ui.ctx().request_repaint();
        }
        let close = close_key || close_button;
        if close {
            self.line(&format!(
                "Opening {number} closed by {}, search {:?}",
                if close_key { "Esc" } else { "its button" },
                opening.search
            ));
        }
        self.opening = Some(opening);
        Drawn { height, close }
    }

    /// The opening `number` starts at `now`: the keys held then are read.
    fn open(&mut self, number: u64, now: Instant) -> Opening {
        let held = self.desktop.keys_down();
        self.line(&format!(
            "Opening {number}: {}; keys held: {held:?}",
            self.switches()
        ));
        Opening {
            number,
            at: now,
            shown_at: None,
            visible_frames: 0,
            focus_wanted: self.take == Take::AtOpening,
            asked: false,
            held_first: held.len(),
            held,
            search: String::new(),
            events: VecDeque::new(),
            reports_done: 0,
        }
    }

    /// On Windows, once the window has shown for a frame without the focus (the game is
    /// remembered then): asks for the foreground, the way of its switch.
    fn ask_for_foreground(&mut self, ui: &Ui, opening: &mut Opening, status: &Status) {
        let due = cfg!(target_os = "windows")
            && self.take == Take::AtOpening
            && !opening.asked
            && opening.visible_frames >= 2;
        if !due {
            return;
        }
        opening.asked = true;
        match self.way {
            Way::Plain => {
                if let Some(answer) = self.desktop.take_foreground(status.place) {
                    self.line(&format!("Foreground asked: {answer}"));
                }
            }
            Way::WithAlt => {
                ui.ctx().send_viewport_cmd(ViewportCommand::Focus);
                self.line("Foreground asked of winit: Alt tapped, then SetForegroundWindow");
            }
        }
    }

    /// Follows the keys held at the opening until they are released; whether the keys are
    /// ignored meanwhile, by their switch.
    fn follow_held_keys(&mut self, ui: &Ui, opening: &mut Opening) -> bool {
        if opening.held.is_empty() {
            return false;
        }
        let down = self.desktop.keys_down();
        let before = opening.held.len();
        opening.held.retain(|key| down.contains(key));
        if opening.held.len() != before {
            self.line(&format!(
                "+{} ms keys still held: {:?}",
                opening.at.elapsed().as_millis(),
                opening.held
            ));
        }
        ui.ctx().request_repaint_after(Duration::from_millis(30));
        self.held_keys == HeldKeys::Ignored && !opening.held.is_empty()
    }

    /// Writes the keys and the texts of the frame to the log, drops them while `ignoring` (Esc
    /// aside); whether Esc was pressed.
    fn take_in_events(&mut self, ui: &Ui, opening: &mut Opening, ignoring: bool) -> bool {
        let since = opening.at.elapsed().as_millis();
        let mut lines = Vec::new();
        let close = ui.input_mut(|input| {
            for event in &input.events {
                let (text, ignored) = match event {
                    Event::Key {
                        key,
                        pressed,
                        repeat,
                        modifiers,
                        ..
                    } => (
                        format!(
                            "key {key:?} {}{}{}",
                            if *pressed { "down" } else { "up" },
                            if *repeat { " (repeat)" } else { "" },
                            if modifiers.any() {
                                format!(" with {modifiers:?}")
                            } else {
                                String::new()
                            }
                        ),
                        ignoring && *key != Key::Escape,
                    ),
                    Event::Text(text) => (format!("text {text:?}"), ignoring),
                    Event::WindowFocused(focused) => (format!("window focused: {focused}"), false),
                    _ => continue,
                };
                let ignored = if ignored { " (ignored)" } else { "" };
                lines.push(format!("+{since} ms {text}{ignored}"));
            }
            if ignoring {
                input.events.retain(|event| match event {
                    Event::Key { key, .. } => *key == Key::Escape,
                    Event::Text(_) | Event::Paste(_) => false,
                    _ => true,
                });
            }
            input.key_pressed(Key::Escape)
        });
        for line in lines {
            self.line(&line);
            opening.events.push_back(line);
            if opening.events.len() > EVENTS_SHOWN {
                opening.events.pop_front();
            }
        }
        close
    }

    /// Draws the search, what the probe saw, and its switches; whether Close was clicked.
    fn draw(&mut self, ui: &mut Ui, opening: &mut Opening, ignoring: bool) -> bool {
        ui.label(RichText::new("Probe 26a2 · keyboard of the market").strong());
        ui.add_space(6.0);
        let search = ui.add(
            TextEdit::singleline(&mut opening.search)
                .hint_text("Search a currency")
                .desired_width(f32::INFINITY),
        );
        if std::mem::take(&mut opening.focus_wanted) {
            search.request_focus();
        }
        ui.add_space(6.0);
        let focused = ui.input(|input| input.viewport().focused == Some(true));
        ui.label(format!(
            "Window has the keyboard: {} · search edited: {}",
            yes_no(focused),
            yes_no(search.has_focus())
        ));
        ui.label(format!(
            "Keys held at the opening: {} · still held: {}{}",
            opening.held_first,
            opening.held.len(),
            if ignoring { " · keys ignored" } else { "" }
        ));
        for event in &opening.events {
            ui.label(RichText::new(event).monospace().small());
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Keyboard");
            ui.radio_value(&mut self.take, Take::AtOpening, "at the opening");
            ui.radio_value(&mut self.take, Take::AtClick, "at a click in the search");
        });
        ui.horizontal(|ui| {
            ui.label("Keys held");
            ui.radio_value(&mut self.held_keys, HeldKeys::Typed, "typed");
            ui.radio_value(
                &mut self.held_keys,
                HeldKeys::Ignored,
                "ignored until released",
            );
        });
        ui.horizontal(|ui| {
            ui.label("Wait");
            for (label, wait) in WAITS {
                ui.radio_value(&mut self.wait, wait, label);
            }
        });
        if cfg!(target_os = "windows") {
            ui.horizontal(|ui| {
                ui.label("Windows");
                ui.radio_value(&mut self.way, Way::Plain, "SetForegroundWindow");
                ui.radio_value(&mut self.way, Way::WithAlt, "with an Alt tapped");
            });
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let close = ui.button("Close").clicked();
            ui.label(format!("Esc closes too · opening {}", opening.number));
            close
        })
        .inner
    }

    /// Writes who has the keyboard to the log, a few times after the window shows.
    fn report(&mut self, ui: &Ui, opening: &mut Opening, status: &Status) {
        let (Some(shown_at), Some(&due)) = (opening.shown_at, REPORTS.get(opening.reports_done))
        else {
            return;
        };
        let due = Duration::from_millis(due);
        let shown_for = shown_at.elapsed();
        if let Some(left) = due.checked_sub(shown_for).filter(|left| !left.is_zero()) {
            ui.ctx().request_repaint_after(left);
            return;
        }
        opening.reports_done += 1;
        let focused = ui.input(|input| input.viewport().focused);
        let report = self.desktop.report();
        self.line(&format!(
            "Shown for {} ms: {report}; egui window focused {focused:?}, search edited {}, \
             keyboard held {}, window active {}, search {:?}",
            shown_for.as_millis(),
            ui.ctx().text_edit_focused(),
            status.window_holds,
            status.window_active,
            opening.search
        ));
        ui.ctx().request_repaint();
    }
}

/// "yes" or "no".
fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

/// The log of this launch of the probe, beside the log of the application.
fn open_log() -> Option<File> {
    let directory = crate::logging::log_directory()?;
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    std::fs::create_dir_all(&directory).ok()?;
    File::create(directory.join(format!("probe-{seconds}.log")))
        .map_err(|error| log::warn!("Probe: its log can't be written: {error}"))
        .ok()
}
