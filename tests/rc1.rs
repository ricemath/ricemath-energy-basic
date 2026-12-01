//! Tests of the one-node model 1R1C (seed): the replay of every fixture row with the routes O
//! and X, and properties of the exact step.

mod common;

use ricemath_energy_basic::rc1::{rc1_heat_for_setpoint, rc1_steady, rc1_step, rc1_time_constant};
use ricemath_energy_basic::{Error, Float};

fn counts(r: &common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.x_rows)
}

fn replay_all<T: Float>() -> [(usize, usize, usize); 4] {
    [
        counts(&common::replay::<T, _>("rc1_time_constant", |_, a, _| {
            rc1_time_constant(a[0], a[1])
        })),
        counts(&common::replay::<T, _>("rc1_steady", |_, a, _| {
            rc1_steady(a[0], a[1], a[2])
        })),
        counts(&common::replay::<T, _>("rc1_step", |_, a, _| {
            rc1_step(a[0], a[1], a[2], a[3], a[4], a[5])
        })),
        counts(&common::replay::<T, _>(
            "rc1_heat_for_setpoint",
            |_, a, _| rc1_heat_for_setpoint(a[0], a[1], a[2], a[3], a[4], a[5]),
        )),
    ]
}

/// Rows, error rows and route X rows of the four functions (f64 file).
const COUNTS_F64: [(usize, usize, usize); 4] =
    [(18, 8, 10), (28, 10, 18), (116, 20, 96), (54, 21, 0)];
/// The same for the f32 file.
const COUNTS_F32: [(usize, usize, usize); 4] =
    [(18, 9, 9), (28, 10, 18), (116, 20, 96), (54, 22, 0)];

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS_F32);
}

/// Route P: two steps of `dt` equal one step of `2 dt` (constant inputs).
#[test]
fn two_steps_equal_one_double_step() {
    for (r, c, dt) in [
        (0.01_f64, 1e6, 600.0),
        (0.005, 1e7, 3600.0),
        (1.0, 1.0, 1e-3),
    ] {
        for (t0, to, q) in [(20.0, -5.0, 0.0), (15.0, 10.0, 1500.0)] {
            let half = rc1_step(r, c, dt, t0, to, q).unwrap();
            let two = rc1_step(r, c, dt, half, to, q).unwrap();
            let one = rc1_step(r, c, 2.0 * dt, t0, to, q).unwrap();
            let scale = t0.abs() + to.abs() + (r * q).abs();
            assert!(
                (two - one).abs() <= 16.0 * f64::EPSILON * scale,
                "{r} {c} {dt}"
            );
        }
    }
}

/// Route P: the set-temperature heat makes the step end at the set temperature, and the
/// steady temperature is a fixed point of the step.
#[test]
fn setpoint_and_steady_state() {
    for (r, c, dt) in [(0.01_f64, 1e6, 600.0), (0.005, 1e7, 60.0)] {
        let q = rc1_heat_for_setpoint(r, c, dt, 16.0, -3.0, 21.0).unwrap();
        let t1 = rc1_step(r, c, dt, 16.0, -3.0, q).unwrap();
        assert!((t1 - 21.0).abs() <= 1e-10, "{r} {c} {dt}");
        let ss = rc1_steady(r, -3.0, 800.0).unwrap();
        let t = rc1_step(r, c, dt, ss, -3.0, 800.0).unwrap();
        assert!((t - ss).abs() <= 4.0 * f64::EPSILON * 8.0);
    }
    assert_eq!(rc1_step(0.01_f32, 1e6, 0.0, 12.5, 0.0, 9.0).unwrap(), 12.5);
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for (r, c, dt) in [(0.01_f32, 1e6_f32, 600.0_f32), (0.005, 1e7, 3600.0)] {
        let (r6, c6, d6) = (f64::from(r), f64::from(c), f64::from(dt));
        let a = rc1_step(r, c, dt, 20.0, -5.0, 1000.0).unwrap();
        let b = rc1_step(r6, c6, d6, 20.0, -5.0, 1000.0).unwrap();
        assert!((f64::from(a) - b).abs() <= 16.0 * f64::from(f32::EPSILON) * 30.0);
        let a = rc1_time_constant(r, c).unwrap();
        let b = rc1_time_constant(r6, c6).unwrap();
        assert!((f64::from(a) - b).abs() <= 2.0 * f64::from(f32::EPSILON) * b);
    }
}

/// The input checks come first, in the order of the arguments.
#[test]
fn inputs_are_checked_in_order() {
    assert!(matches!(
        rc1_step(-1.0_f64, f64::NAN, -1.0, f64::NAN, 0.0, 0.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        rc1_step(1.0_f32, 1.0, 1.0, f32::NAN, f32::NAN, 0.0),
        Err(Error::InvalidInput { name: "t0", .. })
    ));
    assert!(matches!(
        rc1_heat_for_setpoint(1.0_f64, 1.0, 1.0, 0.0, 0.0, f64::INFINITY),
        Err(Error::InvalidInput { name: "t_set", .. })
    ));
    assert!(matches!(
        rc1_steady(1e30_f32, 0.0, 1e30),
        Err(Error::NoValue { .. })
    ));
}
