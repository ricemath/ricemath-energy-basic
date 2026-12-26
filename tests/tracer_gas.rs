//! Tests for the air change rate from a tracer gas test.

use std::fs;
use std::path::PathBuf;

use ricemath_energy_basic::infiltration::{
    ach_from_constant_injection, ach_from_decay, ach_from_decay_series,
};
use ricemath_energy_basic::{Error, Float};

/// Replays the rows of one function; an argument field is `;`-separated, a list is `,`-separated.
fn replay<T: Float>(function: &str, f: impl Fn(&[Vec<T>]) -> Result<T, Error>) -> usize {
    let suffix = if T::MANTISSA_DIGITS == 53 { "" } else { "_f32" };
    let path: PathBuf = [
        std::env::var("CARGO_MANIFEST_DIR").unwrap().as_str(),
        "tests",
        "data",
        &format!("tracer_gas{suffix}.tsv"),
    ]
    .iter()
    .collect();
    let text = fs::read_to_string(path).unwrap();
    let eps = if T::MANTISSA_DIGITS == 53 {
        f64::EPSILON
    } else {
        f64::from(f32::EPSILON)
    };
    let mut count = 0;
    for row in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = row.split('\t').collect();
        if fields[0] != function {
            continue;
        }
        count += 1;
        let a: Vec<Vec<T>> = fields[1]
            .split(';')
            .map(|list| {
                list.split(',')
                    .map(|x| T::from_f64(x.parse().unwrap()))
                    .collect()
            })
            .collect();
        match fields[2] {
            "ok" => {
                let got = f(&a).unwrap().to_f64();
                let o: f64 = fields[3].parse().unwrap();
                let k: f64 = fields[4].parse().unwrap();
                let scale: f64 = fields[5].parse().unwrap();
                let x: f64 = fields[6].parse().unwrap();
                assert!(
                    (got - o).abs() <= k * eps * scale,
                    "{function}: {got} != {o}"
                );
                assert!(
                    (got - x).abs() <= k * eps * scale + (x - o).abs(),
                    "route X {function}"
                );
            }
            "NoValue" => assert!(matches!(f(&a), Err(Error::NoValue { .. }))),
            expected => {
                let name = expected.strip_prefix("InvalidInput:").unwrap();
                assert!(
                    matches!(f(&a), Err(Error::InvalidInput { name: actual, .. }) if actual == name),
                    "{function}: {row}"
                );
            }
        }
    }
    assert!(count > 0, "no fixture rows for {function}");
    count
}

fn run<T: Float>() {
    assert!(
        replay::<T>("ach_from_decay", |a| ach_from_decay(
            a[0][0], a[1][0], a[2][0], a[3][0]
        )) >= 20
    );
    assert!(
        replay::<T>("ach_from_decay_series", |a| ach_from_decay_series(
            &a[0], &a[1], a[2][0]
        )) >= 15
    );
    assert!(
        replay::<T>("ach_from_constant_injection", |a| {
            ach_from_constant_injection(a[0][0], a[1][0], a[2][0], a[3][0])
        }) >= 10
    );
}

#[test]
fn fixture_routes_f64() {
    run::<f64>();
}

#[test]
fn fixture_routes_f32() {
    run::<f32>();
}

#[test]
fn route_p_exact_decay_gives_the_rate_back() {
    let (a, rate, c_out) = (900.0_f64, 0.75, 400.0);
    let at = |t: f64| c_out + a * (-rate * t).exp();
    let two = ach_from_decay(at(0.0), at(2.0), c_out, 2.0).unwrap();
    assert!((two - rate).abs() < 1e-12);
    let times = [0.0, 0.5, 1.0, 1.5, 2.5, 3.0];
    let conc = times.map(at);
    let fit = ach_from_decay_series(&times, &conc, c_out).unwrap();
    assert!((fit - rate).abs() < 1e-12);
}

#[test]
fn route_p_two_point_series_equals_two_point_decay() {
    let (c0, c1, c_out, dt) = (1000.0_f64, 640.0, 420.0, 1.5);
    let pair = ach_from_decay(c0, c1, c_out, dt).unwrap();
    let series = ach_from_decay_series(&[0.0, dt], &[c0, c1], c_out).unwrap();
    assert!((pair - series).abs() <= 1e-14 * pair.abs());
}

#[test]
fn route_p_decay_is_additive_over_equal_steps() {
    let (c0, c1, c2, c_out, dt) = (1500.0_f64, 900.0, 600.0, 400.0, 0.5);
    let first = ach_from_decay(c0, c1, c_out, dt).unwrap();
    let second = ach_from_decay(c1, c2, c_out, dt).unwrap();
    let whole = ach_from_decay(c0, c2, c_out, 2.0 * dt).unwrap();
    assert!((first + second - 2.0 * whole).abs() < 1e-12);
}

#[test]
fn rising_series_gives_a_negative_rate() {
    let rate = ach_from_decay_series(&[0.0_f64, 1.0], &[500.0, 800.0], 400.0).unwrap();
    assert!(rate < 0.0);
}

#[test]
fn series_input_errors_by_name() {
    let bad = |t: &[f64], c: &[f64]| ach_from_decay_series(t, c, 400.0);
    assert!(matches!(
        bad(&[0.0], &[900.0]),
        Err(Error::InvalidInput { name: "times", .. })
    ));
    assert!(matches!(
        bad(&[0.0, 1.0], &[900.0]),
        Err(Error::InvalidInput { name: "conc", .. })
    ));
    assert!(matches!(
        bad(&[1.0, 1.0], &[900.0, 800.0]),
        Err(Error::InvalidInput { name: "times", .. })
    ));
}
