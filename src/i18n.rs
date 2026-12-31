//! Interface translations: the Fluent messages of `locales/`, embedded in the executable.
//!
//! The code never names a message by a string: the messages without arguments are the
//! variants of [`Message`], and each message with arguments has its own method of
//! [`Translator`], the only place that knows the names of its arguments. A few messages
//! without arguments are read by such a method too, which chooses them or puts them in a
//! longer text (`ids.rs`). These methods are in one file per block of the interface:
//! [`window`], [`item`], [`stats`], [`prices`], [`offers`] and [`market`]; the times they write, in
//! [`durations`].

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};

use crate::item::Catalyst;
use crate::language::{Language, PerLanguage};

mod durations;
mod history;
mod ids;
mod item;
mod market;
mod offers;
mod prices;
mod stats;
mod window;

pub use ids::{DOWNLOAD_QUOTE_COUNT, Message};
pub use item::{NumberTag, Requirement};
pub use market::categories;
pub use offers::Linked;
pub use prices::WrittenRange;

/// The Fluent messages of each language, embedded in the executable.
const MESSAGES: PerLanguage<&str> = PerLanguage {
    english: include_str!("../locales/en.ftl"),
    french: include_str!("../locales/fr.ftl"),
};

/// The Fluent messages of `language`.
fn messages(language: Language) -> &'static str {
    MESSAGES.of(language)
}

/// A translated sentence cut around one of its arguments, which the caller writes apart, in
/// bold or in its color: "Rise of the Abyssal has started." is `""`, the league, then
/// `" has started."`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutSentence {
    pub before: String,
    pub after: String,
}

impl CutSentence {
    /// The whole sentence, `argument` in its place.
    #[must_use]
    pub fn whole(&self, argument: &str) -> String {
        format!("{}{argument}{}", self.before, self.after)
    }
}

/// The character [`Translator::around`] puts in place of an argument: no translation writes
/// it, so that the place of the argument is exact whatever the sentence says.
const PLACE: &str = "\u{1}";

/// Gives the texts of the interface in one language.
pub struct Translator {
    bundle: FluentBundle<FluentResource>,
    language: Language,
}

impl Translator {
    /// # Panics
    ///
    /// If the embedded messages of `language` can't be parsed, which the tests rule out.
    #[must_use]
    pub fn new(language: Language) -> Self {
        let resource = FluentResource::try_new(messages(language).to_owned())
            .unwrap_or_else(|(_, errors)| panic!("invalid messages for {language:?}: {errors:?}"));
        let mut bundle = FluentBundle::new(vec![language.identifier()]);
        // Without the Unicode isolation marks around the arguments, which egui would draw as boxes.
        bundle.set_use_isolating(false);
        bundle
            .add_resource(resource)
            .unwrap_or_else(|errors| panic!("duplicate messages for {language:?}: {errors:?}"));
        Self { bundle, language }
    }

    /// The language of its messages, the language of the interface.
    #[must_use]
    pub fn language(&self) -> Language {
        self.language
    }

    /// The text of `message`.
    #[must_use]
    pub fn text(&self, message: Message) -> String {
        self.format(message.id(), None)
    }

    /// The message `id` formatted with `args`, cut around the argument `name`, which the
    /// translation writes once. Without the argument, which the tests rule out, the whole
    /// message comes before it.
    fn around(&self, id: &str, name: &'static str, mut args: FluentArgs<'_>) -> CutSentence {
        args.set(name, PLACE);
        let line = self.format(id, Some(&args));
        let Some((before, after)) = line.split_once(PLACE) else {
            debug_assert!(false, "no {name} in the message {id}");
            return CutSentence {
                before: line,
                after: String::new(),
            };
        };
        debug_assert!(!after.contains(PLACE), "{name} twice in the message {id}");
        CutSentence {
            before: before.to_owned(),
            after: after.to_owned(),
        }
    }

    /// The text of the message `id` with its one argument `name`, a number or a text.
    fn format_with<'a>(
        &self,
        id: &str,
        name: &'static str,
        value: impl Into<FluentValue<'a>>,
    ) -> String {
        let mut args = FluentArgs::new();
        args.set(name, value);
        self.format(id, Some(&args))
    }

    /// The text of the message `id`; the id itself when the message is missing, which the
    /// tests rule out.
    fn format(&self, id: &str, args: Option<&FluentArgs>) -> String {
        let Some(pattern) = self
            .bundle
            .get_message(id)
            .and_then(|message| message.value())
        else {
            debug_assert!(false, "missing message {id}");
            return id.to_owned();
        };
        let mut errors = Vec::new();
        let text = self
            .bundle
            .format_pattern(pattern, args, &mut errors)
            .into_owned();
        debug_assert!(errors.is_empty(), "errors in message {id}: {errors:?}");
        text
    }
}

/// The selector of a kind of catalyst in the messages.
fn catalyst_id(catalyst: Catalyst) -> &'static str {
    match catalyst {
        Catalyst::Life => "life",
        Catalyst::Mana => "mana",
        Catalyst::Defence => "defence",
        Catalyst::Physical => "physical",
        Catalyst::Fire => "fire",
        Catalyst::Cold => "cold",
        Catalyst::Lightning => "lightning",
        Catalyst::Chaos => "chaos",
        Catalyst::Attack => "attack",
        Catalyst::Caster => "caster",
        Catalyst::Speed => "speed",
        Catalyst::Attribute => "attribute",
        Catalyst::Minion => "minion",
    }
}

#[cfg(test)]
mod tests;
