//! Release metadata and README coverage checks.

use std::fs;

#[test]
fn release_version_and_readme_list_all_public_functions() {
    assert_eq!(ricemath_energy_basic::VERSION, "0.1.2");

    let readme = fs::read_to_string(format!(
        "{}/README.md",
        std::env::var("CARGO_MANIFEST_DIR").unwrap()
    ))
    .expect("README.md should be readable");
    let functions = [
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
    for function in functions {
        assert!(
            readme
                .lines()
                .any(|line| line.starts_with("- [`") && line.contains(function)),
            "README function list must include {function}"
        );
    }
}
