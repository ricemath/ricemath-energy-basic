//! The plain calls stay as they are: a pinned list of public Rust signatures, of the functions
//! of the C header, and of the result bits (f64 and f32) of the scalar functions at normal points.
//!
// not here: version: gives a text, no result bits to pin
// not here: error_kind: C-header helper for the error code, no number result
// not here: error_kind_name: C-header helper that gives a text
// not here: note_text: C-header helper that gives a text
// not here: batch_kernel: names the kernel of the batch functions, no number result
//! The whole-task functions `heating_energy_year` and `heating_energy_from_degree_days` are pinned by
//! their replayed fixtures in `tests/whole_task.rs`.
//!
//! The data is `tests/data/plain_api.txt`. The test reads it and never writes it. A pinned line
//! that is missing or changed fails the test and names the function. A new function is allowed.
//! To write the data again after a change that the owner approved, run from the repository root:
//!
//! ```sh
//! cargo test --offline --locked --test plain_api_unchanged -- --ignored --exact --nocapture \
//!     print_plain_api | sed -n 's/^@@ //p' > tests/data/plain_api.txt
//! ```

use core::fmt::Debug;
use ricemath_energy_basic::daily::{
    cdd_double_triangle, cdd_single_triangle, hdd_double_triangle, hdd_single_triangle,
};
use ricemath_energy_basic::infiltration::{ach_from_constant_injection, ach_from_decay};
use ricemath_energy_basic::monthly::{cdd_monthly_hitchin, hdd_monthly_hitchin};
use ricemath_energy_basic::power_law::{
    wind_pressure_at_height, wind_speed_log_law, wind_speed_power_law, wind_speed_site,
};
use ricemath_energy_basic::sine::{
    cdd_double_sine_horizontal, cdd_double_sine_vertical, cdd_single_sine_horizontal,
    cdd_single_sine_vertical,
};
use ricemath_energy_basic::{
    air_changes_per_hour, balance_point, cdd_double_sine, cdd_mean, cdd_met_office,
    cdd_monthly_erbs, cdd_single_sine, degree_day_energy, enhanced_flow, hdd_double_sine, hdd_mean,
    hdd_met_office, hdd_monthly_erbs, hdd_single_sine, leakage_area, power_law_flow,
    rc1_heat_for_setpoint, rc1_steady, rc1_step, rc1_time_constant, sherman_grimsrud_flow,
    stack_pressure, superpose_flows, ua_from_energy, wind_pressure,
};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const HEADER: &str = "capi/include/ricemath_energybasic.h";

/// One result line: the function, the type, the point number and the bits or the error.
fn result_line<T, B: core::fmt::LowerHex, E: Debug>(
    name: &str,
    ty: &str,
    point: usize,
    r: Result<T, E>,
    bits: impl Fn(T) -> B,
) -> String {
    match r {
        Ok(v) => format!("res {name} {ty} {point} {:x}", bits(v)),
        Err(e) => format!("res {name} {ty} {point} err {e:?}"),
    }
}

/// Calls one scalar function at each point, for f64 and for f32 (the literals take the type).
macro_rules! pin {
    ($out:ident, $f:ident; $( ($($a:expr),+) ),+ $(,)?) => {{
        let mut point = 0_usize;
        $(
            $out.push(result_line(stringify!($f), "f64", point, $f::<f64>($($a),+), f64::to_bits));
            $out.push(result_line(stringify!($f), "f32", point, $f::<f32>($($a),+), f32::to_bits));
            point += 1;
        )+
        let _ = point;
    }};
}

/// The result lines of every public scalar function that takes numbers and returns one number.
fn result_lines() -> Vec<String> {
    let mut o: Vec<String> = Vec::new();
    pin!(o, balance_point; (18.0, 500.0, 250.0), (20.0, 800.0, 300.0), (15.5, 300.0, 120.0));
    pin!(o, degree_day_energy; (250.0, 2500.0, 0.9), (300.0, 1800.0, 0.85), (120.0, 3000.0, 0.95));
    pin!(o, ua_from_energy; (500_000.0, 2500.0, 0.9), (800_000.0, 1800.0, 0.85), (300_000.0, 3000.0, 0.95));
    pin!(o, hdd_single_triangle; (2.0, 12.0, 15.5), (8.0, 20.0, 15.5), (14.0, 24.0, 15.5));
    pin!(o, cdd_single_triangle; (2.0, 12.0, 15.5), (8.0, 20.0, 15.5), (14.0, 24.0, 15.5));
    pin!(o, hdd_double_triangle; (2.0, 12.0, 4.0, 15.5), (8.0, 20.0, 9.0, 15.5), (14.0, 24.0, 13.0, 15.5));
    pin!(o, cdd_double_triangle; (2.0, 12.0, 4.0, 15.5), (8.0, 20.0, 9.0, 15.5), (14.0, 24.0, 13.0, 15.5));
    pin!(o, hdd_mean; (2.0, 12.0, 15.5), (8.0, 20.0, 15.5), (14.0, 24.0, 15.5));
    pin!(o, cdd_mean; (2.0, 12.0, 15.5), (8.0, 20.0, 15.5), (14.0, 24.0, 15.5));
    pin!(o, hdd_met_office; (2.0, 12.0, 15.5), (8.0, 20.0, 15.5), (14.0, 24.0, 15.5));
    pin!(o, cdd_met_office; (2.0, 12.0, 15.5), (8.0, 20.0, 15.5), (14.0, 24.0, 15.5));
    pin!(o, hdd_single_sine; (2.0, 12.0, 15.5), (8.0, 20.0, 15.5), (14.0, 24.0, 15.5));
    pin!(o, cdd_single_sine; (2.0, 12.0, 15.5), (8.0, 20.0, 15.5), (14.0, 24.0, 15.5));
    pin!(o, hdd_double_sine; (2.0, 12.0, 4.0, 15.5), (8.0, 20.0, 9.0, 15.5), (14.0, 24.0, 13.0, 15.5));
    pin!(o, cdd_double_sine; (2.0, 12.0, 4.0, 15.5), (8.0, 20.0, 9.0, 15.5), (14.0, 24.0, 13.0, 15.5));
    pin!(o, cdd_single_sine_horizontal; (8.0, 24.0, 15.5, 20.0), (14.0, 30.0, 15.5, 22.0), (2.0, 12.0, 15.5, 20.0));
    pin!(o, cdd_single_sine_vertical; (8.0, 24.0, 15.5, 20.0), (14.0, 30.0, 15.5, 22.0), (2.0, 12.0, 15.5, 20.0));
    pin!(o, cdd_double_sine_horizontal; (8.0, 24.0, 9.0, 15.5, 20.0), (14.0, 30.0, 15.0, 15.5, 22.0), (2.0, 12.0, 4.0, 15.5, 20.0));
    pin!(o, cdd_double_sine_vertical; (8.0, 24.0, 9.0, 15.5, 20.0), (14.0, 30.0, 15.0, 15.5, 22.0), (2.0, 12.0, 4.0, 15.5, 20.0));
    pin!(o, hdd_monthly_erbs; (5.0, 3.0, 15.5, 31.0), (12.0, 4.0, 15.5, 30.0), (20.0, 3.5, 18.0, 31.0));
    pin!(o, cdd_monthly_erbs; (5.0, 3.0, 15.5, 31.0), (12.0, 4.0, 15.5, 30.0), (20.0, 3.5, 18.0, 31.0));
    pin!(o, hdd_monthly_hitchin; (5.0, 15.5, 0.5, 31.0), (12.0, 15.5, 0.4, 30.0), (20.0, 18.0, 0.3, 31.0));
    pin!(o, cdd_monthly_hitchin; (5.0, 15.5, 0.5, 31.0), (12.0, 15.5, 0.4, 30.0), (20.0, 18.0, 0.3, 31.0));
    pin!(o, sherman_grimsrud_flow; (0.05, 10.0, 4.0, 0.000_145, 0.000_104), (0.1, 20.0, 2.0, 0.000_145, 0.000_104), (0.03, 5.0, 6.0, 0.000_145, 0.000_104));
    pin!(o, enhanced_flow; (0.01, 0.65, 10.0, 4.0, 0.000_145, 0.000_104, 0.8), (0.02, 0.6, 20.0, 2.0, 0.000_145, 0.000_104, 1.0), (0.005, 0.7, 5.0, 6.0, 0.000_145, 0.000_104, 0.9));
    pin!(o, air_changes_per_hour; (0.05, 250.0), (0.1, 400.0), (0.02, 150.0));
    pin!(o, ach_from_decay; (1000.0, 700.0, 400.0, 1.0), (1500.0, 900.0, 400.0, 0.5), (800.0, 600.0, 400.0, 2.0));
    pin!(o, ach_from_constant_injection; (0.002, 100.0, 5.0, 250.0), (0.004, 150.0, 10.0, 300.0), (0.001, 60.0, 4.0, 150.0));
    pin!(o, stack_pressure; (1.2, 9.81, 5.0, 293.15, 273.15), (1.2, 9.81, 8.0, 295.15, 278.15), (1.2, 9.81, 3.0, 291.15, 268.15));
    pin!(o, wind_pressure; (1.2, 0.6, 5.0), (1.2, -0.3, 8.0), (1.1, 0.4, 3.0));
    pin!(o, wind_speed_power_law; (5.0, 10.0, 20.0, 0.25), (4.0, 10.0, 5.0, 0.14), (6.0, 10.0, 30.0, 0.33));
    pin!(o, wind_speed_log_law; (5.0, 10.0, 20.0, 0.1), (4.0, 10.0, 5.0, 0.03), (6.0, 10.0, 30.0, 0.5));
    pin!(o, wind_speed_site; (5.0, 10.0, 0.14, 270.0, 10.0, 0.25, 370.0), (4.0, 10.0, 0.14, 270.0, 20.0, 0.14, 270.0), (6.0, 10.0, 0.14, 270.0, 5.0, 0.33, 460.0));
    pin!(o, wind_pressure_at_height; (1.2, 0.6, 5.0, 10.0, 20.0, 0.25), (1.2, -0.3, 4.0, 10.0, 5.0, 0.14), (1.1, 0.4, 6.0, 10.0, 30.0, 0.33));
    pin!(o, power_law_flow; (0.01, 0.65, 4.0), (0.02, 0.6, 10.0), (0.005, 0.7, 2.0));
    pin!(o, leakage_area; (0.01, 0.65, 4.0, 1.2, 0.61), (0.02, 0.6, 10.0, 1.2, 0.61), (0.005, 0.7, 4.0, 1.1, 0.6));
    pin!(o, superpose_flows; (0.02, 0.03, 0.65, 1.0), (0.05, 0.01, 0.6, 1.0), (0.01, 0.04, 0.7, 1.0));
    pin!(o, rc1_time_constant; (0.005, 1.0e7), (0.01, 5.0e6), (0.002, 2.0e7));
    pin!(o, rc1_steady; (0.005, 5.0, 2000.0), (0.01, -5.0, 1000.0), (0.002, 10.0, 4000.0));
    pin!(o, rc1_step; (0.005, 1.0e7, 3600.0, 18.0, 5.0, 2000.0), (0.01, 5.0e6, 1800.0, 20.0, -5.0, 1000.0), (0.002, 2.0e7, 7200.0, 15.0, 10.0, 4000.0));
    pin!(o, rc1_heat_for_setpoint; (0.005, 1.0e7, 3600.0, 18.0, 5.0, 20.0), (0.01, 5.0e6, 1800.0, 20.0, -5.0, 21.0), (0.002, 2.0e7, 7200.0, 15.0, 10.0, 20.0));
    o
}

/// The text of a public function from `pub fn` to the opening brace, in one line.
fn signatures(dir: &Path) -> Result<Vec<String>, String> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for path in files {
        let file = path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let mut open: Option<String> = None;
        for line in text.lines() {
            let t = line.trim();
            if open.is_none() && (t.starts_with("pub fn ") || t.starts_with("pub const fn ")) {
                open = Some(String::new());
            }
            if let Some(buf) = open.as_mut() {
                buf.push(' ');
                buf.push_str(t);
                if t.ends_with('{') || t.ends_with(';') {
                    let one = buf.split_whitespace().collect::<Vec<_>>().join(" ");
                    let one = one.trim_end_matches(['{', ';']).trim().replace(", )", ")");
                    out.push(format!("sig {file} {one}"));
                    open = None;
                }
            }
        }
    }
    Ok(out)
}

/// The declaration lines of the C header.
fn header_lines(root: &Path) -> Result<Vec<String>, String> {
    let path = root.join(HEADER);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    Ok(text
        .lines()
        .filter(|l| l.contains("rm_energybasic_") && l.contains('(') && !l.starts_with("typedef"))
        .filter(|l| !l.starts_with("/*") && !l.starts_with(" *") && !l.starts_with('#'))
        .map(|l| format!("capi {}", l.trim()))
        .collect())
}

/// Every line of the current head.
fn current() -> Result<Vec<String>, String> {
    let root = Path::new(ROOT);
    let mut all = signatures(&root.join("src"))?;
    all.extend(header_lines(root)?);
    all.extend(result_lines());
    Ok(all)
}

/// The name that a data line is about, for the failure text.
fn subject(line: &str) -> String {
    let mut it = line.split_whitespace();
    let kind = it.next().unwrap_or("");
    let rest: Vec<&str> = it.collect();
    let name = match kind {
        "sig" => rest.get(3).copied().unwrap_or(""),
        "capi" => rest.get(1).copied().unwrap_or(""),
        _ => rest.first().copied().unwrap_or(""),
    };
    let name = name.split(['<', '(']).next().unwrap_or(name);
    format!("{kind} {name}")
}

#[test]
fn plain_calls_are_unchanged() -> Result<(), String> {
    let data = std::fs::read_to_string(Path::new(ROOT).join("tests/data/plain_api.txt"))
        .map_err(|e| e.to_string())?;
    let now: BTreeSet<String> = current()?.into_iter().collect();
    let header_here = Path::new(ROOT).join(HEADER).exists();
    let mut bad: Vec<String> = Vec::new();
    let mut pinned = 0_usize;
    for line in data.lines().filter(|l| !l.trim().is_empty()) {
        if line.starts_with("capi ") && !header_here {
            continue;
        }
        pinned += 1;
        if !now.contains(line) {
            bad.push(format!(
                "{}: pinned line changed or missing: {line}",
                subject(line)
            ));
        }
    }
    assert!(pinned > 300, "the data file pins too few lines: {pinned}");
    assert!(bad.is_empty(), "plain calls changed:\n{}", bad.join("\n"));
    Ok(())
}

/// The version of libm is exact, so that each ricemath library uses the same one.
#[test]
fn libm_version_is_exact() {
    let text = std::fs::read_to_string(Path::new(ROOT).join("Cargo.toml")).unwrap_or_default();
    if text.is_empty() {
        return;
    }
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .unwrap_or("");
    assert!(
        line.replace(' ', "").starts_with("libm=\"=0.2.16\""),
        "Cargo.toml: libm is not exactly =0.2.16: {line}"
    );
    assert!(
        !text.contains("force-soft-floats"),
        "Cargo.toml has force-soft-floats"
    );
}

#[test]
fn scalar_results_are_normal_numbers() {
    let lines = result_lines();
    assert!(lines.len() >= 200, "too few result lines: {}", lines.len());
    let errs: Vec<&String> = lines.iter().filter(|l| l.contains(" err ")).collect();
    assert!(
        errs.is_empty(),
        "a pinned point is not a normal point: {errs:?}"
    );
}

/// Prints the data lines. The header of this file gives the command.
#[test]
#[ignore = "prints the pinned data; run it with the command in the file header"]
fn print_plain_api() -> Result<(), String> {
    let mut text = String::from("\n");
    for line in current()? {
        text.push_str("@@ ");
        text.push_str(&line);
        text.push('\n');
    }
    std::io::stdout()
        .write_all(text.as_bytes())
        .map_err(|e| e.to_string())
}
