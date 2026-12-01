//! The validation report of all functions and both types, compared with `docs/validation-report.json`.

mod common;

use std::fs;
use std::path::PathBuf;

use ricemath_energy_basic::{
    DailyMethod, DegreeDayKind, Float, TwoNode, air_changes_per_hour, balance_point, cdd_double_sine,
    cdd_hourly, cdd_mean, cdd_met_office, cdd_monthly_erbs, cdd_single_sine, degree_day_energy,
    degree_day_sum, enhanced_flow, hdd_double_sine, hdd_hourly, hdd_mean, hdd_met_office,
    hdd_monthly_erbs, hdd_single_sine, leakage_area, power_law_fit, power_law_flow,
    rc1_heat_for_setpoint, rc1_steady, rc1_step, rc1_time_constant, sherman_grimsrud_flow,
    stack_pressure, superpose_flows, two_node_steady, two_node_step, two_node_time_constants,
    ua_from_energy, wind_pressure,
};

/// The number of functions in each fixture file.
const FUNCTIONS: usize = 32;
/// The number of fixture rows of each type.
const ROWS_PER_TYPE: usize = 2286;
/// The tolerance factor `k` of the fixture rows.
const K: f64 = 16.0;

/// One object of the report.
struct Entry {
    function: String,
    kind: &'static str,
    report: common::Report,
}

/// The selectors of a fixture variant `<kind>/<method>`.
fn selectors(variant: &str) -> (DegreeDayKind, DailyMethod) {
    let (kind, method) = variant.split_once('/').expect("<kind>/<method>");
    let kind = match kind {
        "heating" => DegreeDayKind::Heating,
        "cooling" => DegreeDayKind::Cooling,
        other => panic!("unknown kind {other}"),
    };
    let method = match method {
        "mean" => DailyMethod::Mean,
        "met_office" => DailyMethod::MetOffice,
        "single_sine" => DailyMethod::SingleSine,
        other => panic!("unknown method {other}"),
    };
    (kind, method)
}

fn pairs<T: Copy>(flat: &[T]) -> Vec<[T; 2]> {
    flat.chunks_exact(2).map(|p| [p[0], p[1]]).collect()
}

/// `air` and `long` are output 0; `mass` and `short` are output 1.
fn component(variant: &str) -> usize {
    usize::from(matches!(variant, "mass" | "short"))
}

fn node_from<T: Float>(a: &[T]) -> TwoNode<T> {
    TwoNode {
        c_air: a[0],
        c_mass: a[1],
        g_air_out: a[2],
        g_air_mass: a[3],
        g_mass_out: a[4],
    }
}

/// The degree-day functions; any other name goes to [`replay_envelope`].
fn replay_degree_days<T: Float>(name: &str) -> common::Report {
    match name {
        "hdd_mean" => common::replay::<T, _>(name, |_, a, _| hdd_mean(a[0], a[1], a[2])),
        "cdd_mean" => common::replay::<T, _>(name, |_, a, _| cdd_mean(a[0], a[1], a[2])),
        "hdd_met_office" => {
            common::replay::<T, _>(name, |_, a, _| hdd_met_office(a[0], a[1], a[2]))
        }
        "cdd_met_office" => {
            common::replay::<T, _>(name, |_, a, _| cdd_met_office(a[0], a[1], a[2]))
        }
        "hdd_single_sine" => {
            common::replay::<T, _>(name, |_, a, _| hdd_single_sine(a[0], a[1], a[2]))
        }
        "cdd_single_sine" => {
            common::replay::<T, _>(name, |_, a, _| cdd_single_sine(a[0], a[1], a[2]))
        }
        "hdd_double_sine" => {
            common::replay::<T, _>(name, |_, a, _| hdd_double_sine(a[0], a[1], a[2], a[3]))
        }
        "cdd_double_sine" => {
            common::replay::<T, _>(name, |_, a, _| cdd_double_sine(a[0], a[1], a[2], a[3]))
        }
        "hdd_hourly" => common::replay::<T, _>(name, |_, a, l| hdd_hourly(&l[0], a[0])),
        "cdd_hourly" => common::replay::<T, _>(name, |_, a, l| cdd_hourly(&l[0], a[0])),
        "degree_day_sum" => common::replay::<T, _>(name, |v, a, l| {
            let (kind, method) = selectors(v);
            degree_day_sum(&pairs(&l[0]), a[0], kind, method)
        }),
        "hdd_monthly_erbs" => {
            common::replay::<T, _>(name, |_, a, _| hdd_monthly_erbs(a[0], a[1], a[2], a[3]))
        }
        "cdd_monthly_erbs" => {
            common::replay::<T, _>(name, |_, a, _| cdd_monthly_erbs(a[0], a[1], a[2], a[3]))
        }
        _ => replay_envelope::<T>(name),
    }
}

/// The balance, infiltration, power-law and fit functions; any other name goes to
/// [`replay_networks`].
fn replay_envelope<T: Float>(name: &str) -> common::Report {
    match name {
        "balance_point" => {
            common::replay::<T, _>(name, |_, a, _| balance_point(a[0], a[1], a[2]))
        }
        "degree_day_energy" => {
            common::replay::<T, _>(name, |_, a, _| degree_day_energy(a[0], a[1], a[2]))
        }
        "ua_from_energy" => {
            common::replay::<T, _>(name, |_, a, _| ua_from_energy(a[0], a[1], a[2]))
        }
        "sherman_grimsrud_flow" => common::replay::<T, _>(name, |_, a, _| {
            sherman_grimsrud_flow(a[0], a[1], a[2], a[3], a[4])
        }),
        "enhanced_flow" => common::replay::<T, _>(name, |_, a, _| {
            enhanced_flow(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
        }),
        "air_changes_per_hour" => {
            common::replay::<T, _>(name, |_, a, _| air_changes_per_hour(a[0], a[1]))
        }
        "stack_pressure" => common::replay::<T, _>(name, |_, a, _| {
            stack_pressure(a[0], a[1], a[2], a[3], a[4])
        }),
        "wind_pressure" => {
            common::replay::<T, _>(name, |_, a, _| wind_pressure(a[0], a[1], a[2]))
        }
        "power_law_flow" => {
            common::replay::<T, _>(name, |_, a, _| power_law_flow(a[0], a[1], a[2]))
        }
        "leakage_area" => common::replay::<T, _>(name, |_, a, _| {
            leakage_area(a[0], a[1], a[2], a[3], a[4])
        }),
        "superpose_flows" => {
            common::replay::<T, _>(name, |_, a, _| superpose_flows(a[0], a[1], a[2], a[3]))
        }
        "power_law_fit" => common::replay::<T, _>(name, |v, _, l| {
            power_law_fit(&l[0], &l[1]).map(|f| match v {
                "c" => f.c,
                "n" => f.n,
                _ => f.r_squared,
            })
        }),
        _ => replay_networks::<T>(name),
    }
}

/// The one-node and two-node functions; any other name is a failure.
fn replay_networks<T: Float>(name: &str) -> common::Report {
    match name {
        "rc1_time_constant" => {
            common::replay::<T, _>(name, |_, a, _| rc1_time_constant(a[0], a[1]))
        }
        "rc1_steady" => common::replay::<T, _>(name, |_, a, _| rc1_steady(a[0], a[1], a[2])),
        "rc1_step" => common::replay::<T, _>(name, |_, a, _| {
            rc1_step(a[0], a[1], a[2], a[3], a[4], a[5])
        }),
        "rc1_heat_for_setpoint" => common::replay::<T, _>(name, |_, a, _| {
            rc1_heat_for_setpoint(a[0], a[1], a[2], a[3], a[4], a[5])
        }),
        "two_node_steady" => common::replay::<T, _>(name, |v, a, _| {
            let y = two_node_steady(&node_from(a), a[5], a[6], a[7])?;
            Ok(y[component(v)])
        }),
        "two_node_time_constants" => common::replay::<T, _>(name, |v, a, _| {
            let y = two_node_time_constants(&node_from(a))?;
            Ok(y[component(v)])
        }),
        "two_node_step" => common::replay::<T, _>(name, |v, a, _| {
            let y = two_node_step(&node_from(a), a[5], [a[6], a[7]], a[8], a[9], a[10])?;
            Ok(y[component(v)])
        }),
        other => panic!("no closure for the fixture function {other}"),
    }
}

/// The entries of one type, in the order in which the functions appear in its fixture file.
fn entries<T: Float>(kind: &'static str) -> Vec<Entry> {
    let table = common::Table::read::<T>();
    let column = table.col("function");
    let mut names: Vec<&str> = Vec::new();
    for row in &table.rows {
        if !names.contains(&row[column].as_str()) {
            names.push(&row[column]);
        }
    }
    assert_eq!(names.len(), FUNCTIONS, "{}: functions", table.name);
    names
        .into_iter()
        .map(|name| Entry {
            function: name.to_string(),
            kind,
            report: replay_degree_days::<T>(name),
        })
        .collect()
}

fn all_entries() -> Vec<Entry> {
    let mut all = entries::<f64>("f64");
    all.extend(entries::<f32>("f32"));
    all
}

/// The JSON text of the report, one object per line.
fn report_text(all: &[Entry]) -> String {
    let lines: Vec<String> = all
        .iter()
        .map(|e| {
            let r = e.report;
            format!(
                "{{\"function\": \"{}\", \"type\": \"{}\", \"rows\": {}, \"error_rows\": {}, \
                 \"x_rows\": {}, \"worst\": {:.3}}}",
                e.function, e.kind, r.rows, r.error_rows, r.x_rows, r.worst
            )
        })
        .collect();
    format!("{{\"functions\": [\n{}\n]}}\n", lines.join(",\n"))
}

#[test]
fn report_equals_the_committed_file() {
    let text = report_text(&all_entries());
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "docs", "validation-report.json"]
        .iter()
        .collect();
    if std::env::var("ENERGY_WRITE_REPORT").is_ok_and(|v| v == "1") {
        fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        return;
    }
    let committed =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert_eq!(
        committed,
        text,
        "{} differs; write it again with ENERGY_WRITE_REPORT=1",
        path.display()
    );
}

#[test]
fn worst_is_within_k_and_every_row_is_counted() {
    let all = all_entries();
    assert_eq!(all.len(), 2 * FUNCTIONS);
    for e in &all {
        let worst = e.report.worst;
        assert!(
            worst.is_finite() && worst <= K,
            "{} {}: worst {worst}",
            e.function,
            e.kind
        );
    }
    for kind in ["f64", "f32"] {
        let rows: usize = all
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| e.report.rows)
            .sum();
        assert_eq!(rows, ROWS_PER_TYPE, "{kind}");
    }
}

/// Every row of both fixture files has the tolerance factor that the report is held to.
#[test]
fn every_fixture_row_has_the_same_k() {
    for table in [common::Table::read::<f64>(), common::Table::read::<f32>()] {
        let column = table.col("k");
        assert_eq!(table.rows.len(), ROWS_PER_TYPE, "{}", table.name);
        for row in table.rows.iter().filter(|r| r[column] != "-") {
            assert_eq!(common::num(&row[column]).to_bits(), K.to_bits(), "{row:?}");
        }
    }
}
