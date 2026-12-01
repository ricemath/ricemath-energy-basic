//! Tests for two-node slice simulation.
use ricemath_energy_basic::rc2::{two_node_simulate, two_node_step};
use ricemath_energy_basic::{Error, TwoNode};

fn net() -> TwoNode<f64> {
    TwoNode { c_air: 4.0, c_mass: 9.0, g_air_out: 1.0, g_air_mass: 0.5, g_mass_out: 0.25 }
}

#[test]
fn one_step_and_repeated_step_match() {
    let n = net();
    let tout = [3.0, 3.0];
    let qa = [1.0, 1.0];
    let qm = [0.5, 0.5];
    let mut out = [[0.0; 2]; 2];
    two_node_simulate(&n, 0.5, [10.0, -4.0], &tout, &qa, &qm, &mut out).unwrap();
    assert_eq!(out[0], two_node_step(&n, 0.5, [10.0, -4.0], tout[0], qa[0], qm[0]).unwrap());
    assert_eq!(out[1], two_node_step(&n, 0.5, out[0], tout[1], qa[1], qm[1]).unwrap());
}

#[test]
fn errors_checked_before_output() {
    let mut out = [[7.0, 8.0]; 2];
    assert!(matches!(two_node_simulate(&net(), 0.5, [0.0, 0.0], &[1.0], &[1.0, 1.0], &[1.0, 1.0], &mut out), Err(Error::InvalidInput { name: "t_out", .. })));
    assert_eq!(out, [[7.0, 8.0]; 2]);
    assert!(matches!(two_node_simulate(&net(), 0.5, [0.0, 0.0], &[1.0, 1.0], &[1.0], &[1.0, 1.0], &mut out), Err(Error::InvalidInput { name: "q_air", .. })));
    assert!(matches!(two_node_simulate(&net(), 0.5, [0.0, 0.0], &[1.0, 1.0], &[1.0, 1.0], &[1.0, 1.0], &mut out[..1]), Err(Error::InvalidInput { name: "out", .. })));
}
