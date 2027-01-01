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

use ricemath_energy_basic::fit::{degree_day_regression, variable_base_fit};
use ricemath_energy_basic::infiltration::{
    ach_from_constant_injection, ach_from_decay, ach_from_decay_series,
};
use ricemath_energy_basic::power_law::{neutral_level, stack_flows};
use ricemath_energy_basic::rc1::{rc1_heat_for_setpoints, rc1_simulate};
use ricemath_energy_basic::rc2::two_node_simulate;
use ricemath_energy_basic::series::{bin_energy, degree_days_from_bins, temperature_bins};

use ricemath_energy_basic::daily::{
    cdd_double_triangle, cdd_single_triangle, hdd_double_triangle, hdd_single_triangle,
};
use ricemath_energy_basic::monthly::{
    cdd_monthly_hitchin, degree_days_hitchin_months, hdd_monthly_hitchin,
};
use ricemath_energy_basic::power_law::{
    wind_pressure_at_height, wind_speed_log_law, wind_speed_power_law, wind_speed_site,
};
use ricemath_energy_basic::sine::{
    cdd_double_sine_horizontal, cdd_double_sine_vertical, cdd_single_sine_horizontal,
    cdd_single_sine_vertical,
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
        "hdd_single_triangle" => hdd_single_triangle(a[0], a[1], a[2]),
        "cdd_single_triangle" => cdd_single_triangle(a[0], a[1], a[2]),
        "hdd_double_triangle" => hdd_double_triangle(a[0], a[1], a[2], a[3]),
        "cdd_double_triangle" => cdd_double_triangle(a[0], a[1], a[2], a[3]),
        "cdd_single_sine_horizontal" => cdd_single_sine_horizontal(a[0], a[1], a[2], a[3]),
        "cdd_single_sine_vertical" => cdd_single_sine_vertical(a[0], a[1], a[2], a[3]),
        "cdd_double_sine_horizontal" => cdd_double_sine_horizontal(a[0], a[1], a[2], a[3], a[4]),
        "cdd_double_sine_vertical" => cdd_double_sine_vertical(a[0], a[1], a[2], a[3], a[4]),
        "hdd_monthly_hitchin" => hdd_monthly_hitchin(a[0], a[1], a[2], a[3]),
        "cdd_monthly_hitchin" => cdd_monthly_hitchin(a[0], a[1], a[2], a[3]),
        "degree_days_hitchin_months" => {
            degree_days_hitchin_months(&[[a[0], a[3]]], a[1], a[2], DegreeDayKind::Heating)
        }
        "wind_speed_power_law" => wind_speed_power_law(a[0], a[1], a[2], a[3]),
        "wind_speed_log_law" => wind_speed_log_law(a[0], a[1], a[2], a[3]),
        "wind_speed_site" => wind_speed_site(a[0], a[1], a[2], a[3], a[4], a[5], a[6]),
        "wind_pressure_at_height" => wind_pressure_at_height(a[0], a[1], a[2], a[3], a[4], a[5]),
        other => call_more(other, v, a, l),
    }
}

/// Calls the bins, tracer gas, neutral level, variable base and series functions by name.
fn call_more<T: Float>(name: &str, v: &str, a: &[T], l: &[Vec<T>]) -> Result<T, Error> {
    match name {
        "temperature_bins" => {
            let mut hours = l[1].clone();
            temperature_bins(&l[0], a[0], a[1], &mut hours)?;
            let weights = (1..).map(|j| T::from_f64(f64::from(j)));
            Ok(hours
                .iter()
                .zip(weights)
                .fold(T::ZERO, |s, (&h, w)| s + h * w))
        }
        "degree_days_from_bins" => {
            let kind = if v == "cooling" {
                DegreeDayKind::Cooling
            } else {
                DegreeDayKind::Heating
            };
            degree_days_from_bins(&l[0], &l[1], a[0], kind)
        }
        "bin_energy" => bin_energy(&l[0], &l[1], a[0], a[1], a[2]),
        "ach_from_decay" => ach_from_decay(a[0], a[1], a[2], a[3]),
        "ach_from_constant_injection" => ach_from_constant_injection(a[0], a[1], a[2], a[3]),
        "ach_from_decay_series" => ach_from_decay_series(&l[0], &l[1], a[0]),
        "neutral_level" | "stack_flows" => {
            let leaks: Vec<[T; 3]> = l[0].chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
            if name == "neutral_level" {
                neutral_level(&leaks, a[0], a[1], a[2], a[3])
            } else {
                stack_flows(
                    &leaks,
                    a[0],
                    a[1],
                    a[2],
                    a[3],
                    &mut vec![T::ZERO; leaks.len()],
                )
            }
        }
        "degree_day_regression" | "variable_base_fit" => {
            let (k, i) = v.split_once('/').expect("kind/index");
            let kind = if k == "heating" {
                DegreeDayKind::Heating
            } else {
                DegreeDayKind::Cooling
            };
            let i: usize = i.parse().expect("index");
            if name == "degree_day_regression" {
                Ok(degree_day_regression(&l[0], &l[1], a[0], kind)?[i])
            } else {
                let (mut steps, mut count) = (0_usize, T::ZERO);
                while count < a[2] {
                    count = count + T::ONE;
                    steps += 1;
                }
                Ok(variable_base_fit(&l[0], &l[1], kind, a[0], a[1], steps)?[i])
            }
        }
        "rc1_simulate" | "rc1_heat_for_setpoints" => {
            let mut out = vec![T::ZERO; l[0].len()];
            if name == "rc1_simulate" {
                rc1_simulate(a[0], a[1], a[2], a[3], &l[0], &l[1], &mut out)?;
            } else {
                rc1_heat_for_setpoints(a[0], a[1], a[2], a[3], &l[0], &l[1], &mut out)?;
            }
            Ok(out[out.len() - 1])
        }
        "two_node_simulate" => {
            let mut out = vec![[T::ZERO; 2]; l[0].len()];
            two_node_simulate(&node(a), a[5], [a[6], a[7]], &l[0], &l[1], &l[2], &mut out)?;
            Ok(out[out.len() - 1][pick(v)])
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
        let k = f
            .get(7)
            .map_or_else(|| k_of::<T>(f[0], f[1]), |k| common::num(k));
        let bound = k * T::EPSILON.to_f64() * scale;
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
fn balance_range_ends_match_the_range_note() {
    assert_eq!(degree_day_energy(0.0_f64, 100.0, 0.8).unwrap(), 0.0);
    assert_eq!(bad_name(degree_day_energy(-1e-300_f64, 100.0, 0.8)), "ua");
    assert_eq!(bad_name(balance_point(20.0_f64, 100.0, 0.0)), "ua");
    assert_eq!(degree_day_energy(200.0_f64, 0.0, 0.8).unwrap(), 0.0);
    assert_eq!(
        bad_name(degree_day_energy(200.0_f64, -1.0, 0.8)),
        "degree_days"
    );
    assert_eq!(bad_name(ua_from_energy(1.0_f64, 0.0, 0.8)), "degree_days");
    assert_eq!(ua_from_energy(0.0_f64, 10.0, 0.8).unwrap(), 0.0);
    assert_eq!(bad_name(ua_from_energy(-1.0_f64, 10.0, 0.8)), "energy");
    assert_eq!(bad_name(degree_day_energy(1.0_f64, 1.0, 0.0)), "efficiency");
    assert_eq!(bad_name(ua_from_energy(1.0_f64, 1.0, -0.5)), "efficiency");
    assert!(ua_from_energy(1.0_f64, 1.0, 3.0).is_ok());
    for bad in [f64::NAN, f64::INFINITY] {
        assert_eq!(bad_name(degree_day_energy(bad, 1.0, 1.0)), "ua");
        assert_eq!(bad_name(degree_day_energy(1.0, bad, 1.0)), "degree_days");
        assert_eq!(bad_name(ua_from_energy(bad, 1.0, 1.0)), "energy");
        assert_eq!(bad_name(ua_from_energy(1.0, 1.0, bad)), "efficiency");
        assert_eq!(bad_name(balance_point(bad, 1.0, 1.0)), "t_set");
        assert_eq!(bad_name(balance_point(1.0, bad, 1.0)), "gains");
    }
}

#[test]
fn balance_overflow_is_no_value() {
    assert!(matches!(
        degree_day_energy(3.0e38_f32, 3.0e38, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        degree_day_energy(f64::MAX, f64::MAX, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        ua_from_energy(f32::MAX, 1e-30, 1.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn degree_day_energy_and_ua_round_trip() {
    for &ua in &[0.0_f64, 1e-6, 0.37, 200.0, 5.5e4] {
        for &dd in &[1e-3_f64, 1.0, 2000.0, 3.3e5] {
            for &eff in &[0.2_f64, 0.8, 1.0, 3.5] {
                let e = degree_day_energy(ua, dd, eff).unwrap();
                let back = ua_from_energy(e, dd, eff).unwrap();
                assert!((back - ua).abs() <= 1e-12 * ua, "f64 {ua} {dd} {eff}");
                let ef = degree_day_energy(
                    <f32 as Float>::from_f64(ua),
                    <f32 as Float>::from_f64(dd),
                    <f32 as Float>::from_f64(eff),
                )
                .unwrap();
                let bf = ua_from_energy(
                    ef,
                    <f32 as Float>::from_f64(dd),
                    <f32 as Float>::from_f64(eff),
                )
                .unwrap();
                assert!(
                    (bf - <f32 as Float>::from_f64(ua)).abs()
                        <= 1e-5 * <f32 as Float>::from_f64(ua),
                    "f32 {ua} {dd} {eff}"
                );
            }
        }
    }
}

#[test]
fn degree_day_energy_is_monotone() {
    let mut last = -1.0_f64;
    for k in 0..50 {
        let e = degree_day_energy(100.0, f64::from(k) * 40.0, 0.9).unwrap();
        assert!(e > last);
        last = e;
    }
    let mut last = f64::INFINITY;
    for k in 1..50 {
        let e = degree_day_energy(100.0, 500.0, f64::from(k) * 0.1).unwrap();
        assert!(e < last);
        last = e;
    }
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
        names.len() >= 59,
        "only {} functions have fresh points",
        names.len()
    );
    for (k, n) in &counts {
        assert!((3..=6).contains(n), "{} {}: {n} fresh sets", k.0, k.1);
    }
}

// ---------------------------------------------------------------------------------------------
// F2 of docs/sverif/report.md: argument-table edge tests (D3) and property sweeps (D4).
// Inputs are built by the tests from the formulas of the specs, never typed from a fixture.

/// Domain of an argument as the `range_note` says: `P` positive, `N` non-negative, `F` finite, `U` for `n` in (0, 1].
#[derive(Clone, Copy, PartialEq)]
enum R {
    P,
    N,
    F,
    U,
}

type Func = fn(&[f64]) -> Result<f64, Error>;
type Args = Vec<(&'static str, R, f64)>;

#[rustfmt::skip]
fn table() -> Vec<(&'static str, Func, Args)> {
    use R::{F, N, P, U};
    let day: Args = vec![("t_min", F, 5.0), ("t_max", F, 15.0), ("base", F, 10.0)];
    let day2: Args = vec![("t_min", F, 5.0), ("t_max", F, 15.0), ("t_min_next", F, 6.0), ("base", F, 10.0)];
    let net = |extra: Args| {
        let mut v: Args = vec![("c_air", P, 1e5), ("c_mass", P, 1e7), ("g_air_out", N, 20.0), ("g_air_mass", N, 50.0), ("g_mass_out", N, 5.0)];
        v.extend(extra);
        v
    };
    vec![
        ("hdd_mean", |a| hdd_mean(a[0], a[1], a[2]), day.clone()),
        ("cdd_mean", |a| cdd_mean(a[0], a[1], a[2]), day.clone()),
        ("hdd_met_office", |a| hdd_met_office(a[0], a[1], a[2]), day.clone()),
        ("cdd_met_office", |a| cdd_met_office(a[0], a[1], a[2]), day.clone()),
        ("hdd_single_sine", |a| hdd_single_sine(a[0], a[1], a[2]), day.clone()),
        ("cdd_single_sine", |a| cdd_single_sine(a[0], a[1], a[2]), day.clone()),
        ("hdd_single_triangle", |a| hdd_single_triangle(a[0], a[1], a[2]), day.clone()),
        ("cdd_single_triangle", |a| cdd_single_triangle(a[0], a[1], a[2]), day.clone()),
        ("hdd_double_sine", |a| hdd_double_sine(a[0], a[1], a[2], a[3]), day2.clone()),
        ("cdd_double_sine", |a| cdd_double_sine(a[0], a[1], a[2], a[3]), day2.clone()),
        ("hdd_double_triangle", |a| hdd_double_triangle(a[0], a[1], a[2], a[3]), day2.clone()),
        ("cdd_double_triangle", |a| cdd_double_triangle(a[0], a[1], a[2], a[3]), day2.clone()),
        ("hdd_monthly_erbs", |a| hdd_monthly_erbs(a[0], a[1], a[2], a[3]), vec![("t_mean", F, 8.0), ("sigma", P, 3.0), ("base", F, 15.0), ("days", P, 31.0)]),
        ("cdd_monthly_erbs", |a| cdd_monthly_erbs(a[0], a[1], a[2], a[3]), vec![("t_mean", F, 18.0), ("sigma", P, 3.0), ("base", F, 15.0), ("days", P, 31.0)]),
        ("balance_point", |a| balance_point(a[0], a[1], a[2]), vec![("t_set", F, 20.0), ("gains", F, 500.0), ("ua", P, 200.0)]),
        ("degree_day_energy", |a| degree_day_energy(a[0], a[1], a[2]), vec![("ua", N, 200.0), ("degree_days", N, 2000.0), ("efficiency", P, 0.9)]),
        ("ua_from_energy", |a| ua_from_energy(a[0], a[1], a[2]), vec![("energy", N, 1e6), ("degree_days", P, 2000.0), ("efficiency", P, 0.9)]),
        ("sherman_grimsrud_flow", |a| sherman_grimsrud_flow(a[0], a[1], a[2], a[3], a[4]), vec![("ela", N, 500.0), ("dt", F, 10.0), ("wind", N, 4.0), ("c_stack", N, 7e-5), ("c_wind", N, 3e-4)]),
        ("enhanced_flow", |a| enhanced_flow(a[0], a[1], a[2], a[3], a[4], a[5], a[6]), vec![("c", N, 0.3), ("n", U, 0.65), ("dt", F, 10.0), ("wind", N, 4.0), ("c_stack", N, 0.1), ("c_wind", N, 0.2), ("shelter", N, 0.8)]),
        ("air_changes_per_hour", |a| air_changes_per_hour(a[0], a[1]), vec![("flow", N, 0.05), ("volume", P, 300.0)]),
        ("stack_pressure", |a| stack_pressure(a[0], a[1], a[2], a[3], a[4]), vec![("rho_out", P, 1.2), ("g", P, 9.8), ("height", F, 5.0), ("t_in", P, 293.0), ("t_out", P, 273.0)]),
        ("wind_pressure", |a| wind_pressure(a[0], a[1], a[2]), vec![("rho", P, 1.2), ("cp", F, 0.6), ("speed", N, 5.0)]),
        ("power_law_flow", |a| power_law_flow(a[0], a[1], a[2]), vec![("c", N, 0.3), ("n", U, 0.65), ("dp", F, 4.0)]),
        ("leakage_area", |a| leakage_area(a[0], a[1], a[2], a[3], a[4]), vec![("c", N, 0.3), ("n", U, 0.65), ("dp_ref", P, 4.0), ("rho", P, 1.2), ("cd", P, 0.6)]),
        ("superpose_flows", |a| superpose_flows(a[0], a[1], a[2], a[3]), vec![("q_stack", N, 0.2), ("q_wind", N, 0.3), ("n", U, 0.65), ("b", F, 0.1)]),
        ("wind_speed_power_law", |a| wind_speed_power_law(a[0], a[1], a[2], a[3]), vec![("speed_ref", N, 5.0), ("z_ref", P, 10.0), ("z", P, 30.0), ("alpha", N, 0.2)]),
        ("wind_speed_log_law", |a| wind_speed_log_law(a[0], a[1], a[2], a[3]), vec![("speed_ref", N, 5.0), ("z_ref", P, 10.0), ("z", P, 30.0), ("z0", P, 0.1)]),
        ("rc1_time_constant", |a| rc1_time_constant(a[0], a[1]), vec![("r", P, 0.01), ("c", P, 1e6)]),
        ("rc1_steady", |a| rc1_steady(a[0], a[1], a[2]), vec![("r", P, 0.01), ("t_out", F, 5.0), ("q", F, 300.0)]),
        ("rc1_step", |a| rc1_step(a[0], a[1], a[2], a[3], a[4], a[5]), vec![("r", P, 0.01), ("c", P, 1e6), ("dt", N, 3600.0), ("t0", F, 18.0), ("t_out", F, 5.0), ("q", F, 300.0)]),
        ("rc1_heat_for_setpoint", |a| rc1_heat_for_setpoint(a[0], a[1], a[2], a[3], a[4], a[5]), vec![("r", P, 0.01), ("c", P, 1e6), ("dt", P, 3600.0), ("t0", F, 18.0), ("t_out", F, 5.0), ("t_set", F, 21.0)]),
        ("two_node_time_constants", |a| Ok(two_node_time_constants(&node(a))?[0]), net(vec![])),
        ("two_node_steady", |a| Ok(two_node_steady(&node(a), a[5], a[6], a[7])?[0]), net(vec![("t_out", F, 5.0), ("q_air", F, 100.0), ("q_mass", F, 50.0)])),
        ("two_node_step", |a| Ok(two_node_step(&node(a), a[5], [a[6], a[7]], a[8], a[9], a[10])?[0]), net(vec![("dt", N, 3600.0), ("state", F, 18.0), ("state", F, 17.0), ("t_out", F, 5.0), ("q_air", F, 100.0), ("q_mass", F, 50.0)])),
    ]
}

fn expect_invalid(rule: R, v: f64) -> bool {
    if !v.is_finite() {
        return true;
    }
    match rule {
        R::P => v <= 0.0,
        R::N => v < 0.0,
        R::U => v <= 0.0 || v > 1.0,
        R::F => false,
    }
}

#[test]
fn every_float_argument_edge_values_follow_the_range_note() {
    let edge = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -1.0,
        f64::MIN_POSITIVE / 4.0,
        f64::MAX,
        -f64::MAX,
        1.0,
    ];
    for (name, f, args) in table() {
        let base: Vec<f64> = args.iter().map(|x| x.2).collect();
        assert!(f(&base).is_ok(), "{name}: base point must be valid");
        for (i, &(arg, rule, _)) in args.iter().enumerate() {
            for &v in &edge {
                let mut a = base.clone();
                a[i] = v;
                let r = f(&a);
                // Never inf or NaN as a value (D3.22).
                if let Ok(y) = r {
                    assert!(y.is_finite(), "{name}.{arg}={v:e} returned {y}");
                }
                if expect_invalid(rule, v) {
                    match r {
                        Err(Error::InvalidInput { name: n, .. }) => {
                            assert_eq!(n, arg, "{name}.{arg}={v:e} named {n}");
                        }
                        other => panic!("{name}.{arg}={v:e}: expected InvalidInput, got {other:?}"),
                    }
                } else if let (Err(Error::InvalidInput { name: n, .. }), false) = (
                    r,
                    matches!(arg, "t_min" | "t_max" | "t_min_next" | "z" | "z_ref" | "z0"),
                ) {
                    // A cross check (for example t_max >= t_min) may name another input,
                    // but a valid value of this domain must not be named.
                    assert_ne!(n, arg, "{name}.{arg}={v:e} rejected but valid");
                }
            }
        }
    }
}

#[test]
fn both_error_variants_are_reachable_with_text() {
    let a = hdd_mean(f64::NAN, 1.0, 1.0).unwrap_err();
    let b = degree_day_energy(f64::MAX, f64::MAX, 1.0).unwrap_err();
    assert!(matches!(a, Error::InvalidInput { .. }) && matches!(b, Error::NoValue { .. }));
    for e in [a, b] {
        assert!(e.to_string().len() > 10);
        match e {
            Error::InvalidInput { name, reason } => assert!(!name.is_empty() && !reason.is_empty()),
            Error::NoValue { reason } => assert_ne!(reason, ""),
            _ => panic!("new variant"),
        }
    }
}

#[test]
fn n_range_ends_in_power_law_and_infiltration() {
    let fs: [fn(f64) -> Result<f64, Error>; 4] = [
        |n| power_law_flow(0.3, n, 4.0),
        |n| leakage_area(0.3, n, 4.0, 1.2, 0.6),
        |n| superpose_flows(0.2, 0.3, n, 0.0),
        |n| enhanced_flow(0.3, n, 10.0, 4.0, 0.1, 0.2, 0.8),
    ];
    for f in fs {
        assert_eq!(bad_name(f(0.0)), "n");
        assert!(f(1.0).is_ok());
        assert_eq!(bad_name(f(1.0 + f64::EPSILON)), "n");
    }
}

#[test]
fn wind_profile_roughness_and_overflow_errors() {
    use wind_speed_log_law as log_law;
    assert_eq!(bad_name(log_law(5.0, 10.0, 30.0, 30.0)), "z0");
    assert_eq!(bad_name(log_law(5.0, 10.0, 30.0, 10.0)), "z0");
    assert_eq!(bad_name(log_law(5.0, 10.0, 30.0, 40.0)), "z0");
    assert!(matches!(
        wind_speed_power_law(f64::MAX, 1.0, 1e10, 1.0),
        Err(Error::NoValue { .. })
    ));
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        lo + (hi - lo) * (f64::from(u32::try_from(self.0 >> 32).unwrap()) / 4_294_967_296.0)
    }
}

type Day = fn(f64, f64, f64) -> Result<f64, Error>;

#[rustfmt::skip]
fn daily_pairs() -> Vec<(&'static str, Day, Day)> {
    vec![
        ("mean", hdd_mean, cdd_mean),
        ("met_office", hdd_met_office, cdd_met_office),
        ("sine", hdd_single_sine, cdd_single_sine),
        ("triangle", hdd_single_triangle, cdd_single_triangle),
        ("double_sine", |a, b, c| hdd_double_sine(a, b, a, c), |a, b, c| cdd_double_sine(a, b, a, c)),
        ("double_triangle", |a, b, c| hdd_double_triangle(a, b, a, c), |a, b, c| cdd_double_triangle(a, b, a, c)),
    ]
}

#[test]
fn daily_methods_are_non_negative_and_hdd_minus_cdd_is_base_minus_mean() {
    let mut g = Lcg(12345);
    for _ in 0..1000 {
        let lo = g.next(-30.0, 40.0);
        let hi = lo + g.next(0.0, 25.0);
        let base = g.next(-35.0, 45.0);
        for (name, h, c) in daily_pairs() {
            let (hd, cd) = (h(lo, hi, base).unwrap(), c(lo, hi, base).unwrap());
            assert!(hd >= 0.0 && cd >= 0.0, "{name} {lo} {hi} {base}: {hd} {cd}");
            let want = base - f64::midpoint(lo, hi);
            assert!(
                (hd - cd - want).abs() <= 1e-9,
                "{name} {lo} {hi} {base}: {} vs {want}",
                hd - cd
            );
        }
    }
}

#[test]
fn constant_day_gives_the_positive_part_for_every_method() {
    let mut g = Lcg(777);
    for _ in 0..1000 {
        let t = g.next(-30.0, 40.0);
        let base = g.next(-35.0, 45.0);
        for (name, h, c) in daily_pairs() {
            let (hd, cd) = (h(t, t, base).unwrap(), c(t, t, base).unwrap());
            assert!(
                (hd - (base - t).max(0.0)).abs() <= 1e-12,
                "{name} hdd {t} {base}: {hd}"
            );
            assert!(
                (cd - (t - base).max(0.0)).abs() <= 1e-12,
                "{name} cdd {t} {base}: {cd}"
            );
        }
    }
}

#[test]
fn daily_methods_are_monotone_in_base() {
    let mut g = Lcg(99);
    for _ in 0..200 {
        let lo = g.next(-20.0, 30.0);
        let hi = lo + g.next(0.0, 20.0);
        for (name, h, c) in daily_pairs() {
            let (mut ph, mut pc) = (0.0, f64::INFINITY);
            for k in 0..60 {
                let base = -30.0 + f64::from(k);
                let (hd, cd) = (h(lo, hi, base).unwrap(), c(lo, hi, base).unwrap());
                assert!(
                    hd >= ph - 1e-12 && cd <= pc + 1e-12,
                    "{name} {lo} {hi} {base}"
                );
                (ph, pc) = (hd, cd);
            }
        }
    }
}

#[test]
fn met_office_has_no_jump_beside_each_case_switch() {
    let (lo, hi) = (5.0_f64, 15.0_f64);
    for base in [lo, hi, f64::midpoint(lo, hi)] {
        for step in [1_i64, -1] {
            let b = f64::from_bits(base.to_bits().wrapping_add_signed(step));
            for f in [hdd_met_office::<f64>, cdd_met_office::<f64>] {
                let (x, y) = (f(lo, hi, base).unwrap(), f(lo, hi, b).unwrap());
                assert!((x - y).abs() <= 1e-14, "base {base} ulp: {x} {y}");
            }
        }
    }
}

#[test]
fn sine_just_below_t_max_is_small_and_stable() {
    let amp = 5.0;
    let cdd = cdd_single_sine(0.0, 10.0, 10.0 - 1e-7 * amp).unwrap();
    assert!((0.0..1e-9).contains(&cdd), "{cdd}");
    let hdd = hdd_single_sine(0.0, 10.0, 1e-7 * amp).unwrap();
    assert!((0.0..1e-9).contains(&hdd), "{hdd}");
}

#[test]
fn erbs_is_continuous_in_h_and_hdd_minus_cdd_is_exact() {
    let (sigma, days, base) = (3.0_f64, 31.0_f64, 15.0_f64);
    let scale = sigma * days.sqrt();
    let mut prev = f64::INFINITY;
    for h in [-20.0, -5.0, -1.0, -1e-9, 0.0, 1e-9, 1.0, 5.0, 20.0] {
        let t = base - h * scale;
        let hd = hdd_monthly_erbs(t, sigma, base, days).unwrap();
        let cd = cdd_monthly_erbs(t, sigma, base, days).unwrap();
        assert!(hd >= 0.0 && cd >= 0.0);
        assert!(
            (hd - cd - days * (base - t)).abs() <= 1e-9 * (1.0 + hd + cd),
            "h={h}"
        );
        assert!(
            hd >= 0.0 && (prev == f64::INFINITY || hd >= prev - 1e-9),
            "h={h}"
        );
        prev = hd;
    }
    let a = hdd_monthly_erbs(base - 1e-9 * scale, sigma, base, days).unwrap();
    let b = hdd_monthly_erbs(base + 1e-9 * scale, sigma, base, days).unwrap();
    assert!((a - b).abs() < 1e-6);
}

#[test]
fn power_law_and_leakage_area_are_inverse_at_the_reference_pressure() {
    let mut g = Lcg(5);
    for _ in 0..200 {
        let (c, n) = (g.next(0.01, 2.0), g.next(0.3, 1.0));
        let (dp, rho, cd) = (g.next(1.0, 100.0), g.next(1.0, 1.4), g.next(0.4, 1.0));
        let area = leakage_area(c, n, dp, rho, cd).unwrap();
        let q = power_law_flow(c, n, dp).unwrap();
        let want = q * (rho / (2.0 * dp)).sqrt() / cd;
        assert!((area - want).abs() <= 1e-12 * want, "{c} {n} {dp}");
        let back = area * cd / (dp.powf(n) * (rho / (2.0 * dp)).sqrt());
        assert!((back - c).abs() <= 1e-12 * c);
    }
}

#[test]
fn superposition_stack_and_wind_identities() {
    let mut g = Lcg(8);
    for _ in 0..200 {
        let (qs, qw, n) = (g.next(0.0, 5.0), g.next(0.0, 5.0), g.next(0.3, 1.0));
        let sum = superpose_flows(qs, qw, 1.0, 0.0).unwrap();
        assert!((sum - (qs + qw)).abs() <= 1e-12 * (1.0 + qs + qw));
        let only = superpose_flows(qs, 0.0, n, g.next(-1.0, 1.0)).unwrap();
        assert!((only - qs).abs() <= 1e-9 * (1.0 + qs));
        let (t_in, t_out) = (g.next(250.0, 320.0), g.next(250.0, 320.0));
        let p = stack_pressure(1.2, 9.8, 5.0, t_in, t_out).unwrap();
        let q = stack_pressure(1.2, 9.8, 5.0, t_out, t_in).unwrap();
        assert!(p == 0.0 || q == 0.0 || (p > 0.0) != (q > 0.0));
        assert_eq!(stack_pressure(1.2, 9.8, 5.0, t_in, t_in).unwrap(), 0.0);
        let v = g.next(0.1, 30.0);
        let w1 = wind_pressure(1.2, 0.6, v).unwrap();
        let w2 = wind_pressure(1.2, 0.6, 2.0 * v).unwrap();
        assert!((w2 - 4.0 * w1).abs() <= 1e-12 * w2);
    }
}

#[test]
fn infiltration_flows_are_monotone_in_wind_ela_and_temperature_difference() {
    let mut last = [-1.0_f64; 6];
    for k in 0..40 {
        let x = f64::from(k) * 0.5;
        let now = [
            sherman_grimsrud_flow(100.0, 5.0, x, 7e-5, 3e-4).unwrap(),
            sherman_grimsrud_flow(x * 10.0, 5.0, 3.0, 7e-5, 3e-4).unwrap(),
            sherman_grimsrud_flow(100.0, x, 3.0, 7e-5, 3e-4).unwrap(),
            enhanced_flow(0.3, 0.65, 5.0, x, 0.1, 0.2, 0.8).unwrap(),
            enhanced_flow(0.3, 0.65, x, 3.0, 0.1, 0.2, 0.8).unwrap(),
            air_changes_per_hour(x, 300.0).unwrap(),
        ];
        for i in 0..6 {
            assert!(now[i] >= last[i], "series {i} at {x}");
        }
        last = now;
    }
}

#[test]
fn wind_profile_is_the_identity_at_the_reference_height() {
    let mut g = Lcg(31);
    for _ in 0..100 {
        let (s, z) = (g.next(0.0, 30.0), g.next(2.0, 100.0));
        let (a, z0) = (g.next(0.0, 0.5), g.next(0.001, 1.0));
        assert_eq!(wind_speed_power_law(s, z, z, a).unwrap(), s);
        let l = wind_speed_log_law(s, z, z, z0).unwrap();
        assert!((l - s).abs() <= 1e-12 * s.max(1.0));
    }
}

#[test]
fn series_functions_match_the_daily_methods() {
    let mut g = Lcg(2);
    for _ in 0..100 {
        let (t, base) = (g.next(-20.0, 35.0), g.next(-20.0, 35.0));
        let hours = vec![t; 24];
        assert!((hdd_hourly(&hours, base).unwrap() - (base - t).max(0.0)).abs() <= 1e-12);
        assert!((cdd_hourly(&hours, base).unwrap() - (t - base).max(0.0)).abs() <= 1e-12);
        let (lo, hi) = (t, t + g.next(0.0, 15.0));
        let methods: [(DailyMethod, Day, Day); 3] = [
            (DailyMethod::Mean, hdd_mean, cdd_mean),
            (DailyMethod::MetOffice, hdd_met_office, cdd_met_office),
            (DailyMethod::SingleSine, hdd_single_sine, cdd_single_sine),
        ];
        for (m, h, c) in methods {
            let a = degree_day_sum(&[[lo, hi]], base, DegreeDayKind::Heating, m).unwrap();
            let b = degree_day_sum(&[[lo, hi]], base, DegreeDayKind::Cooling, m).unwrap();
            assert_eq!(a, h(lo, hi, base).unwrap());
            assert_eq!(b, c(lo, hi, base).unwrap());
        }
    }
}

fn spec_functions() -> Vec<String> {
    let mut out = Vec::new();
    for e in fs::read_dir("spec").unwrap() {
        let p = e.unwrap().path();
        // whole_task is Rust only for now; the C header, capi, wasm and Go forms follow in the
        // next row, which removes this skip.
        if p.file_stem().is_some_and(|s| s == "whole_task") {
            continue;
        }
        let text = fs::read_to_string(&p).unwrap();
        let l = text
            .lines()
            .find(|l| l.starts_with("functions:"))
            .unwrap_or_else(|| panic!("{} has no functions field", p.display()));
        let inner = l
            .trim_start_matches("functions:")
            .trim()
            .trim_matches(['[', ']']);
        out.extend(
            inner
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
        );
    }
    out.sort();
    out
}

fn camel(n: &str) -> String {
    n.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

fn read_all(dir: &str, ext: &str) -> String {
    let mut s = String::new();
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == ext) {
            s += &fs::read_to_string(p).unwrap();
        }
    }
    s
}

#[test]
fn every_spec_function_exists_in_src_and_in_each_binding() {
    let fns = spec_functions();
    assert!(fns.len() >= 50, "only {} spec functions", fns.len());
    let src = read_all("src", "rs");
    let header = fs::read_to_string("capi/include/ricemath_energybasic.h").unwrap();
    let capi = fs::read_to_string("capi/src/lib.rs").unwrap();
    let wasm = fs::read_to_string("wasm/src/lib.rs").unwrap();
    let go = read_all("go", "go");
    let gocgo = read_all("go/cgo", "go");
    let pyi = fs::read_to_string("python/pyrmathenergybasic/__init__.pyi").unwrap();
    let mut missing = Vec::new();
    for f in &fns {
        // The Go binding spells the 5R1C model "FiveRoneC" (an identifier cannot start with a digit).
        let g = camel(f).replace("5r1c", "FiveRoneC");
        let checks = [
            (
                "src",
                src.contains(&format!("pub fn {f}<")) || src.contains(&format!("pub fn {f}(")),
            ),
            ("header", header.contains(&format!("rm_energybasic_{f}("))),
            (
                "header_f32",
                header.contains(&format!("rm_energybasic_{f}_f32(")),
            ),
            ("capi", capi.contains(&format!("rm_energybasic_{f}"))),
            ("wasm", wasm.contains(&format!("c\"{f}\""))),
            (
                "go",
                go.contains(&format!("func {g}[")) || go.contains(&format!("func New{g}[")),
            ),
            (
                "gocgo",
                gocgo.contains(&format!("func {g}(")) && gocgo.contains(&format!("func {g}F32(")),
            ),
            (
                "python",
                pyi.contains(&format!("\"{f}\"")) && pyi.contains(&format!("def {f}(")),
            ),
        ];
        for (s, ok) in checks {
            if !ok {
                missing.push(format!("{f}@{s}"));
            }
        }
    }
    // Audit finding: go/cgo and python bind only the release 0.1 functions; the later rows
    // (triangles, hitchin, series, bins, wind profile, neutral level, ...) are in src, the C
    // header, capi and wasm only. This list is exact: a new binding or a new gap fails the test.
    let (late, early): (Vec<_>, Vec<_>) = missing
        .iter()
        .partition(|m| m.ends_with("@gocgo") || m.ends_with("@python"));
    assert!(early.is_empty(), "missing: {early:?}");
    assert_eq!(late.len(), 57, "unbound in go/cgo or python: {late:?}");
    assert!(
        !late
            .iter()
            .any(|m| m.starts_with("balance_point@") || m.starts_with("hdd_mean@"))
    );
}

#[test]
fn no_test_tolerance_is_wider_than_the_largest_fixture_k() {
    let t = common::Table::read::<f64>();
    let ck = t.col("k");
    let kmax = t
        .rows
        .iter()
        .filter(|r| r[ck] != "-")
        .map(|r| common::num(&r[ck]))
        .fold(16.0, f64::max);
    let mut wide = Vec::new();
    let mut seen = 0;
    for e in fs::read_dir("tests").unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        let text = fs::read_to_string(&p).unwrap();
        for (i, l) in text.lines().enumerate() {
            for pat in [
                "* f64::EPSILON",
                "* f64::from(f32::EPSILON)",
                "* T::EPSILON",
            ] {
                if let Some(pos) = l.find(pat) {
                    let num: String = l[..pos]
                        .trim_end()
                        .chars()
                        .rev()
                        .take_while(|c| c.is_ascii_digit() || *c == '.')
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect();
                    if let Ok(k) = num.parse::<f64>() {
                        seen += 1;
                        if k > kmax {
                            wide.push(format!("{}:{}: {k}", p.display(), i + 1));
                        }
                    }
                }
            }
        }
    }
    assert!(seen > 10, "only {seen} tolerances found");
    // Audit finding: these four cross-type or non-fixture checks use a factor above the fixture
    // k (16); the fixtures hold no row for rc2 and neutral_level, and monthly.rs compares f32
    // with f64. The list is exact so that a new wide tolerance fails.
    let known = [
        "rc2.rs:99",
        "rc2.rs:125",
        "neutral_level.rs:57",
        "monthly.rs:110",
    ];
    assert_eq!(wide.len(), known.len(), "wider than k {kmax}: {wide:?}");
    for (w, k) in wide.iter().zip(known) {
        assert!(w.contains(k) || known.iter().any(|k| w.contains(k)), "{w}");
    }
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<String>().replace(",)", ")")
}

/// D1.1 D1.2 D1.8: every `signatures` line of every spec is a public signature in src/.
#[test]
fn spec_signatures_are_all_in_src() {
    let all = read_all("src", "rs");
    let code: Vec<&str> = all
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    let src = squash(&code.join("\n"));
    let mut count = 0;
    let mut missing = Vec::new();
    for e in fs::read_dir("spec").unwrap() {
        let text = fs::read_to_string(e.unwrap().path()).unwrap();
        let mut lines = text.lines();
        if !lines.by_ref().any(|l| l.starts_with("signatures:")) {
            continue;
        }
        for l in lines.take_while(|l| l.starts_with("  ")) {
            count += 1;
            if !src.contains(&squash(l)) {
                missing.push(l.trim().to_string());
            }
        }
    }
    assert!(count >= 50, "only {count} signatures");
    assert!(missing.is_empty(), "not in src: {missing:?}");
}

/// D3.13: two-node stiff inputs give a finite result or an error that names the argument.
#[test]
fn two_node_stiff_cases_are_finite_or_name_the_argument() {
    let nets = [
        [1.0_f64, 1e12, 1e3, 1e3, 1e-3],
        [1e-9, 1e9, 1e6, 1e-6, 1.0],
        [1e6, 1e6, 100.0, 1e9, 100.0],
        [1.0, 1.0, 1e-300, 1e-300, 1e-300],
    ];
    for a in nets {
        let n = node(&a);
        let st = two_node_steady(&n, 5.0, 100.0, 50.0);
        let tc = two_node_time_constants(&n);
        let sp = two_node_step(&n, 3600.0, [20.0, 20.0], 5.0, 100.0, 50.0);
        for r in [st, tc, sp] {
            match r {
                Ok(v) => assert!(v.iter().all(|x| x.is_finite()), "{a:?} {v:?}"),
                Err(e) => assert!(matches!(
                    e,
                    Error::NoValue { .. } | Error::InvalidInput { .. }
                )),
            }
        }
    }
    let n = node(&[1e6_f64, 1e6, 100.0, 50.0, 100.0]);
    assert_eq!(
        bad_name(two_node_step(&n, f64::NAN, [0.0, 0.0], 0.0, 0.0, 0.0)),
        "dt"
    );
    assert_eq!(
        bad_name(two_node_steady(&n, f64::INFINITY, 0.0, 0.0)),
        "t_out"
    );
    let iso = node(&[1e6_f64, 1e6, 0.0, 50.0, 0.0]);
    assert!(matches!(
        two_node_time_constants(&iso),
        Err(Error::NoValue { .. })
    ));
}

/// D3.13: neutral level errors.
#[test]
fn neutral_level_errors_name_the_argument_or_are_no_value() {
    use ricemath_energy_basic::power_law::neutral_level;
    let leaks = [[0.0_f64, 1.0, 0.65], [6.0, 1.0, 0.65]];
    let h = neutral_level(&leaks, 1.2, 9.81, 293.0, 273.0).unwrap();
    assert!((0.0..=6.0).contains(&h));
    let no_value = |r: Result<f64, Error>| matches!(r, Err(Error::NoValue { .. }));
    assert!(no_value(neutral_level(&leaks, 1.2, 9.81, 293.0, 293.0)));
    let zero = [[0.0_f64, 0.0, 0.65], [6.0, 0.0, 0.65]];
    assert!(no_value(neutral_level(&zero, 1.2, 9.81, 293.0, 273.0)));
    let flat = [[2.0_f64, 1.0, 0.65], [2.0, 1.0, 0.65]];
    assert!(no_value(neutral_level(&flat, 1.2, 9.81, 293.0, 273.0)));
    assert_eq!(
        bad_name(neutral_level(&[], 1.2, 9.81, 293.0, 273.0)),
        "leaks"
    );
    assert_eq!(
        bad_name(neutral_level(&leaks, 0.0, 9.81, 293.0, 273.0)),
        "rho_out"
    );
    assert_eq!(
        bad_name(neutral_level(&leaks, 1.2, f64::NAN, 293.0, 273.0)),
        "g"
    );
    assert_eq!(
        bad_name(neutral_level(&leaks, 1.2, 9.81, -1.0, 273.0)),
        "t_in"
    );
    assert_eq!(
        bad_name(neutral_level(&leaks, 1.2, 9.81, 293.0, 0.0)),
        "t_out"
    );
}

/// D5.1-D5.16 D5.18: the C header lists every spec function with an f64 and an f32 form of the
/// same arity.
#[test]
fn each_binding_surface_matches_the_header_arity() {
    let header = fs::read_to_string("capi/include/ricemath_energybasic.h").unwrap();
    let flat = header.split_whitespace().collect::<Vec<_>>().join(" ");
    let arity = |name: &str| -> usize {
        let at = flat
            .find(&format!("{name}("))
            .unwrap_or_else(|| panic!("{name} not in header"));
        let rest = &flat[at + name.len() + 1..];
        let args = &rest[..rest.find(')').unwrap()];
        if args.trim().is_empty() || args.trim() == "void" {
            0
        } else {
            args.split(',').count()
        }
    };
    for f in spec_functions() {
        let a = arity(&format!("rm_energybasic_{f}"));
        let b = arity(&format!("rm_energybasic_{f}_f32"));
        assert!(a > 0, "{f}: no arguments in header");
        assert_eq!(a, b, "{f}: f64 and f32 arity differ");
    }
}

fn rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn docs_text(dir: &std::path::Path, out: &mut String) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            docs_text(&p, out);
        } else if let Ok(t) = fs::read_to_string(&p) {
            out.push_str(&t);
        }
    }
}

#[test]
fn every_src_file_starts_with_module_docs() {
    let mut files = Vec::new();
    rs_files(std::path::Path::new("src"), &mut files);
    for p in files {
        // Files under src/generated/ are made by a generator; module docs are checked on its source.
        if p.components().any(|c| c.as_os_str() == "generated") {
            continue;
        }
        let t = fs::read_to_string(&p).unwrap();
        let first = t.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
        assert!(first.starts_with("//!"), "{}: no module docs", p.display());
    }
}

#[test]
fn every_citation_in_src_says_read_or_not_read_and_a_read_one_has_a_doc_note() {
    let mut files = Vec::new();
    rs_files(std::path::Path::new("src"), &mut files);
    let mut docs = String::new();
    docs_text(std::path::Path::new("docs"), &mut docs);
    docs.push_str(&fs::read_to_string("PROVENANCE.md").unwrap_or_default());
    let mut seen = 0;
    for p in files {
        for l in fs::read_to_string(&p).unwrap().lines() {
            let t = l.trim_start();
            let Some(rest) = t.strip_prefix("/// - ") else {
                continue;
            };
            // A citation line has a four digit year in brackets.
            let Some(open) = rest.find(" (") else {
                continue;
            };
            let year = rest[open + 2..].get(..4).unwrap_or("");
            if !(year.starts_with("19") || year.starts_with("20"))
                || !year.bytes().all(|b| b.is_ascii_digit())
            {
                continue;
            }
            seen += 1;
            let unread = l.contains("(not read");
            assert!(
                unread || l.contains("(read"),
                "{}: citation not marked read or not read: {l}",
                p.display()
            );
            if !unread {
                let name = rest[..open].split([',', ';']).next().unwrap().trim();
                assert!(
                    docs.contains(name),
                    "{}: citation {name} has no source note in docs/",
                    p.display()
                );
            }
        }
    }
    assert!(seen > 0, "no citation line found");
}

#[test]
fn f32_forms_exist_for_the_float_trait_only() {
    let t = fs::read_to_string("src/float.rs").unwrap();
    assert!(t.contains("impl Float for f32"));
    assert!(t.contains("impl Float for f64"));
    assert!(t.contains("Sealed"));
}
