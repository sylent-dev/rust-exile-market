//! The veil on the X server behind [`Screen`]: a window of `x11rb` of its own rather than an
//! egui viewport, which eframe gives no X11 id of, and whose renderer takes its transparency
//! from the main window (`docs/technical-choices.md`, Veil over the game).
//!
//! The window manager doesn't manage it (override-redirect), so that it never takes the focus
//! and the game stays the active window. It covers the window of the game just under the
//! window over the game, and the presses and the releases of the buttons are selected on it:
//! the X server sends them to this application rather than to the game under it, and with a
//! press everything the pointer does until its release (a probe in the owner's game on
//! 2026-12-20). Nothing reads them here, they are only dropped: the thread of the pointer tells
//! the clicks ([`crate::overlay::PointerWatch`]).
//!
//! It is translucent where a compositor draws the windows: a fifth of black on a visual with an
//! alpha. Without a compositor, the X server would paint that visual opaque, the game hidden
//! behind black: the veil is then a window that is never drawn (`InputOnly`), which takes the
//! click all the same. Read from the protocol, never tried without a compositor.

use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, Colormap, ColormapAlloc, ConfigureWindowAux, ConnectionExt as _,
    CreateWindowAux, Depth, EventMask, PropMode, StackMode, VisualClass, Visualid, Window,
    WindowClass,
};
use x11rb::wrapper::ConnectionExt as _;

use super::Screen;
use crate::overlay::ScreenRect;
use crate::overlay::x11::is_button_held;
use crate::x11::{self as shared, Result, Session};

/// The depth of a visual with an alpha: 24 bits of color and 8 of alpha.
const ALPHA_DEPTH: u8 = 32;
/// The bits of the colors in a pixel of that visual, its alpha in the high byte above them.
const COLORS: u32 = 0x00ff_ffff;
/// The darkness of the veil, of 255: 20 % of black (`specs.md`, Visual style).
const DARKNESS: u32 = 255 * 20 / 100;
/// The pixel of the veil on a visual with an alpha: its darkness as the alpha, and no color,
/// which black is once multiplied by its alpha, as a compositor expects a pixel.
const PIXEL: u32 = DARKNESS << 24;

/// What a translucent veil is drawn with: a visual with an alpha, and the colormap that a
/// window of another visual than its parent's needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Translucent {
    visual: Visualid,
    colormap: Colormap,
}

/// How the veil is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    /// A fifth of black, which the compositor blends over the game.
    Translucent(Translucent),
    /// Never drawn (`InputOnly`): it only takes the click.
    Invisible,
}

/// How the veil is drawn on a screen that has this visual with an alpha, or none, and whose
/// windows a compositor draws or not: translucent only with both.
fn look(translucent: Option<Translucent>, is_composited: bool) -> Look {
    match translucent {
        Some(translucent) if is_composited => Look::Translucent(translucent),
        Some(_) | None => Look::Invisible,
    }
}

/// The visual of `depths`, those of a screen, that carries an alpha: `TrueColor`, 32 bits deep,
/// its colors in the low 24 bits, so that the high byte of a pixel is its alpha ([`PIXEL`]).
fn alpha_visual(depths: &[Depth]) -> Option<Visualid> {
    depths
        .iter()
        .filter(|depth| depth.depth == ALPHA_DEPTH)
        .flat_map(|depth| &depth.visuals)
        .find(|visual| {
            visual.class == VisualClass::TRUE_COLOR
                && visual.red_mask | visual.green_mask | visual.blue_mask == COLORS
        })
        .map(|visual| visual.visual_id)
}

/// Where a window is and how large, as the X server counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Geometry {
    x: i16,
    y: i16,
    width: u16,
    height: u16,
}

impl Geometry {
    /// The geometry of a window that covers `rect`; none for a rectangle without size, or past
    /// what the X server counts (16 bits).
    fn covering(rect: ScreenRect) -> Option<Self> {
        let geometry = Self {
            x: i16::try_from(rect.x).ok()?,
            y: i16::try_from(rect.y).ok()?,
            width: u16::try_from(rect.width).ok()?,
            height: u16::try_from(rect.height).ok()?,
        };
        (geometry.width > 0 && geometry.height > 0).then_some(geometry)
    }
}

/// The veil on the X server.
pub struct XVeil {
    session: Session,
    /// The selection a compositor owns while it draws the windows of the screen
    /// (`_NET_WM_CM_Sn`, EWMH).
    compositor: Atom,
    /// What a translucent veil is drawn with; none on a screen without a visual with an alpha.
    translucent: Option<Translucent>,
    /// The veil, while it is shown.
    window: Option<Window>,
}

impl XVeil {
    /// Connects to the X server, and looks for what a translucent veil is drawn with; the veil
    /// is created each time it shows.
    pub(super) fn connect() -> Result<Self> {
        let session = Session::connect()?;
        let compositor = format!("_NET_WM_CM_S{}", session.screen_number());
        let compositor = session.intern(compositor.as_bytes())?;
        let translucent = translucent(&session)?;
        Ok(Self {
            session,
            compositor,
            translucent,
            window: None,
        })
    }

    /// Whether a compositor draws the windows of the screen: one owns its selection (EWMH,
    /// Compositing Managers), as `KWin` and Mutter also do on the X server of a Wayland session
    /// (`Xwayland::registerReady` of `KWin` and `meta_x11_display_new` of Mutter, read on
    /// 2026-12-24).
    fn is_composited(&self) -> Result<bool> {
        let owner = self
            .session
            .connection()
            .get_selection_owner(self.compositor)?
            .reply()?
            .owner;
        Ok(owner != x11rb::NONE)
    }

    /// Creates the veil, hidden, at `geometry`.
    fn create(&self, geometry: Geometry, look: Look) -> Result<Window> {
        let connection = self.session.connection();
        let veil = connection.generate_id()?;
        // Out of the hands of the window manager, as the window over the game; its presses and
        // its releases sent to this application.
        let unmanaged = CreateWindowAux::new()
            .override_redirect(1)
            .event_mask(EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE);
        let (depth, class, visual, attributes) = match look {
            Look::Translucent(Translucent { visual, colormap }) => (
                ALPHA_DEPTH,
                WindowClass::INPUT_OUTPUT,
                visual,
                // The X server refuses a window of another visual than its parent's without a
                // border pixel and a colormap of its own.
                unmanaged
                    .background_pixel(PIXEL)
                    .border_pixel(0)
                    .colormap(colormap),
            ),
            // A window that is never drawn has no depth of its own.
            Look::Invisible => (
                x11rb::COPY_DEPTH_FROM_PARENT,
                WindowClass::INPUT_ONLY,
                x11rb::COPY_FROM_PARENT,
                unmanaged,
            ),
        };
        connection
            .create_window(
                depth,
                veil,
                self.session.root(),
                geometry.x,
                geometry.y,
                geometry.width,
                geometry.height,
                0,
                class,
                visual,
                &attributes,
            )?
            .check()?;
        Ok(veil)
    }

    /// Names the `veil`: its class first, which tells it from the window over the game, then
    /// its process, as every window of this application, so that it is never one of them
    /// without its class.
    fn name(&self, veil: Window) -> Result<()> {
        let connection = self.session.connection();
        connection
            .change_property8(
                PropMode::REPLACE,
                veil,
                AtomEnum::WM_CLASS,
                AtomEnum::STRING,
                shared::VEIL_CLASS,
            )?
            .check()?;
        connection
            .change_property32(
                PropMode::REPLACE,
                veil,
                self.session.atoms().pid,
                AtomEnum::CARDINAL,
                &[std::process::id()],
            )?
            .check()?;
        Ok(())
    }
}

/// What a translucent veil is drawn with on the screen of `session`, its colormap created; none
/// without a visual with an alpha.
fn translucent(session: &Session) -> Result<Option<Translucent>> {
    let Some(visual) = alpha_visual(&session.screen().allowed_depths) else {
        return Ok(None);
    };
    let connection = session.connection();
    let colormap = connection.generate_id()?;
    connection
        .create_colormap(ColormapAlloc::NONE, colormap, session.root(), visual)?
        .check()?;
    Ok(Some(Translucent { visual, colormap }))
}

impl Screen for XVeil {
    fn overlay(&mut self) -> Result<Option<Window>> {
        self.session.drop_events();
        self.session.overlay()
    }

    fn show(&mut self, game: ScreenRect, overlay: Window) -> Result<()> {
        self.session.drop_events();
        let Some(geometry) = Geometry::covering(game) else {
            return Err(format!("no window of X11 covers the game at {game:?}").into());
        };
        let look = look(self.translucent, self.is_composited()?);
        let veil = self.create(geometry, look)?;
        self.window = Some(veil);
        self.name(veil)?;
        let connection = self.session.connection();
        // Placed before it shows: a new window is on top of the stack, above the window over
        // the game, which the probe saw it cover for a moment when it was shown first.
        connection
            .configure_window(
                veil,
                &ConfigureWindowAux::new()
                    .sibling(overlay)
                    .stack_mode(StackMode::BELOW),
            )?
            .check()?;
        connection.map_window(veil)?.check()?;
        match look {
            Look::Translucent(_) => log::info!("The veil shows over the game"),
            Look::Invisible => log::info!(
                "The veil over the game takes the clicks without darkening the game: no \
                 compositor draws a translucent window"
            ),
        }
        Ok(())
    }

    fn button_held(&mut self) -> Result<bool> {
        self.session.drop_events();
        Ok(is_button_held(self.session.pointer()?.mask))
    }

    fn hide(&mut self) -> Result<()> {
        let Some(veil) = self.window.take() else {
            return Ok(());
        };
        self.session.connection().destroy_window(veil)?.check()?;
        log::info!("The veil over the game hides");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use x11rb::protocol::xproto::Visualtype;

    use super::*;

    const ARGB: Visualid = 0x5c;

    /// A visual of this class, its colors under these masks.
    fn visual(visual_id: Visualid, class: VisualClass, masks: [u32; 3]) -> Visualtype {
        Visualtype {
            visual_id,
            class,
            bits_per_rgb_value: 8,
            colormap_entries: 256,
            red_mask: masks[0],
            green_mask: masks[1],
            blue_mask: masks[2],
        }
    }

    /// The depths of a screen: the usual one, 24 bits deep, then these visuals 32 bits deep.
    fn depths(deep: Vec<Visualtype>) -> Vec<Depth> {
        const RGB: [u32; 3] = [0x00ff_0000, 0x0000_ff00, 0x0000_00ff];
        vec![
            Depth {
                depth: 24,
                visuals: vec![visual(0x21, VisualClass::TRUE_COLOR, RGB)],
            },
            Depth {
                depth: ALPHA_DEPTH,
                visuals: deep,
            },
        ]
    }

    #[test]
    fn the_veil_is_a_fifth_of_black_in_the_alpha_of_its_pixel() {
        assert_eq!(PIXEL, 0x3300_0000);
    }

    #[test]
    fn the_visual_with_an_alpha_is_true_color_32_bits_deep_its_colors_low() {
        let rgb = [0x00ff_0000, 0x0000_ff00, 0x0000_00ff];
        let bgr = [0x0000_00ff, 0x0000_ff00, 0x00ff_0000];
        let rgba = [0xff00_0000, 0x00ff_0000, 0x0000_ff00];
        let true_color = VisualClass::TRUE_COLOR;

        // Past the visual of 24 bits, and past the visuals 32 bits deep that aren't it.
        let screen = depths(vec![
            visual(0x5a, VisualClass::DIRECT_COLOR, rgb),
            visual(0x5b, true_color, rgba),
            visual(ARGB, true_color, rgb),
        ]);
        assert_eq!(alpha_visual(&screen), Some(ARGB));
        // Black has no color: their order doesn't matter.
        assert_eq!(
            alpha_visual(&depths(vec![visual(ARGB, true_color, bgr)])),
            Some(ARGB)
        );

        assert_eq!(alpha_visual(&depths(Vec::new())), None);
        let other_class = depths(vec![visual(ARGB, VisualClass::DIRECT_COLOR, rgb)]);
        assert_eq!(alpha_visual(&other_class), None);
        // Its alpha would be the low byte.
        let alpha_low = depths(vec![visual(ARGB, true_color, rgba)]);
        assert_eq!(alpha_visual(&alpha_low), None);
    }

    #[test]
    fn the_veil_is_translucent_only_where_a_compositor_draws_a_visual_with_an_alpha() {
        let translucent = Translucent {
            visual: ARGB,
            colormap: 0x40_0001,
        };

        assert_eq!(
            look(Some(translucent), true),
            Look::Translucent(translucent)
        );
        // Painted opaque by the X server, it would hide the game behind black.
        assert_eq!(look(Some(translucent), false), Look::Invisible);
        assert_eq!(look(None, true), Look::Invisible);
        assert_eq!(look(None, false), Look::Invisible);
    }

    #[test]
    fn a_window_covers_the_game_where_it_is_as_far_as_the_x_server_counts() {
        // The owner's second screen, right of the first.
        let game = ScreenRect {
            x: 2560,
            y: 0,
            width: 2560,
            height: 1440,
        };
        let covering = Geometry {
            x: 2560,
            y: 0,
            width: 2560,
            height: 1440,
        };
        assert_eq!(Geometry::covering(game), Some(covering));
        // A window that starts left of the screen and above it.
        let off_screen = ScreenRect {
            x: -8,
            y: -31,
            ..game
        };
        assert_eq!(
            Geometry::covering(off_screen),
            Some(Geometry {
                x: -8,
                y: -31,
                ..covering
            })
        );

        assert_eq!(Geometry::covering(ScreenRect { width: 0, ..game }), None);
        assert_eq!(Geometry::covering(ScreenRect { height: 0, ..game }), None);
        assert_eq!(Geometry::covering(ScreenRect { width: -1, ..game }), None);
        assert_eq!(Geometry::covering(ScreenRect { x: 40_000, ..game }), None);
        let too_wide = ScreenRect {
            width: 70_000,
            ..game
        };
        assert_eq!(Geometry::covering(too_wide), None);
    }
}
