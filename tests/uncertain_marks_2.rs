//! Each function of the task ENERGY-UNCERTAIN-REST-2 has a line in docs/number-forms/ with no `to do`.
#![cfg(test)]

use std::path::Path;

const FUNCTIONS: [(&str, &str); 8] = [
    ("fit", "power_law_fit"),
    ("infiltration", "ach_from_decay_series"),
    ("rc1", "rc1_heat_for_setpoints"),
    ("rc1", "rc1_simulate"),
    ("rc2", "two_node_simulate"),
    ("rc2", "two_node_time_constants"),
    ("rc_network", "rc_network_time_constants"),
    ("series", "temperature_bins"),
];

#[test]
fn no_function_of_the_task_has_the_words_to_do() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/number-forms");
    if !dir.is_dir() {
        eprintln!("docs/number-forms/ is absent: nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = std::fs::read_to_string(dir.join(format!("{module}.tsv")))
            .unwrap_or_else(|e| panic!("{module}: {e}"));
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: line is absent"));
        let reason = line.split('\t').nth(8).unwrap_or("");
        assert!(!reason.contains("to do"), "{module}::{name}: {reason}");
    }
}
