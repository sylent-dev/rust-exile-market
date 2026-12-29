//! The texts compared as a player types them, whatever their accents, their case and their
//! punctuation.

/// `text` as it is compared with another one, its words one space apart, without the marks a
/// player may leave out: "jewellers orb" for "Jeweller's Orb", "level 19" for "(Level 19)". The
/// apostrophe of a French word separates it from the one before, as a space: "d augmentation".
#[must_use]
pub fn comparable(text: &str) -> String {
    let is_mark = |letter: char| !letter.is_alphanumeric();
    let joined: Vec<String> = plain_letters(text)
        .split(|letter| is_mark(letter) && letter != '\'')
        .map(|word| match word.strip_suffix("'s") {
            Some(owner) => format!("{owner}s"),
            None => word.to_owned(),
        })
        .collect();
    let joined = joined.join(" ");
    let words: Vec<&str> = joined
        .split(is_mark)
        .filter(|word| !word.is_empty())
        .collect();
    words.join(" ")
}

/// `text` in lower case, its letters without their accents and its apostrophes straight: a
/// player types "ame" for "âme", and "coeur" for "Cœur".
fn plain_letters(text: &str) -> String {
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
    fn a_text_loses_its_accents_its_case_and_its_punctuation() {
        for (text, expected) in [
            ("Éclat de transmutation", "eclat de transmutation"),
            // The accent apart from its letter.
            ("E\u{301}clat", "eclat"),
            ("Médaille d’Arjun", "medaille d arjun"),
            ("Perfect Jeweller's Orb", "perfect jewellers orb"),
            ("Uul-Netol's Catalyst", "uul netols catalyst"),
            ("Uncut Skill Gem (Level 19)", "uncut skill gem level 19"),
            ("Héritage de « À l'unisson »", "heritage de a l unisson"),
            ("Rune de Sauvegarde du Cœur", "rune de sauvegarde du coeur"),
            ("Mjölner", "mjolner"),
        ] {
            assert_eq!(comparable(text), expected);
        }
    }

    /// A letter of a new item that [`comparable`] doesn't know would hide it from a player who
    /// types it without its accent.
    #[test]
    fn every_letter_of_the_names_can_be_typed_without_an_accent() {
        for currency in exchange_currencies::all() {
            for language in Language::ALL {
                let name = comparable(currency.name(language));
                assert!(
                    name.chars()
                        .all(|letter| !letter.is_alphabetic() || letter.is_ascii()),
                    "{name:?}"
                );
            }
        }
    }
}
