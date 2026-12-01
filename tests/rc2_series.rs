//! Tests for two-node slice simulation.
use ricemath_energy_basic::rc2::{two_node_simulate, two_node_steady, two_node_step};
use ricemath_energy_basic::{Error, Float, TwoNode};

fn replay<T: Float>(text: &str) {
    let mut rows = 0usize;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 9);
        let args: Vec<T> = fields[2]
            .split(';')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let lists: Vec<Vec<T>> = fields[3]
            .split('|')
            .map(|part| {
                part.split(';')
                    .map(|v| T::from_f64(v.parse().unwrap()))
                    .collect()
            })
            .collect();
        let net = TwoNode {
            c_air: args[0],
            c_mass: args[1],
            g_air_out: args[2],
            g_air_mass: args[3],
            g_mass_out: args[4],
        };
        let mut output = vec![[T::ZERO; 2]; lists[0].len()];
        let result = two_node_simulate(
            &net,
            args[5],
            [args[6], args[7]],
            &lists[0],
            &lists[1],
            &lists[2],
            &mut output,
        );
        if fields[4] != "-" {
            match fields[4] {
                "InvalidInput:dt" => assert!(matches!(
                    result,
                    Err(Error::InvalidInput { name: "dt", .. })
                )),
                "InvalidInput:t_out" => assert!(matches!(
                    result,
                    Err(Error::InvalidInput { name: "t_out", .. })
                )),
                "NoValue" => assert!(matches!(result, Err(Error::NoValue { .. }))),
                error => panic!("unknown fixture error: {error}"),
            }
            rows += 1;
            continue;
        }
        result.unwrap();
        let node = usize::from(fields[1] == "mass");
        let got = output[lists[0].len() - 1][node].to_f64();
        let oracle: f64 = fields[5].parse().unwrap();
        let scale: f64 = fields[6].parse().unwrap();
        let k: f64 = fields[7].parse().unwrap();
        assert!(
            (got - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
            "{line}"
        );
        let route_x: f64 = fields[8].parse().unwrap();
        let x_tolerance = if T::EPSILON.to_f64() > 1e-10 {
            2e-5
        } else {
            2e-8
        };
        assert!(
            (got - route_x).abs() <= x_tolerance * route_x.abs().max(1.0),
            "route X mismatch: {line}"
        );
        rows += 1;
    }
    assert_eq!(rows, 3513, "unexpected oracle fixture row count");
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/rc2_series.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/rc2_series_f32.tsv"));
}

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
