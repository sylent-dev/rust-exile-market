//! What the band under the title bar warns the player of.

use crate::hotkey::{HotkeyState, Shortcut};
use crate::i18n::{Message, Translator};
use crate::session::PricesState;
use crate::ui;

/// What may go wrong, as the application knows it now.
#[derive(Debug, Clone, Copy)]
pub(super) struct WarningCauses {
    pub(super) is_clipboard_readable: bool,
    pub(super) hotkey: HotkeyState,
    /// The keys the hotkey listens to.
    pub(super) keys: Shortcut,
    pub(super) prices: PricesState,
}

impl WarningCauses {
    /// The warnings, in the words of `i18n`: none while all goes well.
    pub(super) fn warnings(self, i18n: &Translator) -> Vec<String> {
        let mut warnings = Vec::new();
        if !self.is_clipboard_readable {
            warnings.push(i18n.text(Message::ClipboardUnreadable));
        }
        if self.hotkey == HotkeyState::Taken {
            warnings.push(i18n.hotkey_taken_warning(&ui::written_keys(self.keys, i18n)));
        }
        match self.prices {
            PricesState::Unavailable(failure) => warnings.push(i18n.prices_unavailable(failure)),
            PricesState::Known {
                age,
                failure: Some(failure),
            } => warnings.push(i18n.prices_failed(failure, &i18n.age(age))),
            PricesState::Downloading { .. } | PricesState::Known { failure: None, .. } => {}
        }
        warnings
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::language::Language;
    use crate::market::Failure;

    /// All goes well, but for the hotkey in this `state`.
    fn causes(hotkey: HotkeyState) -> WarningCauses {
        WarningCauses {
            is_clipboard_readable: true,
            hotkey,
            keys: "Ctrl+Shift+D".parse().unwrap(),
            prices: PricesState::Known {
                age: Duration::from_mins(10),
                failure: None,
            },
        }
    }

    #[test]
    fn the_key_taken_by_another_application_is_warned_of_in_the_words_of_the_player() {
        let taken = causes(HotkeyState::Taken);
        assert_eq!(
            taken.warnings(&Translator::new(Language::English)),
            ["Ctrl+Shift+D is taken by another application. Choose another key in the settings."]
        );
        assert_eq!(
            taken.warnings(&Translator::new(Language::French)),
            [
                "Ctrl+Maj+D est déjà pris par une autre application. Choisissez une autre touche \
                 dans les réglages."
            ]
        );
    }

    /// Turned off by the player, or without one on this system, the hotkey is no trouble.
    #[test]
    fn a_hotkey_that_isnt_taken_has_no_warning() {
        let i18n = Translator::new(Language::English);
        for state in [
            HotkeyState::Listening,
            HotkeyState::Off,
            HotkeyState::Unavailable,
        ] {
            assert!(causes(state).warnings(&i18n).is_empty(), "{state:?}");
        }
    }

    #[test]
    fn each_trouble_has_its_warning() {
        let i18n = Translator::new(Language::English);
        let all = WarningCauses {
            is_clipboard_readable: false,
            prices: PricesState::Unavailable(Failure::Unreachable),
            ..causes(HotkeyState::Taken)
        };
        assert_eq!(
            all.warnings(&i18n),
            [
                i18n.text(Message::ClipboardUnreadable),
                i18n.hotkey_taken_warning("Ctrl+Shift+D"),
                i18n.prices_unavailable(Failure::Unreachable),
            ]
        );
    }
}
