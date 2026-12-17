//! Given/When/Then: the N-node network functions agree with the mpmath values of
//! `tools/oracle/gen_x24.py` (`tests/data/rc_network.tsv`).
use ricemath_energy_basic::rc_network::{
    RcNetwork, rc_network_steady, rc_network_step_cn, rc_network_step_exact,
    rc_network_time_constants,
};
use ricemath_energy_basic::{Error, Float, TwoNode, two_node_step};

fn array<T: Float, const N: usize>(field: &str) -> [T; N] {
    let values: Vec<T> = field
        .split(';')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect();
    assert_eq!(values.len(), N);
    core::array::from_fn(|i| values[i])
}

fn check<T: Float, const N: usize>(kind: &str, key: &str, want: &str, tol: f64) {
    let f: Vec<_> = key.split('|').collect();
    let g: Vec<&str> = f[2].split(';').collect();
    let net = RcNetwork::<T, N> {
        capacitance: array(f[0]),
        g_out: array(f[1]),
        g: core::array::from_fn(|i| array(&g[i * N..(i + 1) * N].join(";"))),
    };
    let heat: [T; N] = array(f[3]);
    let t_out = array::<T, 1>(f[4])[0];
    let state: [T; N] = array(f[5]);
    let dt = array::<T, 1>(f[6])[0];
    let got = match kind {
        "exact" => rc_network_step_exact(&net, dt, &state, t_out, &heat),
        "cn" => rc_network_step_cn(&net, dt, &state, t_out, &heat),
        "steady" => rc_network_steady(&net, t_out, &heat),
        _ => rc_network_time_constants(&net),
    }
    .unwrap();
    for (got, want) in got.into_iter().zip(array::<T, N>(want)) {
        let (got, want) = (got.to_f64(), want.to_f64());
        assert!(
            (got - want).abs() <= tol * want.abs().max(1.0),
            "{kind} {got} != {want}: {key}"
        );
    }
}

fn replay<T: Float>(tol: f64) {
    let mut rows = 0;
    for line in include_str!("data/rc_network.tsv").lines().skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        match f[2].split('|').next().unwrap().split(';').count() {
            3 => check::<T, 3>(f[0], f[2], f[3], tol),
            4 => check::<T, 4>(f[0], f[2], f[3], tol),
            _ => check::<T, 5>(f[0], f[2], f[3], tol),
        }
        rows += 1;
    }
    assert_eq!(rows, 14);
}

#[test]
fn replay_f64() {
    replay::<f64>(1e-11);
}

#[test]
fn replay_f32() {
    replay::<f32>(2e-3);
}

#[test]
fn two_nodes_equal_the_two_node_model() {
    let two = TwoNode {
        c_air: 1e6_f64,
        c_mass: 1e7,
        g_air_out: 100.0,
        g_air_mass: 500.0,
        g_mass_out: 20.0,
    };
    let net = RcNetwork {
        capacitance: [1e6, 1e7],
        g_out: [100.0, 20.0],
        g: [[0.0, 500.0], [500.0, 0.0]],
    };
    let a = two_node_step(&two, 7200.0, [20.0, 12.0], -5.0, 900.0, 50.0).unwrap();
    let b = rc_network_step_exact(&net, 7200.0, &[20.0, 12.0], -5.0, &[900.0, 50.0]).unwrap();
    assert!((a[0] - b[0]).abs() < 1e-10 && (a[1] - b[1]).abs() < 1e-10);
}

#[test]
fn bad_networks_are_refused() {
    let good = RcNetwork {
        capacitance: [1.0_f64, 1.0],
        g_out: [1.0, 0.0],
        g: [[0.0, 1.0], [1.0, 0.0]],
    };
    let named = |net: RcNetwork<f64, 2>, want: &str| {
        let got = rc_network_steady(&net, 0.0, &[0.0; 2]);
        assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == want));
    };
    named(
        RcNetwork {
            capacitance: [0.0, 1.0],
            ..good
        },
        "capacitance",
    );
    named(
        RcNetwork {
            g_out: [-1.0, 0.0],
            ..good
        },
        "g_out",
    );
    named(
        RcNetwork {
            g: [[0.0, 1.0], [2.0, 0.0]],
            ..good
        },
        "g",
    );
    named(
        RcNetwork {
            g: [[1.0, 1.0], [1.0, 0.0]],
            ..good
        },
        "g",
    );
    let floating = RcNetwork {
        g: [[0.0; 2]; 2],
        ..good
    };
    assert!(matches!(
        rc_network_steady(&floating, 0.0, &[0.0; 2]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        rc_network_time_constants(&floating),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        rc_network_step_cn(&good, -1.0, &[0.0; 2], 0.0, &[0.0; 2]),
        Err(Error::InvalidInput { name: "dt", .. })
    ));
    let empty = RcNetwork::<f64, 0> {
        capacitance: [],
        g_out: [],
        g: [],
    };
    assert!(matches!(
        rc_network_steady(&empty, 0.0, &[]),
        Err(Error::InvalidInput { name: "net", .. })
    ));
}
