//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the error rows of the fixtures hold for exact data, for
//! every function of the plan. The last tests check the fixture files themselves: both files
//! hold every function of the plan, the tolerance factors have their floor, and the hard
//! cases of `PLAN.md` have rows. (All tests that read the fixtures are in this file and in the
//! function test files, because each test file that uses `tests/common` must use `replay`.)

mod common;

use std::collections::BTreeSet;

use common::{Table, num, opt};
use ricemath_energy_basic::daily::{hdd_mean, hdd_met_office};
use ricemath_energy_basic::rc1::{rc1_heat_for_setpoint, rc1_step};
use ricemath_energy_basic::{Error, Float};

/// Every function of the plan, in the order of the fixture file.
const FUNCTIONS: [&str; 32] = [
    "hdd_mean",
    "cdd_mean",
    "hdd_met_office",
    "cdd_met_office",
    "hdd_single_sine",
    "cdd_single_sine",
    "hdd_double_sine",
    "cdd_double_sine",
    "hdd_hourly",
    "cdd_hourly",
    "degree_day_sum",
    "hdd_monthly_erbs",
    "cdd_monthly_erbs",
    "balance_point",
    "degree_day_energy",
    "ua_from_energy",
    "sherman_grimsrud_flow",
    "enhanced_flow",
    "air_changes_per_hour",
    "stack_pressure",
    "wind_pressure",
    "power_law_flow",
    "leakage_area",
    "superpose_flows",
    "power_law_fit",
    "rc1_time_constant",
    "rc1_steady",
    "rc1_step",
    "rc1_heat_for_setpoint",
    "two_node_steady",
    "two_node_time_constants",
    "two_node_step",
];

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("hdd_met_office", |_, a, _| {
        hdd_met_office(a[0], a[1], a[2]).map(|v| v * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("rc1_step", |_, a, _| {
        rc1_step(a[0], a[1], a[2], a[3], a[4], a[5]).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("hdd_mean", |_, a, _| {
        hdd_mean(a[0].min(a[1]), a[0].max(a[1]), a[2])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("rc1_heat_for_setpoint", |_, a, _| {
        rc1_heat_for_setpoint(a[0], a[1], a[2], a[3], a[4], a[5]).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_plain_form_of_the_setpoint_heat() {
    // 1 - exp(-x) instead of -exp_m1(-x): the small time steps of the fixtures fail.
    common::replay::<f64, _>("rc1_heat_for_setpoint", |_, a, _| {
        rc1_heat_for_setpoint(a[0], a[1], a[2], a[3], a[4], a[5])?;
        let (r, c, dt, t0, to, ts) = (a[0], a[1], a[2], a[3], a[4], a[5]);
        let e = 1.0 - (-(dt / (r * c))).exp();
        Ok((t0 + (ts - t0) / e - to) / r)
    });
}

/// The oracle values themselves pass the replay of every function, in both files: the bound
/// is not negative, the error rows are well formed, and route X is within its bound.
fn replay_oracle<T: Float>() {
    let t = Table::read::<T>();
    let [cf, cv, ca, cl, ce, co] =
        ["function", "variant", "args", "list", "error", "o"].map(|c| t.col(c));
    for f in FUNCTIONS {
        let rows: Vec<&Vec<String>> = t.rows.iter().filter(|r| r[cf] == f).collect();
        common::replay::<T, _>(f, |v, a, l| {
            let key = (bits(a), l.iter().map(|s| bits(s)).collect::<Vec<_>>());
            let r = rows
                .iter()
                .find(|r| {
                    r[cv] == v
                        && bits(&common::args::<T>(&r[ca])) == key.0
                        && common::lists::<T>(&r[cl])
                            .iter()
                            .map(|s| bits(s))
                            .collect::<Vec<_>>()
                            == key.1
                })
                .unwrap_or_else(|| panic!("{f}: row not found"));
            match r[ce].strip_prefix("InvalidInput:") {
                Some(n) => Err(Error::InvalidInput {
                    name: name_of(n),
                    reason: "fixture",
                }),
                None if r[ce] == "NoValue" => Err(Error::NoValue { reason: "fixture" }),
                None => Ok(T::from_f64(num(&r[co]))),
            }
        });
    }
}

/// The bits of a slice of values (NaN rows compare by their bits).
fn bits<T: Float>(a: &[T]) -> Vec<u64> {
    a.iter().map(|v| v.to_f64().to_bits()).collect()
}

/// A static name for an error of the oracle replay.
fn name_of(n: &str) -> &'static str {
    const NAMES: [&str; 49] = [
        "t_min",
        "t_max",
        "base",
        "t_min_next",
        "temps",
        "days",
        "t_mean",
        "sigma",
        "t_set",
        "gains",
        "ua",
        "degree_days",
        "efficiency",
        "energy",
        "ela",
        "dt",
        "wind",
        "c_stack",
        "c_wind",
        "c",
        "n",
        "shelter",
        "flow",
        "volume",
        "rho_out",
        "g",
        "height",
        "t_in",
        "t_out",
        "rho",
        "cp",
        "speed",
        "dp",
        "dp_ref",
        "cd",
        "q_stack",
        "q_wind",
        "b",
        "q",
        "r",
        "t0",
        "c_air",
        "c_mass",
        "g_air_out",
        "g_air_mass",
        "g_mass_out",
        "state",
        "q_air",
        "q_mass",
    ];
    NAMES
        .iter()
        .copied()
        .find(|x| *x == n)
        .unwrap_or_else(|| panic!("unknown argument name {n}"))
}

#[test]
fn oracle_passes_replay_f64() {
    replay_oracle::<f64>();
}

#[test]
fn oracle_passes_replay_f32() {
    replay_oracle::<f32>();
}

/// Both files hold every function of the plan, in the same rows; each value row has its
/// tolerance factor (a power of two, at least 16) and a scale that is not negative.
#[test]
fn fixture_files_are_complete() {
    let t64 = Table::read::<f64>();
    let t32 = Table::read::<f32>();
    for t in [&t64, &t32] {
        let [cf, ce, ck, cs, cx] = ["function", "error", "k", "scale", "x"].map(|c| t.col(c));
        let names: BTreeSet<&str> = t.rows.iter().map(|r| r[cf].as_str()).collect();
        assert_eq!(names, FUNCTIONS.iter().copied().collect(), "{}", t.name);
        for r in &t.rows {
            if r[ce] == "-" {
                let k = num(&r[ck]);
                assert!(k >= 16.0 && k.log2().fract() == 0.0, "{}: k {k}", t.name);
                assert!(num(&r[cs]) >= 0.0, "{}: scale", t.name);
            } else {
                assert!(opt(&r[cx]).is_none(), "{}: x on an error row", t.name);
            }
        }
    }
}

/// The hard cases of `PLAN.md` have rows: the base one ulp beside `t_max`, a small time step,
/// the f32 overflow (a `NoValue` row in the f32 file only), and an error row of each kind.
#[test]
fn hard_cases_have_rows() {
    let t64 = Table::read::<f64>();
    let t32 = Table::read::<f32>();
    let [cf, ca, ce] = ["function", "args", "error"].map(|c| t64.col(c));
    let has = |t: &Table, f: &str, args: &str, err: &str| {
        t.rows
            .iter()
            .any(|r| r[cf] == f && r[ca] == args && r[ce] == err)
    };
    let near = format!("5.0;20.0;{}", f64::from_bits(20.0_f64.to_bits() - 1));
    assert!(has(&t64, "hdd_single_sine", &near, "-"));
    assert!(has(
        &t64,
        "rc1_step",
        "0.01;1000000.0;1e-06;20.0;-10.0;0.0",
        "-"
    ));
    assert!(has(&t64, "rc1_time_constant", "1e+30;1e+30", "-"));
    assert!(has(
        &t32,
        "rc1_time_constant",
        "1.0000000150474662e+30;1.0000000150474662e+30",
        "NoValue"
    ));
    assert!(has(&t64, "hdd_mean", "5.0;4.0;18.0", "InvalidInput:t_max"));
    assert!(has(
        &t64,
        "superpose_flows",
        "0.01;0.01;1.0;-3.0",
        "NoValue"
    ));
}
