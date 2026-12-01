//! Tests of the two-node thermal network: replay of every fixture row (routes O and X) and
//! properties of the exact step (route P).

mod common;

use ricemath_energy_basic::rc1::rc1_step;
use ricemath_energy_basic::rc2::{two_node_steady, two_node_step, two_node_time_constants};
use ricemath_energy_basic::{Error, Float, TwoNode};

/// `air` and `long` are output 0; `mass` and `short` are output 1.
fn component(variant: &str) -> usize {
    match variant {
        "air" | "long" => 0,
        _ => 1,
    }
}

fn node_from<T: Float>(a: &[T]) -> TwoNode<T> {
    TwoNode {
        c_air: a[0],
        c_mass: a[1],
        g_air_out: a[2],
        g_air_mass: a[3],
        g_mass_out: a[4],
    }
}

fn replay_type<T: Float>() {
    let r = common::replay::<T, _>("two_node_steady", |variant, a, _| {
        let net = node_from(a);
        let y = two_node_steady(&net, a[5], a[6], a[7])?;
        Ok(y[component(variant)])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (124, 28, 96));

    let r = common::replay::<T, _>("two_node_time_constants", |variant, a, _| {
        let net = node_from(a);
        let y = two_node_time_constants(&net)?;
        Ok(y[component(variant)])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (31, 19, 12));

    let r = common::replay::<T, _>("two_node_step", |variant, a, _| {
        let net = node_from(a);
        let y = two_node_step(&net, a[5], [a[6], a[7]], a[8], a[9], a[10])?;
        Ok(y[component(variant)])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (277, 37, 240));
}

#[test]
fn replay_f64() {
    replay_type::<f64>();
}

#[test]
fn replay_f32() {
    replay_type::<f32>();
}

fn net(c_air: f64, c_mass: f64, g_air_out: f64, g_air_mass: f64, g_mass_out: f64) -> TwoNode<f64> {
    TwoNode {
        c_air,
        c_mass,
        g_air_out,
        g_air_mass,
        g_mass_out,
    }
}

/// Route P: `dt = 0` gives the state exactly.
#[test]
fn dt_zero_keeps_the_state() {
    for n in [
        net(1e6, 1e7, 100.0, 500.0, 20.0),
        net(1e3, 1e9, 50.0, 1000.0, 5.0),
    ] {
        let state = [20.0, -5.0];
        let got = two_node_step(&n, 0.0, state, 10.0, 1000.0, 300.0).unwrap();
        assert_eq!(got, state);
    }
}

/// Route P: a step of `1e9` reaches the steady state within `1e-9`, for 2 networks.
#[test]
fn long_step_reaches_steady_state() {
    for n in [
        net(1e6, 1e7, 100.0, 500.0, 0.0),
        net(1e3, 1e9, 50.0, 1000.0, 5.0),
    ] {
        let steady = two_node_steady(&n, -5.0, 1000.0, 300.0).unwrap();
        let got = two_node_step(&n, 1e9, [20.0, 15.0], -5.0, 1000.0, 300.0).unwrap();
        assert!((got[0] - steady[0]).abs() <= 1e-9, "{got:?} {steady:?}");
        assert!((got[1] - steady[1]).abs() <= 1e-9, "{got:?} {steady:?}");
    }
}

/// Route P: two steps of `dt` equal one step of `2 dt`, for 3 networks.
#[test]
fn two_steps_equal_one_double_step() {
    let state = [20.0, 15.0];
    let t_out = -5.0;
    let scale = state[0].abs() + state[1].abs() + t_out.abs() + 1.0;
    let bound = 64.0 * f64::EPSILON * scale;
    for n in [
        net(1e6, 1e6, 100.0, 0.0, 100.0),
        net(1e6, 1e6, 100.0, 1e-6, 100.0),
        net(1e6, 1e7, 100.0, 500.0, 0.0),
    ] {
        let mid = two_node_step(&n, 600.0, state, t_out, 1000.0, 300.0).unwrap();
        let two = two_node_step(&n, 600.0, mid, t_out, 1000.0, 300.0).unwrap();
        let one = two_node_step(&n, 1200.0, state, t_out, 1000.0, 300.0).unwrap();
        assert!((two[0] - one[0]).abs() <= bound, "{two:?} {one:?}");
        assert!((two[1] - one[1]).abs() <= bound, "{two:?} {one:?}");
    }
}

/// Route P: with `g_air_mass = 0` the air node matches `rc1_step` (`r = 1 / g_air_out`).
#[test]
fn decoupled_air_matches_rc1() {
    for (c_air, c_mass, g_air_out, g_mass_out, dt, t_air, t_mass, t_out, q_air, q_mass) in [
        (
            1e6, 1e6, 100.0, 100.0, 600.0, 20.0, 40.0, -5.0, 1000.0, 200.0,
        ),
        (2e5, 3e5, 40.0, 80.0, 3600.0, 18.0, 12.0, 3.0, 500.0, -100.0),
    ] {
        let n = net(c_air, c_mass, g_air_out, 0.0, g_mass_out);
        let air = two_node_step(&n, dt, [t_air, t_mass], t_out, q_air, q_mass).unwrap()[0];
        let rc = rc1_step(1.0 / g_air_out, c_air, dt, t_air, t_out, q_air).unwrap();
        let scale = t_air.abs() + t_out.abs() + (q_air / g_air_out).abs() + 1.0;
        assert!(
            (air - rc).abs() <= 64.0 * f64::EPSILON * scale,
            "{air} {rc}"
        );
    }
}

/// Route P: `f32` agrees with `f64` within `1e-4` absolute, for 2 networks.
#[test]
fn f32_agrees_with_f64() {
    let doubles = [net(4.0, 9.0, 1.0, 0.5, 0.25), net(1.0, 1.0, 2.0, 0.0, 2.0)];
    let floats = [
        TwoNode {
            c_air: 4.0_f32,
            c_mass: 9.0,
            g_air_out: 1.0,
            g_air_mass: 0.5,
            g_mass_out: 0.25,
        },
        TwoNode {
            c_air: 1.0_f32,
            c_mass: 1.0,
            g_air_out: 2.0,
            g_air_mass: 0.0,
            g_mass_out: 2.0,
        },
    ];
    for (wide, narrow) in doubles.into_iter().zip(floats) {
        let a = two_node_steady(&narrow, -5.0, 2.0, 0.5).unwrap();
        let b = two_node_steady(&wide, -5.0, 2.0, 0.5).unwrap();
        assert!((b[0] - f64::from(a[0])).abs() <= 1e-4);
        assert!((b[1] - f64::from(a[1])).abs() <= 1e-4);
        let a = two_node_time_constants(&narrow).unwrap();
        let b = two_node_time_constants(&wide).unwrap();
        assert!((b[0] - f64::from(a[0])).abs() <= 1e-4);
        assert!((b[1] - f64::from(a[1])).abs() <= 1e-4);
        let a = two_node_step(&narrow, 0.5, [10.0, -4.0], 2.0, 1.0, -0.5).unwrap();
        let b = two_node_step(&wide, 0.5, [10.0, -4.0], 2.0, 1.0, -0.5).unwrap();
        assert!((b[0] - f64::from(a[0])).abs() <= 1e-4);
        assert!((b[1] - f64::from(a[1])).abs() <= 1e-4);
    }
}

/// Route P: no path to the outside, a zero mass capacity, and a NaN state.
#[test]
fn route_p_errors() {
    let isolated = net(1e6, 1e7, 0.0, 500.0, 0.0);
    assert!(matches!(
        two_node_steady(&isolated, 10.0, 0.0, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        two_node_time_constants(&isolated),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        two_node_step(&isolated, 60.0, [20.0, 15.0], 0.0, 0.0, 0.0),
        Err(Error::NoValue { .. })
    ));
    let zero_mass = net(1e6, 0.0, 100.0, 500.0, 0.0);
    assert!(matches!(
        two_node_steady(&zero_mass, 10.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "c_mass", .. })
    ));
    assert!(matches!(
        two_node_time_constants(&zero_mass),
        Err(Error::InvalidInput { name: "c_mass", .. })
    ));
    assert!(matches!(
        two_node_step(&zero_mass, 60.0, [20.0, 15.0], 0.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "c_mass", .. })
    ));
    let base = net(1e6, 1e7, 100.0, 500.0, 0.0);
    assert!(matches!(
        two_node_step(&base, 60.0, [f64::NAN, 15.0], 0.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "state", .. })
    ));
    assert!(matches!(
        two_node_step(&base, 60.0, [20.0, f64::NAN], 0.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "state", .. })
    ));
    assert!(matches!(
        two_node_step(
            &base,
            -1.0,
            [f64::NAN, f64::NAN],
            f64::NAN,
            f64::NAN,
            f64::NAN
        ),
        Err(Error::InvalidInput { name: "dt", .. })
    ));
}
