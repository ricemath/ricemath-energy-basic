//! Replay routes O and X and route P properties for single and double sine degree days.

mod common;

use ricemath_energy_basic::Error;
use ricemath_energy_basic::daily::{cdd_mean, hdd_mean};
use ricemath_energy_basic::sine::{
    cdd_double_sine, cdd_single_sine, hdd_double_sine, hdd_single_sine,
};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("hdd_single_sine", |_, a, _| {
        hdd_single_sine(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (78, 10, 68));
    let r = common::replay::<f64, _>("cdd_single_sine", |_, a, _| {
        cdd_single_sine(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (78, 10, 68));
    let r = common::replay::<f64, _>("hdd_double_sine", |_, a, _| {
        hdd_double_sine(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (42, 14, 28));
    let r = common::replay::<f64, _>("cdd_double_sine", |_, a, _| {
        cdd_double_sine(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (42, 14, 28));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("hdd_single_sine", |_, a, _| {
        hdd_single_sine(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (78, 11, 67));
    let r = common::replay::<f32, _>("cdd_single_sine", |_, a, _| {
        cdd_single_sine(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (78, 10, 68));
    let r = common::replay::<f32, _>("hdd_double_sine", |_, a, _| {
        hdd_double_sine(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (42, 14, 28));
    let r = common::replay::<f32, _>("cdd_double_sine", |_, a, _| {
        cdd_double_sine(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (42, 14, 28));
}

#[test]
fn heating_minus_cooling_is_base_minus_mean() {
    for (lo, hi) in [(-12.0_f64, -2.0), (4.0, 16.0), (20.0, 30.0), (8.0, 8.0)] {
        for base in [-5.0, 10.0, 25.0] {
            let h = hdd_single_sine(lo, hi, base).unwrap();
            let c = cdd_single_sine(lo, hi, base).unwrap();
            let want = base - (0.5 * lo + 0.5 * hi);
            let tol = 8.0 * f64::EPSILON * (lo.abs() + hi.abs() + base.abs());
            assert!((h - c - want).abs() <= tol);
        }
    }
}

#[test]
fn outside_and_at_endpoints_equal_mean_method() {
    for (lo, hi) in [(-12.0_f64, -2.0), (4.0, 16.0), (20.0, 30.0), (8.0, 8.0)] {
        for base in [lo - 10.0, lo, hi, hi + 10.0] {
            assert_eq!(hdd_single_sine(lo, hi, base), hdd_mean(lo, hi, base));
            assert_eq!(cdd_single_sine(lo, hi, base), cdd_mean(lo, hi, base));
        }
    }
}

#[test]
fn repeated_minimum_matches_single_within_two_ulp() {
    for (lo, hi) in [(-12.0_f64, -2.0), (4.0, 16.0), (20.0, 30.0), (8.0, 8.0)] {
        for base in [lo - 1.0, lo, 0.5 * lo + 0.5 * hi, hi, hi + 1.0] {
            let pairs = [
                (
                    hdd_single_sine(lo, hi, base),
                    hdd_double_sine(lo, hi, lo, base),
                ),
                (
                    cdd_single_sine(lo, hi, base),
                    cdd_double_sine(lo, hi, lo, base),
                ),
            ];
            for (single, double) in pairs {
                let s = single.unwrap();
                let d = double.unwrap();
                assert!(s >= 0.0 && d >= 0.0);
                assert!(s.to_bits().abs_diff(d.to_bits()) <= 2);
            }
        }
    }
}

#[test]
fn f32_agrees_with_f64_at_same_inputs() {
    for (lo, hi, base) in [
        (-12.0_f32, -2.0, -5.0),
        (4.0, 16.0, 10.0),
        (20.0, 30.0, 25.0),
    ] {
        let (l, h, b) = (f64::from(lo), f64::from(hi), f64::from(base));
        let pairs = [
            (hdd_single_sine(lo, hi, base), hdd_single_sine(l, h, b)),
            (cdd_single_sine(lo, hi, base), cdd_single_sine(l, h, b)),
            (
                hdd_double_sine(lo, hi, lo + 1.0, base),
                hdd_double_sine(l, h, l + 1.0, b),
            ),
            (
                cdd_double_sine(lo, hi, lo + 1.0, base),
                cdd_double_sine(l, h, l + 1.0, b),
            ),
        ];
        let tol = 16.0 * f64::from(f32::EPSILON) * (l.abs() + h.abs() + b.abs());
        for (narrow, wide) in pairs {
            assert!((f64::from(narrow.unwrap()) - wide.unwrap()).abs() <= tol);
        }
    }
}

#[test]
fn invalid_inputs_report_first_argument_in_order() {
    for single in [hdd_single_sine::<f64>, cdd_single_sine::<f64>] {
        for (lo, hi, base, name) in [
            (f64::NAN, f64::NAN, f64::NAN, "t_min"),
            (2.0, 1.0, f64::NAN, "t_max"),
            (1.0, 2.0, f64::NAN, "base"),
        ] {
            assert!(
                matches!(single(lo, hi, base), Err(Error::InvalidInput { name: n, .. }) if n == name)
            );
        }
    }
    for double in [hdd_double_sine::<f64>, cdd_double_sine::<f64>] {
        for (lo, hi, next, base, name) in [
            (f64::NAN, f64::NAN, f64::NAN, f64::NAN, "t_min"),
            (2.0, 1.0, f64::NAN, f64::NAN, "t_max"),
            (1.0, 2.0, 3.0, f64::NAN, "t_min_next"),
            (1.0, 2.0, f64::NAN, f64::NAN, "t_min_next"),
            (1.0, 2.0, 1.0, f64::NAN, "base"),
        ] {
            assert!(
                matches!(double(lo, hi, next, base), Err(Error::InvalidInput { name: n, .. }) if n == name)
            );
        }
    }
}
