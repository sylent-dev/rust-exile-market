//! The window of the veil over the game on Windows, drawn by the application: an egui window of
//! its own, black, which the clicks go through, over the window of the game. Windows makes it
//! translucent and keeps it under the window over the game ([`crate::overlay::Veil`], which says
//! when it shows; `docs/technical-choices.md`, Veil over the game on Windows).

use egui::{Color32, Context, ViewportBuilder, ViewportId, WindowLevel, pos2, vec2};

use super::{to_points, viewport_scale};
use crate::overlay::{self, ScreenRect};

/// Draws the window of the veil, at every frame as the window over the game is
/// ([`super::OverlayWindow::show`]): over `game`, the window of the game, as soon as the window
/// over the game opens, and shown while `is_shown`.
#[cfg_attr(
    not(target_os = "windows"),
    expect(
        dead_code,
        reason = "drawn on Windows alone; its builder is tested on every system"
    )
)]
pub(super) fn draw(ctx: &Context, game: Option<ScreenRect>, is_shown: bool) {
    let id = ViewportId::from_hash_of("veil-over-the-game");
    let builder = builder(game, is_shown, viewport_scale(ctx, id));
    ctx.show_viewport_immediate(id, builder, |ui, _| {
        ui.painter()
            .rect_filled(ui.ctx().content_rect(), 0.0, Color32::BLACK);
    });
}

/// The builder of the window of the veil, on a screen of `scale` pixels per point: over `game`
/// once the window over the game opened, so that it is on the screen of the game, at its scale,
/// before it shows; hidden where it was otherwise. Only its visibility, its position and its
/// size depend on them, which eframe changes by a command: the window is never made again, a
/// new one coming above the window over the game.
fn builder(game: Option<ScreenRect>, is_shown: bool, scale: f32) -> ViewportBuilder {
    let mut builder = ViewportBuilder::default()
        .with_title(overlay::VEIL_TITLE)
        .with_decorations(false)
        .with_active(false)
        .with_taskbar(false)
        .with_resizable(false)
        // Opaque, and made translucent as a whole by Windows: transparent by its own pixels, it
        // never showed (the probe of step 20c5a).
        .with_transparent(false)
        .with_mouse_passthrough(true)
        .with_window_level(WindowLevel::AlwaysOnTop)
        .with_visible(is_shown);
    if let Some(game) = game {
        builder = builder
            .with_position(pos2(to_points(game.x, scale), to_points(game.y, scale)))
            // A row less than the game, as the probe of step 20c5a showed it: a window of
            // OpenGL that covers the screen whole might be drawn without the compositor, which
            // makes it translucent. The whole height wasn't tried.
            .with_inner_size(vec2(
                to_points(game.width, scale),
                to_points(game.height - 1, scale),
            ));
    }
    builder
}

#[cfg(test)]
mod tests {
    use egui::ViewportCommand;

    use super::*;

    const GAME: ScreenRect = ScreenRect {
        x: 1920,
        y: 0,
        width: 2560,
        height: 1440,
    };

    #[test]
    fn the_veil_is_placed_shown_and_hidden_without_being_created_again() {
        // Created hidden with the first frame, as eframe keeps it.
        let mut window = builder(None, false, 1.0);

        // The window over the game opened, pinned, closed, then opened on another screen.
        let created_again: Vec<bool> = [
            builder(Some(GAME), false, 1.0),
            builder(Some(GAME), true, 1.0),
            builder(None, false, 1.0),
            builder(Some(ScreenRect { x: 0, ..GAME }), false, 1.25),
        ]
        .into_iter()
        .map(|frame| window.patch(frame).1)
        .collect();

        assert_eq!(created_again, [false; 4]);
    }

    #[test]
    fn the_veil_covers_the_game_but_its_last_row_before_it_shows_and_hides_where_it_was() {
        let mut window = builder(None, false, 2.0);

        // The window over the game opened, pinned, closed.
        let commands: Vec<Vec<ViewportCommand>> = [
            builder(Some(GAME), false, 2.0),
            builder(Some(GAME), true, 2.0),
            builder(None, false, 2.0),
        ]
        .into_iter()
        .map(|frame| window.patch(frame).0)
        .collect();

        assert_eq!(
            commands,
            [
                vec![
                    ViewportCommand::OuterPosition(pos2(960.0, 0.0)),
                    ViewportCommand::InnerSize(vec2(1280.0, 719.5)),
                ],
                vec![ViewportCommand::Visible(true)],
                vec![ViewportCommand::Visible(false)],
            ]
        );
    }

    #[test]
    fn the_clicks_go_through_the_veil_which_is_opaque_for_windows_to_make_it_translucent() {
        let window = builder(Some(GAME), true, 1.0);

        assert_eq!(window.mouse_passthrough, Some(true));
        assert_eq!(window.transparent, Some(false));
        assert_eq!(window.title.as_deref(), Some(overlay::VEIL_TITLE));
    }
}
