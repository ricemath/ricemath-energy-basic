//! Tests for two-node slice simulation.
use ricemath_energy_basic::rc2::{two_node_simulate, two_node_steady, two_node_step};
use ricemath_energy_basic::{Error, TwoNode};

#[test]
fn constant_inputs_approach_steady_and_steps_match() {
    let net = TwoNode {
        c_air: 4.0_f64,
        c_mass: 9.0,
        g_air_out: 1.0,
        g_air_mass: 0.5,
        g_mass_out: 0.25,
    };
    let tout = [3.0; 128];
    let qa = [1.0; 128];
    let qm = [0.5; 128];
    let mut out = [[0.0; 2]; 128];
    two_node_simulate(&net, 100.0, [10.0, -4.0], &tout, &qa, &qm, &mut out).unwrap();
    let first = two_node_step(&net, 100.0, [10.0, -4.0], tout[0], qa[0], qm[0]).unwrap();
    assert_eq!(out[0], first);
    assert_eq!(
        out[1],
        two_node_step(&net, 100.0, out[0], tout[1], qa[1], qm[1]).unwrap()
    );
    let steady = two_node_steady(&net, 3.0, 1.0, 0.5).unwrap();
    assert!((out[127][0] - steady[0]).abs() < 1e-9);
    assert!((out[127][1] - steady[1]).abs() < 1e-9);
}

#[test]
fn validates_lengths_values_and_output_atomically() {
    let net = TwoNode {
        c_air: 4.0_f64,
        c_mass: 9.0,
        g_air_out: 1.0,
        g_air_mass: 0.5,
        g_mass_out: 0.25,
    };
    let mut out = [[7.0, 8.0]; 2];
    assert!(matches!(
        two_node_simulate(&net, 0.5, [0.0, 0.0], &[1.0], &[1.0, 1.0], &[1.0], &mut out),
        Err(Error::InvalidInput { name: "q_air", .. })
    ));
    assert_eq!(out, [[7.0, 8.0]; 2]);
    assert!(matches!(
        two_node_simulate(
            &net,
            0.5,
            [0.0, 0.0],
            &[1.0, f64::NAN],
            &[1.0, 1.0],
            &[1.0, 1.0],
            &mut out
        ),
        Err(Error::InvalidInput { name: "t_out", .. })
    ));
    assert!(matches!(
        two_node_simulate(
            &net,
            0.5,
            [0.0, 0.0],
            &[1.0, 1.0],
            &[1.0, 1.0],
            &[1.0, 1.0],
            &mut out[..1]
        ),
        Err(Error::InvalidInput { name: "out", .. })
    ));
}
