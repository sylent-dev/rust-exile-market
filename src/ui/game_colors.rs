//! The colors of the values of the game and of the trade site, the same in every block that
//! shows them: the rarity of an item, the tier of a waystone, the level of a gem, the tier of a
//! modifier and the status of a seller.

use egui::Color32;

use super::theme::color;
use crate::item::{Rarity, TOP_GEM_LEVEL};
use crate::trade::offers::SellerStatus;

/// The color of the name of an item of `rarity`, as in the game.
pub(super) fn rarity(rarity: Rarity) -> Color32 {
    match rarity {
        Rarity::Normal => color::NORMAL,
        Rarity::Magic => color::MAGIC,
        Rarity::Rare => color::RARE,
        Rarity::Unique => color::UNIQUE,
        Rarity::Currency => color::CURRENCY,
        Rarity::Gem => color::GEM,
    }
}

/// The color of the tier of a waystone, which tells at a glance how dangerous the map is:
/// tiers 1 to 5 white, 6 to 10 the yellow of a warning, 11 to 15 the orange of the best tier
/// of a modifier, 16 (a corrupted waystone raised one tier) the corrupted red.
pub(super) fn waystone_tier(tier: u32) -> Color32 {
    match tier {
        ..=5 => color::TEXT,
        6..=10 => color::WARNING,
        11..=15 => color::TIER_1,
        _ => color::VAAL,
    }
}

/// The color of the level of a gem, as the tier of a waystone: up to 19 white, 20 (the highest
/// from the gem) the orange of tier 1, 21 (raised by the corruption) the corrupted red.
pub(super) fn gem_level(level: u32) -> Color32 {
    match level {
        ..TOP_GEM_LEVEL => color::TEXT,
        TOP_GEM_LEVEL => color::TIER_1,
        _ => color::VAAL,
    }
}

/// The color of the tier of a modifier: tier 1 in a vivid orange, tiers 2 and 3 in white, the
/// others faint.
pub(super) fn modifier_tier(tier: u32) -> Color32 {
    match tier {
        1 => color::TIER_1,
        2 | 3 => color::ACCENT,
        _ => color::FAINT,
    }
}

/// The color of the dot of a seller `status`, in the list of the offers and in the tooltip.
pub(super) fn seller_status(status: SellerStatus) -> Color32 {
    match status {
        SellerStatus::Online => color::RISE,
        SellerStatus::Away => color::WARNING,
        SellerStatus::Offline => color::FALL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tier_of_a_waystone_has_the_color_of_its_band() {
        assert_eq!(waystone_tier(1), color::TEXT);
        assert_eq!(waystone_tier(5), color::TEXT);
        assert_eq!(waystone_tier(6), color::WARNING);
        assert_eq!(waystone_tier(10), color::WARNING);
        assert_eq!(waystone_tier(11), color::TIER_1);
        assert_eq!(waystone_tier(15), color::TIER_1);
        assert_eq!(waystone_tier(16), color::VAAL);
    }

    #[test]
    fn the_level_of_a_gem_at_its_top_has_its_color() {
        assert_eq!(gem_level(1), color::TEXT);
        assert_eq!(gem_level(19), color::TEXT);
        assert_eq!(gem_level(20), color::TIER_1);
        assert_eq!(gem_level(21), color::VAAL);
    }

    #[test]
    fn the_tier_of_a_modifier_is_orange_at_1_white_at_2_and_3_and_faint_past_them() {
        assert_eq!(
            [1, 2, 3, 4, 13].map(modifier_tier),
            [
                color::TIER_1,
                color::ACCENT,
                color::ACCENT,
                color::FAINT,
                color::FAINT
            ]
        );
    }

    #[test]
    fn a_seller_online_is_green_away_yellow_and_offline_red() {
        let statuses = [
            SellerStatus::Online,
            SellerStatus::Away,
            SellerStatus::Offline,
        ];

        let colors = statuses.map(seller_status);

        assert_eq!(colors, [color::RISE, color::WARNING, color::FALL]);
    }
}
