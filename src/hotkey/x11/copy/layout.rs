//! The layout of the keyboard under X11, as the copy of the hotkey reads it: the keycodes of the
//! keys it sends, the modifiers the player holds, and the ones it releases around its keys.

use x11rb::protocol::xproto::Keycode;

use crate::hotkey::Shortcut;
use crate::hotkey::sent_keys::Held;

/// The keysyms of the keys pressed or released, from `X11/keysymdef.h`.
pub(super) const XK_C: u32 = 0x0063;
pub(super) const XK_SHIFT_L: u32 = 0xffe1;
const XK_SHIFT_R: u32 = 0xffe2;
pub(super) const XK_CONTROL_L: u32 = 0xffe3;
const XK_META_L: u32 = 0xffe7;
const XK_META_R: u32 = 0xffe8;
const XK_ALT_L: u32 = 0xffe9;
const XK_ALT_R: u32 = 0xffea;

/// The modifiers of a hotkey other than Ctrl, left and right, by their keysyms: Shift, Alt, and
/// Meta, which some layouts give to the Alt key.
pub(super) const MODIFIERS: [(u32, Modifier); 6] = [
    (XK_SHIFT_L, Modifier::Shift),
    (XK_SHIFT_R, Modifier::Shift),
    (XK_ALT_L, Modifier::Alt),
    (XK_ALT_R, Modifier::Alt),
    (XK_META_L, Modifier::Alt),
    (XK_META_R, Modifier::Alt),
];

/// A modifier of a hotkey other than Ctrl.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Modifier {
    /// Released around the copy while the player holds it: Ctrl+Shift+C isn't the copy.
    Shift,
    /// Left held: Ctrl+Alt+C is the advanced copy of the game, which gives the same text.
    Alt,
}

impl Modifier {
    /// Its name, as the log writes it.
    fn name(self) -> &'static str {
        match self {
            Self::Shift => "Shift",
            Self::Alt => "Alt",
        }
    }

    /// Whether `shortcut` holds it.
    fn in_shortcut(self, shortcut: Shortcut) -> bool {
        match self {
            Self::Shift => shortcut.shift(),
            Self::Alt => shortcut.alt(),
        }
    }
}

/// The keyboard mapping of the X server: `keysyms_per_keycode` keysyms for each keycode from
/// `min_keycode`.
pub(super) struct Layout {
    pub(super) min_keycode: Keycode,
    pub(super) keysyms_per_keycode: u8,
    pub(super) keysyms: Vec<u32>,
}

impl Layout {
    /// The keycode that gives `keysym` in the first column of the mapping (the first group,
    /// without Shift), otherwise in another column (another level or group).
    pub(super) fn keycode(&self, keysym: u32) -> Option<Keycode> {
        let mut keycodes = self.keysyms_by_keycode();
        let offset = keycodes
            .clone()
            .position(|keysyms| keysyms.first() == Some(&keysym))
            .or_else(|| keycodes.position(|keysyms| keysyms.contains(&keysym)))?;
        self.min_keycode.checked_add(u8::try_from(offset).ok()?)
    }

    /// The keys of [`MODIFIERS`] held in `keymap` (a bit for each keycode, from keycode 0),
    /// with their modifier, read from the first column of the mapping.
    fn held_modifiers(&self, keymap: &[u8]) -> Vec<(Keycode, Modifier)> {
        self.keysyms_by_keycode()
            .zip(self.min_keycode..=Keycode::MAX)
            .filter(|&(_, keycode)| {
                keymap
                    .get(usize::from(keycode / 8))
                    .is_some_and(|byte| byte & (1 << (keycode % 8)) != 0)
            })
            .filter_map(|(keysyms, keycode)| {
                let first = keysyms.first()?;
                MODIFIERS
                    .iter()
                    .find(|(keysym, _)| keysym == first)
                    .map(|&(_, modifier)| (keycode, modifier))
            })
            .collect()
    }

    /// The keys of the modifiers of `shortcut` other than Ctrl that the player no longer holds,
    /// none of their keys left or right among `held`: they were released before the key of the
    /// hotkey, which the game didn't see ([`Held::missed`]). Each of their keys, since which one
    /// the player pressed is unknown; none of a modifier one of whose keys is held.
    fn missed_modifiers(
        &self,
        shortcut: Shortcut,
        held: &[(Keycode, Modifier)],
    ) -> Vec<(Keycode, Modifier)> {
        let mut missed: Vec<(Keycode, Modifier)> = Vec::new();
        for (keysym, modifier) in MODIFIERS {
            if modifier.in_shortcut(shortcut)
                && !held.iter().any(|&(_, held)| held == modifier)
                && let Some(key) = self.keycode(keysym)
                && !missed.iter().any(|&(missed, _)| missed == key)
            {
                missed.push((key, modifier));
            }
        }
        missed
    }

    /// The keysyms of each keycode, from `min_keycode`.
    fn keysyms_by_keycode(&self) -> std::slice::Chunks<'_, u32> {
        self.keysyms
            .chunks(usize::from(self.keysyms_per_keycode).max(1))
    }
}

/// The modifiers the keys of a copy release, read right before them (step 6 of
/// [`send_copy`](super::send_copy)).
pub(super) struct Released {
    /// Around the copy, then pressed again: the Shift the player holds, with which the game
    /// wouldn't read Ctrl+C. Alt is left held: Ctrl+Alt+C copies the same text.
    pub(super) around: Vec<(Keycode, Modifier)>,
    /// Once more, for the game, which missed their release ([`Layout::missed_modifiers`]).
    pub(super) missed: Vec<(Keycode, Modifier)>,
}

impl Released {
    /// Those of a copy of `shortcut`, among the keys the player holds (`keymap`, a bit for
    /// each keycode).
    pub(super) fn among(layout: &Layout, shortcut: Shortcut, keymap: &[u8]) -> Self {
        let held = layout.held_modifiers(keymap);
        let missed = layout.missed_modifiers(shortcut, &held);
        let around = held
            .into_iter()
            .filter(|&(_, modifier)| modifier == Modifier::Shift)
            .collect();
        Self { around, missed }
    }

    /// What the keys of the copy are made from ([`crate::hotkey::sent_keys::copy_keys`]): these
    /// modifiers, and whether the player holds Ctrl (`control`).
    pub(super) fn held(&self, control: bool) -> Held<Keycode> {
        let keycodes = |keys: &[(Keycode, Modifier)]| keys.iter().map(|&(key, _)| key).collect();
        Held {
            control,
            others: keycodes(&self.around),
            missed: keycodes(&self.missed),
        }
    }
}

/// The names of `modifiers`, for the log.
pub(super) fn modifier_names(modifiers: &[(Keycode, Modifier)]) -> Vec<&'static str> {
    modifiers
        .iter()
        .map(|&(_, modifier)| modifier.name())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A layout from keycode 8, of two keysyms for each keycode.
    fn layout(keysyms: &[u32]) -> Layout {
        Layout {
            min_keycode: 8,
            keysyms_per_keycode: 2,
            keysyms: keysyms.to_vec(),
        }
    }

    /// `a A`, `c C`, `Control_L`, `ccedilla c`.
    const LETTERS: [u32; 8] = [0x61, 0x41, 0x63, 0x43, XK_CONTROL_L, 0, 0xe7, 0x63];

    #[test]
    fn finds_the_keycode_of_a_keysym_without_modifier_first() {
        assert_eq!(layout(&LETTERS).keycode(XK_C), Some(9));
        assert_eq!(layout(&LETTERS).keycode(XK_CONTROL_L), Some(10));
    }

    /// `a`, `Alt_L` (`Meta_L` with Shift), `Shift_R`, `Control_L`, then `Alt_R` on keycode 17.
    const MODIFIER_KEYS: [u32; 20] = [
        0x61,
        0x41,
        XK_ALT_L,
        XK_META_L,
        XK_SHIFT_R,
        0,
        XK_CONTROL_L,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        XK_ALT_R,
        0,
    ];

    #[test]
    fn finds_the_alt_and_shift_keys_held_and_leaves_ctrl() {
        // Keycodes 8 to 11 held (the four lowest bits of the second byte), and 17 (the second
        // bit of the third byte).
        let layout = layout(&MODIFIER_KEYS);
        let mut keymap = [0; 32];
        keymap[1] = 0b0000_1111;
        keymap[2] = 0b0000_0010;
        assert_eq!(
            layout.held_modifiers(&keymap),
            [
                (9, Modifier::Alt),
                (10, Modifier::Shift),
                (17, Modifier::Alt)
            ]
        );
        // `a` and Ctrl only.
        keymap[1] = 0b0000_1001;
        keymap[2] = 0;
        assert_eq!(layout.held_modifiers(&keymap), []);
    }

    #[test]
    fn the_modifiers_of_the_hotkey_no_longer_held_are_released_for_the_game() {
        let layout = layout(&MODIFIER_KEYS);
        let alt_d: Shortcut = "Alt+D".parse().unwrap();
        // Both Alt keys (Meta, on the left Alt too, once only); no Shift, not in the hotkey.
        assert_eq!(
            layout.missed_modifiers(alt_d, &[]),
            [(9, Modifier::Alt), (17, Modifier::Alt)]
        );
        // An Alt still held, left or right: none, the other one never pressed.
        assert_eq!(layout.missed_modifiers(alt_d, &[(9, Modifier::Alt)]), []);
        assert_eq!(layout.missed_modifiers(alt_d, &[(17, Modifier::Alt)]), []);
        // A Shift held tells nothing of Alt.
        assert_eq!(
            layout.missed_modifiers(alt_d, &[(10, Modifier::Shift)]),
            [(9, Modifier::Alt), (17, Modifier::Alt)]
        );
        // Ctrl+D: nothing.
        assert_eq!(layout.missed_modifiers(Shortcut::default(), &[]), []);
        let shift_d: Shortcut = "Ctrl+Shift+D".parse().unwrap();
        assert_eq!(
            layout.missed_modifiers(shift_d, &[]),
            [(10, Modifier::Shift)]
        );
    }

    #[test]
    fn finds_a_keysym_given_with_a_modifier_only() {
        assert_eq!(layout(&LETTERS).keycode(0x41), Some(8));
    }

    #[test]
    fn a_keysym_missing_from_the_mapping_has_no_keycode() {
        assert_eq!(layout(&LETTERS).keycode(0x64), None);
        assert_eq!(layout(&[]).keycode(XK_C), None);
    }

    #[test]
    fn a_keycode_past_the_last_one_is_none() {
        let mut keysyms = vec![0; 600];
        keysyms[598] = XK_C;
        assert_eq!(layout(&keysyms).keycode(XK_C), None);
    }
}
