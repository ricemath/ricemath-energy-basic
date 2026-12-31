//! Given/When/Then checks of the public exact-number forms and their error boundaries.

use ricemath_energy_basic::{Error, Fraction, balance_point_ratio, degree_day_energy_ratio};

#[test]
fn integer_widths_and_ratios_preserve_exact_results() {
    // Given mixed integer widths and exact ratios, when evaluated, then cancellation stays exact.
    assert_eq!(
        balance_point_ratio(21_i32, 600_i64, 200_u32),
        Ok(Fraction::from_int(18))
    );
    assert_eq!(
        degree_day_energy_ratio((1, 3), (1, 7), 2_u64),
        Fraction::new(4, 7).ok_or(Error::NoValue {
            reason: "invalid test fraction"
        })
    );
    assert_eq!(
        balance_point_ratio(9_007_199_254_740_993_i64, 0_i32, 1_u64),
        Ok(Fraction::from_int(9_007_199_254_740_993))
    );
}

#[test]
fn invalid_ratios_and_plain_domains_are_rejected() {
    // Given a zero denominator or invalid plain input, when evaluated, then the argument is named.
    assert!(matches!(
        balance_point_ratio((1, 0), 0_i32, 1_i32),
        Err(Error::InvalidInput { name: "t_set", .. })
    ));
    assert!(matches!(
        balance_point_ratio(20_i32, 0_i32, 0_i32),
        Err(Error::InvalidInput { name: "ua", .. })
    ));
    assert!(matches!(
        degree_day_energy_ratio(1_i32, 2_i32, -1_i32),
        Err(Error::InvalidInput {
            name: "efficiency",
            ..
        })
    ));
}

#[test]
fn rounded_forms_refuse_inexact_integers_and_short_workspace() {
    // Given rounded forms, when an integer loses bits or workspace is short, then the call fails.
    use ricemath_energy_basic::{hdd_hourly_ratio, hdd_mean_ratio};
    assert!(matches!(
        hdd_mean_ratio(9_007_199_254_740_993_i64, 20_i32, 18_i32),
        Err(Error::InvalidInput { name: "t_min", .. })
    ));
    assert!(hdd_hourly_ratio(&[10_i32, 12_i32], 18_i32, &mut [0.0; 1]).is_err());
    assert_eq!(
        hdd_hourly_ratio(&[10_i32; 24], 18_i32, &mut [0.0; 24]),
        Ok(8.0)
    );
}
