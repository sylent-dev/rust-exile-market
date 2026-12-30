// Copyright (C) 2026 Sylent. GPL-3.0-or-later, with the additional terms of its
// section 7 in assets/NOTICE.md.

//! Exile Market: the price of a Path of Exile 2 item as soon as it is copied in the game.

// No console window next to the application on Windows, except in debug builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bug_report;
mod clipboard;
mod dates;
mod exchange_currencies;
mod files;
mod filters;
mod format;
mod game_data;
mod game_window;
mod hotkey;
mod http;
mod i18n;
mod item;
mod item_history;
mod item_names;
mod language;
mod league;
mod logging;
mod market;
mod offers_state;
mod overlay;
#[cfg_attr(not(test), expect(dead_code, reason = "the Market tab, step 26d"))]
mod plain_text;
mod price;
mod roll_difference;
mod search_gate;
mod session;
mod settings;
mod single_instance;
mod system_dialog;
mod tier_rolls;
mod trade;
mod ui;
mod update;
mod window_error;
mod words;
mod worker;
#[cfg(target_os = "linux")]
mod x11;

use std::cell::Cell;
use std::process::ExitCode;

/// The name of the application, in every language.
const APP_NAME: &str = "Exile Market";
/// The version of the application, from `Cargo.toml`.
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The author of the application, shown while the settings are open.
const AUTHOR: &str = "Sylent";
/// The donation page of the project, opened by the link of the status bar of the settings.
const DONATION_PAGE: &str = "https://ko-fi.com/sylentdev";
/// The name of the executable (`[[bin]]` in `Cargo.toml`), also the application id of the
/// window, which the desktop groups its windows by.
const APP_ID: &str = env!("CARGO_BIN_NAME");
/// The name of the folders of the application in the user's directories (log, then settings
/// and cache).
const FOLDER_NAME: &str = APP_ID;
/// The application icon (`assets/logo/icon.svg`, rendered by `scripts/app-icon.py`); the
/// Windows executable has its own, linked by `build.rs`.
const ICON: &[u8] = include_bytes!("../assets/logo/icon.png");

/// Whether the application works with the game on this system: on Linux and Windows. The hotkey,
/// the window over the game and Close with the game exist only there: nothing is built yet for
/// the macOS client that came with Path of Exile 2 1.0 (`backlog.md`, Features).
const WORKS_WITH_THE_GAME: bool = cfg!(any(target_os = "linux", target_os = "windows"));

/// The narrow layout of version 1.
const WINDOW_SIZE: [f32; 2] = [420.0, 720.0];
/// The smallest window the narrow layout still fits in.
const MIN_WINDOW_SIZE: [f32; 2] = [360.0, 420.0];

fn main() -> ExitCode {
    // Before the log, whose rotation would rename the log of the Exile Market already open. The
    // lock is held until the end of `main`: `unlocked` borrows `instance`, so that it can't be
    // dropped sooner.
    let instance = single_instance::take();
    let unlocked = match &instance {
        single_instance::Instance::Alone { .. } => None,
        single_instance::Instance::AlreadyOpen => {
            tell_already_open();
            return ExitCode::SUCCESS;
        }
        single_instance::Instance::Unlocked(error) => Some(error),
    };
    logging::init();
    log::info!("{APP_NAME} {VERSION} started");
    if let Some(error) = unlocked {
        log::warn!("The lock of a single {APP_NAME} couldn't be taken, launched anyway: {error}");
    }
    // Read before the window opens, which starts always on top when it is set.
    let settings_file = settings::SettingsFile::in_config_directory();
    let settings = settings_file.load();
    // The language of the message of a window that can't open.
    let settings_language = settings.language().language();
    // Set once the window is open, so that a later error isn't told as a window that can't open.
    let opened = Cell::new(false);
    let opened = &opened;
    let result = eframe::run_native(
        APP_NAME,
        native_options(&settings, &settings_file),
        Box::new(move |creation| {
            opened.set(true);
            Ok(Box::new(app::ExileMarketApp::new(
                creation,
                settings,
                settings_file,
            )))
        }),
    );
    match result {
        Ok(()) => {
            log::info!("{}", logging::closed_message());
            ExitCode::SUCCESS
        }
        Err(error) if opened.get() => {
            log::error!("The window failed: {error}");
            ExitCode::FAILURE
        }
        Err(error) => {
            let cause = window_error::Cause::of(&error);
            log::error!("The window failed to open ({cause:?}): {error}");
            let translator = i18n::Translator::new(settings_language);
            system_dialog::show(
                &window_error::message(&translator, cause, &error.to_string(), logging::path()),
                system_dialog::Sign::Error,
            );
            // The message already told the error: no `Error: …` written after it, as returning
            // the error would.
            ExitCode::FAILURE
        }
    }
}

/// Tells the player that the application already runs, in the language of its settings.
fn tell_already_open() {
    let language = settings::SettingsFile::in_config_directory()
        .peek()
        .language()
        .language();
    system_dialog::show(
        &single_instance::message(&i18n::Translator::new(language)),
        system_dialog::Sign::Information,
    );
}

/// The options of the window: its title bar drawn by the application, its level from the
/// settings, its size and position kept by eframe next to the settings file.
fn native_options(
    settings: &settings::Settings,
    settings_file: &settings::SettingsFile,
) -> eframe::NativeOptions {
    on_x11(eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_app_id(APP_ID)
            .with_icon(icon())
            .with_inner_size(WINDOW_SIZE)
            .with_min_inner_size(MIN_WINDOW_SIZE)
            // The title bar of the application replaces the one of the system.
            .with_decorations(false)
            .with_window_level(settings.window_level()),
        // eframe restores the size and the position of the window of the last session, on a
        // screen that is still there.
        persist_window: true,
        persistence_path: settings_file.window_file(),
        ..Default::default()
    })
}

/// The application icon, shown by the system in its taskbar and its window switcher.
fn icon() -> std::sync::Arc<egui::IconData> {
    std::sync::Arc::new(
        eframe::icon_data::from_png_bytes(ICON)
            .expect("the embedded icon is a PNG, checked by a test"),
    )
}

/// On Linux, the window always goes through X11 (XWayland under Wayland), like the game run by
/// Proton, so that the clipboard can be read without the focus: see docs/technical-choices.md (Linux display).
/// Without it, winit would pick Wayland, which the OpenGL renderer isn't built for.
#[cfg(target_os = "linux")]
fn on_x11(options: eframe::NativeOptions) -> eframe::NativeOptions {
    use winit::platform::x11::EventLoopBuilderExtX11;
    eframe::NativeOptions {
        event_loop_builder: Some(Box::new(|builder| {
            builder.with_x11();
        })),
        ..options
    }
}

/// The other systems have one display server only.
#[cfg(not(target_os = "linux"))]
fn on_x11(options: eframe::NativeOptions) -> eframe::NativeOptions {
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_executable_is_named_without_the_prefix_of_the_repository() {
        assert_eq!(APP_ID, "exile-market");
        assert_eq!(FOLDER_NAME, APP_ID);
    }

    #[test]
    fn the_icon_is_a_square_png_large_enough_for_every_screen() {
        let icon = icon();
        assert_eq!((icon.width, icon.height), (256, 256));
    }
}
