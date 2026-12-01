//! Tests of the monthly degree days of Erbs: the replay of every fixture row with the routes
//! O and X, and the properties of the stable form.

mod common;

use ricemath_energy_basic::monthly::{cdd_monthly_erbs, hdd_monthly_erbs};
use ricemath_energy_basic::Error;

/// Rows, error rows and route X rows of each function, the same in both fixture files.
const COUNTS: (usize, usize, usize) = (102, 14, 87);

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("hdd_monthly_erbs", |_, a, _| {
        hdd_monthly_erbs(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), COUNTS);
    let r = common::replay::<f64, _>("cdd_monthly_erbs", |_, a, _| {
        cdd_monthly_erbs(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), COUNTS);
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("hdd_monthly_erbs", |_, a, _| {
        hdd_monthly_erbs(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), COUNTS);
    let r = common::replay::<f32, _>("cdd_monthly_erbs", |_, a, _| {
        cdd_monthly_erbs(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), COUNTS);
}

/// Route P: heating minus cooling is `days * (base - t_mean)`, within `1e-12` relative.
#[test]
fn heating_minus_cooling_is_days_times_gap() {
    for (t_mean, sigma, base, days) in [
        (-10.0_f64, 1.0, 15.5, 28.0),
        (0.0, 2.5, 18.0, 31.0),
        (12.0, 4.0, 15.5, 30.0),
        (22.0, 3.0, 18.0, 31.0),
        (8.0, 5.0, 10.0, 29.0),
    ] {
        let hdd = hdd_monthly_erbs(t_mean, sigma, base, days).unwrap();
        let cdd = cdd_monthly_erbs(t_mean, sigma, base, days).unwrap();
        let want = days * (base - t_mean);
        let got = hdd - cdd;
        assert!(
            (got - want).abs() <= 1e-12 * want.abs(),
            "{t_mean} {sigma} {base} {days}: got {got}, want {want}"
        );
    }
}

/// Route P: 30 degrees below the base, `sigma = 1`, `days = 30`, heating is the full gap
/// within `1e-8` relative and cooling is a positive tail below `1e-6`.
#[test]
fn large_gap_is_the_full_degree_days() {
    let (sigma, days) = (1.0_f64, 30.0);
    let (t_mean, base) = (-12.0, 18.0);
    let want = days * (base - t_mean);
    let hdd = hdd_monthly_erbs(t_mean, sigma, base, days).unwrap();
    let cdd = cdd_monthly_erbs(t_mean, sigma, base, days).unwrap();
    assert!((hdd - want).abs() <= 1e-8 * want.abs());
    assert!(cdd > 0.0);
    assert!(cdd < 1e-6);
}

/// Route P: heating rises, and cooling falls, across five rising bases.
#[test]
fn value_rises_with_base() {
    let bases = [8.0_f64, 12.0, 16.0, 20.0, 24.0];
    let mut prev_h = hdd_monthly_erbs(16.0, 3.0, bases[0], 30.0).unwrap();
    let mut prev_c = cdd_monthly_erbs(16.0, 3.0, bases[0], 30.0).unwrap();
    for b in bases.iter().skip(1).copied() {
        let h = hdd_monthly_erbs(16.0, 3.0, b, 30.0).unwrap();
        let c = cdd_monthly_erbs(16.0, 3.0, b, 30.0).unwrap();
        assert!(h > prev_h, "base {b}");
        assert!(c < prev_c, "base {b}");
        prev_h = h;
        prev_c = c;
    }
}

/// Route P: `f32` is within `64 * f32::EPSILON` relative of `f64` at the same inputs.
#[test]
fn f32_agrees_with_f64() {
    for (t_mean, sigma, base, days) in [
        (-5.0_f32, 1.5, 15.5, 31.0),
        (12.0, 4.0, 18.0, 28.0),
        (26.0, 2.0, 18.0, 30.0),
    ] {
        let t6 = f64::from(t_mean);
        let s6 = f64::from(sigma);
        let b6 = f64::from(base);
        let d6 = f64::from(days);
        let pairs = [
            (
                hdd_monthly_erbs(t_mean, sigma, base, days).unwrap(),
                hdd_monthly_erbs(t6, s6, b6, d6).unwrap(),
            ),
            (
                cdd_monthly_erbs(t_mean, sigma, base, days).unwrap(),
                cdd_monthly_erbs(t6, s6, b6, d6).unwrap(),
            ),
        ];
        for (narrow, wide) in pairs {
            let tol = 64.0 * f64::from(f32::EPSILON) * wide.abs();
            assert!(
                (f64::from(narrow) - wide).abs() <= tol,
                "{t_mean} {sigma} {base} {days}"
            );
        }
    }
}

/// Route P: `sigma = 0` is `InvalidInput` named `"sigma"`.
#[test]
fn sigma_zero_is_invalid() {
    assert!(matches!(
        hdd_monthly_erbs(10.0_f64, 0.0, 18.0, 30.0),
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
    assert!(matches!(
        cdd_monthly_erbs(10.0_f32, 0.0, 18.0, 31.0),
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
}

/// The input checks come first, in the order of the arguments.
#[test]
fn inputs_are_checked_in_order() {
    assert!(matches!(
        hdd_monthly_erbs(f64::NAN, 0.0, f64::INFINITY, f64::NAN),
        Err(Error::InvalidInput { name: "t_mean", .. })
    ));
    assert!(matches!(
        cdd_monthly_erbs(5.0_f32, f32::NAN, f32::NAN, 0.0),
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
    assert!(matches!(
        hdd_monthly_erbs(-2.0_f64, 1.0, f64::NEG_INFINITY, -3.0),
        Err(Error::InvalidInput { name: "base", .. })
    ));
    assert!(matches!(
        cdd_monthly_erbs(1.0_f64, 1.0, 15.5, 0.0),
        Err(Error::InvalidInput { name: "days", .. })
    ));
}
