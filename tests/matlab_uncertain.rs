//! MATLAB measured structs: the generated files are current, the Octave tests pass, and the
//! MATLAB page puts plain usage before the uncertainty section.

use std::path::Path;
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn have(tool: &str) -> bool {
    Command::new(tool)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Scenario: Supported bindings pass the final gate. The generated MATLAB files are current.
#[test]
fn generated_matlab_files_are_current() {
    if !have("python3") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/matlab/gen_mex.py", "--check"])
        .current_dir(root())
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// Scenario: MATLAB matches uncertainty references, rejects invalid inputs, reports limits.
#[test]
fn octave_uncertain_tests_pass() {
    let mex = root().join("target/matlab/ricemath_energybasic_mex.mex");
    if !have("octave") || !mex.exists() {
        return;
    }
    let out = Command::new("octave")
        .args([
            "--no-gui",
            "--no-window-system",
            "--norc",
            "--quiet",
            "--eval",
            "addpath('matlab/src','matlab/generated','target/matlab'); \
             [p,n]=test('matlab/tests/test_uncertain.m','quiet'); exit(n-p)",
        ])
        .current_dir(root())
        .output()
        .expect("octave runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// Scenario: MATLAB page explains both calls. Plain usage comes first, then the measured section.
#[test]
fn matlab_page_orders_plain_before_measured() {
    let page = std::fs::read_to_string(root().join("docs/matlab.md")).expect("page exists");
    let quick = page.find("## Quick start").expect("quick start");
    let section = page.find("## Optional uncertainty calls").expect("section");
    assert!(quick < section);
    assert!(!page[..section].contains("std_dev"));
    let text = &page[section..];
    for needle in [
        "independent",
        "gradient",
        "near_limit",
        "cannot be recognized",
        "struct array",
    ] {
        assert!(text.contains(needle), "missing: {needle}");
    }
}
