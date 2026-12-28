//! The log of the application: what happened, to follow it and to find the cause of a bug.
//!
//! The log of the current session is `exile-market.log`, in the state directory of the
//! application on Linux, `~/Library/Logs/exile-market` on macOS, the local data directory on
//! Windows; the log of the previous session stays next to it, as `exile-market.previous.log`.
//! Debug builds also write to the error output. The texts copied outside the game are never
//! logged.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use directories::BaseDirs;
use log::{Level, LevelFilter, Log, Metadata, Record};
use simplelog::{CombinedLogger, Config, ConfigBuilder, SharedLogger, WriteLogger};

const FILE_NAME: &str = "exile-market.log";
const PREVIOUS_FILE_NAME: &str = "exile-market.previous.log";

/// The log files of this session, once open.
static FILES: OnceLock<Files> = OnceLock::new();

/// The log files of this session.
struct Files {
    /// The log of this session.
    path: PathBuf,
    /// Whether the log of the previous session was kept at the start, next to it: not in the
    /// first session, nor when it couldn't be renamed (the file next to it would then be the log
    /// of an older session).
    previous_kept: bool,
}

/// The log file of this session.
struct LogFile {
    path: PathBuf,
    file: File,
    rotation: Rotation,
}

/// What became of the log of the previous session at the start.
enum Rotation {
    /// Kept next to the log of this session.
    Kept,
    /// The first session: no previous log.
    None,
    /// It couldn't be renamed: the file next to it would be the log of an older session.
    Failed(io::Error),
}

/// Starts the log, and logs the panics. Without a log file (a folder that can't be written),
/// the application works the same.
pub fn init() {
    let config = {
        let mut builder = ConfigBuilder::new();
        builder.set_time_format_rfc3339();
        // Local time, or UTC when the offset can't be read.
        let _ = builder.set_time_offset_to_local();
        builder.build()
    };

    let mut loggers: Vec<Box<dyn SharedLogger>> = Vec::new();
    #[cfg(debug_assertions)]
    loggers.push(Box::new(QuietCrates(simplelog::TermLogger::new(
        LevelFilter::Debug,
        config.clone(),
        simplelog::TerminalMode::Stderr,
        simplelog::ColorChoice::Auto,
    ))));
    let log_file = open_file().map(|log_file| {
        loggers.push(Box::new(QuietCrates(WriteLogger::new(
            LevelFilter::Info,
            config,
            log_file.file,
        ))));
        (log_file.path, log_file.rotation)
    });
    if CombinedLogger::init(loggers).is_err() {
        // A logger is already installed: keep it.
        return;
    }
    match log_file {
        Ok((path, rotation)) => {
            log::info!("Log file: {}", without_home(&path).display());
            let _ = FILES.set(Files {
                path,
                previous_kept: matches!(rotation, Rotation::Kept),
            });
            if let Rotation::Failed(error) = rotation {
                log::warn!("The log of the previous session couldn't be kept: {error}");
            }
        }
        Err(error) => log::warn!("No log file: {error}"),
    }

    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let thread = std::thread::current();
        log::error!(
            "Panic in the {} thread: {panic}",
            thread.name().unwrap_or("unnamed")
        );
        default_hook(panic);
    }));
}

/// A logger without the messages of [`QUIET_CRATES`] but their warnings and errors.
struct QuietCrates<L>(Box<L>);

/// The crates whose messages below the warnings are left out: `arboard` logs every reading of
/// the X11 clipboard that times out (the clipboard watching logs the lasting failures itself;
/// its warnings and errors explain a whisper that couldn't be copied); `zbus`, each step of
/// the D-Bus connection that accesskit opens on Linux for the screen readers; `tracing`, the
/// target it gives to the spans without a field of every crate (those of zbus, and those of
/// winit at each frame in a debug build), written to the log on Linux only, where calloop
/// turns on its feature `log`.
const QUIET_CRATES: [&str; 3] = ["arboard", "tracing", "zbus"];

/// Whether a message of `target` at `level` is logged.
fn kept(target: &str, level: Level) -> bool {
    level <= Level::Warn
        || !QUIET_CRATES.iter().any(|name| {
            target
                .strip_prefix(name)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
        })
}

impl<L: SharedLogger> Log for QuietCrates<L> {
    fn enabled(&self, metadata: &Metadata) -> bool {
        kept(metadata.target(), metadata.level()) && self.0.enabled(metadata)
    }

    fn log(&self, record: &Record) {
        if kept(record.target(), record.level()) {
            self.0.log(record);
        }
    }

    fn flush(&self) {
        self.0.flush();
    }
}

impl<L: SharedLogger + 'static> SharedLogger for QuietCrates<L> {
    fn level(&self) -> LevelFilter {
        self.0.level()
    }

    fn config(&self) -> Option<&Config> {
        self.0.config()
    }

    fn as_log(self: Box<Self>) -> Box<dyn Log> {
        self
    }
}

/// The log file of this session; none without a log file.
pub fn path() -> Option<&'static Path> {
    FILES.get().map(|files| files.path.as_path())
}

/// The log file of the previous session, next to the one of this session; none in the first
/// session, or when it couldn't be kept at the start.
pub fn previous_path() -> Option<PathBuf> {
    FILES
        .get()
        .filter(|files| files.previous_kept)
        .map(|files| files.path.with_file_name(PREVIOUS_FILE_NAME))
}

/// The message written once at the end of a session closed by the player; a log without it
/// tells a crash.
#[must_use]
pub fn closed_message() -> String {
    format!("{} closed", crate::APP_NAME)
}

/// Opens the log file of this session, after keeping the one of the previous session when
/// it can.
fn open_file() -> io::Result<LogFile> {
    let directory = log_directory().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "no home directory for the log file",
        )
    })?;
    fs::create_dir_all(&directory)?;
    let path = directory.join(FILE_NAME);
    let rotation = match fs::rename(&path, directory.join(PREVIOUS_FILE_NAME)) {
        Ok(()) => Rotation::Kept,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Rotation::None,
        Err(error) => Rotation::Failed(error),
    };
    let file = File::create(&path)?;
    Ok(LogFile {
        path,
        file,
        rotation,
    })
}

/// The folder of the log: the state folder of the application on Linux,
/// `~/Library/Logs/exile-market` on macOS, its local data folder on Windows, which has no state
/// folder.
pub fn log_directory() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        let home = BaseDirs::new()?.home_dir().to_path_buf();
        return Some(home.join("Library/Logs").join(crate::FOLDER_NAME));
    }
    let directories = crate::files::project_directories()?;
    Some(
        directories
            .state_dir()
            .unwrap_or_else(|| directories.data_local_dir())
            .to_path_buf(),
    )
}

/// What the log writes before the class of a window, which the bug report hides when the window
/// isn't the game (`The active window, of class steam, isn't the game`).
pub const OF_CLASS: &str = "of class ";
/// What the log writes after the class of a window taken for the game.
pub const IS_THE_GAME: &str = ", is the game";
/// What the log writes after the class of a window that isn't the game.
pub const ISNT_THE_GAME: &str = ", isn't the game";
/// What the log writes after the class of the window a copy is sent to, before the state of
/// Ctrl (`Copy sent … to the window of class steam_app_2694490 (Ctrl still held)`).
pub const BEFORE_CONTROL: &str = " (Ctrl ";

/// A window as the log tells it, by its `class` and whether it is the game, so that the bug
/// report keeps the class of the game and hides the others (`of class steam, isn't the game`).
#[cfg_attr(
    all(not(any(target_os = "linux", target_os = "windows")), not(test)),
    expect(dead_code, reason = "no hotkey on this system")
)]
#[must_use]
pub fn window_told(class: &str, is_game: bool) -> String {
    let game = if is_game { IS_THE_GAME } else { ISNT_THE_GAME };
    format!("{OF_CLASS}{class}{game}")
}

/// The longest text of another program or of a web service written in a line of the log.
const PLAIN_LENGTH: usize = 200;

/// A text that the application didn't write (the class of a window, an identifier in an answer
/// of a web service, the first line of a copied text) as the log writes it: on one line, without
/// control characters, and cut when long, so that it can neither write lines of its own in the
/// log nor fill it.
#[must_use]
pub fn plain(text: &str) -> String {
    let mut plain: String = text.chars().take(PLAIN_LENGTH).map(on_one_line).collect();
    if text.chars().nth(PLAIN_LENGTH).is_some() {
        plain.push('…');
    }
    plain
}

/// `character` as a text kept on one line holds it: a space in place of a control character (a
/// line break, a tab, an escape) or of a line separator of Unicode, which isn't one for
/// `char::is_control`, in a line of the log as in a message of the chat of the game.
#[must_use]
pub fn on_one_line(character: char) -> char {
    if character.is_control() || matches!(character, '\u{2028}' | '\u{2029}') {
        ' '
    } else {
        character
    }
}

/// The path with `~` for the home directory, so that the log doesn't show the account name.
pub fn without_home(path: &Path) -> PathBuf {
    BaseDirs::new()
        .and_then(|directories| {
            path.strip_prefix(directories.home_dir())
                .ok()
                .map(|rest| Path::new("~").join(rest))
        })
        .unwrap_or_else(|| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_of_another_program_is_logged_on_one_short_line() {
        assert_eq!(plain("steam_app_2694490"), "steam_app_2694490");
        assert_eq!(
            plain("a\n12:00:00 [INFO] fake\r\u{1b}[2J\0b\u{2028}c\u{2029}d"),
            "a 12:00:00 [INFO] fake  [2J b c d"
        );
        assert_eq!(plain(&"é".repeat(PLAIN_LENGTH)), "é".repeat(PLAIN_LENGTH));
        assert_eq!(
            plain(&"é".repeat(PLAIN_LENGTH + 1)),
            format!("{}…", "é".repeat(PLAIN_LENGTH))
        );
    }

    #[test]
    fn the_quiet_crates_log_only_their_warnings_and_errors() {
        assert!(!kept("arboard::platform::linux::x11", Level::Info));
        assert!(!kept("arboard", Level::Debug));
        assert!(kept("arboard::platform::linux::x11", Level::Warn));
        assert!(kept("arboard", Level::Error));
        assert!(kept("rust_exile_market::clipboard", Level::Info));
        assert!(kept("arboardish", Level::Info), "another crate");
        // The lines of the D-Bus connection: a span with fields has the target of its module,
        // one without has the target of `tracing` (tried with tracing 0.1.44 on 2026-12-19).
        assert!(!kept("zbus::connection::handshake::common", Level::Info));
        assert!(!kept("zbus::proxy", Level::Info));
        assert!(!kept("tracing::span", Level::Info));
        assert!(kept("zbus::connection", Level::Warn));
        assert!(kept("zbus_names", Level::Info), "another crate");
    }
}
