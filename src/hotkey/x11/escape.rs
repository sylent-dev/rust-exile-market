//! Esc grabbed under X11 on a thread of its own ([`crate::hotkey::escape`]).
//!
//! `global-hotkey` answers a grab or a release once its thread looks at its orders, every
//! 50 ms, and only after the copy of a press under way, which that thread sends (its 0.9.0,
//! `src/platform_impl/x11/mod.rs`, read on 2026-12-24). A frame of the window must not wait
//! for it: the copy of a press on a pinned window waits itself for that frame, which takes the
//! veil away.

use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Weak};

use global_hotkey::GlobalHotKeyManager;

use crate::hotkey::escape::{self, EscapeGrab};

/// Takes Esc from the game while the window over the game asks for it, on a thread of its own
/// until it is dropped.
pub struct EscapeKey {
    /// What the window asked last: the thread is told of each change only.
    wanted: bool,
    /// Tells the thread; none when it couldn't start.
    orders: Option<Sender<bool>>,
}

impl EscapeKey {
    /// Starts the thread, which grabs Esc with `manager`; without it, written to the log, Esc
    /// stays the game's.
    pub fn start(manager: &Arc<GlobalHotKeyManager>) -> Self {
        let (orders, received) = std::sync::mpsc::channel();
        let manager = Arc::downgrade(manager);
        let started = std::thread::Builder::new()
            .name("escape-key".to_owned())
            .spawn(move || follow(&received, &manager));
        let orders = match started {
            Ok(_) => Some(orders),
            Err(error) => {
                log::warn!("Esc can't be taken from the game: {error}");
                None
            }
        };
        Self {
            wanted: false,
            orders,
        }
    }

    /// Takes Esc from the game while `wanted`, and gives it back otherwise, without waiting for
    /// it: within 50 ms, or once the copy under way is sent.
    pub fn take(&mut self, wanted: bool) {
        if std::mem::replace(&mut self.wanted, wanted) == wanted {
            return;
        }
        if let Some(orders) = &self.orders {
            // The thread ended with the hotkeys of the system: nothing left to grab with.
            let _ = orders.send(wanted);
        }
    }
}

/// Grabs and releases Esc as `orders` say, until they end or the hotkeys of the system are
/// dropped. Of the orders that came while the last one was carried out, only the last counts.
fn follow(orders: &Receiver<bool>, manager: &Weak<GlobalHotKeyManager>) {
    let mut grab = EscapeGrab::default();
    while let Ok(wanted) = orders.recv() {
        let wanted = orders.try_iter().last().unwrap_or(wanted);
        let Some(manager) = manager.upgrade() else {
            return;
        };
        grab.follow(
            wanted,
            || manager.register(escape::hotkey()),
            || manager.unregister(escape::hotkey()),
        );
    }
}
