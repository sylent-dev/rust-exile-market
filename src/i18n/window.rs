//! The texts of the window around the item: the status bar (the states it joins are in
//! [`prices`](super::prices) and [`offers`](super::offers)), the bubbles, the settings, the bug
//! report, and the dialogs of the system in place of the window.

use fluent_bundle::FluentArgs;

use super::ids::{
    ALREADY_OPEN, ALREADY_OPEN_WHERE, BUG_REPORT_JOIN_ITEM, BUG_REPORT_LOG_SESSION, HOTKEY_TAKEN,
    HOTKEY_TAKEN_SETTINGS, HOTKEY_TAKEN_WARNING, LEAGUE_TOOLTIP, NEW_LEAGUE,
    SETTINGS_CHECKED_TIERS_SPOKEN, SETTINGS_FILTER_START_SHARE, SETTINGS_FILTER_START_SPOKEN,
    STATUS_BAR, STATUS_MADE_BY, STATUS_UPDATE, UPDATE_AVAILABLE, WINDOW_ERROR_DETAILS,
    WINDOW_ERROR_DISPLAY, WINDOW_ERROR_DISPLAY_FIX, WINDOW_ERROR_LOG, WINDOW_ERROR_OPENGL,
    WINDOW_ERROR_OPENGL_FIX, WINDOW_ERROR_OTHER, WINDOW_ERROR_OTHER_FIX,
};
use super::{CutSentence, Translator};
use crate::window_error::Cause;

impl Translator {
    /// The line of the status bar: the state of the prices, then of the trade site.
    #[must_use]
    pub fn status_bar(&self, prices: &str, trade: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("prices", prices);
        args.set("trade", trade);
        self.format(STATUS_BAR, Some(&args))
    }

    /// The author in the status bar while the settings are open, after the version: "Made by
    /// Sylent".
    #[must_use]
    pub fn made_by(&self) -> String {
        self.format_with(STATUS_MADE_BY, "author", crate::AUTHOR)
    }

    /// The tooltip of the league block, with the mode of the league (`Softcore`).
    #[must_use]
    pub fn league_tooltip(&self, mode: &str) -> String {
        self.format_with(LEAGUE_TOOLTIP, "mode", mode)
    }

    /// The bubble of a new league, around its name.
    #[must_use]
    pub fn new_league(&self) -> CutSentence {
        self.around(NEW_LEAGUE, "league", FluentArgs::new())
    }

    /// The bubble of a newer version of `app`, around the version: "Exile Market 0.2.0 is
    /// available."
    #[must_use]
    pub fn update_available(&self, app: &str) -> CutSentence {
        let mut args = FluentArgs::new();
        args.set("app", app);
        self.around(UPDATE_AVAILABLE, "version", args)
    }

    /// A newer version in the status bar of the settings, a link: "0.2.0 available".
    #[must_use]
    pub fn status_update(&self, version: &str) -> String {
        self.format_with(STATUS_UPDATE, "version", version)
    }

    /// The key of the hotkey taken by another application, in the settings: "Ctrl+D is taken by
    /// another application."
    #[must_use]
    pub fn hotkey_taken(&self, hotkey: &str) -> String {
        self.format_with(HOTKEY_TAKEN, "hotkey", hotkey)
    }

    /// The same in the band of the warnings, then where to choose another.
    #[must_use]
    pub fn hotkey_taken_warning(&self, hotkey: &str) -> String {
        self.format_with(HOTKEY_TAKEN_WARNING, "hotkey", hotkey)
    }

    /// The key of the hotkey taken by another application, in the settings, on the line after
    /// [`Self::hotkey_taken`]: where to choose another, and the keys that still `copy`.
    #[must_use]
    pub fn hotkey_taken_settings(&self, copy: &str) -> String {
        self.format_with(HOTKEY_TAKEN_SETTINGS, "copy", copy)
    }

    /// What a screen reader says of a pill of the tiers of a rare item checked at first, `tiers`
    /// its words: "Check the modifiers of a rare item: T1 to T3".
    #[must_use]
    pub fn checked_tiers_spoken(&self, tiers: &str) -> String {
        self.format_with(SETTINGS_CHECKED_TIERS_SPOKEN, "tiers", tiers)
    }

    /// A pill of the share of the values of an item its filters start at: "90 %".
    #[must_use]
    pub fn filter_start_share(&self, share: u8) -> String {
        self.format_with(SETTINGS_FILTER_START_SHARE, "share", share.to_string())
    }

    /// What a screen reader says of a pill of the share the filters start at: "Filters start at
    /// 90 %".
    #[must_use]
    pub fn filter_start_spoken(&self, share: u8) -> String {
        self.format_with(SETTINGS_FILTER_START_SPOKEN, "share", share.to_string())
    }

    /// The checkbox that joins the item to the bug report, around its name, in bold.
    #[must_use]
    pub fn bug_report_join_item(&self) -> CutSentence {
        self.around(BUG_REPORT_JOIN_ITEM, "name", FluentArgs::new())
    }

    /// What a screen reader says of a pill of the choice of the log, `session` its word.
    #[must_use]
    pub fn bug_report_log_session(&self, session: &str) -> String {
        self.format_with(BUG_REPORT_LOG_SESSION, "session", session)
    }

    /// The message of a window that can't open for `cause`: what failed, then what to do.
    #[must_use]
    pub fn window_error(&self, cause: Cause) -> [String; 2] {
        let (failed, fix) = match cause {
            Cause::Display => (WINDOW_ERROR_DISPLAY, WINDOW_ERROR_DISPLAY_FIX),
            Cause::OpenGl => (WINDOW_ERROR_OPENGL, WINDOW_ERROR_OPENGL_FIX),
            Cause::Other => (WINDOW_ERROR_OTHER, WINDOW_ERROR_OTHER_FIX),
        };
        let mut args = FluentArgs::new();
        args.set("app", crate::APP_NAME);
        args.set("issues", concat!(env!("CARGO_PKG_REPOSITORY"), "/issues"));
        [
            self.format(failed, Some(&args)),
            self.format(fix, Some(&args)),
        ]
    }

    /// The log file under the message of a window that can't open for a cause to report.
    #[must_use]
    pub fn window_error_log(&self, path: &str) -> String {
        self.format_with(WINDOW_ERROR_LOG, "path", path)
    }

    /// The error itself, last in the message of a window that can't open.
    #[must_use]
    pub fn window_error_details(&self, error: &str) -> String {
        self.format_with(WINDOW_ERROR_DETAILS, "error", error)
    }

    /// The message of a launch while the application already runs: that it is open, then where
    /// its window may be.
    #[must_use]
    pub fn already_open(&self) -> [String; 2] {
        [
            self.format_with(ALREADY_OPEN, "app", crate::APP_NAME),
            self.format(ALREADY_OPEN_WHERE, None),
        ]
    }
}
