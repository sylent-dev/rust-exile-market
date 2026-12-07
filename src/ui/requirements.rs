//! The requirements line of an item, in the item block and in the tooltip of an offer: the level
//! and the attributes it requires, each in its color.

use egui::text::LayoutJob;
use egui::{Color32, FontId};

use super::theme::{color, text};
use super::widgets;
use crate::i18n::{Requirement, Translator};
use crate::item::Requirements;

/// The level and the attributes of `requirements`, each in its color; none without any.
pub(super) fn parts(
    requirements: Requirements,
    i18n: &Translator,
) -> Option<Vec<(String, Color32)>> {
    let parts: Vec<(String, Color32)> = [
        (Requirement::Level, requirements.level, color::WEAK),
        (
            Requirement::Strength,
            requirements.strength,
            color::STRENGTH,
        ),
        (
            Requirement::Dexterity,
            requirements.dexterity,
            color::DEXTERITY,
        ),
        (
            Requirement::Intelligence,
            requirements.intelligence,
            color::INTELLIGENCE,
        ),
    ]
    .into_iter()
    .filter_map(|(part, value, tint)| Some((i18n.requirement(part, value?), tint)))
    .collect();
    (!parts.is_empty()).then_some(parts)
}

/// The requirements line of `parts` in `font`, in gray with each attribute in its color:
/// "Requires Level 65 · 145 Dex".
pub(super) fn line(parts: &[(String, Color32)], i18n: &Translator, font: &FontId) -> LayoutJob {
    let requires = i18n.requirements_line();
    let mut job = LayoutJob::default();
    widgets::append(&mut job, &requires.before, font, color::WEAK);
    for (index, (part, tint)) in parts.iter().enumerate() {
        if index > 0 {
            widgets::append(&mut job, text::SEPARATOR, font, color::WEAK);
        }
        widgets::append(&mut job, part, font, *tint);
    }
    widgets::append(&mut job, &requires.after, font, color::WEAK);
    job
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::Language;

    #[test]
    fn each_attribute_has_its_color_and_an_item_without_any_has_no_line() {
        let i18n = Translator::new(Language::English);
        let all = Requirements {
            level: Some(65),
            strength: Some(10),
            dexterity: Some(20),
            intelligence: Some(30),
        };
        let part = |text: &str, tint| (text.to_owned(), tint);

        assert_eq!(
            parts(all, &i18n),
            Some(vec![
                part("Level 65", color::WEAK),
                part("10 Str", color::STRENGTH),
                part("20 Dex", color::DEXTERITY),
                part("30 Int", color::INTELLIGENCE),
            ])
        );
        assert_eq!(parts(Requirements::default(), &i18n), None);
    }
}
