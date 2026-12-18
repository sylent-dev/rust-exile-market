//! The limits that find comparable items, their decimals, the signs and the shares of a roll.

use super::*;
use crate::filters;

/// The limit of [`comparable_limit`] at 90 %, the share the filters start at by default.
fn at_90(value: f64, decimals: u8, half: Half) -> f64 {
    comparable_limit(value, decimals, half, FilterStart::default())
}

#[test]
fn a_rare_limit_leaves_10_percent_on_the_worse_side_also_for_a_negative_value() {
    let whole = |value, half| at_90(value, 0, half);

    assert!((whole(12.0, Half::Minimum) - 11.0).abs() < 1e-9);
    assert!((whole(18.0, Half::Maximum) - 20.0).abs() < 1e-9);
    // The item passes its own filter.
    assert!((whole(-15.0, Half::Minimum) - -17.0).abs() < 1e-9);
    assert!((whole(-15.0, Half::Maximum) - -14.0).abs() < 1e-9);
    assert!((at_90(-7.5, 1, Half::Minimum) - -8.3).abs() < 1e-9);
}

#[test]
fn a_rare_limit_keeps_the_decimals_of_the_copied_value_so_that_it_fits_in_its_field() {
    // 12.2 life regenerated per second, the owner's Demon Garb: 10.98 overflowed the field.
    assert!((at_90(12.2, 1, Half::Minimum) - 11.0).abs() < 1e-9);
    assert_eq!(filters::limit_text(at_90(12.2, 1, Half::Minimum)), "11");
    assert!((at_90(12.5, 1, Half::Minimum) - 11.3).abs() < 1e-9);
    assert!((at_90(1.55, 2, Half::Minimum) - 1.4).abs() < 1e-9);
    assert!((at_90(0.3, 1, Half::Minimum) - 0.3).abs() < 1e-9);
    assert!((at_90(2.4, 1, Half::Maximum) - 2.6).abs() < 1e-9);
    assert!((at_90(-12.2, 1, Half::Minimum) - -13.4).abs() < 1e-9);
}

/// The filters starting at `percent`, from 70 to 100.
fn start_at(percent: u8) -> FilterStart {
    FilterStart::try_from(percent).expect("a share")
}

#[test]
fn a_rare_limit_at_100_percent_is_the_value_of_the_item_itself() {
    let exact = |value, decimals, half| comparable_limit(value, decimals, half, start_at(100));

    assert!((exact(12.2, 1, Half::Minimum) - 12.2).abs() < 1e-9);
    assert!((exact(18.0, 0, Half::Maximum) - 18.0).abs() < 1e-9);
    assert!((exact(-15.0, 0, Half::Minimum) - -15.0).abs() < 1e-9);
    // The average of two whole rolls, not rounded up past it.
    assert!((exact(37.5, 0, Half::Minimum) - 37.5).abs() < 1e-9);
    assert!((floored_minimum(30.0, start_at(100)) - 30.0).abs() < 1e-9);
    // A DPS of 30.4, shown 30: rounded down, the weapon passes it.
    assert!((floored_minimum(30.4, start_at(100)) - 30.0).abs() < 1e-9);
}

#[test]
fn a_rare_limit_at_70_percent_leaves_30_percent_rounded_to_the_copied_decimals() {
    let wide = |value, decimals, half| comparable_limit(value, decimals, half, start_at(70));

    // 8.54, written with the one decimal of 12.2.
    assert!((wide(12.2, 1, Half::Minimum) - 8.5).abs() < 1e-9);
    // 23.4 for a line better lower, written whole.
    assert!((wide(18.0, 0, Half::Maximum) - 23.0).abs() < 1e-9);
    assert!((wide(-16.0, 0, Half::Minimum) - -21.0).abs() < 1e-9);
    // 26.25, from the average of two whole rolls.
    assert!((wide(37.5, 0, Half::Minimum) - 26.0).abs() < 1e-9);
    // 7.7 of a percentage of a waystone, rounded down.
    assert!((floored_minimum(11.0, start_at(70)) - 7.0).abs() < 1e-9);
    assert!((floored_minimum(30.0, start_at(70)) - 21.0).abs() < 1e-9);
}

#[test]
fn a_whole_value_or_a_dps_rounded_down_loses_nothing_more_than_its_share() {
    assert!((floored_minimum(90.0, start_at(70)) - 63.0).abs() < 1e-9);
    for start in FilterStart::ALL {
        let percent = u32::from(start.percent());
        for value in 0..=3000_u32 {
            let expected = value * percent / 100;
            assert!(
                (floored_minimum(f64::from(value), start) - f64::from(expected)).abs() < 1e-9,
                "{value} at {percent} %"
            );
        }
        // A DPS as `Weapon::dps` gives it: the sum of the least and the most damage of a hit
        // (up to 1,600, a hit of 800) times attacks per second from 0.80 to 2.50, over 200.
        for least_and_most in 2..=1600_u32 {
            for hundredths in 80..=250_u32 {
                let dps = f64::from(least_and_most * hundredths) / 200.0;
                let expected = least_and_most * hundredths * percent / 20_000;
                assert!(
                    (floored_minimum(dps, start) - f64::from(expected)).abs() < 1e-9,
                    "{dps} at {percent} %"
                );
            }
        }
    }
}

#[test]
fn a_rare_item_always_passes_its_own_filter() {
    let passes = |value: f64, decimals: u8, start: FilterStart| {
        comparable_limit(value, decimals, Half::Minimum, start) <= value
            && comparable_limit(value, decimals, Half::Maximum, start) >= value
            && (value < 0.0 || floored_minimum(value, start) <= value)
    };
    // Every value written with 0, 1 or 2 decimals, positive or negative, at every share.
    for start in FilterStart::ALL {
        for decimals in 0..=2 {
            let scale = 10f64.powi(i32::from(decimals));
            for step in -3000..=3000 {
                let value = f64::from(step) / scale;
                assert!(
                    passes(value, decimals, start),
                    "{value} with {decimals} decimals at {} %",
                    start.percent()
                );
            }
        }
    }
    // The rounding would cross the value: the average of three whole rolls, and a value with
    // more decimals than the numbers are written with.
    assert!((at_90(4.0 / 3.0, 0, Half::Maximum) - 4.0 / 3.0).abs() < 1e-9);
    assert!((at_90(5.0 / 3.0, 0, Half::Minimum) - 5.0 / 3.0).abs() < 1e-9);
    assert!((at_90(0.019, 2, Half::Minimum) - 0.019).abs() < 1e-9);
}

#[test]
fn the_decimals_of_a_value_are_two_at_most() {
    assert_eq!(decimals(12.0), 0);
    assert_eq!(decimals(-15.0), 0);
    assert_eq!(decimals(12.2), 1);
    assert_eq!(decimals(-7.5), 1);
    assert_eq!(decimals(1.55), 2);
    assert_eq!(decimals(0.123), 2);
    assert_eq!(decimals(7.59), 2);
    assert_eq!(decimals(-1.55), 2);
    // Floating-point noise isn't a decimal.
    assert_eq!(decimals(0.1 + 0.2), 1);
    assert_eq!(decimals(1e6 + 0.2), 1);
}

#[test]
fn the_range_of_a_negative_value_takes_its_sign() {
    // The game writes a negative range without its sign.
    assert_eq!(
        signed(
            Range {
                min: 10.0,
                max: 20.0
            },
            -15.0
        ),
        Range {
            min: -20.0,
            max: -10.0
        }
    );
}

#[test]
fn a_range_of_one_value_is_full() {
    assert!((share(5.0, Range { min: 5.0, max: 5.0 }) - 1.0).abs() < 1e-9);
    assert!(
        (share(
            30.0,
            Range {
                min: 20.0,
                max: 40.0
            }
        ) - 0.5)
            .abs()
            < 1e-9
    );
}
