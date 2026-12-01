//! Tests of the daily degree days (seed): the replay of every fixture row with the routes O
//! and X, and properties of the mean and the Met Office methods.

mod common;

use ricemath_energy_basic::daily::{cdd_mean, cdd_met_office, hdd_mean, hdd_met_office};
use ricemath_energy_basic::{Error, Float};

fn counts(r: &common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.x_rows)
}

fn replay_all<T: Float>() -> [(usize, usize, usize); 4] {
    [
        counts(&common::replay::<T, _>("hdd_mean", |_, a, _| {
            hdd_mean(a[0], a[1], a[2])
        })),
        counts(&common::replay::<T, _>("cdd_mean", |_, a, _| {
            cdd_mean(a[0], a[1], a[2])
        })),
        counts(&common::replay::<T, _>("hdd_met_office", |_, a, _| {
            hdd_met_office(a[0], a[1], a[2])
        })),
        counts(&common::replay::<T, _>("cdd_met_office", |_, a, _| {
            cdd_met_office(a[0], a[1], a[2])
        })),
    ]
}

/// Rows, error rows and route X rows of the four functions (f64 file).
const COUNTS_F64: [(usize, usize, usize); 4] =
    [(78, 10, 68), (78, 10, 68), (78, 10, 0), (78, 10, 0)];
/// The same for the f32 file.
const COUNTS_F32: [(usize, usize, usize); 4] =
    [(78, 11, 67), (78, 10, 68), (78, 11, 0), (78, 10, 0)];

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS_F32);
}

/// Route P: for every day, heating minus cooling is the base minus the mean, in both methods.
#[test]
fn heating_minus_cooling_is_base_minus_mean() {
    for (lo, hi) in [
        (-12.0_f64, -1.0),
        (2.0, 21.0),
        (12.0, 19.0),
        (15.0, 29.0),
        (17.0, 40.0),
    ] {
        for b in [0.0, 15.5, 18.0, 23.0] {
            let m = 0.5 * lo + 0.5 * hi;
            let tol = 4.0 * f64::EPSILON * (lo.abs() + hi.abs() + b.abs());
            let d1 = hdd_mean(lo, hi, b).unwrap() - cdd_mean(lo, hi, b).unwrap();
            let d2 = hdd_met_office(lo, hi, b).unwrap() - cdd_met_office(lo, hi, b).unwrap();
            assert!((d1 - (b - m)).abs() <= tol, "{lo} {hi} {b}");
            assert!((d2 - (b - m)).abs() <= tol, "{lo} {hi} {b}");
        }
    }
}

/// Route P: the four cases of the Met Office method join without a jump.
#[test]
fn met_office_cases_join() {
    let (lo, hi) = (4.0_f64, 22.0);
    for b in [lo, hi, 0.5 * lo + 0.5 * hi] {
        for f in [hdd_met_office::<f64>, cdd_met_office::<f64>] {
            let below = f(lo, hi, b - 1e-9).unwrap();
            let above = f(lo, hi, b + 1e-9).unwrap();
            assert!((below - above).abs() < 1e-8, "b={b}");
        }
    }
}

/// Route P: the Met Office value is never below the mean-method value for heating when the
/// base is inside the day, and both agree when the base is outside it.
#[test]
fn met_office_against_mean() {
    let (lo, hi) = (5.0_f64, 25.0);
    for b in [0.0, 5.0, 25.0, 30.0] {
        assert_eq!(hdd_met_office(lo, hi, b), hdd_mean(lo, hi, b));
        assert_eq!(cdd_met_office(lo, hi, b), cdd_mean(lo, hi, b));
    }
    for b in [8.0, 15.0, 22.0] {
        assert!(hdd_met_office(lo, hi, b).unwrap() >= hdd_mean(lo, hi, b).unwrap());
    }
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for (lo, hi, b) in [
        (-3.5_f32, 9.25, 15.5),
        (10.0, 18.0, 15.5),
        (14.0, 30.0, 18.0),
    ] {
        let (l, h, bb) = (f64::from(lo), f64::from(hi), f64::from(b));
        let pairs = [
            (
                hdd_met_office(lo, hi, b).unwrap(),
                hdd_met_office(l, h, bb).unwrap(),
            ),
            (
                cdd_met_office(lo, hi, b).unwrap(),
                cdd_met_office(l, h, bb).unwrap(),
            ),
            (hdd_mean(lo, hi, b).unwrap(), hdd_mean(l, h, bb).unwrap()),
        ];
        for (a, w) in pairs {
            let tol = 8.0 * f64::from(f32::EPSILON) * (l.abs() + h.abs() + bb.abs());
            assert!((f64::from(a) - w).abs() <= tol);
        }
    }
}

/// The input checks come first, in the order of the arguments.
#[test]
fn inputs_are_checked_in_order() {
    assert!(matches!(
        hdd_mean(f64::NAN, f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "t_min", .. })
    ));
    assert!(matches!(
        cdd_mean(1.0_f32, f32::INFINITY, f32::NAN),
        Err(Error::InvalidInput { name: "t_max", .. })
    ));
    assert!(matches!(
        hdd_met_office(3.0_f64, 2.0, f64::NAN),
        Err(Error::InvalidInput { name: "t_max", .. })
    ));
}
