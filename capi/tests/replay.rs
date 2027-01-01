//! Replay the scoped fixtures through C and the core, including error details.
#![cfg(test)]

// Run generated number form checks on every platform that runs fixture replay.
#[path = "replay/forms.rs"]
mod forms;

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
    if matches!(text, "" | "-" | "()") {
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
    let bits = |vs: &[T]| vs.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>();
    let expected = code(&row.error, positions);
    let marker = |vs: &[T]| bits(vs).iter().all(|b| *b == 123.0_f64.to_bits());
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
        let errors = spec.errors + usize::from(T::MANTISSA_DIGITS == 24) * spec.extra32;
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

macro_rules! added_call {
    ($row:ident, $params:literal, $result:expr, $f:ident, ($($arg:expr),*), ($($out:ident),+)) => {{
        let params: Vec<_> = $params.split_whitespace().collect();
        let mut positions: Positions = params.iter().enumerate().map(|(i, n)| ((*n).to_owned(), Some(i32::try_from(i).unwrap()))).collect();
        for name in ["t_mean", "days"] {
            if !params.contains(&name) { positions.push((name.to_owned(), None)); }
        }
        compare(&$row, &positions, &params, $result.map(Vec::from), |detail| {
            $(let mut $out: Real = 123.0;)+
            // SAFETY: all inputs are live slices and each output and detail has disjoint writable storage.
            let status = unsafe { $f($($arg,)* $(&raw mut $out,)+ detail) };
            (status, vec![$($out),+])
        })
    }};
}
macro_rules! added_replay {
    ($module:ident, $t:ty, $suffix:literal, [$($name:ident: $f:ident),+]) => {
        mod $module {
            use super::*;
            $(use c::$f as $name;)+
            type Real = $t;
            fn dispatch(row: &Row<'_>, parts: &[&str], kind: i32) -> bool {
                let a = numbers::<Real>(row.args);
                match row.function {
                    "hdd_single_triangle" => {
                        let &[t_min, t_max, base] = a.as_slice() else { panic!("bad scalar") };
                        added_call!(row, "t_min t_max base out", daily::hdd_single_triangle(t_min, t_max, base).map(|v| [v]), hdd_single_triangle, (t_min, t_max, base), (out))
                    }
                    "cdd_single_triangle" => {
                        let &[t_min, t_max, base] = a.as_slice() else { panic!("bad scalar") };
                        added_call!(row, "t_min t_max base out", daily::cdd_single_triangle(t_min, t_max, base).map(|v| [v]), cdd_single_triangle, (t_min, t_max, base), (out))
                    }
                    "hdd_double_triangle" => {
                        let &[t_min, t_max, t_min_next, base] = a.as_slice() else { panic!("bad scalar") };
                        added_call!(row, "t_min t_max t_min_next base out", daily::hdd_double_triangle(t_min, t_max, t_min_next, base).map(|v| [v]), hdd_double_triangle, (t_min, t_max, t_min_next, base), (out))
                    }
                    "cdd_double_triangle" => {
                        let &[t_min, t_max, t_min_next, base] = a.as_slice() else { panic!("bad scalar") };
                        added_call!(row, "t_min t_max t_min_next base out", daily::cdd_double_triangle(t_min, t_max, t_min_next, base).map(|v| [v]), cdd_double_triangle, (t_min, t_max, t_min_next, base), (out))
                    }
                    "ach_from_decay" => {
                        let &[c0, c1, c_out, dt] = a.as_slice() else { panic!("bad scalar") };
                        added_call!(row, "c0 c1 c_out dt out", infiltration::ach_from_decay(c0, c1, c_out, dt).map(|v| [v]), ach_from_decay, (c0, c1, c_out, dt), (out))
                    }
                    "ach_from_constant_injection" => {
                        let &[rate, conc, c_out, volume] = a.as_slice() else { panic!("bad scalar") };
                        added_call!(row, "rate conc c_out volume out", infiltration::ach_from_constant_injection(rate, conc, c_out, volume).map(|v| [v]), ach_from_constant_injection, (rate, conc, c_out, volume), (out))
                    }
                    "hdd_monthly_hitchin" => {
                        let &[t_mean, base, k, days] = a.as_slice() else { panic!("bad scalar") };
                        added_call!(row, "t_mean base k days out", monthly::hdd_monthly_hitchin(t_mean, base, k, days).map(|v| [v]), hdd_monthly_hitchin, (t_mean, base, k, days), (out))
                    }
                    "cdd_monthly_hitchin" => {
                        let &[t_mean, base, k, days] = a.as_slice() else { panic!("bad scalar") };
                        added_call!(row, "t_mean base k days out", monthly::cdd_monthly_hitchin(t_mean, base, k, days).map(|v| [v]), cdd_monthly_hitchin, (t_mean, base, k, days), (out))
                    }
                    "ach_from_decay_series" => {
                        let &[times, conc, background] = parts else { panic!("bad series") };
                        let (times, conc, a) = (numbers::<Real>(times), numbers::<Real>(conc), numbers::<Real>(background));
                        let &[background] = a.as_slice() else { panic!("bad background") };
                        added_call!(row, "times times_len conc conc_len c_out out",
                            infiltration::ach_from_decay_series(&times, &conc, background).map(|v| [v]),
                            ach_from_decay_series, (times.as_ptr(), times.len(), conc.as_ptr(), conc.len(), background), (out))
                    }
                    "degree_days_hitchin_months" => {
                        let &[t, base, k, days] = a.as_slice() else { panic!("bad months") };
                        let months = [[t, days]];
                        added_call!(row, "months n base k kind out",
                            monthly::degree_days_hitchin_months(&months, base, k, c::kind_of(kind).unwrap()).map(|v| [v]),
                            degree_days_hitchin_months, (months.as_ptr(), months.len(), base, k, kind), (out))
                    }
                    "degree_day_regression" | "variable_base_fit" => {
                        let &[temperatures, energy] = parts else { panic!("bad fit") };
                        let (t, e) = (numbers::<Real>(temperatures), numbers::<Real>(energy));
                        if row.function == "degree_day_regression" {
                            let &[base] = a.as_slice() else { panic!("bad base") };
                            added_call!(row, "t_mean t_mean_len energy energy_len base kind intercept slope r_squared",
                                fit::degree_day_regression(&t, &e, base, c::kind_of(kind).unwrap()),
                                degree_day_regression, (t.as_ptr(), t.len(), e.as_ptr(), e.len(), base, kind), (intercept, slope, r_squared))
                        } else {
                            let &[lo, hi, _] = a.as_slice() else { panic!("bad range") };
                            let steps = row.args.rsplit(',').next().unwrap().parse::<usize>().unwrap();
                            added_call!(row, "t_mean t_mean_len energy energy_len kind base_lo base_hi steps base_out intercept slope r_squared",
                                fit::variable_base_fit(&t, &e, c::kind_of(kind).unwrap(), lo, hi, steps),
                                variable_base_fit, (t.as_ptr(), t.len(), e.as_ptr(), e.len(), kind, lo, hi, steps), (base_out, intercept, slope, r_squared))
                        }
                    }
                    _ => return false,
                }
            }
            #[test]
            fn replay_added_exports() {
                let start = std::time::Instant::now();
                let sources = if $suffix == "" {
                    [include_str!("../../tests/data/triangle.tsv"), include_str!("../../tests/data/tracer_gas.tsv"), include_str!("../../tests/data/hitchin.tsv"), include_str!("../../tests/data/variable_base.tsv")]
                } else {
                    [include_str!("../../tests/data/triangle_f32.tsv"), include_str!("../../tests/data/tracer_gas_f32.tsv"), include_str!("../../tests/data/hitchin_f32.tsv"), include_str!("../../tests/data/variable_base_f32.tsv")]
                };
                let mut counts = BTreeMap::<&str, usize>::new();
                for text in sources {
                    for line in text.lines().filter(|l| !l.starts_with('#')) {
                        let fields: Vec<_> = line.split('\t').collect();
                        let (name, variant, args, parts, status) = match fields.as_slice() {
                            [name, variant, args, t, e, status, _, _, _, _] => (*name, *variant, *args, vec![*t, *e], *status),
                            [name, args, status, _, _, _, _] => (*name, "-", *args, args.split(';').collect(), *status),
                            _ => panic!("bad fixture: {line}"),
                        };
                        if ![$(stringify!($name)),+].contains(&name) { continue; }
                        let error = match status {
                            "ok" => "-".to_owned(), "NoValue" => status.to_owned(),
                            s if s.starts_with("InvalidInput:") => s.to_owned(),
                            s => format!("InvalidInput:{s}"),
                        };
                        let row = Row { function: name, variant, args, list: "-", error };
                        assert!(dispatch(&row, &parts, i32::from(variant == "cooling")), "{line}");
                        *counts.entry(name).or_default() += 1;
                    }
                }
                $(assert!(counts.get(stringify!($name)).copied().unwrap_or_default() > 0);)+
                assert!(start.elapsed().as_secs() < 60);
            }
        }
    };
}
added_replay!(added_wide, f64, "", [hdd_single_triangle: rm_energybasic_hdd_single_triangle, cdd_single_triangle: rm_energybasic_cdd_single_triangle, hdd_double_triangle: rm_energybasic_hdd_double_triangle, cdd_double_triangle: rm_energybasic_cdd_double_triangle, ach_from_decay: rm_energybasic_ach_from_decay, ach_from_constant_injection: rm_energybasic_ach_from_constant_injection, hdd_monthly_hitchin: rm_energybasic_hdd_monthly_hitchin, cdd_monthly_hitchin: rm_energybasic_cdd_monthly_hitchin, ach_from_decay_series: rm_energybasic_ach_from_decay_series, degree_days_hitchin_months: rm_energybasic_degree_days_hitchin_months, degree_day_regression: rm_energybasic_degree_day_regression, variable_base_fit: rm_energybasic_variable_base_fit]);
added_replay!(added_narrow, f32, "_f32", [hdd_single_triangle: rm_energybasic_hdd_single_triangle_f32, cdd_single_triangle: rm_energybasic_cdd_single_triangle_f32, hdd_double_triangle: rm_energybasic_hdd_double_triangle_f32, cdd_double_triangle: rm_energybasic_cdd_double_triangle_f32, ach_from_decay: rm_energybasic_ach_from_decay_f32, ach_from_constant_injection: rm_energybasic_ach_from_constant_injection_f32, hdd_monthly_hitchin: rm_energybasic_hdd_monthly_hitchin_f32, cdd_monthly_hitchin: rm_energybasic_cdd_monthly_hitchin_f32, ach_from_decay_series: rm_energybasic_ach_from_decay_series_f32, degree_days_hitchin_months: rm_energybasic_degree_days_hitchin_months_f32, degree_day_regression: rm_energybasic_degree_day_regression_f32, variable_base_fit: rm_energybasic_variable_base_fit_f32]);

macro_rules! remaining_check {
    ($row:ident, $params:expr, $result:expr, $expected:expr, $actual:expr, $call:expr) => {{
        let result = $result;
        let params: Vec<_> = $params.split_whitespace().collect();
        let mut detail = fresh_detail(true);
        // SAFETY: all pointers reference live, disjoint input and output buffers of their stated lengths.
        let status = unsafe { ($call)(&raw mut detail) };
        let wanted = result.err().map_or_else(|| fresh_detail(false), |e| c::fault_of(&e, &params).detail());
        assert_eq!(status, wanted.code, "{:?}", $row);
        assert!(same_detail(&detail, &wanted), "{:?}", $row);
        let bits = |v: &[Real]| v.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&$actual), bits(&$expected), "{:?}", $row);
    }};
}
macro_rules! remaining_replay {
    ($module:ident, $t:ty, $suffix:literal, [$($name:ident: $f:ident),+]) => {
        mod $module {
            use super::*;
            $(use c::$f as $name;)+
            type Real = $t;
            fn wind(row: &Row<'_>) {
                let a = numbers::<Real>(row.args);
                let mut expected = vec![123.0]; let mut actual = expected.clone();
                match row.function {
                    "wind_speed_power_law" => {
                        let &[speed_ref, z_ref, z, alpha] = a.as_slice() else { panic!("bad wind args") };
                        remaining_check!(row, "speed_ref z_ref z alpha out", power_law::wind_speed_power_law(speed_ref, z_ref, z, alpha).map(|v| *expected.first_mut().unwrap() = v), expected, actual,
                            |d| wind_speed_power_law(speed_ref, z_ref, z, alpha, actual.as_mut_ptr(), d));
                    }
                    "wind_speed_log_law" => {
                        let &[speed_ref, z_ref, z, z0] = a.as_slice() else { panic!("bad wind args") };
                        remaining_check!(row, "speed_ref z_ref z z0 out", power_law::wind_speed_log_law(speed_ref, z_ref, z, z0).map(|v| *expected.first_mut().unwrap() = v), expected, actual,
                            |d| wind_speed_log_law(speed_ref, z_ref, z, z0, actual.as_mut_ptr(), d));
                    }
                    "wind_speed_site" => {
                        let &[speed_met, z_met, alpha_met, delta_met, z, alpha, delta] = a.as_slice() else { panic!("bad wind args") };
                        remaining_check!(row, "speed_met z_met alpha_met delta_met z alpha delta out", power_law::wind_speed_site(speed_met, z_met, alpha_met, delta_met, z, alpha, delta).map(|v| *expected.first_mut().unwrap() = v), expected, actual,
                            |d| wind_speed_site(speed_met, z_met, alpha_met, delta_met, z, alpha, delta, actual.as_mut_ptr(), d));
                    }
                    "wind_pressure_at_height" => {
                        let &[rho, cp, speed_ref, z_ref, z, alpha] = a.as_slice() else { panic!("bad wind args") };
                        remaining_check!(row, "rho cp speed_ref z_ref z alpha out", power_law::wind_pressure_at_height(rho, cp, speed_ref, z_ref, z, alpha).map(|v| *expected.first_mut().unwrap() = v), expected, actual,
                            |d| wind_pressure_at_height(rho, cp, speed_ref, z_ref, z, alpha, actual.as_mut_ptr(), d));
                    }
                    _ => unreachable!(),
                }
            }
            fn dispatch(row: &Row<'_>, lists: &[&str]) {
                let a = numbers::<Real>(row.args);
                let mut expected = vec![123.0]; let mut actual = expected.clone();
                match row.function {
                    "neutral_level" | "stack_flows" => {
                        let &[rho, g, ti, to, ref rest @ ..] = a.as_slice() else { panic!("bad leaks") };
                        let leaks: Vec<_> = rest.chunks_exact(3).map(|p| { let &[z, c, n] = p else { unreachable!() }; [z, c, n] }).collect();
                        if row.function == "neutral_level" {
                            remaining_check!(row, "leaks leaks_len rho_out g t_in t_out out",
                                power_law::neutral_level(&leaks, rho, g, ti, to).map(|v| *expected.first_mut().unwrap() = v), expected, actual,
                                |d| neutral_level(leaks.as_ptr(), leaks.len(), rho, g, ti, to, actual.as_mut_ptr(), d));
                        } else {
                            let mut want = vec![123.0; leaks.len()]; let mut got = want.clone();
                            let result = power_law::stack_flows(&leaks, rho, g, ti, to, &mut want).map(|v| *expected.first_mut().unwrap() = v);
                            remaining_check!(row, "leaks leaks_len rho_out g t_in t_out out out_len inflow", result,
                                [want, expected].concat(), [got.clone(), actual.clone()].concat(), |d| {
                                    let code = stack_flows(leaks.as_ptr(), leaks.len(), rho, g, ti, to, got.as_mut_ptr(), got.len(), actual.as_mut_ptr(), d);
                                    code
                                });
                        }
                    }
                    "temperature_bins" | "degree_days_from_bins" | "bin_energy" => {
                        let &[temps, hours] = lists else { panic!("bad bins") };
                        let temps = numbers::<Real>(temps); let hours = numbers::<Real>(hours);
                        if row.function == "temperature_bins" {
                            let &[lowest, width] = a.as_slice() else { panic!("bad bins args") };
                            expected = hours.clone(); actual = hours;
                            remaining_check!(row, "temps temps_len lowest width out out_len",
                                series::temperature_bins(&temps, lowest, width, &mut expected), expected, actual,
                                |d| temperature_bins(temps.as_ptr(), temps.len(), lowest, width, actual.as_mut_ptr(), actual.len(), d));
                        } else if row.function == "degree_days_from_bins" {
                            let &[base] = a.as_slice() else { panic!("bad base") };
                            let kind = i32::from(row.variant == "cooling");
                            remaining_check!(row, "bin_temps bin_temps_len hours hours_len base kind out",
                                series::degree_days_from_bins(&temps, &hours, base, c::kind_of(kind).unwrap()).map(|v| *expected.first_mut().unwrap() = v), expected, actual,
                                |d| degree_days_from_bins(temps.as_ptr(), temps.len(), hours.as_ptr(), hours.len(), base, kind, actual.as_mut_ptr(), d));
                        } else {
                            let &[ua, balance, efficiency] = a.as_slice() else { panic!("bad energy") };
                            remaining_check!(row, "bin_temps bin_temps_len hours hours_len ua balance efficiency out",
                                series::bin_energy(&temps, &hours, ua, balance, efficiency).map(|v| *expected.first_mut().unwrap() = v), expected, actual,
                                |d| bin_energy(temps.as_ptr(), temps.len(), hours.as_ptr(), hours.len(), ua, balance, efficiency, actual.as_mut_ptr(), d));
                        }
                    }
                    "rc1_simulate" | "rc1_heat_for_setpoints" => {
                        let &[r, c, dt, t0] = a.as_slice() else { panic!("bad rc1") };
                        let &[t, q] = lists else { panic!("bad series") };
                        let (t, q) = (numbers::<Real>(t), numbers::<Real>(q));
                        expected = vec![123.0; t.len()]; actual = expected.clone();
                        let (core, export): (fn(Real, Real, Real, Real, &[Real], &[Real], &mut [Real]) -> Result<(), Error>, unsafe extern "C" fn(_, _, _, _, _, _, _, _, _, _, _) -> _) =
                            if row.function == "rc1_simulate" { (rc1::rc1_simulate::<Real>, rc1_simulate) } else { (rc1::rc1_heat_for_setpoints::<Real>, rc1_heat_for_setpoints) };
                        let params = if row.function == "rc1_simulate" { "r c dt t0 t_out t_out_len q q_len out out_len" } else { "r c dt t0 t_out t_out_len t_set t_set_len out out_len" };
                        remaining_check!(row, params, core(r, c, dt, t0, &t, &q, &mut expected), expected, actual,
                            |d| export(r, c, dt, t0, t.as_ptr(), t.len(), q.as_ptr(), q.len(), actual.as_mut_ptr(), actual.len(), d));
                    }
                    "two_node_simulate" => {
                        let &[ca, cm, go, gm, gmo, dt, ta, tm] = a.as_slice() else { panic!("bad rc2") };
                        let net = Net { c_air: ca, c_mass: cm, g_air_out: go, g_air_mass: gm, g_mass_out: gmo };
                        let core = TwoNode { c_air: ca, c_mass: cm, g_air_out: go, g_air_mass: gm, g_mass_out: gmo };
                        let &[t, qa, qm] = lists else { panic!("bad rc2 series") };
                        let (t, qa, qm) = (numbers::<Real>(t), numbers::<Real>(qa), numbers::<Real>(qm));
                        let mut want = vec![[123.0; 2]; t.len()]; let mut got = want.clone();
                        remaining_check!(row, "net dt state t_out t_out_len q_air q_air_len q_mass q_mass_len out out_len",
                            rc2::two_node_simulate(&core, dt, [ta, tm], &t, &qa, &qm, &mut want), want.concat(), got.concat(),
                            |d| two_node_simulate(&net, dt, &[ta, tm], t.as_ptr(), t.len(), qa.as_ptr(), qa.len(), qm.as_ptr(), qm.len(), got.as_mut_ptr(), got.len(), d));
                    }
                    _ => wind(row),
                }
            }
            #[test]
            fn replay_requested_exports() {
                let start = std::time::Instant::now(); let mut counts = BTreeMap::new(); let mut skipped = 0;
                for source in ["wind_profile", "neutral_level", "bins", "rc1_series", "rc2_series"] {
                    let path = format!("{}/../tests/data/{source}{}.tsv", env!("CARGO_MANIFEST_DIR"), $suffix);
                    let text = std::fs::read_to_string(path).unwrap();
                    for line in text.lines().filter(|l| !l.starts_with('#') && !l.starts_with("function")) {
                        let fields: Vec<_> = line.split('\t').collect();
                        let (name, variant, args, lists, status) = match fields.as_slice() {
                            [n, a, e, _, _, _, _] if source == "rc1_series" => (*n, "-", *a, e.split('|').collect(), "ok"),
                            [n, a, e, _, _, _, _] => (*n, "-", *a, vec![], *e),
                            [n, v, a, t, h, e, _, _, _, _] => (*n, *v, *a, vec![*t, *h], *e),
                            [n, v, a, l, e, _, _, _, _] => (*n, *v, *a, l.split('|').collect(), *e),
                            _ => panic!("bad fixture"),
                        };
                        if ![$(stringify!($name)),+].contains(&name) { skipped += 1; continue; }
                        let row = Row { function: name, variant, args, list: "-", error: status.to_owned() };
                        dispatch(&row, &lists); *counts.entry(name.to_owned()).or_insert(0) += 1;
                    }
                }
                $(assert!(counts.get(stringify!($name)).copied().unwrap_or(0) > 0);)+
                println!("requested exports {}: {counts:?}; {skipped} skipped", stringify!($t));
                assert!(start.elapsed().as_secs() < 60);
            }
        }
    };
}
remaining_replay!(remaining_wide, f64, "", [wind_speed_power_law: rm_energybasic_wind_speed_power_law, wind_speed_log_law: rm_energybasic_wind_speed_log_law, wind_speed_site: rm_energybasic_wind_speed_site, wind_pressure_at_height: rm_energybasic_wind_pressure_at_height, neutral_level: rm_energybasic_neutral_level, stack_flows: rm_energybasic_stack_flows, rc1_simulate: rm_energybasic_rc1_simulate, rc1_heat_for_setpoints: rm_energybasic_rc1_heat_for_setpoints, two_node_simulate: rm_energybasic_two_node_simulate, temperature_bins: rm_energybasic_temperature_bins, degree_days_from_bins: rm_energybasic_degree_days_from_bins, bin_energy: rm_energybasic_bin_energy]);
remaining_replay!(remaining_narrow, f32, "_f32", [wind_speed_power_law: rm_energybasic_wind_speed_power_law_f32, wind_speed_log_law: rm_energybasic_wind_speed_log_law_f32, wind_speed_site: rm_energybasic_wind_speed_site_f32, wind_pressure_at_height: rm_energybasic_wind_pressure_at_height_f32, neutral_level: rm_energybasic_neutral_level_f32, stack_flows: rm_energybasic_stack_flows_f32, rc1_simulate: rm_energybasic_rc1_simulate_f32, rc1_heat_for_setpoints: rm_energybasic_rc1_heat_for_setpoints_f32, two_node_simulate: rm_energybasic_two_node_simulate_f32, temperature_bins: rm_energybasic_temperature_bins_f32, degree_days_from_bins: rm_energybasic_degree_days_from_bins_f32, bin_energy: rm_energybasic_bin_energy_f32]);
