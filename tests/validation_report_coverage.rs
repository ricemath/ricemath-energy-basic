//! Given/When/Then: each function with a section in `docs/pages/functions.md` is in
//! `docs/validation-report.json` or in `NOT_IN_REPORT` with a reason, and the README gives the
//! true number of functions of the report.

use std::fs;
use std::path::PathBuf;

const BATCH: &str = "batch function: the scalar function is in the report; tests/batch.rs \
                     compares each lane with it bit for bit";
const U_FN: &str = "uncertainty function: its reference rows are in tests/data/uncertain_reference.tsv \
                    and are not in the report yet; it is not shown as checked against the report";

const RECORD: &str = "whole task: its reference rows are in tests/data/whole_task.tsv (made by \
                      tools/oracle/gen_whole_task.py) and are checked by tests/whole_task.rs; not in the report yet";

/// The documented functions that have no entry in the report, each with its reason.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    ("balance_point_batch", BATCH),
    ("degree_day_energy_batch", BATCH),
    ("ua_from_energy_batch", BATCH),
    ("air_changes_per_hour_batch", BATCH),
    (
        "batch_kernel",
        "helper: it returns the name of the kernel; it has no reference rows",
    ),
    ("balance_point_u", U_FN),
    ("balance_point_propagate", U_FN),
    ("degree_day_energy_u", U_FN),
    ("degree_day_energy_propagate", U_FN),
    ("ua_from_energy_u", U_FN),
    ("ua_from_energy_propagate", U_FN),
    ("hdd_single_triangle_u", U_FN),
    ("hdd_single_triangle_propagate", U_FN),
    ("cdd_single_triangle_u", U_FN),
    ("cdd_single_triangle_propagate", U_FN),
    ("hdd_double_triangle_u", U_FN),
    ("hdd_double_triangle_propagate", U_FN),
    ("cdd_double_triangle_u", U_FN),
    ("cdd_double_triangle_propagate", U_FN),
    ("hdd_mean_u", U_FN),
    ("hdd_mean_propagate", U_FN),
    ("cdd_mean_u", U_FN),
    ("cdd_mean_propagate", U_FN),
    ("hdd_met_office_u", U_FN),
    ("hdd_met_office_propagate", U_FN),
    ("cdd_met_office_u", U_FN),
    ("cdd_met_office_propagate", U_FN),
    ("sherman_grimsrud_flow_u", U_FN),
    ("sherman_grimsrud_flow_propagate", U_FN),
    ("enhanced_flow_u", U_FN),
    ("enhanced_flow_propagate", U_FN),
    ("air_changes_per_hour_u", U_FN),
    ("air_changes_per_hour_propagate", U_FN),
    ("ach_from_decay_u", U_FN),
    ("ach_from_decay_propagate", U_FN),
    ("ach_from_constant_injection_u", U_FN),
    ("ach_from_constant_injection_propagate", U_FN),
    ("heating_energy_year", RECORD),
    ("heating_energy_from_degree_days", RECORD),
];

fn read(parts: &[&str]) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR")].iter().chain(parts).collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The functions with a section (`### name`) in the page of the functions.
fn documented(page: &str) -> Vec<String> {
    page.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

/// The names of the functions of the report, each once.
fn reported(json: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in json.lines() {
        if let Some(rest) = line.strip_prefix("{\"function\": \"") {
            let name = rest.split('"').next().expect("name").to_string();
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

/// The functions that the checks name: the ones of the page that are in neither place.
fn uncovered(docs: &[String], report: &[String], list: &[(&str, &str)]) -> Vec<String> {
    docs.iter()
        .filter(|d| {
            !report.contains(d)
                && !list
                    .iter()
                    .any(|(n, why)| n == &d.as_str() && !why.is_empty())
        })
        .cloned()
        .collect()
}

#[test]
fn every_documented_function_is_in_the_report_or_in_the_list() {
    let docs = documented(&read(&["docs", "pages", "functions.md"]));
    let report = reported(&read(&["docs", "validation-report.json"]));
    assert!(docs.len() > 40 && report.len() > 30);
    assert_eq!(
        uncovered(&docs, &report, NOT_IN_REPORT),
        Vec::<String>::new()
    );
}

#[test]
fn a_documented_function_in_neither_place_is_found() {
    let docs = vec!["hdd_mean".to_string(), "no_such_function".to_string()];
    let report = vec!["hdd_mean".to_string()];
    assert_eq!(uncovered(&docs, &report, &[]), ["no_such_function"]);
    // An entry with no reason does not count.
    assert_eq!(
        uncovered(&docs, &report, &[("no_such_function", "")]),
        ["no_such_function"]
    );
}

#[test]
fn a_name_in_the_list_is_not_in_the_report_and_is_documented() {
    let docs = documented(&read(&["docs", "pages", "functions.md"]));
    let report = reported(&read(&["docs", "validation-report.json"]));
    for (name, why) in NOT_IN_REPORT {
        assert!(
            !report.iter().any(|r| r == name),
            "{name} is in the report too"
        );
        assert!(
            docs.iter().any(|d| d == name),
            "{name} has no section in the page"
        );
        assert!(!why.is_empty(), "{name}: no reason");
    }
}

#[test]
fn the_readme_gives_the_number_of_functions_of_the_report() {
    let report = reported(&read(&["docs", "validation-report.json"]));
    let readme = read(&["README.md"]);
    let want = format!(
        "covers {} functions, each in `f64` and in `f32`",
        report.len()
    );
    assert!(readme.contains(&want), "README.md lacks: {want}");
}
