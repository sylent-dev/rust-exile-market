//! The images of `assets/`, embedded in the executable.

use egui::load::Bytes;
use egui::{Image, ImageSource, TextureFilter, TextureOptions, include_image};

use super::category_title::MarketSection;
use crate::exchange_currencies::{Category, ExchangeCurrency};

/// The emblem of the title bar and of the empty state, white, to tint.
#[must_use]
pub fn emblem() -> ImageSource<'static> {
    include_image!("../../assets/logo/emblem.svg")
}

/// The orbs of the three currencies of the prices, in their colors.
#[must_use]
pub fn divine_orb() -> ImageSource<'static> {
    include_image!("../../assets/currencies/divine-orb.png")
}

/// The Chaos Orb.
#[must_use]
pub fn chaos_orb() -> ImageSource<'static> {
    include_image!("../../assets/currencies/chaos-orb.png")
}

/// The Exalted Orb.
#[must_use]
pub fn exalted_orb() -> ImageSource<'static> {
    include_image!("../../assets/currencies/exalted-orb.png")
}

/// The icon of an item of the currency exchange, the currency of a price.
pub fn exchange_icon(currency: &'static ExchangeCurrency) -> Image<'static> {
    Image::new(ImageSource::Bytes {
        uri: format!("bytes://exchange/{}.png", currency.id).into(),
        bytes: Bytes::Static(currency.icon),
    })
}

/// The art behind the title of `section`, smooth at less than half its size, as a title shows it.
pub fn category_art(section: MarketSection) -> Image<'static> {
    let source = match section {
        MarketSection::Popular => include_image!("../../assets/categories/popular.jpg"),
        MarketSection::Of(Category::Currency) => {
            include_image!("../../assets/categories/currency.jpg")
        }
        MarketSection::Of(Category::Abyss) => {
            include_image!("../../assets/categories/abyss.jpg")
        }
        MarketSection::Of(Category::AtzirisTemple) => {
            include_image!("../../assets/categories/atziris-temple.jpg")
        }
        MarketSection::Of(Category::Breach) => {
            include_image!("../../assets/categories/breach.jpg")
        }
        MarketSection::Of(Category::Conquerors) => {
            include_image!("../../assets/categories/conquerors.jpg")
        }
        MarketSection::Of(Category::Delirium) => {
            include_image!("../../assets/categories/delirium.jpg")
        }
        MarketSection::Of(Category::Essences) => {
            include_image!("../../assets/categories/essences.jpg")
        }
        MarketSection::Of(Category::Expedition) => {
            include_image!("../../assets/categories/expedition.jpg")
        }
        MarketSection::Of(Category::Fragments) => {
            include_image!("../../assets/categories/fragments.jpg")
        }
        MarketSection::Of(Category::Idols) => {
            include_image!("../../assets/categories/idols.jpg")
        }
        MarketSection::Of(Category::LineageGems) => {
            include_image!("../../assets/categories/lineage-gems.jpg")
        }
        MarketSection::Of(Category::Ritual) => {
            include_image!("../../assets/categories/ritual.jpg")
        }
        MarketSection::Of(Category::Runes) => {
            include_image!("../../assets/categories/runes.jpg")
        }
        MarketSection::Of(Category::SoulCores) => {
            include_image!("../../assets/categories/soul-cores.jpg")
        }
        MarketSection::Of(Category::UncutGems) => {
            include_image!("../../assets/categories/uncut-gems.jpg")
        }
    };
    let smooth = TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear));
    Image::new(source).texture_options(smooth)
}

/// The gear of the title bar, white, to tint.
#[must_use]
pub fn settings() -> ImageSource<'static> {
    include_image!("../../assets/icons/settings.svg")
}

/// The bolt of an offer of instant buyout, white, to tint.
#[must_use]
pub fn bolt() -> ImageSource<'static> {
    include_image!("../../assets/icons/bolt.svg")
}

/// The bug of the title bar, which opens the bug report, white, to tint.
#[must_use]
pub fn bug() -> ImageSource<'static> {
    include_image!("../../assets/icons/bug.svg")
}
