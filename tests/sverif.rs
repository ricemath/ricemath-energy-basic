//! SVERIF-2: fresh oracle points (`tools/sverif/fresh_points.py`) and checks of docs/sverif/dod.md.

mod common;

use std::fs;

use ricemath_energy_basic::{
    DailyMethod, DegreeDayKind, Error, Float, TwoNode, air_changes_per_hour, balance_point,
    cdd_double_sine, cdd_hourly, cdd_mean, cdd_met_office, cdd_monthly_erbs, cdd_single_sine,
    degree_day_energy, degree_day_sum, enhanced_flow, hdd_double_sine, hdd_hourly, hdd_mean,
    hdd_met_office, hdd_monthly_erbs, hdd_single_sine, leakage_area, power_law_fit, power_law_flow,
    rc1_heat_for_setpoint, rc1_steady, rc1_step, rc1_time_constant, sherman_grimsrud_flow,
    stack_pressure, superpose_flows, two_node_steady, two_node_step, two_node_time_constants,
    ua_from_energy, wind_pressure,
};

fn node<T: Float>(a: &[T]) -> TwoNode<T> {
    TwoNode {
        c_air: a[0],
        c_mass: a[1],
        g_air_out: a[2],
        g_air_mass: a[3],
        g_mass_out: a[4],
    }
}

fn pick(v: &str) -> usize {
    usize::from(matches!(v, "mass" | "short"))
}

/// Calls one public function by its fixture name (same argument order as the fixtures).
fn call<T: Float>(name: &str, v: &str, a: &[T], l: &[Vec<T>]) -> Result<T, Error> {
    match name {
        "hdd_mean" => hdd_mean(a[0], a[1], a[2]),
        "cdd_mean" => cdd_mean(a[0], a[1], a[2]),
        "hdd_met_office" => hdd_met_office(a[0], a[1], a[2]),
        "cdd_met_office" => cdd_met_office(a[0], a[1], a[2]),
        "hdd_single_sine" => hdd_single_sine(a[0], a[1], a[2]),
        "cdd_single_sine" => cdd_single_sine(a[0], a[1], a[2]),
        "hdd_double_sine" => hdd_double_sine(a[0], a[1], a[2], a[3]),
        "cdd_double_sine" => cdd_double_sine(a[0], a[1], a[2], a[3]),
        "hdd_hourly" => hdd_hourly(&l[0], a[0]),
        "cdd_hourly" => cdd_hourly(&l[0], a[0]),
        "degree_day_sum" => {
            let (k, m) = v.split_once('/').expect("kind/method");
            let kind = if k == "heating" {
                DegreeDayKind::Heating
            } else {
                DegreeDayKind::Cooling
            };
            let method = match m {
                "mean" => DailyMethod::Mean,
                "met_office" => DailyMethod::MetOffice,
                _ => DailyMethod::SingleSine,
            };
            let days: Vec<[T; 2]> = l[0].chunks_exact(2).map(|p| [p[0], p[1]]).collect();
            degree_day_sum(&days, a[0], kind, method)
        }
        "hdd_monthly_erbs" => hdd_monthly_erbs(a[0], a[1], a[2], a[3]),
        "cdd_monthly_erbs" => cdd_monthly_erbs(a[0], a[1], a[2], a[3]),
        "balance_point" => balance_point(a[0], a[1], a[2]),
        "degree_day_energy" => degree_day_energy(a[0], a[1], a[2]),
        "ua_from_energy" => ua_from_energy(a[0], a[1], a[2]),
        "sherman_grimsrud_flow" => sherman_grimsrud_flow(a[0], a[1], a[2], a[3], a[4]),
        "enhanced_flow" => enhanced_flow(a[0], a[1], a[2], a[3], a[4], a[5], a[6]),
        "air_changes_per_hour" => air_changes_per_hour(a[0], a[1]),
        "stack_pressure" => stack_pressure(a[0], a[1], a[2], a[3], a[4]),
        "wind_pressure" => wind_pressure(a[0], a[1], a[2]),
        "power_law_flow" => power_law_flow(a[0], a[1], a[2]),
        "leakage_area" => leakage_area(a[0], a[1], a[2], a[3], a[4]),
        "superpose_flows" => superpose_flows(a[0], a[1], a[2], a[3]),
        "power_law_fit" => power_law_fit(&l[0], &l[1]).map(|f| match v {
            "c" => f.c,
            "n" => f.n,
            _ => f.r_squared,
        }),
        "rc1_time_constant" => rc1_time_constant(a[0], a[1]),
        "rc1_steady" => rc1_steady(a[0], a[1], a[2]),
        "rc1_step" => rc1_step(a[0], a[1], a[2], a[3], a[4], a[5]),
        "rc1_heat_for_setpoint" => rc1_heat_for_setpoint(a[0], a[1], a[2], a[3], a[4], a[5]),
        "two_node_steady" => Ok(two_node_steady(&node(a), a[5], a[6], a[7])?[pick(v)]),
        "two_node_time_constants" => Ok(two_node_time_constants(&node(a))?[pick(v)]),
        "two_node_step" => {
            Ok(two_node_step(&node(a), a[5], [a[6], a[7]], a[8], a[9], a[10])?[pick(v)])
        }
        other => panic!("no call for {other}"),
    }
}

/// The largest fixture factor k of a function and variant (route tolerance of the fixtures).
fn k_of<T: Float>(name: &str, v: &str) -> f64 {
    let t = common::Table::read::<T>();
    let [cf, cv, ck] = ["function", "variant", "k"].map(|c| t.col(c));
    t.rows
        .iter()
        .filter(|r| r[cf] == name && r[cv] == v && r[ck] != "-")
        .map(|r| common::num(&r[ck]))
        .fold(16.0, f64::max)
}

/// Replays every fresh row with the route tolerance `k * eps * scale` (and route X).
fn fresh<T: Float>() -> usize {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = fs::read_to_string(path).expect("fresh_points.tsv");
    let mut failures = Vec::new();
    let mut n = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (a, l) = (common::args::<T>(f[2]), common::lists::<T>(f[3]));
        let (o, scale) = (common::num(f[4]), common::num(f[5]));
        let bound = k_of::<T>(f[0], f[1]) * T::EPSILON.to_f64() * scale;
        n += 1;
        match call(f[0], f[1], &a, &l) {
            Ok(y) => {
                let y = y.to_f64();
                if (y - o).abs() > bound || y.is_nan() {
                    failures.push(format!(
                        "{} {} {}: got {y:e} oracle {o:e} bound {bound:e}",
                        f[0], f[1], f[2]
                    ));
                }
                if let Some(x) = common::opt(f[6]) {
                    if (y - x).abs() > bound + (x - o).abs() {
                        failures.push(format!(
                            "{} {} {}: route X got {y:e} x {x:e}",
                            f[0], f[1], f[2]
                        ));
                    }
                }
            }
            Err(e) => failures.push(format!("{} {} {}: error {e:?}", f[0], f[1], f[2])),
        }
    }
    assert!(
        failures.is_empty(),
        "{} failed of {n}:\n{}",
        failures.len(),
        failures.join("\n")
    );
    n
}

#[test]
fn fresh_points_f64() {
    assert!(fresh::<f64>() >= 150);
}

#[test]
fn fresh_points_f32() {
    assert!(fresh::<f32>() >= 150);
}

fn bad_name<T: core::fmt::Debug>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn nan_and_inf_name_the_argument() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(bad_name(hdd_mean(bad, 10.0, 15.0)), "t_min");
        assert_eq!(bad_name(cdd_mean(5.0, bad, 15.0)), "t_max");
        assert_eq!(bad_name(hdd_single_sine(5.0, 10.0, bad)), "base");
        assert_eq!(bad_name(rc1_step(bad, 1e6, 10.0, 20.0, 5.0, 0.0)), "r");
        assert_eq!(bad_name(rc1_step(0.01, 1e6, 10.0, 20.0, bad, 0.0)), "t_out");
    }
}

#[test]
fn empty_slices_and_inverted_day_name_the_input() {
    assert_eq!(bad_name(hdd_hourly::<f64>(&[], 18.0)), "temps");
    assert_eq!(bad_name(cdd_hourly::<f32>(&[], 18.0)), "temps");
    assert_eq!(bad_name(hdd_mean(5.0, 4.0, 18.0)), "t_max");
    assert_eq!(bad_name(cdd_single_sine(5.0, 4.0, 18.0)), "t_max");
}

#[test]
fn rc1_zero_step_two_steps_and_round_trip() {
    let (r, c, t0, to, q) = (0.01, 1e6, 18.0, 5.0, 300.0);
    assert_eq!(rc1_step(r, c, 0.0, t0, to, q).unwrap(), t0);
    let one = rc1_step(r, c, 7200.0, t0, to, q).unwrap();
    let mid = rc1_step(r, c, 3600.0, t0, to, q).unwrap();
    let two = rc1_step(r, c, 3600.0, mid, to, q).unwrap();
    assert!((one - two).abs() < 1e-9);
    let ss = rc1_steady(r, to, q).unwrap();
    assert!((rc1_step(r, c, 1e3, ss, to, q).unwrap() - ss).abs() < 1e-9);
    let heat = rc1_heat_for_setpoint(r, c, 3600.0, t0, to, 21.0).unwrap();
    assert!((rc1_step(r, c, 3600.0, t0, to, heat).unwrap() - 21.0).abs() < 1e-9);
}

#[test]
fn fit_of_equal_pressures_is_no_value_and_exact_data_is_exact() {
    assert!(matches!(
        power_law_fit(&[50.0, 50.0, 50.0], &[1.0, 1.1, 1.2]),
        Err(Error::NoValue { .. })
    ));
    let dp = [5.0, 10.0, 20.0, 40.0, 80.0];
    let q: Vec<f64> = dp.iter().map(|d: &f64| 0.3 * d.powf(0.65)).collect();
    let f = power_law_fit(&dp, &q).unwrap();
    assert!(
        (f.c - 0.3).abs() < 1e-12
            && (f.n - 0.65).abs() < 1e-12
            && (f.r_squared - 1.0).abs() < 1e-12
    );
}

#[test]
fn fixture_replay_helper_accepts_the_mean_method() {
    let r = common::replay::<f64, _>("hdd_mean", |_, a, _| hdd_mean(a[0], a[1], a[2]));
    assert!(r.rows > 0 && r.error_rows <= r.rows && r.worst >= 0.0);
}

#[test]
fn every_oracle_function_has_three_to_six_fresh_sets_per_variant() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = fs::read_to_string(path).expect("fresh_points.tsv");
    let mut counts: std::collections::BTreeMap<(String, String), usize> =
        std::collections::BTreeMap::new();
    for l in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let f: Vec<&str> = l.split('\t').collect();
        *counts
            .entry((f[0].to_string(), f[1].to_string()))
            .or_default() += 1;
    }
    let names: std::collections::BTreeSet<&str> = counts.keys().map(|k| k.0.as_str()).collect();
    assert!(
        names.len() >= 32,
        "only {} functions have fresh points",
        names.len()
    );
    for (k, n) in &counts {
        assert!((3..=6).contains(n), "{} {}: {n} fresh sets", k.0, k.1);
    }
}
