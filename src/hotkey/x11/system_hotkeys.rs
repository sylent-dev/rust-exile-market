//! The hotkeys of the system under X11 ([`SystemHotkeys`]): the only way the code of X11 grabs a
//! key and gives it back.
//!
//! `global-hotkey` writes its `UngrabKey` requests in the buffer of its connection and never
//! sends them: they leave with the next request it waits an answer for, the keyboard mapping
//! it reads at its next grab or release (`register_hotkey`, `unregister_hotkey` and
//! `keysym_to_keycode` in its `src/platform_impl/x11/mod.rs`, 0.9.0 and 0.11.0, read on
//! 2026-12-28). It writes them in two places. At a release: released once, a key would stay
//! taken until then, Esc from the game after a pinned window closes, the hotkey from the other
//! X11 windows once the game is left. And when the X server refuses it a grab, to free those
//! it got before ([`SystemHotkeys::grab`]).

use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

use global_hotkey::GlobalHotKeyManager;
use global_hotkey::hotkey::HotKey;

/// The hotkeys of the system, which the code of X11 reaches through [`Self::grab`] and
/// [`Self::release`] alone: the `unregister` of `global-hotkey`, which leaves a key taken, can't
/// be called on them.
pub(super) struct SystemHotkeys {
    manager: GlobalHotKeyManager,
    /// The keys grabbed or being asked for. Behind a lock, since the threads that grab a key
    /// share these hotkeys (the one that follows the active window, the one of the window, the
    /// one of Esc): held for one statement, never while `global-hotkey` answers.
    held: Mutex<HashSet<HotKey>>,
}

impl SystemHotkeys {
    /// The hotkeys of `manager`, none of them grabbed.
    pub(super) fn new(manager: GlobalHotKeyManager) -> Self {
        Self {
            manager,
            held: Mutex::default(),
        }
    }

    /// Grabs `hotkey` for every window, whole or not at all. `global-hotkey` grabs a key four
    /// times, once for each state of Caps Lock and Num Lock, and stops at the first grab the X
    /// server refuses, another client holding it: the grabs it got before would stay, the key
    /// taken in those states of the locks and heard by nobody. A grab refused is released,
    /// which sends the requests that free them.
    ///
    /// A key these hotkeys hold already, or are asking for, is refused here as `global-hotkey`
    /// would refuse it, before it is asked: it refuses such a key as it refuses one another
    /// client holds, and the release of that refusal would give the first grab back.
    pub(super) fn grab(&self, hotkey: HotKey) -> global_hotkey::Result<()> {
        let is_new = self.held().insert(hotkey);
        if !is_new {
            return Err(global_hotkey::Error::AlreadyRegistered(hotkey));
        }
        let grabbed = self.manager.register(hotkey);
        if grabbed.is_err() {
            // Its failure isn't told, the refusal is. A release that fails has read the keyboard
            // mapping first, which sent the requests; the connection lost, the X server freed
            // every grab.
            let _ = self.send_release(hotkey);
            // After the release: asked for meanwhile, the key would be grabbed, then freed by
            // it.
            self.held().remove(&hotkey);
        }
        grabbed
    }

    /// Gives `hotkey` back to the X server at once ([`Self::send_release`]).
    ///
    /// Fails as one release does, when the keycode of the key can no longer be read: the
    /// connection lost, where the X server gave the key back already, or the key gone from the
    /// keyboard mapping since it was grabbed, where it stays taken. Either way the key stays held
    /// here, as its holder keeps it and tries the release again later.
    pub(super) fn release(&self, hotkey: HotKey) -> global_hotkey::Result<()> {
        self.send_release(hotkey)?;
        self.held().remove(&hotkey);
        Ok(())
    }

    /// Releases `hotkey` in one order that names it twice: the second release reads the
    /// keyboard mapping first, which sends the requests of the first. Its own requests wait in
    /// the buffer in turn and free nothing more: the connection sends them before those of any
    /// grab that follows. One order, since `global-hotkey` carries out one at each look, every
    /// 50 ms: released by two orders, the key would wait for two looks.
    fn send_release(&self, hotkey: HotKey) -> global_hotkey::Result<()> {
        self.manager.unregister_all(&[hotkey, hotkey])
    }

    /// The keys grabbed or being asked for, locked for one statement.
    fn held(&self) -> MutexGuard<'_, HashSet<HotKey>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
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

    /// A key of a test, grabbed with Ctrl, Alt and Shift, which no desktop is known to grab: the
    /// tests may run by hand too. Each test takes a key of its own: the tests of one process
    /// run at the same time on one X server, which would refuse the key of one to the other.
    #[derive(Clone, Copy)]
    struct TestKey {
        code: Code,
        /// Its keysym, from `X11/keysymdef.h`.
        keysym: u32,
    }

    /// The key of the test of a key refused, then free.
    const F9: TestKey = TestKey {
        code: Code::F9,
        keysym: 0xffc6,
    };

    /// The key of the test of a key asked for twice.
    const F10: TestKey = TestKey {
        code: Code::F10,
        keysym: 0xffc7,
    };

    /// The key of the test of a release.
    const F11: TestKey = TestKey {
        code: Code::F11,
        keysym: 0xffc8,
    };

    /// The key of the test of a grab refused.
    const F12: TestKey = TestKey {
        code: Code::F12,
        keysym: 0xffc9,
    };

    impl TestKey {
        /// The key as `global-hotkey` grabs it.
        fn hotkey(self) -> HotKey {
            HotKey::new(
                Some(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SHIFT),
                self.code,
            )
        }
    }

    /// The states of Caps Lock and Num Lock `global-hotkey` grabs a key with, one grab for each,
    /// in its order (`ignored_mods` in its `src/platform_impl/x11/mod.rs`): neither, Num Lock,
    /// Caps Lock, both.
    fn lock_states() -> [ModMask; 4] {
        [
            ModMask::default(),
            ModMask::M2,
            ModMask::LOCK,
            ModMask::M2 | ModMask::LOCK,
        ]
    }

    /// The modifiers of a [`TestKey`] as the X server names them, with `locks`.
    fn modifiers_with(locks: ModMask) -> ModMask {
        ModMask::CONTROL | ModMask::M1 | ModMask::SHIFT | locks
    }

    /// The key held with every state of the locks ([`Client::held_by_others`]).
    const ALL: [bool; 4] = [true; 4];

    /// The key held with no state of the locks.
    const NONE: [bool; 4] = [false; 4];

    /// A client of the X server other than `global-hotkey`, which asks it about the key of a
    /// test, or holds it.
    struct Client {
        connection: RustConnection,
        root: Window,
        /// The keycode of the key on the keyboard of the X server.
        keycode: Keycode,
    }

    impl Client {
        /// Connects to the X server, and finds the keycode of `key` on its keyboard.
        fn connect(key: TestKey) -> Self {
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
                .position(|keysyms| keysyms.contains(&key.keysym))
                .expect("the key of the test on the keyboard");
            let keycode = first + u8::try_from(index).expect("a keycode");
            Self {
                connection,
                root,
                keycode,
            }
        }

        /// Asks the X server for the key with `locks`, which it refuses while another client
        /// holds it (`BadAccess`).
        fn ask(&self, locks: ModMask) -> Result<(), ReplyError> {
            self.connection
                .grab_key(
                    false,
                    self.root,
                    modifiers_with(locks),
                    self.keycode,
                    GrabMode::ASYNC,
                    GrabMode::ASYNC,
                )
                .expect("a grab asked for")
                .check()
        }

        /// Holds the key with `locks` until this client frees it or is dropped. A client that
        /// holds it never asks who else does ([`Self::held_by_others`]), which would free it.
        fn hold(&self, locks: ModMask) {
            self.ask(locks).expect("the key held");
        }

        /// Frees the key with `locks`, which this client holds: free for the others once the X
        /// server has answered.
        fn free(&self, locks: ModMask) {
            self.connection
                .ungrab_key(self.keycode, self.root, modifiers_with(locks))
                .expect("a grab freed")
                .check()
                .expect("a grab freed");
        }

        /// For each of [`lock_states`], whether another client holds the key: asked for here,
        /// and freed at once when the X server gives it.
        fn held_by_others(&self) -> [bool; 4] {
            lock_states().map(|locks| match self.ask(locks) {
                Ok(()) => {
                    self.free(locks);
                    false
                }
                Err(ReplyError::X11Error(error)) if error.error_kind == ErrorKind::Access => true,
                Err(error) => panic!("the X server can't be asked for a grab: {error}"),
            })
        }
    }

    /// The hotkeys of the system, on a connection of their own.
    fn system_hotkeys() -> SystemHotkeys {
        SystemHotkeys::new(GlobalHotKeyManager::new().expect("the hotkeys of the system"))
    }

    #[test]
    #[ignore = "asks a real X server: see the module"]
    fn a_key_released_is_free_at_once_and_grabbed_again_after() {
        let other = Client::connect(F11);
        let hotkeys = system_hotkeys();
        assert_eq!(other.held_by_others(), NONE, "the key is taken already");

        hotkeys.grab(F11.hotkey()).expect("the key grabbed");
        assert_eq!(other.held_by_others(), ALL);

        hotkeys.release(F11.hotkey()).expect("the key released");
        assert_eq!(other.held_by_others(), NONE);

        // The requests of the release that wait in the buffer leave before those of a grab.
        hotkeys.grab(F11.hotkey()).expect("the key grabbed again");
        assert_eq!(other.held_by_others(), ALL);
    }

    #[test]
    #[ignore = "asks a real X server: see the module"]
    fn a_grab_refused_halfway_leaves_no_key_taken() {
        let other = Client::connect(F12);
        let holder = Client::connect(F12);
        let hotkeys = system_hotkeys();
        // Another client holds the key with both locks on, the last grab `global-hotkey` asks
        // for: it gets the three before it.
        holder.hold(ModMask::M2 | ModMask::LOCK);
        let held_by_the_holder = [false, false, false, true];
        assert_eq!(
            other.held_by_others(),
            held_by_the_holder,
            "the key is taken already"
        );

        let refusal = hotkeys.grab(F12.hotkey()).expect_err("a grab refused");

        assert!(
            matches!(refusal, global_hotkey::Error::AlreadyRegistered(_)),
            "{refusal}"
        );
        assert_eq!(other.held_by_others(), held_by_the_holder);
    }

    #[test]
    #[ignore = "asks a real X server: see the module"]
    fn a_key_asked_for_twice_keeps_its_first_grab() {
        let other = Client::connect(F10);
        let hotkeys = system_hotkeys();
        hotkeys.grab(F10.hotkey()).expect("the key grabbed");

        let refusal = hotkeys.grab(F10.hotkey()).expect_err("a key held already");

        assert!(
            matches!(refusal, global_hotkey::Error::AlreadyRegistered(_)),
            "{refusal}"
        );
        // Asked for once more: still refused here, the key still held.
        hotkeys.grab(F10.hotkey()).expect_err("a key still held");
        assert_eq!(other.held_by_others(), ALL);
    }

    #[test]
    #[ignore = "asks a real X server: see the module"]
    fn a_key_refused_is_grabbed_once_it_is_free() {
        let other = Client::connect(F9);
        let holder = Client::connect(F9);
        let hotkeys = system_hotkeys();
        holder.hold(ModMask::default());
        hotkeys.grab(F9.hotkey()).expect_err("a grab refused");

        // The other client lets go: tried again, as at the next activation of the game.
        holder.free(ModMask::default());
        hotkeys
            .grab(F9.hotkey())
            .expect("the key grabbed once it is free");

        assert_eq!(other.held_by_others(), ALL);
    }
}
