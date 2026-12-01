//! Tests for 1R1C simulation over slices.

use ricemath_energy_basic::rc1::{rc1_heat_for_setpoints, rc1_simulate, rc1_step, rc1_steady};
use ricemath_energy_basic::Error;

#[test]
fn series_fixture_replay_placeholder() {
    // Replaced with generated fixture replay after fixture format is established.
    let mut out = [0.0_f64; 2];
    assert!(rc1_simulate(1.0, 3600.0, 600.0, 20.0, &[0.0, 0.0], &[0.0, 0.0], &mut out).is_ok());
}

#[test]
fn route_p_step_equivalence_and_setpoints() {
    let (r, c, dt, t0) = (0.01_f64, 1e6, 600.0, 15.0);
    let tout = [0.0, 2.0, -1.0];
    let q = [100.0, 80.0, 20.0];
    let mut out = [0.0; 3];
    rc1_simulate(r, c, dt, t0, &tout, &q, &mut out).unwrap();
    let mut t = t0;
    for k in 0..3 {
        t = rc1_step(r, c, dt, t, tout[k], q[k]).unwrap();
        assert_eq!(out[k], t);
    }

    let set = [20.0, 18.0, 19.0];
    let mut heat = [0.0; 3];
    rc1_heat_for_setpoints(r, c, dt, t0, &tout, &set, &mut heat).unwrap();
    let mut reached = [0.0; 3];
    rc1_simulate(r, c, dt, t0, &tout, &heat, &mut reached).unwrap();
    for (got, want) in reached.iter().zip(set) {
        assert!((got - want).abs() < 1e-12);
    }
    let mut converged = [0.0; 2];
    rc1_simulate(1.0, 10.0, 1000.0, 0.0, &[5.0, 5.0], &[0.0, 0.0], &mut converged).unwrap();
    assert_eq!(converged[1], rc1_steady(1.0, 5.0, 0.0).unwrap());
}

#[test]
fn invalid_inputs_and_lengths() {
    let mut out = [0.0_f64; 2];
    assert!(matches!(rc1_simulate(1.0, 1.0, 1.0, 0.0, &[], &[], &mut out), Err(Error::InvalidInput { name: "t_out", .. })));
    assert!(matches!(rc1_simulate(1.0, 1.0, 1.0, 0.0, &[1.0], &[], &mut out), Err(Error::InvalidInput { name: "q", .. })));
    assert!(matches!(rc1_simulate(1.0, 1.0, 1.0, 0.0, &[1.0, 2.0], &[0.0, 0.0], &mut out[..1]), Err(Error::InvalidInput { name: "out", .. })));
    assert!(matches!(rc1_simulate(1.0, 1.0, 1.0, 0.0, &[1.0, f64::NAN], &[0.0, 0.0], &mut out), Err(Error::InvalidInput { name: "t_out", .. })));
    assert!(matches!(rc1_heat_for_setpoints(1.0, 1.0, 1.0, 0.0, &[1.0], &[], &mut out), Err(Error::InvalidInput { name: "t_set", .. })));
}
