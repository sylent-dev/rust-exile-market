use super::*;
use crate::filters::Filters;
use crate::i18n::Translator;
use crate::item::CopiedItem;
use crate::language::Language;
use crate::ui::item_block::fixtures::bare_stats;

#[test]
fn the_state_tags_but_unidentified_are_filters() {
    let ring = Item::parse(
        &CopiedItem::from_text(
            "Item Class: Rings\nRarity: Rare\nRuby Ring\n--------\nItem Level: 81\n\
                 --------\nUnidentified\n--------\nTwice Corrupted",
        )
        .expect("an item"),
    )
    .expect("read");
    let i18n = Translator::new(Language::English);
    let mut filters = Filters::default();
    let ring_stats = bare_stats(&ring, None);
    let block = ItemBlock::new(&ring_stats, &mut filters, &i18n);

    let kinds: Vec<(String, Option<ItemState>)> = block
        .tags()
        .into_iter()
        .map(|(label, kind)| match kind {
            TagKind::Plain | TagKind::Top(_) => (label, None),
            TagKind::State(state, _) => (label, Some(state)),
        })
        .collect();
    assert_eq!(
        kinds[..2],
        [
            (
                "Twice Corrupted".to_owned(),
                Some(ItemState::TwiceCorrupted)
            ),
            ("Unidentified".to_owned(), None),
        ]
    );
}

#[test]
fn a_state_tag_says_what_it_searches_gray_and_lit() {
    let tooltips = |language, state| {
        let i18n = Translator::new(language);
        let tag = state_tag(state).expect("a filter");
        (i18n.text(tag.tooltip(false)), i18n.text(tag.tooltip(true)))
    };
    let pair = |gray: &str, lit: &str| (gray.to_owned(), lit.to_owned());

    assert_eq!(
        tooltips(Language::English, ItemState::Corrupted),
        pair("Corrupted or not", "Corrupted offers only")
    );
    assert_eq!(
        tooltips(Language::English, ItemState::TwiceCorrupted),
        pair("Corrupted or not", "Twice corrupted offers only")
    );
    assert_eq!(
        tooltips(Language::French, ItemState::Mirrored),
        pair("Reflétées ou non", "Offres reflétées seulement")
    );
    assert_eq!(
        state_tag(ItemState::Fractured).map(|tag| tag.text),
        Some(color::FRACTURED)
    );
    assert_eq!(state_tag(ItemState::Unidentified), None);
}
