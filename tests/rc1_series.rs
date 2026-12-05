//! Tests for 1R1C simulation over input slices.

use ricemath_energy_basic::Error;
use ricemath_energy_basic::rc1::{rc1_heat_for_setpoints, rc1_simulate, rc1_steady, rc1_step};

fn replay<T: Float>(
    text: &str,
    f: impl Fn(&str, &[T], &[T], &[T], &mut [T]) -> Result<(), Error>,
) -> usize {
    let mut count = 0;
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("function"))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let function = fields[0];
        let args: Vec<T> = fields[1]
            .split(';')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let mut lists = fields[2].split('|');
        let t_out: Vec<T> = lists
            .next()
            .unwrap()
            .split(';')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let second: Vec<T> = lists
            .next()
            .unwrap()
            .split(';')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let mut out = vec![T::ZERO; t_out.len()];
        f(function, &args, &t_out, &second, &mut out).unwrap();
        let o: T = T::from_f64(fields[3].parse().unwrap());
        let scale: T = T::from_f64(fields[4].parse().unwrap());
        let k: T = T::from_f64(fields[5].parse().unwrap());
        let got = *out.last().unwrap();
        let bound = k * T::EPSILON * scale;
        if fields[6] != "-" {
            let x = T::from_f64(fields[6].parse().unwrap());
            assert!(
                (got - x).abs() <= bound + (x - o).abs(),
                "{function}: route X mismatch"
            );
        }
        assert!(
            (got - o).abs() <= bound,
            "{function}: {got:?} vs {o:?}, bound {bound:?}"
        );
        count += 1;
    }
    count
}

use ricemath_energy_basic::Float;

#[test]
fn oracle_replay_f64() {
    let n = replay::<f64>(
        include_str!("data/rc1_series.tsv"),
        |function, a, t, s, out| {
            if function == "rc1_simulate" {
                rc1_simulate(a[0], a[1], a[2], a[3], t, s, out)
            } else {
                rc1_heat_for_setpoints(a[0], a[1], a[2], a[3], t, s, out)
            }
        },
    );
    assert_eq!(n, 32);
}

#[test]
fn oracle_replay_f32() {
    let n = replay::<f32>(
        include_str!("data/rc1_series_f32.tsv"),
        |function, a, t, s, out| {
            if function == "rc1_simulate" {
                rc1_simulate(a[0], a[1], a[2], a[3], t, s, out)
            } else {
                rc1_heat_for_setpoints(a[0], a[1], a[2], a[3], t, s, out)
            }
        },
    );
    assert_eq!(n, 32);
}

#[test]
fn route_p_and_errors() {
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
    rc1_simulate(
        1.0,
        10.0,
        1000.0,
        0.0,
        &[5.0, 5.0],
        &[0.0, 0.0],
        &mut converged,
    )
    .unwrap();
    assert_eq!(converged[1], rc1_steady(1.0, 5.0, 0.0).unwrap());
    assert!(matches!(
        rc1_simulate(1.0, 1.0, 1.0, 0.0, &[], &[], &mut out),
        Err(Error::InvalidInput { name: "t_out", .. })
    ));
    assert!(matches!(
        rc1_simulate(1.0, 1.0, 1.0, 0.0, &[1.0], &[], &mut out),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        rc1_heat_for_setpoints(1.0, 1.0, 1.0, 0.0, &[1.0], &[], &mut out),
        Err(Error::InvalidInput { name: "t_set", .. })
    ));
}
