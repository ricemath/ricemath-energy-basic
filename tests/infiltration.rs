//! Replay and property tests for infiltration flows and air changes per hour.

mod common;

use ricemath_energy_basic::infiltration::{
    air_changes_per_hour, enhanced_flow, sherman_grimsrud_flow,
};
use ricemath_energy_basic::{Error, Float};

fn replay_all<T: Float>() {
    let r = common::replay::<T, _>("sherman_grimsrud_flow", |_, a, _| {
        sherman_grimsrud_flow(a[0], a[1], a[2], a[3], a[4])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (207, 15, 192));
    let r = common::replay::<T, _>("enhanced_flow", |_, a, _| {
        enhanced_flow(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (165, 21, 0));
    let r = common::replay::<T, _>("air_changes_per_hour", |_, a, _| {
        air_changes_per_hour(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (15, 7, 8));
}

#[test]
fn replay_f64() {
    replay_all::<f64>();
}

#[test]
fn replay_f32() {
    replay_all::<f32>();
}

// Positive f32 values promoted to f64 have 29 trailing zero significand bits.
fn within_two_ulps<T: Float>(got: T, want: T) {
    let distance = got.to_f64().to_bits().abs_diff(want.to_f64().to_bits());
    assert!(distance <= 2 * (1_u64 << (53 - T::MANTISSA_DIGITS)));
}

fn flow_properties<T: Float>() {
    for dt in [0.0, 0.125, 3.5, 17.0, 144.0] {
        let dt = T::from_f64(dt);
        let ela = T::from_f64(1.25);
        let c_stack = T::from_f64(0.375);
        let wind = T::from_f64(2.5);
        let c_wind = T::from_f64(0.625);
        let q = sherman_grimsrud_flow(ela, dt, wind, c_stack, c_wind).unwrap();
        assert_eq!(
            sherman_grimsrud_flow(ela, -dt, wind, c_stack, c_wind),
            Ok(q)
        );
        within_two_ulps(
            sherman_grimsrud_flow(ela, dt, wind, c_stack, T::ZERO).unwrap(),
            ela * (c_stack * dt.abs()).sqrt(),
        );
        let enhanced = enhanced_flow(ela, T::HALF, -dt, wind, c_stack, T::ZERO, T::ONE).unwrap();
        let expected = ela * c_stack * dt.abs().sqrt();
        assert!((enhanced - expected).abs() <= T::from_f64(4.0) * T::EPSILON * expected);
        within_two_ulps(
            sherman_grimsrud_flow(T::TWO * ela, dt, wind, c_stack, c_wind).unwrap(),
            T::TWO * q,
        );
        let enhanced = enhanced_flow(ela, T::HALF, dt, wind, c_stack, c_wind, T::HALF).unwrap();
        within_two_ulps(
            enhanced_flow(T::TWO * ela, T::HALF, dt, wind, c_stack, c_wind, T::HALF).unwrap(),
            T::TWO * enhanced,
        );
    }
    for volume in [0.125, 1.0, 375.0, 10000.0] {
        let volume = T::from_f64(volume);
        within_two_ulps(
            air_changes_per_hour(volume / T::from_f64(3600.0), volume).unwrap(),
            T::ONE,
        );
        assert_eq!(air_changes_per_hour(T::ZERO, volume), Ok(T::ZERO));
    }
}

#[test]
fn sign_stack_scaling_and_air_change_identities() {
    flow_properties::<f64>();
    flow_properties::<f32>();
}

#[test]
fn f32_agrees_with_f64() {
    for dt in [-31.25_f32, 0.0, 0.125, 17.5] {
        for wind in [0.0_f32, 0.25, 7.5] {
            for n in [0.25_f32, 0.5, 1.0] {
                for (got, want) in [
                    (
                        sherman_grimsrud_flow(1.25, dt, wind, 0.375, 0.625).unwrap(),
                        sherman_grimsrud_flow(1.25, f64::from(dt), f64::from(wind), 0.375, 0.625)
                            .unwrap(),
                    ),
                    (
                        enhanced_flow(1.25, n, dt, wind, 0.375, 0.625, 0.5).unwrap(),
                        enhanced_flow(
                            1.25,
                            f64::from(n),
                            f64::from(dt),
                            f64::from(wind),
                            0.375,
                            0.625,
                            0.5,
                        )
                        .unwrap(),
                    ),
                    (
                        air_changes_per_hour(wind, 375.0).unwrap(),
                        air_changes_per_hour(f64::from(wind), 375.0).unwrap(),
                    ),
                ] {
                    assert!(
                        (f64::from(got) - want).abs()
                            <= 16.0 * f64::from(f32::EPSILON) * want.abs()
                    );
                }
            }
        }
    }
}

fn invalid_inputs<T: Float>() {
    assert!(matches!(
        enhanced_flow(
            T::ONE,
            T::from_f64(1.5),
            T::NAN,
            T::ZERO,
            T::ONE,
            T::ONE,
            T::ONE
        ),
        Err(Error::InvalidInput {
            name: "n",
            reason: "must be greater than 0 and at most 1"
        })
    ));
    assert!(matches!(
        enhanced_flow(-T::ONE, T::ZERO, T::NAN, T::ZERO, T::ONE, T::ONE, T::ONE),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        sherman_grimsrud_flow(T::ONE, T::NAN, -T::ONE, T::ZERO, T::ZERO),
        Err(Error::InvalidInput { name: "dt", .. })
    ));
    assert!(matches!(
        air_changes_per_hour(T::ONE, T::ZERO),
        Err(Error::InvalidInput { name: "volume", .. })
    ));
    assert!(matches!(
        air_changes_per_hour(-T::ONE, T::ZERO),
        Err(Error::InvalidInput { name: "flow", .. })
    ));
    for result in [
        sherman_grimsrud_flow(T::MAX, T::TWO, T::ZERO, T::TWO, T::ZERO),
        enhanced_flow(T::MAX, T::ONE, T::TWO, T::ZERO, T::ONE, T::ZERO, T::ONE),
        air_changes_per_hour(T::MAX, T::ONE),
    ] {
        assert!(matches!(result, Err(Error::NoValue { .. })));
    }
}

#[test]
fn input_order_and_overflow_errors() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
}
