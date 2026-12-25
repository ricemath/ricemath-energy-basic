//! COBOL -U entries: the generated copybooks are current, the COBOL test program replays the
//! reference table `tests/data/uncertain_reference.tsv` through the C `_propagate` exports, the
//! example program prints the expected note handling, and the page puts plain usage first.

use std::path::Path;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Scenario: COBOL propagation interface. The copybooks equal the generator output.
#[cfg(unix)]
#[test]
fn generated_cobol_files_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gen_cobol_uncertain.py", "--check"])
        .current_dir(root())
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// Scenario: every function in scope has a `-U` entry in the copybook.
#[test]
fn every_function_in_scope_has_an_entry() {
    let scope = std::fs::read_to_string(root().join("docs/uncertainty-scope.md")).expect("scope");
    let copy = std::fs::read_to_string(root().join("cobol/copy/RMEBUNC.cpy")).expect("copybook");
    let mut count = 0;
    for line in scope.lines().filter(|l| l.starts_with("| `")) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells.get(3) == Some(&"yes") {
            let name = cells[1].trim_matches('`');
            let entry = format!("       {}-U.", name.to_uppercase().replace('_', "-"));
            assert!(copy.contains(&entry), "no entry for {name}");
            count += 1;
        }
    }
    assert!(count >= 40);
}

/// Scenario: COBOL example and note text. The test program and the example run.
#[cfg(unix)]
#[test]
fn cobol_programs_pass() {
    let lib = root().join("target/release/libricemath_energy_basic_capi.a");
    if !tool_present("cobc", "--version") || !tool_present("bash", "--version") || !lib.exists() {
        return;
    }
    let out = Command::new("bash")
        .args(["cobol/test/run_uncertain.sh", "target/cobol-uncertain"])
        .current_dir(root())
        .output()
        .expect("bash runs");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("COBOL UNCERTAIN TESTS PASSED"),
        "{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Scenario: Binding documentation consistency. Plain usage comes before the word uncertainty.
#[test]
fn cobol_page_puts_plain_usage_first() {
    let page = std::fs::read_to_string(root().join("cobol/README.md")).expect("cobol/README.md");
    let lower = page.to_lowercase();
    let first = lower.find("uncertain").expect("an uncertainty section");
    assert!(lower.find("plain").is_some_and(|p| p < first));
    assert!(lower[..first].contains("call static"));
    assert!(page.contains("The plain calls do not change"));
    assert!(page.contains("NOTE-TEXT-U"));
}
