//! The amounts of currency, the numbers and the tiers as the window writes them, the same in
//! every language: a point before the decimals, no thousands separator, `K` and `M` for the
//! large amounts, `T` before a tier, a real minus sign.

use crate::price::in_orbs::UnitPrice;
use crate::price::{Direction, Orb, Trend};

/// `value` of `currency`, e.g. `12.4`, `182`, `1.3K`, `125K`, `1.2M`. At most three
/// significant digits and two decimals, without trailing zeros; the Exalted Orbs, worth
/// little, without decimals from 10. Under 0.01, `<0.01`.
#[must_use]
pub fn amount(value: f64, currency: Orb) -> String {
    written(
        value,
        if currency == Orb::Exalted {
            FromTen::Whole
        } else {
            FromTen::OneDecimal
        },
    )
}

/// An amount of gold, the fee of an offer of instant buyout, written as the amounts of
/// currency, without decimals from 10 as the Exalted Orbs: `15.1K`, `950`.
#[must_use]
pub fn gold(value: f64) -> String {
    written(value, FromTen::Whole)
}

/// The abbreviation of `orb`, after an amount of it: `div`, `c`, `ex`.
#[must_use]
pub fn orb(orb: Orb) -> &'static str {
    match orb {
        Orb::Divine => "div",
        Orb::Chaos => "c",
        Orb::Exalted => "ex",
    }
}

/// After the units that make one orb: `347 = 1`.
pub const TURNED_AROUND: &str = " = 1";

/// `price`, in `currency`, without the orb: `5.24`, and `347 = 1` when it is turned around.
#[must_use]
pub fn unit_price(price: UnitPrice, currency: Orb) -> String {
    match price {
        UnitPrice::Orbs(orbs) => amount(orbs, currency),
        UnitPrice::UnitsForOne(units) => format!("{}{TURNED_AROUND}", amount(units, currency)),
    }
}

/// Units of a currency exchanged, written as an amount without decimals from 10: `125K`, `3`.
#[must_use]
pub fn units(count: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "three digits of it are written")]
    written(count as f64, FromTen::Whole)
}

/// `count` units exchanged in an hour: `125K/h`.
#[must_use]
pub fn hourly_units(count: u32) -> String {
    format!("{}/h", units(count.into()))
}

/// The change of `trend` in percent, with its sign: `+4%`, `−34%`, `0%` for a stable price.
#[must_use]
pub fn change(trend: Trend) -> String {
    match trend.direction() {
        Direction::Rise => format!("+{}%", percent(trend.change)),
        Direction::Fall => format!("−{}%", percent(trend.change)),
        Direction::Stable => "0%".to_owned(),
    }
}

/// The size of `change` in percent, rounded, without its sign: 4 for `0.044`.
#[must_use]
pub fn percent(change: f64) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive change, capped"
    )]
    let percent = (change.abs() * 100.0).round().clamp(0.0, 1e6) as u32;
    percent
}

/// How an amount from 10 to 100 is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FromTen {
    /// `12.4`.
    OneDecimal,
    /// `12`: a currency worth little.
    Whole,
}

/// `value` as [`amount`] writes it, `from_ten` from 10 to 100.
fn written(value: f64, from_ten: FromTen) -> String {
    if !value.is_finite() || value <= 0.0 {
        return "0".to_owned();
    }
    if value < 0.01 {
        return "<0.01".to_owned();
    }
    let decimals: u8 = match value {
        v if v >= 100.0 => 0,
        v if v >= 10.0 => match from_ten {
            FromTen::Whole => 0,
            FromTen::OneDecimal => 1,
        },
        _ => 2,
    };
    let small = rounded(value, decimals);
    if small < 1000.0 {
        return trimmed(small, decimals);
    }
    // One decimal under 100K, none from it.
    let thousands = rounded(value / 1e3, u8::from(value < 1e5));
    if thousands < 1000.0 {
        return format!("{}K", trimmed(thousands, 1));
    }
    // One decimal under 100M, none from it.
    let millions = rounded(value / 1e6, u8::from(value < 1e8));
    format!("{}M", trimmed(millions, 1))
}

/// The decimals a number of a modifier or of its range is written with, at most.
pub const NUMBER_DECIMALS: u8 = 2;

/// A number of a modifier or of its range, e.g. `40`, `1.5`: [`NUMBER_DECIMALS`] decimals at
/// most, without trailing zeros.
#[must_use]
pub fn number(value: f64) -> String {
    trimmed(rounded(value, NUMBER_DECIMALS), NUMBER_DECIMALS)
}

/// The tier `number` of a modifier or of a waystone: `T2`. Not a message of `locales/`, being
/// the same in every language.
#[must_use]
pub fn tier(number: u32) -> String {
    format!("T{number}")
}

/// `value` rounded to `decimals` decimals.
#[must_use]
pub fn rounded(value: f64, decimals: u8) -> f64 {
    let scale = 10f64.powi(i32::from(decimals));
    (value * scale).round() / scale
}

/// `value` with at most `decimals` decimals, without trailing zeros.
fn trimmed(value: f64, decimals: u8) -> String {
    let decimals = usize::from(decimals);
    let text = format!("{value:.decimals$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_amounts_of_the_mock_up_are_written_as_drawn() {
        assert_eq!(amount(12.4, Orb::Divine), "12.4");
        assert_eq!(amount(123.2, Orb::Chaos), "123");
        assert_eq!(amount(8990.0, Orb::Exalted), "9K");
        assert_eq!(amount(0.25, Orb::Divine), "0.25");
        assert_eq!(amount(2.49, Orb::Chaos), "2.49");
        assert_eq!(amount(182.3, Orb::Exalted), "182");
        assert_eq!(amount(1320.0, Orb::Exalted), "1.3K");
        assert_eq!(amount(27_640.0, Orb::Exalted), "27.6K");
        assert_eq!(amount(1.8, Orb::Divine), "1.8");
    }

    #[test]
    fn the_large_amounts_are_shortened() {
        assert_eq!(amount(125_400.0, Orb::Exalted), "125K");
        assert_eq!(amount(1_240_000.0, Orb::Exalted), "1.2M");
        // Rounded up to the next unit.
        assert_eq!(amount(999.6, Orb::Exalted), "1K");
        assert_eq!(amount(999_960.0, Orb::Exalted), "1M");
        assert_eq!(amount(99_960.0, Orb::Exalted), "100K");
        assert_eq!(amount(123_456_789.0, Orb::Exalted), "123M");
        assert_eq!(amount(12_345_678.0, Orb::Exalted), "12.3M");
    }

    /// The gold fees of the measure of 2026-11-28 (`docs/trade-site-usage.md`).
    #[test]
    fn a_gold_fee_is_written_as_an_amount_without_decimals_from_ten() {
        assert_eq!(gold(15_136.0), "15.1K");
        assert_eq!(gold(1582.0), "1.6K");
        assert_eq!(gold(19_593.0), "19.6K");
        assert_eq!(gold(950.4), "950");
        assert_eq!(gold(12.5), "13");
    }

    #[test]
    fn a_unit_price_turned_around_says_how_many_make_one_orb() {
        assert_eq!(unit_price(UnitPrice::Orbs(5.243), Orb::Exalted), "5.24");
        let turned = |units, orb| unit_price(UnitPrice::UnitsForOne(units), orb);
        assert_eq!(turned(4.2, Orb::Exalted), "4.2 = 1");
        assert_eq!(turned(346.6, Orb::Divine), "347 = 1");
    }

    #[test]
    fn the_units_exchanged_are_whole_from_ten() {
        assert_eq!(hourly_units(0), "0/h");
        assert_eq!(hourly_units(3), "3/h");
        assert_eq!(hourly_units(180), "180/h");
        assert_eq!(hourly_units(125_400), "125K/h");
        // The Chaos Orbs exchanged on 2026-12-27.
        assert_eq!(units(423_000_000), "423M");
    }

    #[test]
    fn a_change_is_rounded_to_a_whole_percent_with_its_sign() {
        let written = |of| {
            change(Trend {
                change: of,
                days: 7,
            })
        };

        assert_eq!(written(0.044), "+4%");
        assert_eq!(written(-0.106), "−11%");
        assert_eq!(written(12.3), "+1230%");
        // Under 1 %, a stable price, though it rounds to 1.
        assert_eq!(written(0.006), "0%");
        assert_eq!(written(-0.006), "0%");
    }

    #[test]
    fn a_number_of_a_modifier_has_no_trailing_zeros() {
        assert_eq!(number(40.0), "40");
        assert_eq!(number(1.5), "1.5");
        assert_eq!(number(0.125), "0.13");
    }

    #[test]
    fn an_amount_that_isnt_a_number_is_zero() {
        assert_eq!(amount(f64::INFINITY, Orb::Exalted), "0");
        assert_eq!(amount(f64::NAN, Orb::Exalted), "0");
    }

    #[test]
    fn the_small_amounts_keep_their_decimals() {
        assert_eq!(amount(0.1, Orb::Exalted), "0.1");
        assert_eq!(amount(4.0, Orb::Divine), "4");
        assert_eq!(amount(17.44, Orb::Chaos), "17.4");
        assert_eq!(amount(17.44, Orb::Exalted), "17");
        assert_eq!(amount(0.004, Orb::Divine), "<0.01");
        assert_eq!(amount(0.0, Orb::Divine), "0");
    }
}
