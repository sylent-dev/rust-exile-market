//! What the hotkey ([`crate::hotkey`]) and the window over the game ([`crate::overlay`]) read
//! alike on the X server, through a [`Session`] each: the active window of the desktop, the
//! windows of this application, the pointer, and where the keyboard is; and the
//! [`LazyConnection`] of the window over the game, made at its first use.

use std::error::Error;

use x11rb::connection::Connection;
use x11rb::errors::ReplyError;
use x11rb::protocol::ErrorKind;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, GetWindowAttributesReply,
    InputFocus, MapState, QueryPointerReply, Screen, Window,
};
use x11rb::rust_connection::RustConnection;

/// The result of a call to the X server: an error of the connection or of a reply, or a failure
/// told in words (`the desktop didn't make it active in time`).
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The atoms read on the windows.
#[derive(Debug, Clone, Copy)]
pub struct Atoms {
    /// `_NET_ACTIVE_WINDOW`, the window the desktop gives the focus to.
    pub active_window: Atom,
    /// `_NET_WM_PID`, the process of a window, which winit writes on each of its windows.
    pub pid: Atom,
    /// `_EXILE_MARKET_GAME`, the game the helper of the window over the game carries
    /// ([`crate::overlay`]), while it is shown.
    pub game_behind: Atom,
    /// `_NET_SUPPORTED`, the hints the desktop keeps, on the root window.
    pub supported: Atom,
    /// `_NET_WM_NAME`, the title of a window in UTF-8.
    pub net_wm_name: Atom,
    /// `UTF8_STRING`, the type of `_NET_WM_NAME`.
    pub utf8_string: Atom,
}

/// A connection to the X server, with its root window and the atoms of the application. Each
/// user keeps its own: the threads of the hotkey and the window over the game never wait for one
/// another.
pub struct Session {
    connection: RustConnection,
    /// The number of its screen.
    screen: usize,
    root: Window,
    atoms: Atoms,
}

impl Session {
    /// Connects to the X server of `DISPLAY`, on its default screen.
    ///
    /// # Errors
    ///
    /// When the X server can't be reached, or the atoms can't be read.
    pub fn connect() -> Result<Self> {
        let (connection, screen) = x11rb::connect(None)?;
        let root = connection.setup().roots[screen].root;
        let atom = |name: &[u8]| intern(&connection, name);
        let atoms = Atoms {
            active_window: atom(b"_NET_ACTIVE_WINDOW")?,
            pid: atom(b"_NET_WM_PID")?,
            game_behind: atom(b"_EXILE_MARKET_GAME")?,
            supported: atom(b"_NET_SUPPORTED")?,
            net_wm_name: atom(b"_NET_WM_NAME")?,
            utf8_string: atom(b"UTF8_STRING")?,
        };
        Ok(Self {
            connection,
            screen,
            root,
            atoms,
        })
    }

    /// The connection, for the requests only one user makes.
    #[must_use]
    pub fn connection(&self) -> &RustConnection {
        &self.connection
    }

    /// The number of the screen, which names what a desktop keeps for each screen (the
    /// selection of its compositor, `_NET_WM_CM_S0` for the first).
    #[must_use]
    pub fn screen_number(&self) -> usize {
        self.screen
    }

    /// The screen as the X server told it when the connection was made: its visuals.
    #[must_use]
    pub fn screen(&self) -> &Screen {
        &self.connection.setup().roots[self.screen]
    }

    /// The root window of the screen.
    #[must_use]
    pub fn root(&self) -> Window {
        self.root
    }

    /// The atoms of the application.
    #[must_use]
    pub fn atoms(&self) -> Atoms {
        self.atoms
    }

    /// The atom of `name`, created when the X server doesn't know it yet.
    pub fn intern(&self, name: &[u8]) -> Result<Atom> {
        intern(&self.connection, name)
    }

    /// The active window of the desktop, none when it gives the focus to a window outside X11.
    pub fn active_window(&self) -> Result<Option<Window>> {
        let window = self
            .connection
            .get_property(
                false,
                self.root,
                self.atoms.active_window,
                AtomEnum::WINDOW,
                0,
                1,
            )?
            .reply()?
            .value32()
            .and_then(|mut windows| windows.next())
            .unwrap_or(x11rb::NONE);
        Ok((window != x11rb::NONE).then_some(window))
    }

    /// Whether the desktop keeps the hint `hint` up to date (`_NET_SUPPORTED`, EWMH), such as
    /// `_NET_ACTIVE_WINDOW`: none is kept before the window manager starts.
    pub fn supports(&self, hint: Atom) -> Result<bool> {
        // Read whole: the server sends the property up to its length.
        let supported = self
            .connection
            .get_property(
                false,
                self.root,
                self.atoms.supported,
                AtomEnum::ATOM,
                0,
                u32::MAX,
            )?
            .reply()?;
        Ok(supports(supported.value32().into_iter().flatten(), hint))
    }

    /// The `WM_CLASS` of `window`, an instance name then a class name, each ended by a null
    /// byte.
    pub fn window_class(&self, window: Window) -> Result<Vec<u8>> {
        self.property(window, AtomEnum::WM_CLASS.into(), AtomEnum::STRING.into())
    }

    /// The title of `window`: its `_NET_WM_NAME`, otherwise its old `WM_NAME` of any type, read
    /// only then: Wine or Xlib may write it in UTF-8 or as compound text, the title of the game
    /// being in ASCII alike in each.
    pub fn window_title(&self, window: Window) -> Result<Vec<u8>> {
        title(
            self.property(window, self.atoms.net_wm_name, self.atoms.utf8_string)?,
            || self.property(window, AtomEnum::WM_NAME.into(), AtomEnum::ANY.into()),
        )
    }

    /// The first 1,024 bytes of the property `name` of `window`, of type `kind`: enough for a
    /// class or a title.
    fn property(&self, window: Window, name: Atom, kind: Atom) -> Result<Vec<u8>> {
        Ok(self
            .connection
            .get_property(false, window, name, kind, 0, 256)?
            .reply()?
            .value)
    }

    /// The pointer, on the root window: where it is, its child window there and the buttons and
    /// modifiers held. It needs no grab.
    pub fn pointer(&self) -> Result<QueryPointerReply> {
        Ok(self.connection.query_pointer(self.root)?.reply()?)
    }

    /// Whether the veil over the game is the window under the pointer: the game doesn't see the
    /// pointer through it.
    pub fn pointer_on_veil(&self) -> Result<bool> {
        let window = self.pointer()?.child;
        // Its attributes aren't asked for: no window that the window manager manages has the
        // class of the veil.
        Ok(window != x11rb::NONE && self.unmanaged(window, true)? == Some(Unmanaged::Veil))
    }

    /// The window that has the keyboard.
    pub fn focused(&self) -> Result<Window> {
        Ok(self.connection.get_input_focus()?.reply()?.focus)
    }

    /// Whether `window` belongs to this application: its `_NET_WM_PID` is the id of this
    /// process. A window gone isn't.
    pub fn is_ours(&self, window: Window) -> Result<bool> {
        Ok(self.ours_unless_gone(window)?.unwrap_or(false))
    }

    /// Whether `window` belongs to this application, none when it is gone meanwhile.
    pub fn ours_unless_gone(&self, window: Window) -> Result<Option<bool>> {
        let reply = unless_gone(
            self.connection
                .get_property(false, window, self.atoms.pid, AtomEnum::CARDINAL, 0, 1)?
                .reply(),
        )?;
        Ok(reply.map(|reply| {
            reply.value32().and_then(|mut values| values.next()) == Some(std::process::id())
        }))
    }

    /// The game `window` carries, when it is the helper of the window over the game, shown on a
    /// single screen ([`crate::overlay`]): a window of this application with the game in
    /// `_EXILE_MARKET_GAME`. The hotkey takes it for the game.
    pub fn game_behind(&self, window: Window) -> Result<Option<Window>> {
        let Some(reply) = unless_gone(
            self.connection
                .get_property(
                    false,
                    window,
                    self.atoms.game_behind,
                    AtomEnum::WINDOW,
                    0,
                    1,
                )?
                .reply(),
        )?
        else {
            return Ok(None);
        };
        let game = reply
            .value32()
            .and_then(|mut windows| windows.next())
            .filter(|&game| game != x11rb::NONE);
        if game.is_none() || !self.is_ours(window)? {
            return Ok(None);
        }
        Ok(game)
    }

    /// Whether `window` is the window over the game ([`Unmanaged::Overlay`]). A window gone
    /// isn't.
    pub fn is_overlay(&self, window: Window) -> Result<bool> {
        let attributes = unless_gone(self.connection.get_window_attributes(window)?.reply())?;
        match attributes {
            Some(attributes) => self.is_overlay_with(window, &attributes),
            None => Ok(false),
        }
    }

    /// The window over the game, once it is shown, looked for from the top of the stack: winit
    /// raises a window each time it shows it (`set_visible` of winit 0.30.13).
    pub fn overlay(&self) -> Result<Option<Window>> {
        for (window, attributes) in self.root_children()?.into_iter().rev() {
            if attributes.map_state == MapState::VIEWABLE
                && self.is_overlay_with(window, &attributes)?
            {
                return Ok(Some(window));
            }
        }
        Ok(None)
    }

    /// Whether `window`, with these `attributes`, is the window over the game
    /// ([`Self::is_overlay`]): the one rule of both ways to find it.
    fn is_overlay_with(
        &self,
        window: Window,
        attributes: &GetWindowAttributesReply,
    ) -> Result<bool> {
        let unmanaged = self.unmanaged(window, attributes.override_redirect)?;
        Ok(unmanaged == Some(Unmanaged::Overlay))
    }

    /// Which window of this application that the window manager doesn't manage `window` is
    /// ([`unmanaged`]), the window manager leaving it alone or not (`override_redirect`).
    fn unmanaged(&self, window: Window, override_redirect: bool) -> Result<Option<Unmanaged>> {
        unmanaged(
            override_redirect,
            || self.is_ours(window),
            || {
                let class = unless_gone(
                    self.connection
                        .get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)?
                        .reply(),
                )?;
                Ok(class.map(|class| class.value))
            },
        )
    }

    /// The children of the root window from the bottom of the stack to its top, with their
    /// attributes, asked for all at once; a window gone meanwhile is left out.
    pub fn root_children(&self) -> Result<Vec<(Window, GetWindowAttributesReply)>> {
        let children = self.connection.query_tree(self.root)?.reply()?.children;
        let cookies = children
            .into_iter()
            .map(|window| Ok((window, self.connection.get_window_attributes(window)?)))
            .collect::<Result<Vec<_>>>()?;
        let mut attributes = Vec::with_capacity(cookies.len());
        for (window, cookie) in cookies {
            if let Some(reply) = unless_gone(cookie.reply())? {
                attributes.push((window, reply));
            }
        }
        Ok(attributes)
    }

    /// Asks the desktop to make `window` the active window (`_NET_ACTIVE_WINDOW`), as a pager
    /// does (source 2), which the focus stealing prevention of `KWin` lets through.
    pub fn activate(&self, window: Window) -> Result<()> {
        let event = ClientMessageEvent::new(32, window, self.atoms.active_window, [2, 0, 0, 0, 0]);
        self.connection
            .send_event(
                false,
                self.root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                event,
            )?
            .check()?;
        Ok(())
    }

    /// Gives the keyboard to `window`; it goes back to the root window if `window` hides, which
    /// [`is_nowhere`] recognizes.
    pub fn set_focus(&self, window: Window) -> Result<()> {
        self.connection
            .set_input_focus(InputFocus::PARENT, window, x11rb::CURRENT_TIME)?
            .check()?;
        Ok(())
    }

    /// Drops the events the X server sends to every client, such as a change of the keyboard
    /// mapping, which are never needed, so that they don't pile up.
    pub fn drop_events(&self) {
        while let Ok(Some(_)) = self.connection.poll_for_event() {}
    }
}

/// Whether the hints of `_NET_SUPPORTED`, `supported`, hold `hint`.
fn supports(mut supported: impl Iterator<Item = Atom>, hint: Atom) -> bool {
    supported.any(|atom| atom == hint)
}

/// The title of a window: its `_NET_WM_NAME`, otherwise its old `WM_NAME`, read only then.
fn title(net_wm_name: Vec<u8>, wm_name: impl FnOnce() -> Result<Vec<u8>>) -> Result<Vec<u8>> {
    if net_wm_name.is_empty() {
        wm_name()
    } else {
        Ok(net_wm_name)
    }
}

/// A connection to the X server made at its first use, and made again at the next use after an
/// error; one that can't be made is written to the log once, and never tried again.
pub struct LazyConnection<T> {
    /// A plain function: the connections of the application capture nothing, and a test hands
    /// its fake through a `thread_local!`.
    connect: fn() -> Result<T>,
    /// What the application can't do without it, written to the log when it can't be made.
    unavailable_message: &'static str,
    link: Link<T>,
}

/// Where the connection of a [`LazyConnection`] is.
enum Link<T> {
    Waiting,
    Connected(T),
    /// It couldn't be made.
    Unavailable,
}

impl<T> LazyConnection<T> {
    /// Not connected yet: `connect` is called at the first [`Self::get_or_connect`].
    pub fn new(connect: fn() -> Result<T>, unavailable_message: &'static str) -> Self {
        Self {
            connect,
            unavailable_message,
            link: Link::Waiting,
        }
    }

    /// The connection, made now when it isn't yet; none when it can't be.
    pub fn get_or_connect(&mut self) -> Option<&mut T> {
        if let Link::Waiting = self.link {
            self.link = match (self.connect)() {
                Ok(connection) => Link::Connected(connection),
                Err(error) => {
                    log::warn!("{}: no X server ({error})", self.unavailable_message);
                    Link::Unavailable
                }
            };
        }
        self.get()
    }

    /// The connection, when it is made; never makes it.
    pub fn get(&mut self) -> Option<&mut T> {
        match &mut self.link {
            Link::Connected(connection) => Some(connection),
            Link::Waiting | Link::Unavailable => None,
        }
    }

    /// Drops the connection after a failure of its user, of the X server or not (the window
    /// sought not there): it is made again at the next use, which costs one connection.
    pub fn forget(&mut self) {
        if let Link::Connected(_) = self.link {
            self.link = Link::Waiting;
        }
    }
}

/// The atom of `name` on `connection`, created when the X server doesn't know it yet.
fn intern(connection: &RustConnection, name: &[u8]) -> Result<Atom> {
    Ok(connection.intern_atom(false, name)?.reply()?.atom)
}

/// The reply of a request on a window, none when the window is gone meanwhile (the tree of the
/// windows changes between two requests); a lost connection stays an error.
pub fn unless_gone<T>(reply: std::result::Result<T, ReplyError>) -> Result<Option<T>> {
    match reply {
        Ok(reply) => Ok(Some(reply)),
        Err(ReplyError::X11Error(error))
            if matches!(error.error_kind, ErrorKind::Window | ErrorKind::Drawable) =>
        {
            Ok(None)
        }
        Err(error) => Err(error.into()),
    }
}

/// A window of this application that the window manager doesn't manage (override-redirect).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unmanaged {
    /// The window over the game.
    Overlay,
    /// The veil under it, which only its class tells from it ([`VEIL_CLASS`]).
    Veil,
}

/// Which window of this application that the window manager doesn't manage a window is, by its
/// `override_redirect`, then by whether it `is_ours`, then by its `class`, none when it is gone
/// meanwhile. None for a managed window, for one of another application and for one gone.
///
/// Each is read only when the one before leaves a doubt, since each is a request to the X server,
/// and the class last: the veil writes its class before its process, so that a window told of
/// this application has its class already, and a veil being made is never the window over the
/// game.
fn unmanaged(
    override_redirect: bool,
    is_ours: impl FnOnce() -> Result<bool>,
    class: impl FnOnce() -> Result<Option<Vec<u8>>>,
) -> Result<Option<Unmanaged>> {
    if !override_redirect || !is_ours()? {
        return Ok(None);
    }
    Ok(class()?.map(|class| {
        if class == VEIL_CLASS {
            Unmanaged::Veil
        } else {
            Unmanaged::Overlay
        }
    }))
}

/// The class of the helper of the window over the game (`WM_CLASS`: its instance, then its class).
pub const HELPER_CLASS: &[u8] = b"exile-market-helper\0exile-market\0";

/// The class of the veil over the game (`WM_CLASS`: its instance, then its class), which tells
/// it from the window over the game ([`Unmanaged`]).
pub const VEIL_CLASS: &[u8] = b"exile-market-veil\0exile-market\0";

/// Whether the keyboard, at `focused`, is in no window: the root window (which gets it when the
/// window that had it hides), or no window. Not the window under the pointer (`PointerRoot`), a
/// mode the window manager chooses, which the keyboard of this application never leaves.
#[must_use]
pub fn is_nowhere(focused: Window, root: Window) -> bool {
    focused == root || focused == x11rb::NONE
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const ROOT: Window = 0x410;

    /// A class but the one of the veil: winit writes the one of the window over the game.
    const OTHER_CLASS: &[u8] = b"exile-market\0exile-market\0";

    #[test]
    fn the_window_over_the_game_and_the_veil_are_told_apart_by_their_class() {
        let of_class = |class: &[u8]| {
            let class = class.to_vec();
            unmanaged(true, || Ok(true), || Ok(Some(class))).unwrap()
        };

        assert_eq!(of_class(OTHER_CLASS), Some(Unmanaged::Overlay));
        assert_eq!(of_class(VEIL_CLASS), Some(Unmanaged::Veil));
    }

    #[test]
    fn the_main_window_is_neither_and_costs_no_request() {
        // Managed by the desktop, of the class of the window over the game.
        let main_window = unmanaged(false, || panic!("asked"), || panic!("asked"));

        assert_eq!(main_window.unwrap(), None);
    }

    #[test]
    fn a_window_of_another_application_or_gone_is_neither() {
        // A menu of another application, or the veil before it writes its process: its class
        // isn't read.
        let menu = unmanaged(true, || Ok(false), || panic!("asked"));
        assert_eq!(menu.unwrap(), None);
        // The veil destroyed between the two readings of it.
        assert_eq!(unmanaged(true, || Ok(true), || Ok(None)).unwrap(), None);
    }

    /// A connection that counts itself in `connections`, the static of its test, which the
    /// function given to a [`LazyConnection`] can't capture.
    fn counted(connections: &'static AtomicUsize) -> usize {
        connections.fetch_add(1, Ordering::Relaxed) + 1
    }

    #[test]
    fn a_connection_is_made_at_its_first_use_only() {
        static CONNECTIONS: AtomicUsize = AtomicUsize::new(0);
        let mut lazy = LazyConnection::new(|| Ok(counted(&CONNECTIONS)), "test");
        assert_eq!(lazy.get(), None);
        assert_eq!(lazy.get_or_connect(), Some(&mut 1));
        assert_eq!(lazy.get_or_connect(), Some(&mut 1));
        assert_eq!(lazy.get(), Some(&mut 1));
        assert_eq!(CONNECTIONS.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn a_connection_forgotten_after_an_error_is_made_again_at_the_next_use() {
        static CONNECTIONS: AtomicUsize = AtomicUsize::new(0);
        let mut lazy = LazyConnection::new(|| Ok(counted(&CONNECTIONS)), "test");
        lazy.get_or_connect();
        lazy.forget();
        assert_eq!(lazy.get(), None);
        assert_eq!(lazy.get_or_connect(), Some(&mut 2));
    }

    #[test]
    fn a_connection_that_cant_be_made_is_tried_once() {
        static ATTEMPTS: AtomicUsize = AtomicUsize::new(0);
        let mut lazy = LazyConnection::<()>::new(
            || {
                ATTEMPTS.fetch_add(1, Ordering::Relaxed);
                Err("no display".into())
            },
            "test",
        );
        for _ in 0..3 {
            assert_eq!(lazy.get_or_connect(), None);
            lazy.forget();
        }
        assert_eq!(ATTEMPTS.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn the_root_and_no_window_are_nowhere_the_pointer_root_isnt() {
        assert!(is_nowhere(ROOT, ROOT));
        assert!(is_nowhere(x11rb::NONE, ROOT));
        assert!(!is_nowhere(u32::from(InputFocus::POINTER_ROOT), ROOT));
        assert!(!is_nowhere(0x660_0001, ROOT));
    }

    #[test]
    fn a_hint_is_kept_only_when_the_desktop_says_it() {
        let (active_window, other) = (300, 404);
        assert!(supports(
            [301, other, active_window].into_iter(),
            active_window
        ));
        assert!(!supports([other, 405].into_iter(), active_window));
        // No `_NET_SUPPORTED` at all: a window manager not started yet, or none.
        assert!(!supports(std::iter::empty(), active_window));
    }

    #[test]
    fn reads_the_old_title_only_without_net_wm_name() {
        let old = || -> Result<Vec<u8>> { Ok(b"Path of Exile 2".to_vec()) };
        assert_eq!(title(Vec::new(), old).unwrap(), b"Path of Exile 2");
        assert_eq!(
            title(b"Steam".to_vec(), || panic!("read without need")).unwrap(),
            b"Steam"
        );
    }
}
