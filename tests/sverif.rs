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
fn first_bad_argument_in_signature_order_is_named() {
    assert_eq!(bad_name(hdd_mean(f64::NAN, f64::NAN, f64::NAN)), "t_min");
    assert_eq!(
        bad_name(rc1_step(-1.0, -1.0, -1.0, f64::NAN, 0.0, 0.0)),
        "r"
    );
    assert_eq!(bad_name(hdd_hourly(&[1.0, f64::NAN], f64::NAN)), "temps");
}

#[test]
fn empty_slices_and_inverted_day_name_the_input() {
    assert_eq!(bad_name(hdd_hourly::<f64>(&[], 18.0)), "temps");
    assert_eq!(bad_name(cdd_hourly::<f32>(&[], 18.0)), "temps");
    let none: [[f64; 2]; 0] = [];
    assert_eq!(
        bad_name(degree_day_sum(
            &none,
            18.0,
            DegreeDayKind::Heating,
            DailyMethod::Mean
        )),
        "days"
    );
    for f in [
        hdd_mean,
        cdd_mean,
        hdd_met_office,
        cdd_met_office,
        hdd_single_sine,
        cdd_single_sine,
    ] {
        assert_eq!(bad_name(f(5.0, 4.0, 18.0)), "t_max");
    }
}

#[test]
fn constant_day_gives_the_plain_difference() {
    for (t, b) in [(10.0, 18.0), (25.0, 18.0), (18.0, 18.0)] {
        let hdd = f64::max(b - t, 0.0);
        let cdd = f64::max(t - b, 0.0);
        for (h, c) in [
            (hdd_mean(t, t, b), cdd_mean(t, t, b)),
            (hdd_met_office(t, t, b), cdd_met_office(t, t, b)),
            (hdd_single_sine(t, t, b), cdd_single_sine(t, t, b)),
        ] {
            assert!((h.unwrap() - hdd).abs() < 1e-12 && (c.unwrap() - cdd).abs() < 1e-12);
        }
    }
}

#[test]
fn mean_hdd_minus_cdd_is_base_minus_mean_and_nonnegative() {
    let mut s = 12345_u64;
    let mut u = move || {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(s >> 40).unwrap()) / f64::from(1_u32 << 24)
    };
    for _ in 0..1000 {
        let (tn, span, b) = (u() * 60.0 - 30.0, u() * 25.0, u() * 60.0 - 20.0);
        let tx = tn + span;
        for (h, c) in [
            (hdd_mean(tn, tx, b), cdd_mean(tn, tx, b)),
            (hdd_met_office(tn, tx, b), cdd_met_office(tn, tx, b)),
            (hdd_single_sine(tn, tx, b), cdd_single_sine(tn, tx, b)),
        ] {
            let (h, c) = (h.unwrap(), c.unwrap());
            assert!(h >= 0.0 && c >= 0.0, "{tn} {tx} {b}");
            assert!(
                (h - c - (b - f64::midpoint(tn, tx))).abs() < 1e-9,
                "{tn} {tx} {b}: {h} {c}"
            );
        }
    }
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
fn superposition_edge_cases() {
    assert!((superpose_flows(3.0, 4.0, 1.0, 0.0).unwrap() - 7.0).abs() < 1e-12);
    assert!((superpose_flows(3.0, 0.0, 0.65, 0.5).unwrap() - 3.0).abs() < 1e-12);
    assert!(matches!(
        superpose_flows(1.0, 1.0, 0.5, -3.0),
        Err(Error::NoValue { .. })
    ));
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
fn two_node_without_path_to_outside_is_no_value() {
    let net = TwoNode {
        c_air: 1e6,
        c_mass: 1e7,
        g_air_out: 0.0,
        g_air_mass: 500.0,
        g_mass_out: 0.0,
    };
    assert!(matches!(
        two_node_steady(&net, 5.0, 0.0, 0.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn overflow_is_an_error_never_infinity() {
    let r = rc1_steady(f64::MAX, 0.0, f64::MAX);
    assert!(matches!(r, Err(Error::NoValue { .. })));
    assert!(matches!(
        power_law_flow(f64::MAX, 1.0, f64::MAX),
        Err(Error::NoValue { .. })
    ));
    // f32 overflow where f64 is finite (dod D3.8)
    assert!(rc1_time_constant(1e20_f64, 1e20).is_ok());
    assert!(matches!(
        rc1_time_constant(1e20_f32, 1e20),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn fixture_replay_helper_still_accepts_the_mean_method() {
    let r = common::replay::<f64, _>("hdd_mean", |_, a, _| hdd_mean(a[0], a[1], a[2]));
    assert!(r.rows > 0 && r.error_rows <= r.rows && r.x_rows <= r.rows && r.worst >= 0.0);
}
