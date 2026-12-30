use std::time::Duration;

use egui::load::BytesPoll;

use super::*;
use crate::language::Language;
use crate::ui::fixtures::{drawn_texts, run_frame};

/// Every title of the market.
fn sections() -> impl Iterator<Item = MarketSection> {
    let categories = Category::ALL.into_iter().map(MarketSection::Of);
    std::iter::once(MarketSection::Popular).chain(categories)
}

/// A context with the image loaders of the application.
fn context() -> egui::Context {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    ctx
}

#[test]
fn a_title_says_its_name_and_the_number_of_its_currencies() {
    let title = |section, language| {
        let i18n = Translator::new(language);
        let output = run_frame(&context(), egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(Pos2::ZERO, vec2(420.0, HEIGHT));
            let title = CategoryTitle {
                section,
                count: 38,
                i18n: &i18n,
            };
            title.show(ui, rect, RowState::Folded { is_even: false });
        });
        drawn_texts(&output.shapes)
    };

    assert_eq!(
        title(MarketSection::Of(Category::SoulCores), Language::English),
        ["Soul Cores", "38"]
    );
    assert_eq!(
        title(MarketSection::Popular, Language::French),
        ["Populaire", "38"]
    );
}

/// The decoder of their format is one of the application, and none is that of another category.
#[test]
fn every_title_has_its_own_art() {
    let ctx = context();
    let mut arts = Vec::new();
    for section in sections() {
        let image = images::category_art(section);
        let uri = image.uri().expect("an embedded image").to_owned();
        // Its bytes, which the first load of the image gives to the loaders.
        let started = std::time::Instant::now();
        let size = loop {
            match image.load_for_size(&ctx, vec2(311.0, HEIGHT)) {
                Ok(TexturePoll::Ready { texture }) => break texture.size,
                Ok(TexturePoll::Pending { .. }) if started.elapsed() < Duration::from_secs(20) => {
                    std::thread::sleep(Duration::from_millis(1));
                }
                Ok(_) => panic!("{section:?}: its image isn't read"),
                Err(error) => panic!("{section:?}: {error}"),
            }
        };
        assert_eq!(size, vec2(800.0, 134.0), "{section:?}");
        let Ok(BytesPoll::Ready { bytes, .. }) = ctx.try_load_bytes(&uri) else {
            panic!("{section:?}: no bytes");
        };
        arts.push((uri, bytes));
    }
    for (index, (uri, bytes)) in arts.iter().enumerate() {
        let twin = arts[..index]
            .iter()
            .find(|(other_uri, other)| other_uri == uri || other.as_ref() == bytes.as_ref());
        assert!(twin.is_none(), "{uri}");
    }
}

#[test]
fn the_art_covers_its_room_from_its_middle() {
    // Wider than the room: cut on both sides.
    assert_eq!(
        covering_part(vec2(800.0, 100.0), vec2(200.0, 50.0)),
        Rect::from_min_max(pos2(0.25, 0.0), pos2(0.75, 1.0))
    );
    // Higher: cut above and under.
    assert_eq!(
        covering_part(vec2(800.0, 200.0), vec2(400.0, 50.0)),
        Rect::from_min_max(pos2(0.0, 0.25), pos2(1.0, 0.75))
    );
}
