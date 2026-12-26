//! Tests for wind speed profiles and wind pressure at height.

use std::fs;
use std::path::PathBuf;

use ricemath_energy_basic::power_law::{
    wind_pressure_at_height, wind_speed_log_law, wind_speed_power_law, wind_speed_site,
};
use ricemath_energy_basic::{Error, Float};

fn replay<T: Float>(function: &str, f: impl Fn(&[T]) -> Result<T, Error>) -> usize {
    let suffix = if T::MANTISSA_DIGITS == 53 { "" } else { "_f32" };
    let path: PathBuf = [
        std::env::var("CARGO_MANIFEST_DIR").unwrap().as_str(),
        "tests",
        "data",
        &format!("wind_profile{suffix}.tsv"),
    ]
    .iter()
    .collect();
    let text = fs::read_to_string(path).unwrap();
    let mut count = 0;
    for row in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = row.split('\t').collect();
        if fields[0] != function {
            continue;
        }
        count += 1;
        let a: Vec<T> = fields[1]
            .split(';')
            .map(|x| T::from_f64(x.parse().unwrap()))
            .collect();
        match fields[2] {
            "ok" => {
                let got = f(&a).unwrap().to_f64();
                let o: f64 = fields[3].parse().unwrap();
                let k: f64 = fields[4].parse().unwrap();
                let scale: f64 = fields[5].parse().unwrap();
                let x: f64 = fields[6].parse().unwrap();
                let eps = if T::MANTISSA_DIGITS == 53 {
                    f64::EPSILON
                } else {
                    f64::from(f32::EPSILON)
                };
                assert!(
                    (got - o).abs() <= k * eps * scale,
                    "{function}: {got} != {o}"
                );
                assert!(
                    (got - x).abs() <= k * eps * scale + (x - o).abs(),
                    "route X {function}"
                );
            }
            expected if expected.starts_with("InvalidInput:") => {
                let name = expected.trim_start_matches("InvalidInput:");
                assert!(
                    matches!(f(&a), Err(Error::InvalidInput { name: actual, .. }) if actual == name)
                );
            }
            _ => assert!(matches!(f(&a), Err(Error::NoValue { .. }))),
        }
    }
    assert!(count > 0, "no fixture rows for {function}");
    count
}

#[test]
fn fixture_routes_f64() {
    assert!(
        replay::<f64>("wind_speed_power_law", |a| wind_speed_power_law(
            a[0], a[1], a[2], a[3]
        )) >= 24
    );
    assert!(
        replay::<f64>("wind_speed_log_law", |a| wind_speed_log_law(
            a[0], a[1], a[2], a[3]
        )) >= 24
    );
    assert!(
        replay::<f64>("wind_speed_site", |a| wind_speed_site(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6]
        )) >= 24
    );
    assert!(
        replay::<f64>("wind_pressure_at_height", |a| wind_pressure_at_height(
            a[0], a[1], a[2], a[3], a[4], a[5]
        )) >= 24
    );
}

#[test]
fn fixture_routes_f32() {
    assert!(
        replay::<f32>("wind_speed_power_law", |a| wind_speed_power_law(
            a[0], a[1], a[2], a[3]
        )) >= 24
    );
    assert!(
        replay::<f32>("wind_speed_log_law", |a| wind_speed_log_law(
            a[0], a[1], a[2], a[3]
        )) >= 24
    );
    assert!(
        replay::<f32>("wind_speed_site", |a| wind_speed_site(
            a[0], a[1], a[2], a[3], a[4], a[5], a[6]
        )) >= 24
    );
    assert!(
        replay::<f32>("wind_pressure_at_height", |a| wind_pressure_at_height(
            a[0], a[1], a[2], a[3], a[4], a[5]
        )) >= 24
    );
}

#[test]
fn route_p_identities_and_square_scaling() {
    assert_eq!(wind_speed_power_law(7.0_f64, 15.0, 15.0, 0.2).unwrap(), 7.0);
    assert_eq!(
        wind_speed_site(7.0_f64, 12.0, 0.17, 2.0, 12.0, 0.17, 2.0).unwrap(),
        7.0
    );
    let p1 = wind_pressure_at_height(1.2_f64, 0.5, 4.0, 10.0, 20.0, 0.2).unwrap();
    let p2 = wind_pressure_at_height(1.2_f64, 0.5, 8.0, 10.0, 20.0, 0.2).unwrap();
    assert!((p2 / p1 - 4.0).abs() < 1e-14);
}
