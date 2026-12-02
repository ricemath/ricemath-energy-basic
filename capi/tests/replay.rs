//! Replay the scoped fixtures through C and the core, including error details.
#![cfg(test)]

use core::ptr;
use ricemath_energy_basic::{
    Error, Float, TwoNode, balance, daily, fit, infiltration, monthly, power_law, rc1, rc2, series,
    sine,
};
use ricemath_energy_basic_capi::{
    self as c, RmEnergybasicErrorDetail as Detail, RmEnergybasicPowerLawFit as Fit,
    RmEnergybasicTwoNode as Net,
};
use std::collections::BTreeMap;

#[derive(Debug)]
struct Row<'a> {
    function: &'a str,
    variant: &'a str,
    args: &'a str,
    list: &'a str,
    error: String,
}
fn numbers<T: Float>(text: &str) -> Vec<T> {
    if matches!(text, "-" | "()") {
        return Vec::new();
    }
    text.split([';', ','])
        .map(|s| T::from_f64(s.parse::<f64>().unwrap()))
        .collect()
}
fn fresh_detail(dirty: bool) -> Detail {
    let n = u32::from(dirty);
    Detail {
        code: -i32::try_from(n).unwrap(),
        set: n,
        expected: u64::from(n),
        found: u64::from(n),
        index: u64::from(n),
        expected_value: f64::from(n),
        found_value: f64::from(n),
        field: [core::ffi::c_char::from_ne_bytes([u8::try_from(n).unwrap()]); 32],
        reason: [core::ffi::c_char::from_ne_bytes([u8::try_from(n).unwrap()]); 128],
    }
}
type Positions = Vec<(String, Option<i32>)>;
#[derive(Debug)]
struct Spec {
    name: &'static str,
    rows: usize,
    errors: usize,
    extra32: usize,
    cutoff: bool,
    positions: Positions,
}
fn code(error: &str, positions: &Positions) -> Option<i32> {
    match error {
        "-" => Some(0),
        "NoValue" => Some(2),
        _ => {
            let field = error.strip_prefix("InvalidInput:")?;
            positions
                .iter()
                .find(|(name, _)| name == field)
                .map(|(_, position)| position.map_or(1, |p| 1 + 256 * (p + 1)))
        }
    }
}
fn same_detail(a: &Detail, b: &Detail) -> bool {
    a == b
        && a.expected_value.to_bits() == b.expected_value.to_bits()
        && a.found_value.to_bits() == b.found_value.to_bits()
}
fn compare<T: Float>(
    row: &Row<'_>,
    positions: &Positions,
    params: &[&str],
    core: Result<Vec<T>, Error>,
    mut call: impl FnMut(*mut Detail) -> (i32, Vec<T>),
) -> bool {
    let mut detail = fresh_detail(true);
    let (status, output) = call(&raw mut detail);
    // Conversion to f64 is exact for f32, including signed zero; these bits preserve equality.
    let bits = |values: &[T]| {
        values
            .iter()
            .map(|v| v.to_f64().to_bits())
            .collect::<Vec<_>>()
    };
    let expected = code(&row.error, positions);
    let marker = |values: &[T]| {
        values
            .iter()
            .all(|v| v.to_f64().to_bits() == 123.0_f64.to_bits())
    };
    match core {
        Ok(values) => {
            row.error == "-"
                && expected == Some(status)
                && status == 0
                && bits(&values) == bits(&output)
                && same_detail(&detail, &fresh_detail(false))
        }
        Err(error) => {
            let (text, field) = match &error {
                Error::InvalidInput { name, .. } => (format!("InvalidInput:{name}"), *name),
                Error::NoValue { .. } => ("NoValue".to_owned(), ""),
                _ => return false,
            };
            let field_bytes: Vec<_> = detail
                .field
                .iter()
                .take_while(|v| **v != 0)
                .map(|v| v.to_ne_bytes()[0])
                .collect();
            let (null_status, null_output) = call(ptr::null_mut());
            row.error == text
                && expected == Some(status)
                && marker(&output)
                && same_detail(&detail, &c::fault_of(&error, params).detail())
                && field_bytes == field.as_bytes()
                && null_status == status
                && marker(&null_output)
        }
    }
}
fn selectors(variant: &str) -> Option<(i32, i32)> {
    let (kind, method) = variant.split_once('/')?;
    let kind = match kind {
        "heating" => 0,
        "cooling" => 1,
        _ => return None,
    };
    let method = match method {
        "mean" => 0,
        "met_office" => 1,
        "single_sine" => 2,
        _ => return None,
    };
    Some((kind, method))
}
fn supported(row: &Row<'_>) -> bool {
    match row.function {
        "two_node_steady" | "two_node_step" => matches!(row.variant, "air" | "mass"),
        "two_node_time_constants" => matches!(row.variant, "long" | "short"),
        "power_law_fit" => matches!(row.variant, "c" | "n" | "r2"),
        "degree_day_sum" => selectors(row.variant).is_some(),
        _ => row.variant == "-",
    }
}
fn replay<T: Float>(
    file: &str,
    text: &str,
    cutoff: bool,
    dispatch: impl Fn(&Row<'_>, &Positions) -> bool,
) {
    let specs: Vec<_> = specifications()
        .into_iter()
        .filter(|s| s.cutoff == cutoff)
        .collect();
    let mut counts = BTreeMap::<&str, (usize, usize)>::new();
    let mut failures = Vec::new();
    let mut skipped = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        if !cutoff && fields[0] == "function" {
            continue;
        }
        assert_eq!(fields.len(), if cutoff { 7 } else { 9 }, "{file}: {line}");
        let (function, variant, args, list, error) = if cutoff {
            let error = match fields[2] {
                "ok" => "-".to_owned(),
                "NoValue" => "NoValue".to_owned(),
                s => format!("InvalidInput:{s}"),
            };
            (fields[0], "-", fields[1], "-", error)
        } else {
            (
                fields[0],
                fields[1],
                fields[2],
                fields[3],
                fields[4].to_owned(),
            )
        };
        let row = Row {
            function,
            variant,
            args,
            list,
            error,
        };
        let Some(spec) = specs
            .iter()
            .find(|s| s.name == row.function)
            .filter(|_| supported(&row))
        else {
            skipped += 1;
            continue;
        };
        let count = counts.entry(spec.name).or_default();
        count.0 += 1;
        count.1 += usize::from(row.error != "-");
        if !dispatch(&row, &spec.positions) && failures.len() < 20 {
            failures.push(format!("{file}: {row:?}"));
        }
    }
    for spec in &specs {
        let got = counts.get(spec.name).copied().unwrap_or_default();
        let errors = spec.errors
            + if T::MANTISSA_DIGITS == 24 {
                spec.extra32
            } else {
                0
            };
        assert!(
            got.0 >= spec.rows && got.1 >= errors,
            "{file}: {} counts {got:?}, minima ({}, {errors})",
            spec.name,
            spec.rows
        );
    }
    let totals = counts
        .values()
        .fold((0, 0), |(r, e), (nr, ne)| (r + nr, e + ne));
    println!(
        "{file}: {} rows, {} error rows, {skipped} skipped",
        totals.0, totals.1
    );
    assert!(
        failures.is_empty(),
        "failed rows (up to 20):\n{}",
        failures.join("\n")
    );
}
// Each invocation creates fresh output storage, including the null-detail retry.
macro_rules! invoke {
    ($row:expr, $positions:expr, $params:expr, $result:expr;
     $out:ident = $init:expr => $function:ident($($arg:expr),*); $values:expr) => {
        compare($row, $positions, $params, $result, |detail| {
            let mut $out = $init;
            // SAFETY: inputs are readable for their stated lengths; fresh output and optional detail are disjoint.
            let status = unsafe { $function($($arg,)* &raw mut $out, detail) };
            (status, $values)
        })
    };
}
macro_rules! other {
    () => {
        fn network(row: &Row<'_>, positions: &Positions, a: &[Real]) -> bool {
            let net = Net { c_air: a[0], c_mass: a[1], g_air_out: a[2], g_air_mass: a[3], g_mass_out: a[4] };
            let core = TwoNode { c_air: a[0], c_mass: a[1], g_air_out: a[2], g_air_mass: a[3], g_mass_out: a[4] };
            match row.function {
                "two_node_steady" => {
                    assert_eq!(a.len(), 8);
                    let result = rc2::two_node_steady(&core, a[5], a[6], a[7]).map(Vec::from);
                    invoke!(row, positions, &["net", "t_out", "q_air", "q_mass", "out"], result;
                        out = [123.0; 2] => c_steady(&raw const net, a[5], a[6], a[7]); out.to_vec())
                }
                "two_node_time_constants" => {
                    assert_eq!(a.len(), 5);
                    let result = rc2::two_node_time_constants(&core).map(Vec::from);
                    invoke!(row, positions, &["net", "out"], result;
                        out = [123.0; 2] => c_tau(&raw const net); out.to_vec())
                }
                _ => {
                    assert_eq!(a.len(), 11);
                    let state = [a[6], a[7]];
                    let result = rc2::two_node_step(&core, a[5], state, a[8], a[9], a[10]).map(Vec::from);
                    invoke!(row, positions, &["net", "dt", "state", "t_out", "q_air", "q_mass", "out"], result;
                        out = [123.0; 2] => c_step(&raw const net, a[5], &raw const state, a[8], a[9], a[10]); out.to_vec())
                }
            }
        }
        fn other(row: &Row<'_>, positions: &Positions) -> bool {
            let a = numbers::<Real>(row.args);
            let lists: Vec<Vec<Real>> = if row.list == "-" { Vec::new() } else { row.list.split('|').map(numbers).collect() };
            match row.function {
                "two_node_steady" | "two_node_time_constants" | "two_node_step" => {
                    assert!(lists.is_empty());
                    network(row, positions, &a)
                }
                "power_law_fit" => {
                    assert!(a.is_empty()); assert_eq!(lists.len(), 2);
                    let (dp, q) = (&lists[0], &lists[1]);
                    let result = fit::power_law_fit(dp, q).map(|f| vec![f.c, f.n, f.r_squared]);
                    invoke!(row, positions, &["dp", "dp_len", "q", "q_len", "out"], result;
                        out = Fit { c: 123.0, n: 123.0, r_squared: 123.0 } => c_fit(dp.as_ptr(), dp.len(), q.as_ptr(), q.len()); vec![out.c, out.n, out.r_squared])
                }
                "hdd_hourly" | "cdd_hourly" => {
                    assert_eq!(a.len(), 1); assert_eq!(lists.len(), 1);
                    let temps = &lists[0];
                    let (core, c_fn): (_, Hourly) = if row.function == "hdd_hourly" { (series::hdd_hourly(temps, a[0]), c_hdd) } else { (series::cdd_hourly(temps, a[0]), c_cdd) };
                    invoke!(row, positions, &["temps", "n", "base", "out"], core.map(|v| vec![v]);
                        out = 123.0 => c_fn(temps.as_ptr(), temps.len(), a[0]); vec![out])
                }
                "degree_day_sum" => {
                    assert_eq!(a.len(), 1); assert_eq!(lists.len(), 1); assert_eq!(lists[0].len() % 2, 0);
                    let days: Vec<_> = lists[0].chunks_exact(2).map(|p| [p[0], p[1]]).collect();
                    let (kind, method) = selectors(row.variant).unwrap();
                    let result = series::degree_day_sum(&days, a[0], c::kind_of(kind).unwrap(), c::method_of(method).unwrap());
                    invoke!(row, positions, &["days", "n", "base", "kind", "method", "out"], result.map(|v| vec![v]);
                        out = 123.0 => c_sum(days.as_ptr(), days.len(), a[0], kind, method); vec![out])
                }
                _ => unreachable!("unscoped function {}", row.function),
            }
        }
    };
}
macro_rules! scalars {
    ($($path:path, $c64:ident, $c32:ident, ($($arg:ident),+), $rows:literal, $errors:literal, $extra:literal, $cut:literal;)+) => {
        fn specifications() -> Vec<Spec> {
            let mut specs = vec![$(Spec { name: stringify!($c64).strip_prefix("rm_energybasic_").unwrap(), rows: $rows, errors: $errors, extra32: $extra, cutoff: $cut,
                positions: [$(stringify!($arg)),+].into_iter().enumerate().map(|(i, n)| (n.to_owned(), Some(i32::try_from(i).unwrap()))).collect() }),+];
            other_specs(&mut specs);
            specs
        }
        scalars!(@module wide, f64, [rm_energybasic_two_node_steady, rm_energybasic_two_node_time_constants, rm_energybasic_two_node_step, rm_energybasic_power_law_fit, rm_energybasic_hdd_hourly, rm_energybasic_cdd_hourly, rm_energybasic_degree_day_sum], [$($path, $c64, ($($arg),+);)+]);
        scalars!(@module narrow, f32, [rm_energybasic_two_node_steady_f32, rm_energybasic_two_node_time_constants_f32, rm_energybasic_two_node_step_f32, rm_energybasic_power_law_fit_f32, rm_energybasic_hdd_hourly_f32, rm_energybasic_cdd_hourly_f32, rm_energybasic_degree_day_sum_f32], [$($path, $c32, ($($arg),+);)+]);
    };
    (@module $module:ident, $t:ty, [$steady:ident, $tau:ident, $step:ident, $fit:ident, $hdd:ident, $cdd:ident, $sum:ident], [$($path:path, $c_fn:ident, ($($arg:ident),+);)+]) => {
        mod $module {
            use super::*;
            use c::{$steady as c_steady, $tau as c_tau, $step as c_step, $fit as c_fit, $hdd as c_hdd, $cdd as c_cdd, $sum as c_sum};
            type Real = $t;
            type Hourly = unsafe extern "C" fn(*const Real, usize, Real, *mut Real, *mut Detail) -> i32;
            fn dispatch(row: &Row<'_>, positions: &Positions) -> bool {
                match row.function {
                    $(name if name == stringify!($c_fn).trim_end_matches("_f32").strip_prefix("rm_energybasic_").unwrap() => {
                        assert_eq!(row.list, "-");
                        let a = numbers::<Real>(row.args);
                        let &[$($arg),+] = a.as_slice() else { panic!("bad argument count: {row:?}") };
                        compare(row, positions, &[$(stringify!($arg)),+, "out"], $path($($arg),+).map(|v| vec![v]), |detail| {
                            let mut out = 123.0;
                            // SAFETY: out and optional detail are disjoint writable caller storage.
                            let status = unsafe { c::$c_fn($($arg),+, &raw mut out, detail) };
                            (status, vec![out])
                        })
                    },)+
                    _ => other(row, positions),
                }
            }
            other!();
            #[test]
            fn replay_all_fixtures() {
                let start = std::time::Instant::now();
                if Real::MANTISSA_DIGITS == 53 {
                    replay::<Real>("values.tsv", include_str!("../../tests/fixtures/values.tsv"), false, dispatch);
                    replay::<Real>("sine_cutoff.tsv", include_str!("../../tests/data/sine_cutoff.tsv"), true, dispatch);
                } else {
                    replay::<Real>("values_f32.tsv", include_str!("../../tests/fixtures/values_f32.tsv"), false, dispatch);
                    replay::<Real>("sine_cutoff_f32.tsv", include_str!("../../tests/data/sine_cutoff_f32.tsv"), true, dispatch);
                }
                println!("replay {}: {:.6} seconds", stringify!($t), start.elapsed().as_secs_f64());
                assert!(start.elapsed().as_secs() < 60);
            }
        }
    };
}
scalars! {
    daily::hdd_mean, rm_energybasic_hdd_mean, rm_energybasic_hdd_mean_f32, (t_min, t_max, base), 78, 10, 1, false;
    daily::cdd_mean, rm_energybasic_cdd_mean, rm_energybasic_cdd_mean_f32, (t_min, t_max, base), 78, 10, 0, false;
    daily::hdd_met_office, rm_energybasic_hdd_met_office, rm_energybasic_hdd_met_office_f32, (t_min, t_max, base), 78, 10, 1, false;
    daily::cdd_met_office, rm_energybasic_cdd_met_office, rm_energybasic_cdd_met_office_f32, (t_min, t_max, base), 78, 10, 0, false;
    sine::hdd_single_sine, rm_energybasic_hdd_single_sine, rm_energybasic_hdd_single_sine_f32, (t_min, t_max, base), 78, 10, 1, false;
    sine::cdd_single_sine, rm_energybasic_cdd_single_sine, rm_energybasic_cdd_single_sine_f32, (t_min, t_max, base), 78, 10, 0, false;
    sine::hdd_double_sine, rm_energybasic_hdd_double_sine, rm_energybasic_hdd_double_sine_f32, (t_min, t_max, t_min_next, base), 42, 14, 0, false;
    sine::cdd_double_sine, rm_energybasic_cdd_double_sine, rm_energybasic_cdd_double_sine_f32, (t_min, t_max, t_min_next, base), 42, 14, 0, false;
    monthly::hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs, rm_energybasic_hdd_monthly_erbs_f32, (t_mean, sigma, base, days), 102, 14, 0, false;
    monthly::cdd_monthly_erbs, rm_energybasic_cdd_monthly_erbs, rm_energybasic_cdd_monthly_erbs_f32, (t_mean, sigma, base, days), 102, 14, 0, false;
    balance::balance_point, rm_energybasic_balance_point, rm_energybasic_balance_point_f32, (t_set, gains, ua), 46, 10, 0, false;
    balance::degree_day_energy, rm_energybasic_degree_day_energy, rm_energybasic_degree_day_energy_f32, (ua, degree_days, efficiency), 37, 10, 0, false;
    balance::ua_from_energy, rm_energybasic_ua_from_energy, rm_energybasic_ua_from_energy_f32, (energy, degree_days, efficiency), 29, 11, 0, false;
    rc1::rc1_time_constant, rm_energybasic_rc1_time_constant, rm_energybasic_rc1_time_constant_f32, (r, c), 18, 8, 1, false;
    rc1::rc1_steady, rm_energybasic_rc1_steady, rm_energybasic_rc1_steady_f32, (r, t_out, q), 28, 10, 0, false;
    rc1::rc1_step, rm_energybasic_rc1_step, rm_energybasic_rc1_step_f32, (r, c, dt, t0, t_out, q), 116, 20, 0, false;
    rc1::rc1_heat_for_setpoint, rm_energybasic_rc1_heat_for_setpoint, rm_energybasic_rc1_heat_for_setpoint_f32, (r, c, dt, t0, t_out, t_set), 54, 21, 1, false;
    infiltration::sherman_grimsrud_flow, rm_energybasic_sherman_grimsrud_flow, rm_energybasic_sherman_grimsrud_flow_f32, (ela, dt, wind, c_stack, c_wind), 207, 15, 0, false;
    infiltration::enhanced_flow, rm_energybasic_enhanced_flow, rm_energybasic_enhanced_flow_f32, (c, n, dt, wind, c_stack, c_wind, shelter), 165, 21, 0, false;
    infiltration::air_changes_per_hour, rm_energybasic_air_changes_per_hour, rm_energybasic_air_changes_per_hour_f32, (flow, volume), 15, 7, 0, false;
    power_law::stack_pressure, rm_energybasic_stack_pressure, rm_energybasic_stack_pressure_f32, (rho_out, g, height, t_in, t_out), 43, 19, 0, false;
    power_law::wind_pressure, rm_energybasic_wind_pressure, rm_energybasic_wind_pressure_f32, (rho, cp, speed), 28, 10, 0, false;
    power_law::power_law_flow, rm_energybasic_power_law_flow, rm_energybasic_power_law_flow_f32, (c, n, dp), 45, 9, 0, false;
    power_law::leakage_area, rm_energybasic_leakage_area, rm_energybasic_leakage_area_f32, (c, n, dp_ref, rho, cd), 54, 18, 0, false;
    power_law::superpose_flows, rm_energybasic_superpose_flows, rm_energybasic_superpose_flows_f32, (q_stack, q_wind, n, b), 67, 13, 0, false;
    sine::cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal, rm_energybasic_cdd_single_sine_horizontal_f32, (t_min, t_max, base, upper), 58, 15, 1, true;
    sine::cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical, rm_energybasic_cdd_single_sine_vertical_f32, (t_min, t_max, base, upper), 58, 15, 1, true;
    sine::cdd_double_sine_horizontal, rm_energybasic_cdd_double_sine_horizontal, rm_energybasic_cdd_double_sine_horizontal_f32, (t_min, t_max, t_min_next, base, upper), 62, 19, 1, true;
    sine::cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical, rm_energybasic_cdd_double_sine_vertical_f32, (t_min, t_max, t_min_next, base, upper), 62, 19, 1, true;
}
macro_rules! other_specs {
    ($specs:ident; $($name:literal, $rows:literal, $errors:literal, $positions:literal;)+) => {$(
        $specs.push(Spec { name: $name, rows: $rows, errors: $errors, extra32: 0, cutoff: false,
            positions: $positions.split_whitespace().map(|s| {
                let (field, pos) = s.split_once(':').unwrap();
                (field.to_owned(), Some(pos.parse().unwrap()))
            }).collect() });
    )+};
}
fn other_specs(specs: &mut Vec<Spec>) {
    // Explicit core error names and C positions, independent of the library aliases.
    other_specs! { specs;
        "two_node_steady", 124, 28, "c_air:0 c_mass:0 g_air_out:0 g_air_mass:0 g_mass_out:0 t_out:1 q_air:2 q_mass:3";
        "two_node_time_constants", 31, 19, "c_air:0 c_mass:0 g_air_out:0 g_air_mass:0 g_mass_out:0";
        "two_node_step", 277, 37, "c_air:0 c_mass:0 g_air_out:0 g_air_mass:0 g_mass_out:0 dt:1 state:2 t_out:3 q_air:4 q_mass:5";
        "power_law_fit", 27, 12, "dp:0 q:2";
        "hdd_hourly", 29, 9, "temps:0 base:2";
        "cdd_hourly", 29, 9, "temps:0 base:2";
        "degree_day_sum", 61, 7, "days:0 t_min:0 t_max:0 base:2";
    }
}
