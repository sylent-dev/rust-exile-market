//! The hotkeys of the system under X11 ([`SystemHotkeys`]): the only way the code of X11 grabs a
//! key and gives it back.
//!
//! `global-hotkey` writes the `UngrabKey` requests of a release in the buffer of its connection
//! and never sends them: they leave with the next request it waits an answer for, the keyboard
//! mapping it reads at its next grab or release (`unregister_hotkey` and `keysym_to_keycode` in
//! its `src/platform_impl/x11/mod.rs`, 0.9.0 and 0.11.0, read on 2026-12-28). Released once, a
//! key would stay taken until then: Esc from the game after a pinned window closes, the hotkey
//! from the other X11 windows once the game is left.

use global_hotkey::GlobalHotKeyManager;
use global_hotkey::hotkey::HotKey;

/// The hotkeys of the system, which the code of X11 reaches through [`Self::grab`] and
/// [`Self::release`] alone: the `unregister` of `global-hotkey`, which leaves a key taken, can't
/// be called on them.
pub(super) struct SystemHotkeys(GlobalHotKeyManager);

impl SystemHotkeys {
    /// The hotkeys of `manager`.
    pub(super) fn new(manager: GlobalHotKeyManager) -> Self {
        Self(manager)
    }

    /// Grabs `hotkey` for every window.
    pub(super) fn grab(&self, hotkey: HotKey) -> global_hotkey::Result<()> {
        self.0.register(hotkey)
    }

    /// Gives `hotkey` back to the X server at once, in one order that names it twice: the
    /// second release reads the keyboard mapping first, which sends the requests of the first.
    /// Its own requests wait in the buffer in turn and free nothing more: the connection sends
    /// them before those of any grab that follows. One order, since `global-hotkey` carries out
    /// one at each look, every 50 ms: released by two orders, the key would wait for two looks.
    ///
    /// Fails as one release does, when the keycode of the key can no longer be read: the
    /// connection lost, where the X server gave the key back already, or the key gone from the
    /// keyboard mapping since it was grabbed, where it stays taken.
    pub(super) fn release(&self, hotkey: HotKey) -> global_hotkey::Result<()> {
        self.0.unregister_all(&[hotkey, hotkey])
    }
}

#[cfg(test)]
mod x_server_tests {
    //! The tests that ask a real X server, which a machine may not have: `cargo test` leaves
    //! them out, and the CI runs them on a virtual one (`.github/scripts/x-server-tests.sh`,
    //! which finds them by the name of this module and counts them by the reason they are
    //! ignored for).

    use global_hotkey::hotkey::{Code, Modifiers};
    use x11rb::connection::Connection as _;
    use x11rb::errors::ReplyError;
    use x11rb::protocol::ErrorKind;
    use x11rb::protocol::xproto::{ConnectionExt as _, GrabMode, Keycode, ModMask, Window};
    use x11rb::rust_connection::RustConnection;

    use super::*;

    /// The keysym of F11, from `X11/keysymdef.h`.
    const XK_F11: u32 = 0xffc8;

    /// Ctrl+Alt+Shift+F11, which no desktop is known to grab: the test may run by hand too.
    fn test_key() -> HotKey {
        HotKey::new(
            Some(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SHIFT),
            Code::F11,
        )
    }

    /// The modifiers of [`test_key`] as the X server names them, with each state of Caps Lock
    /// and Num Lock: `global-hotkey` grabs a key once for each (`ignored_mods` in its
    /// `src/platform_impl/x11/mod.rs`).
    fn grabbed_modifiers() -> [ModMask; 4] {
        let key = ModMask::CONTROL | ModMask::M1 | ModMask::SHIFT;
        [
            ModMask::default(),
            ModMask::M2,
            ModMask::LOCK,
            ModMask::M2 | ModMask::LOCK,
        ]
        .map(|locks| key | locks)
    }

    /// Another client of the X server, which asks it whether [`test_key`] is grabbed.
    struct OtherClient {
        connection: RustConnection,
        root: Window,
        /// The keycode of F11 on the keyboard of the X server.
        keycode: Keycode,
    }

    impl OtherClient {
        /// Connects to the X server, and finds the keycode of F11 on its keyboard.
        fn connect() -> Self {
            let (connection, screen) =
                x11rb::connect(None).expect("an X server to ask (`xvfb-run` starts one)");
            let setup = connection.setup();
            let root = setup.roots[screen].root;
            let first = setup.min_keycode;
            let mapping = connection
                .get_keyboard_mapping(first, setup.max_keycode - first + 1)
                .expect("the keyboard mapping asked for")
                .reply()
                .expect("the keyboard mapping");
            let index = mapping
                .keysyms
                .chunks(usize::from(mapping.keysyms_per_keycode))
                .position(|keysyms| keysyms.contains(&XK_F11))
                .expect("F11 on the keyboard");
            let keycode = first + u8::try_from(index).expect("a keycode");
            Self {
                connection,
                root,
                keycode,
            }
        }

        /// How many of the four grabs of [`test_key`] another client holds.
        fn grabs_held(&self) -> usize {
            grabbed_modifiers()
                .into_iter()
                .filter(|&modifiers| self.is_refused(modifiers))
                .count()
        }

        /// Whether the X server refuses this client the key with `modifiers`, another one
        /// holding it (`BadAccess`); a grab it gives is freed at once.
        fn is_refused(&self, modifiers: ModMask) -> bool {
            let grab = self
                .connection
                .grab_key(
                    false,
                    self.root,
                    modifiers,
                    self.keycode,
                    GrabMode::ASYNC,
                    GrabMode::ASYNC,
                )
                .expect("a grab asked for")
                .check();
            match grab {
                Ok(()) => {
                    self.connection
                        .ungrab_key(self.keycode, self.root, modifiers)
                        .expect("a grab freed")
                        .check()
                        .expect("a grab freed");
                    false
                }
                Err(ReplyError::X11Error(error)) if error.error_kind == ErrorKind::Access => true,
                Err(error) => panic!("the X server can't be asked for a grab: {error}"),
            }
        }
    }

    #[test]
    #[ignore = "asks a real X server: see the module"]
    fn a_key_released_is_free_at_once_and_grabbed_again_after() {
        let other = OtherClient::connect();
        let hotkeys =
            SystemHotkeys::new(GlobalHotKeyManager::new().expect("the hotkeys of the system"));
        let key = test_key();
        assert_eq!(
            other.grabs_held(),
            0,
            "the key of the test is taken already"
        );

        hotkeys.grab(key).expect("the key grabbed");
        assert_eq!(other.grabs_held(), 4);

        hotkeys.release(key).expect("the key released");
        assert_eq!(other.grabs_held(), 0);

        // The requests of the release that wait in the buffer leave before those of a grab.
        hotkeys.grab(key).expect("the key grabbed again");
        assert_eq!(other.grabs_held(), 4);
    }
}
