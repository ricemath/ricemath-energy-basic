//! Tests of the two-node network: fixture replay (routes O and X) and route P.

mod common;

use ricemath_energy_basic::rc1::rc1_step;
use ricemath_energy_basic::rc2::{two_node_steady, two_node_step, two_node_time_constants};
use ricemath_energy_basic::{Error, Float, TwoNode};

/// `air` and `long` are output 0; `mass` and `short` are output 1.
fn component(variant: &str) -> usize {
    usize::from(matches!(variant, "mass" | "short"))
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
        let y = two_node_steady(&node_from(a), a[5], a[6], a[7])?;
        Ok(y[component(variant)])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (124, 28, 96));
    let r = common::replay::<T, _>("two_node_time_constants", |variant, a, _| {
        let y = two_node_time_constants(&node_from(a))?;
        Ok(y[component(variant)])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (31, 19, 12));
    let r = common::replay::<T, _>("two_node_step", |variant, a, _| {
        let y = two_node_step(&node_from(a), a[5], [a[6], a[7]], a[8], a[9], a[10])?;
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

fn node<T: Float>(c_air: T, c_mass: T, g_air_out: T, g_air_mass: T, g_mass_out: T) -> TwoNode<T> {
    TwoNode {
        c_air,
        c_mass,
        g_air_out,
        g_air_mass,
        g_mass_out,
    }
}

fn within(got: [f64; 2], expect: [f64; 2], bound: f64) {
    assert!(
        (got[0] - expect[0]).abs() <= bound && (got[1] - expect[1]).abs() <= bound,
        "{got:?} {expect:?} {bound}"
    );
}

/// Route P: `dt = 0` gives the state exactly.
#[test]
fn dt_zero_keeps_the_state() {
    for n in [
        node(1e6, 1e7, 100.0, 500.0, 20.0),
        node(1e3, 1e9, 50.0, 1000.0, 5.0),
    ] {
        let state = [20.0, -5.0];
        assert_eq!(
            two_node_step(&n, 0.0, state, 10.0, 1000.0, 300.0).unwrap(),
            state
        );
    }
}

/// Route P: a step of `1e9` reaches the steady state within `1e-9`, for 2 networks.
#[test]
fn long_step_reaches_steady_state() {
    for n in [
        node(1e6, 1e7, 100.0, 500.0, 0.0),
        node(1e3, 1e9, 50.0, 1000.0, 5.0),
    ] {
        let steady = two_node_steady(&n, -5.0, 1000.0, 300.0).unwrap();
        let got = two_node_step(&n, 1e9, [20.0, 15.0], -5.0, 1000.0, 300.0).unwrap();
        within(got, steady, 1e-9);
    }
}

/// Route P: two steps of `dt` equal one step of `2 dt`, for 3 networks.
#[test]
fn two_steps_equal_one_double_step() {
    let state = [20.0, 15.0];
    let t_out = -5.0;
    let bound = 64.0 * f64::EPSILON * (state[0].abs() + state[1].abs() + t_out.abs() + 1.0);
    for n in [
        node(1e6, 1e6, 100.0, 0.0, 100.0),
        node(1e6, 1e6, 100.0, 1e-6, 100.0),
        node(1e6, 1e7, 100.0, 500.0, 0.0),
    ] {
        let mid = two_node_step(&n, 600.0, state, t_out, 1000.0, 300.0).unwrap();
        let two = two_node_step(&n, 600.0, mid, t_out, 1000.0, 300.0).unwrap();
        let one = two_node_step(&n, 1200.0, state, t_out, 1000.0, 300.0).unwrap();
        within(two, one, bound);
    }
}

/// Route P: `g_air_mass = 0` makes the air node match `rc1_step` (`r = 1 / g_air_out`).
#[test]
fn decoupled_air_matches_rc1() {
    for (c_air, c_mass, gao, gmo, dt, t_air, t_mass, t_out, q_air, q_mass) in [
        (
            1e6, 1e6, 100.0, 100.0, 600.0, 20.0, 40.0, -5.0, 1000.0, 200.0,
        ),
        (2e5, 3e5, 40.0, 80.0, 3600.0, 18.0, 12.0, 3.0, 500.0, -100.0),
    ] {
        let n = node(c_air, c_mass, gao, 0.0, gmo);
        let air = two_node_step(&n, dt, [t_air, t_mass], t_out, q_air, q_mass).unwrap()[0];
        let rc = rc1_step(1.0 / gao, c_air, dt, t_air, t_out, q_air).unwrap();
        let scale = t_air.abs() + t_out.abs() + (q_air / gao).abs() + 1.0;
        assert!(
            (air - rc).abs() <= 64.0 * f64::EPSILON * scale,
            "{air} {rc}"
        );
    }
}

fn widen(n: TwoNode<f32>) -> TwoNode<f64> {
    TwoNode {
        c_air: f64::from(n.c_air),
        c_mass: f64::from(n.c_mass),
        g_air_out: f64::from(n.g_air_out),
        g_air_mass: f64::from(n.g_air_mass),
        g_mass_out: f64::from(n.g_mass_out),
    }
}

/// Route P: `f32` agrees with `f64` within `1e-4` absolute, for 2 networks.
#[test]
fn f32_agrees_with_f64() {
    for narrow in [
        node(4.0_f32, 9.0, 1.0, 0.5, 0.25),
        node(1.0, 1.0, 2.0, 0.0, 2.0),
    ] {
        let wide = widen(narrow);
        within(
            two_node_steady(&wide, -5.0, 2.0, 0.5).unwrap(),
            two_node_steady(&narrow, -5.0, 2.0, 0.5)
                .unwrap()
                .map(f64::from),
            1e-4,
        );
        within(
            two_node_time_constants(&wide).unwrap(),
            two_node_time_constants(&narrow).unwrap().map(f64::from),
            1e-4,
        );
        within(
            two_node_step(&wide, 0.5, [10.0, -4.0], 2.0, 1.0, -0.5).unwrap(),
            two_node_step(&narrow, 0.5, [10.0, -4.0], 2.0, 1.0, -0.5)
                .unwrap()
                .map(f64::from),
            1e-4,
        );
    }
}

fn assert_invalid(err: Result<[f64; 2], Error>, name: &str) {
    assert!(matches!(err, Err(Error::InvalidInput { name: got, .. }) if got == name));
}

/// Route P: no path outside, a zero mass capacity, and a NaN state (after `dt`).
#[test]
fn route_p_errors() {
    let isolated = node(1e6, 1e7, 0.0, 500.0, 0.0);
    for err in [
        two_node_steady(&isolated, 10.0, 0.0, 0.0),
        two_node_time_constants(&isolated),
        two_node_step(&isolated, 60.0, [20.0, 15.0], 0.0, 0.0, 0.0),
    ] {
        assert!(matches!(err, Err(Error::NoValue { .. })));
    }
    let zero_mass = node(1e6, 0.0, 100.0, 500.0, 0.0);
    assert_invalid(two_node_steady(&zero_mass, 10.0, 0.0, 0.0), "c_mass");
    assert_invalid(two_node_time_constants(&zero_mass), "c_mass");
    assert_invalid(
        two_node_step(&zero_mass, 60.0, [20.0, 15.0], 0.0, 0.0, 0.0),
        "c_mass",
    );
    let base = node(1e6, 1e7, 100.0, 500.0, 0.0);
    assert_invalid(
        two_node_step(&base, 60.0, [f64::NAN, 15.0], 0.0, 0.0, 0.0),
        "state",
    );
    assert_invalid(
        two_node_step(&base, 60.0, [20.0, f64::NAN], 0.0, 0.0, 0.0),
        "state",
    );
    assert_invalid(
        two_node_step(
            &base,
            -1.0,
            [f64::NAN, f64::NAN],
            f64::NAN,
            f64::NAN,
            f64::NAN,
        ),
        "dt",
    );
}
