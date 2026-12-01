//! Tests of the power law of a leaky envelope: replay of every fixture row and route P.

mod common;

use ricemath_energy_basic::power_law::{
    leakage_area, power_law_flow, stack_pressure, superpose_flows, wind_pressure,
};
use ricemath_energy_basic::{Error, Float};

fn counts(r: &common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.x_rows)
}

fn replay_all<T: Float>() -> [(usize, usize, usize); 5] {
    [
        counts(&common::replay::<T, _>("stack_pressure", |_, a, _| {
            stack_pressure(a[0], a[1], a[2], a[3], a[4])
        })),
        counts(&common::replay::<T, _>("wind_pressure", |_, a, _| {
            wind_pressure(a[0], a[1], a[2])
        })),
        counts(&common::replay::<T, _>("power_law_flow", |_, a, _| {
            power_law_flow(a[0], a[1], a[2])
        })),
        counts(&common::replay::<T, _>("leakage_area", |_, a, _| {
            leakage_area(a[0], a[1], a[2], a[3], a[4])
        })),
        counts(&common::replay::<T, _>("superpose_flows", |_, a, _| {
            superpose_flows(a[0], a[1], a[2], a[3])
        })),
    ]
}

/// Rows, error rows and route X rows. The f64 and f32 fixtures share these counts.
const COUNTS: [(usize, usize, usize); 5] = [
    (43, 19, 24),
    (28, 10, 18),
    (45, 9, 36),
    (54, 18, 36),
    (67, 13, 0),
];

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// Route P: the flow is odd in `dp`, including a zero coefficient and a zero pressure.
#[test]
fn flow_is_odd_in_dp() {
    for (c, n, dp) in [
        (0.1_f64, 0.65, 4.0),
        (0.01, 0.5, 50.0),
        (1.0, 1.0, 1e-6),
        (0.0, 0.5, 10.0),
        (2.0, 0.75, 0.0),
        (3.0, 0.5, -4.0),
    ] {
        let pos = power_law_flow(c, n, dp).unwrap();
        let neg = power_law_flow(c, n, -dp).unwrap();
        assert_eq!(neg, -pos, "{c} {n} {dp}");
    }
    for (c, n, dp) in [(0.25_f32, 0.5, 4.0), (0.0, 1.0, -8.0), (1.5, 0.75, 0.0)] {
        let pos = power_law_flow(c, n, dp).unwrap();
        let neg = power_law_flow(c, n, -dp).unwrap();
        assert_eq!(neg, -pos, "{c} {n} {dp}");
    }
}

/// Route P: `superpose_flows(q, 0, n, b)` is `q` within `4 eps q`, for three exponents.
#[test]
fn superpose_with_zero_wind_is_stack() {
    for n in [0.5_f64, 0.75, 1.0] {
        for q in [0.0, 0.01, 0.25, 2.0, 100.0] {
            for b in [-0.5, 0.0, 0.5] {
                let y = superpose_flows(q, 0.0, n, b).unwrap();
                let tol = 4.0 * f64::EPSILON * q;
                assert!((y - q).abs() <= tol, "n={n} q={q} b={b} y={y}");
            }
        }
    }
    for n in [0.5_f32, 0.75, 1.0] {
        for q in [0.0, 0.25, 3.0] {
            for b in [-0.25, 0.0, 0.5] {
                let y = superpose_flows(q, 0.0, n, b).unwrap();
                let tol = 4.0 * f32::EPSILON * q;
                assert!((y - q).abs() <= tol, "f32 n={n} q={q} b={b} y={y}");
            }
        }
    }
}

/// Route P: the stack pressure is 0 when the temperatures are equal. A negative height
/// keeps its sign.
#[test]
fn stack_pressure_zero_when_temperatures_match() {
    for (rho, g, h, t) in [
        (1.0_f64, 2.0, 4.0, 300.0),
        (1.25, 9.5, -3.5, 280.0),
        (1.0, 9.5, 0.0, 250.0),
    ] {
        assert_eq!(stack_pressure(rho, g, h, t, t).unwrap(), 0.0);
    }
    assert_eq!(
        stack_pressure(1.0_f32, 2.0, -4.0, 200.0, 200.0).unwrap(),
        0.0
    );
    // 1 * 1 * -4 * (200 - 100) / 200 = -2.
    assert_eq!(
        stack_pressure(1.0_f64, 1.0, -4.0, 200.0, 100.0).unwrap(),
        -2.0
    );
    // 0.5 * 2 * -0.5 * 2^2 = -2.
    assert_eq!(wind_pressure(2.0_f64, -0.5, 2.0).unwrap(), -2.0);
}

/// Route P: with `n = 0.5` and `cd = 1`, the area is `c sqrt(rho / 2)` within 4 eps.
#[test]
fn leakage_area_half_exponent_is_orifice() {
    for (c, dp, rho) in [
        (2.0_f64, 4.0, 2.0),
        (1.0, 16.0, 8.0),
        (0.25, 4.0, 1.0),
        (0.0, 10.0, 1.25),
        (0.5, 50.0, 1.0),
        (0.1, 4.0, 1.2),
    ] {
        let got = leakage_area(c, 0.5, dp, rho, 1.0).unwrap();
        let want = c * (rho / 2.0).sqrt();
        let tol = 4.0 * f64::EPSILON * want.abs();
        assert!(
            (got - want).abs() <= tol,
            "{c} {dp} {rho}: got {got} want {want}"
        );
    }
    for (c, dp, rho) in [
        (2.0_f32, 4.0, 2.0),
        (0.25, 16.0, 8.0),
        (0.0, 4.0, 1.0),
        (0.5, 9.0, 2.0),
    ] {
        let got = leakage_area(c, 0.5, dp, rho, 1.0).unwrap();
        let want = c * (rho / 2.0).sqrt();
        let tol = 4.0 * f32::EPSILON * want.abs();
        assert!(
            (got - want).abs() <= tol,
            "f32 {c} {dp} {rho}: got {got} want {want}"
        );
    }
}

fn agrees(narrow: f32, wide: f64) {
    let tol = 16.0 * f64::from(f32::EPSILON) * wide.abs();
    let diff = (f64::from(narrow) - wide).abs();
    assert!(
        diff <= tol,
        "f32 {narrow} f64 {wide} diff {diff:e} tol {tol:e}"
    );
}

/// Route P: each f32 result is within 16 f32 eps, relative, of the f64 result.
#[test]
fn f32_agrees_with_f64() {
    let (rho, g, h, ti, to) = (1.25_f32, 9.5, -3.5, 300.0, 280.0);
    agrees(
        stack_pressure(rho, g, h, ti, to).unwrap(),
        stack_pressure(
            f64::from(rho),
            f64::from(g),
            f64::from(h),
            f64::from(ti),
            f64::from(to),
        )
        .unwrap(),
    );
    agrees(
        stack_pressure(1.0_f32, 2.0, 4.0, 293.0, 293.0).unwrap(),
        stack_pressure(1.0_f64, 2.0, 4.0, 293.0, 293.0).unwrap(),
    );
    let (rho, cp, speed) = (1.25_f32, -0.5, 4.0);
    agrees(
        wind_pressure(rho, cp, speed).unwrap(),
        wind_pressure(f64::from(rho), f64::from(cp), f64::from(speed)).unwrap(),
    );
    agrees(
        wind_pressure(1.5_f32, 0.25, 0.0).unwrap(),
        wind_pressure(1.5_f64, 0.25, 0.0).unwrap(),
    );
    for (c, n, dp) in [
        (0.25_f32, 0.5, 4.0),
        (1.0, 0.75, -8.0),
        (0.0, 1.0, 3.0),
        (2.0, 1.0, 0.0),
    ] {
        agrees(
            power_law_flow(c, n, dp).unwrap(),
            power_law_flow(f64::from(c), f64::from(n), f64::from(dp)).unwrap(),
        );
    }
    for (c, n, dp, rho, cd) in [
        (0.25_f32, 0.5, 4.0, 2.0, 1.0),
        (0.5, 0.75, 16.0, 1.25, 0.5),
        (0.0, 1.0, 10.0, 1.0, 1.0),
    ] {
        agrees(
            leakage_area(c, n, dp, rho, cd).unwrap(),
            leakage_area(
                f64::from(c),
                f64::from(n),
                f64::from(dp),
                f64::from(rho),
                f64::from(cd),
            )
            .unwrap(),
        );
    }
    for (qs, qw, n, b) in [
        (0.25_f32, 0.0, 0.5, -0.25),
        (0.25, 0.5, 0.75, 0.0),
        (1.0, 0.25, 1.0, 0.5),
        (0.0, 0.0, 0.5, -0.5),
    ] {
        agrees(
            superpose_flows(qs, qw, n, b).unwrap(),
            superpose_flows(f64::from(qs), f64::from(qw), f64::from(n), f64::from(b)).unwrap(),
        );
    }
}

/// Route P: a negative superposition sum is [`Error::NoValue`]; `n = 0` is named `"n"`.
#[test]
fn negative_sum_and_bad_exponent() {
    assert!(matches!(
        superpose_flows(0.01_f64, 0.01, 1.0, -3.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        superpose_flows(0.01_f32, 0.01, 1.0, -3.0),
        Err(Error::NoValue { .. })
    ));
    for n in [0.0_f64, f64::NAN] {
        assert!(matches!(
            power_law_flow(0.1, n, 4.0),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            leakage_area(0.1, n, 4.0, 1.2, 1.0),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            superpose_flows(0.01, 0.02, n, 0.0),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
    assert!(matches!(
        power_law_flow(0.1_f64, 1.5, 4.0),
        Err(Error::InvalidInput {
            name: "n",
            reason: "must be greater than 0 and at most 1",
        })
    ));
    assert!(matches!(
        power_law_flow(0.1_f32, 0.0, 4.0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
}

/// The first failing argument, in signature order, is the name of the error.
#[test]
fn inputs_are_checked_in_order() {
    assert!(matches!(
        stack_pressure(f64::NAN, f64::NAN, f64::NAN, f64::NAN, f64::NAN),
        Err(Error::InvalidInput {
            name: "rho_out",
            ..
        })
    ));
    assert!(matches!(
        stack_pressure(1.0_f64, 9.0, 1.0, f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "t_in", .. })
    ));
    assert!(matches!(
        stack_pressure(1.0_f32, 1.0, f32::INFINITY, 300.0, 280.0),
        Err(Error::InvalidInput { name: "height", .. })
    ));
    assert!(matches!(
        wind_pressure(-1.0_f64, f64::NAN, -1.0),
        Err(Error::InvalidInput { name: "rho", .. })
    ));
    assert!(matches!(
        wind_pressure(1.2_f64, 0.5, -0.1),
        Err(Error::InvalidInput { name: "speed", .. })
    ));
    assert!(matches!(
        power_law_flow(-1.0_f64, 0.0, f64::NAN),
        Err(Error::InvalidInput { name: "c", .. })
    ));
}

/// Later arguments are named only when the earlier ones are valid. Overflow is `NoValue`.
#[test]
fn later_inputs_and_overflow() {
    assert!(matches!(
        power_law_flow(1.0_f64, 0.65, f64::INFINITY),
        Err(Error::InvalidInput { name: "dp", .. })
    ));
    assert!(matches!(
        leakage_area(-0.1_f32, 0.0, 0.0, f32::NAN, 0.0),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        leakage_area(0.1_f64, 0.5, 4.0, 1.2, 0.0),
        Err(Error::InvalidInput { name: "cd", .. })
    ));
    assert!(matches!(
        superpose_flows(-0.01_f64, -0.01, 0.0, f64::NAN),
        Err(Error::InvalidInput {
            name: "q_stack",
            ..
        })
    ));
    assert!(matches!(
        superpose_flows(0.01_f64, 0.01, 0.5, f64::NAN),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        stack_pressure(f32::MAX, f32::MAX, f32::MAX, 2.0, 1.0),
        Err(Error::NoValue { .. })
    ));
}
