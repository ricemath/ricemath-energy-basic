//! Replay and property tests for balance-point temperature and degree-day energy.

mod common;

use ricemath_energy_basic::balance::{balance_point, degree_day_energy, ua_from_energy};
use ricemath_energy_basic::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("balance_point", |_, a, _| balance_point(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (46, 10, 36));
    let r = common::replay::<T, _>("degree_day_energy", |_, a, _| {
        degree_day_energy(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (37, 10, 27));
    let r = common::replay::<T, _>("ua_from_energy", |_, a, _| ua_from_energy(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (29, 11, 18));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

fn inverse_and_zero_properties<T: Float>() {
    for (ua, dd, eff) in [
        (0.0, 1.0, 1.0),
        (125.0, 1800.0, 0.85),
        (0.125, 0.75, 1.25),
        (10000.0, 0.001, 0.3),
    ] {
        let (ua, dd, eff) = (T::from_f64(ua), T::from_f64(dd), T::from_f64(eff));
        let energy = degree_day_energy(ua, dd, eff).unwrap();
        let recovered = ua_from_energy(energy, dd, eff).unwrap();
        assert!((recovered - ua).abs() <= T::from_f64(4.0) * T::EPSILON * ua);
        assert_eq!(degree_day_energy(ua, T::ZERO, eff).unwrap(), T::ZERO);
    }
    for t in [-40.0, 0.0, 21.5, 100.0] {
        let t = T::from_f64(t);
        assert_eq!(balance_point(t, T::ZERO, T::from_f64(125.0)), Ok(t));
    }
}

/// Route P: energy and its inverse agree; zero days and zero gains give exact identities.
#[test]
fn inverse_and_zero_identities() {
    inverse_and_zero_properties::<f64>();
    inverse_and_zero_properties::<f32>();
}

/// Route P: all three f32 functions agree with f64 at the same representable inputs.
#[test]
fn f32_agrees_with_f64() {
    for (a, b, c) in [
        (21.5_f32, 3.25, 0.85),
        (0.125, 0.75, 1.25),
        (10000.0, 0.001, 0.3),
        (0.0, 1.0, 1.0),
    ] {
        let (aa, bb, cc) = (f64::from(a), f64::from(b), f64::from(c));
        for (got, want) in [
            (
                balance_point(a, b, c).unwrap(),
                balance_point(aa, bb, cc).unwrap(),
            ),
            (
                degree_day_energy(a, b, c).unwrap(),
                degree_day_energy(aa, bb, cc).unwrap(),
            ),
            (
                ua_from_energy(a, b, c).unwrap(),
                ua_from_energy(aa, bb, cc).unwrap(),
            ),
        ] {
            assert!((f64::from(got) - want).abs() <= 8.0 * f64::from(f32::EPSILON) * want.abs());
        }
    }
}

fn invalid_inputs<T: Float>() {
    for result in [
        degree_day_energy(T::ONE, T::ONE, T::ZERO),
        ua_from_energy(T::ONE, T::ONE, T::ZERO),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput {
                name: "efficiency",
                ..
            })
        ));
    }
    assert!(matches!(
        balance_point(T::ONE, T::ZERO, T::ZERO),
        Err(Error::InvalidInput { name: "ua", .. })
    ));
    assert!(matches!(
        balance_point(T::NAN, T::NAN, T::ZERO),
        Err(Error::InvalidInput { name: "t_set", .. })
    ));
    assert!(matches!(
        balance_point(T::ONE, T::NAN, T::ZERO),
        Err(Error::InvalidInput { name: "gains", .. })
    ));
    assert!(matches!(
        degree_day_energy(-T::ONE, -T::ONE, T::ZERO),
        Err(Error::InvalidInput { name: "ua", .. })
    ));
    assert!(matches!(
        degree_day_energy(T::ONE, -T::ONE, T::ZERO),
        Err(Error::InvalidInput {
            name: "degree_days",
            ..
        })
    ));
    assert!(matches!(
        ua_from_energy(-T::ONE, T::ZERO, T::ZERO),
        Err(Error::InvalidInput { name: "energy", .. })
    ));
    assert!(matches!(
        ua_from_energy(T::ONE, T::ZERO, T::ZERO),
        Err(Error::InvalidInput {
            name: "degree_days",
            ..
        })
    ));
}

#[test]
fn invalid_inputs_are_named_in_argument_order() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
}

fn overflow<T: Float>() {
    for result in [
        balance_point(T::MAX, -T::MAX, T::HALF),
        degree_day_energy(T::MAX, T::ONE, T::ONE),
        ua_from_energy(T::MAX, T::ONE, T::TWO),
    ] {
        assert!(matches!(result, Err(Error::NoValue { .. })));
    }
}

#[test]
fn nonfinite_results_give_no_value() {
    overflow::<f64>();
    overflow::<f32>();
}
