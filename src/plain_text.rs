//! The texts compared as a player types them, whatever their accents and their case.

/// `text` in lower case, its letters without their accents and its apostrophes straight: a
/// player types "ame" for "âme", and "coeur" for "Cœur".
#[must_use]
pub fn plain(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    for letter in text.chars().flat_map(char::to_lowercase) {
        match letter {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => plain.push('a'),
            'ç' => plain.push('c'),
            'è' | 'é' | 'ê' | 'ë' => plain.push('e'),
            'ì' | 'í' | 'î' | 'ï' => plain.push('i'),
            'ñ' => plain.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => plain.push('o'),
            'ù' | 'ú' | 'û' | 'ü' => plain.push('u'),
            'ý' | 'ÿ' => plain.push('y'),
            'æ' => plain.push_str("ae"),
            'œ' => plain.push_str("oe"),
            '’' => plain.push('\''),
            // An accent apart from its letter, as macOS writes some texts.
            '\u{300}'..='\u{36f}' => {}
            _ => plain.push(letter),
        }
    }
    plain
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exchange_currencies;
    use crate::language::Language;

    #[test]
    fn a_text_loses_its_accents_and_its_case() {
        for (text, expected) in [
            ("Éclat de transmutation", "eclat de transmutation"),
            // The accent apart from its letter.
            ("E\u{301}clat", "eclat"),
            ("Médaille d’Arjun", "medaille d'arjun"),
            ("Rune de Sauvegarde du Cœur", "rune de sauvegarde du coeur"),
            ("Mjölner", "mjolner"),
        ] {
            assert_eq!(plain(text), expected);
        }
    }

    /// A letter of a new item that [`plain`] doesn't know would hide it from a player who types
    /// it without its accent.
    #[test]
    fn every_letter_of_the_names_can_be_typed_without_an_accent() {
        for currency in exchange_currencies::all() {
            for language in Language::ALL {
                let name = plain(currency.name(language));
                assert!(
                    name.chars()
                        .all(|letter| !letter.is_alphabetic() || letter.is_ascii()),
                    "{name:?}"
                );
            }
        }
    }
}
