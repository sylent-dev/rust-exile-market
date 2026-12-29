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

use super::release::release;
use crate::hotkey::escape::{self, Asked, EscapeGrab};

/// Takes Esc from the game while the window over the game asks for it, on a thread of its own
/// until it is dropped.
pub struct EscapeKey {
    /// What the window asked last: the thread is told of each change only.
    asked: Asked,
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
            .spawn(move || carry_out(&received, &manager));
        let orders = match started {
            Ok(_) => Some(orders),
            Err(error) => {
                log::warn!("Esc can't be taken from the game: {error}");
                None
            }
        };
        Self {
            asked: Asked::default(),
            orders,
        }
    }

    /// Takes Esc from the game while `wanted`, and gives it back otherwise, without waiting for
    /// it: `global-hotkey` carries out one order at each look, every 50 ms, so within 50 ms;
    /// about 100 ms once the game is left, the hotkey being released first; or once the copy
    /// under way is sent.
    pub fn follow(&mut self, wanted: bool) {
        if !self.asked.set(wanted) {
            return;
        }
        if let Some(orders) = &self.orders {
            // The thread ended with the hotkeys of the system: nothing left to grab with.
            let _ = orders.send(wanted);
        }
    }
}

/// Grabs and releases Esc as `orders` say, until they end or the hotkeys of the system are
/// dropped.
fn carry_out(orders: &Receiver<bool>, manager: &Weak<GlobalHotKeyManager>) {
    let mut grab = EscapeGrab::default();
    while let Ok(first) = orders.recv() {
        let wanted = last_order(first, orders);
        let Some(manager) = manager.upgrade() else {
            return;
        };
        grab.follow(
            wanted,
            || manager.register(escape::hotkey()),
            || release(&manager, escape::hotkey()),
        );
    }
}

/// The order to carry out once `first` is received: the last of those that came since, while
/// the one before was carried out (`global-hotkey` answers late during a copy). Each carried
/// out in turn, Esc would be taken for a window closed since, and the game left without it for
/// as long.
fn last_order(first: bool, orders: &Receiver<bool>) -> bool {
    orders.try_iter().last().unwrap_or(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An Esc key that tells no thread: its orders are read by the test.
    fn escape_key() -> (EscapeKey, Receiver<bool>) {
        let (orders, received) = std::sync::mpsc::channel();
        let escape = EscapeKey {
            asked: Asked::default(),
            orders: Some(orders),
        };
        (escape, received)
    }

    #[test]
    fn the_thread_is_told_of_each_change_and_of_nothing_else() {
        let (mut escape, received) = escape_key();

        // Asked at each frame: not pinned, pinned for two frames, closed, pinned again.
        for wanted in [false, true, true, false, false, true] {
            escape.follow(wanted);
        }

        // The release is told as the grab is: Esc goes back to the game.
        assert_eq!(received.try_iter().collect::<Vec<_>>(), [true, false, true]);
    }

    #[test]
    fn of_the_orders_that_came_meanwhile_only_the_last_counts() {
        let (mut escape, received) = escape_key();
        // Pinned, then closed, while a copy kept the thread of the hotkeys busy.
        escape.follow(true);
        escape.follow(false);
        let first = received.recv().expect("the first order");

        assert!(first);
        assert!(!last_order(first, &received));
        // Nothing came since: the order received.
        assert!(last_order(true, &received));
        assert!(!last_order(false, &received));
    }

    #[test]
    fn without_its_thread_esc_stays_the_games_and_nothing_fails() {
        let mut escape = EscapeKey {
            asked: Asked::default(),
            orders: None,
        };
        escape.follow(true);
        escape.follow(false);

        // And once the thread ended, with the hotkeys of the system.
        let (mut escape, received) = escape_key();
        drop(received);
        escape.follow(true);
        escape.follow(false);
    }
}
