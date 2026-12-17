//! Given/When/Then checks for the public-function rustdoc gate.

use std::io::Write;
use std::process::{Command, Output, Stdio};

/// These tests check a repository tool. Without Python (for example in an emulator
/// container) they skip and print the reason.
fn python_missing() -> bool {
    let found = Command::new("python3")
        .args(["-I", "-c", ""])
        .output()
        .is_ok_and(|output| output.status.success());
    if !found {
        eprintln!("skipped: python3 is not available, so the documentation checker cannot run");
    }
    !found
}

fn check(source: &str) -> Output {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py");
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; from pathlib import Path; m = runpy.run_path(sys.argv[1]); faults = m['check_source'](sys.stdin.read(), Path('src/nested/sample.rs')); print(*faults, sep=chr(10)); sys.exit(bool(faults))",
            script,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start documentation checker");
    child
        .stdin
        .take()
        .expect("checker stdin")
        .write_all(source.as_bytes())
        .expect("write Rust source");
    let output = child.wait_with_output().expect("checker output");
    assert!(output.stderr.is_empty(), "{output:?}");
    output
}

const DOCS: &str = "/// # Usage\n/// # Examples\n/// # See also\n";

#[test]
fn given_missing_sections_when_checked_then_reports_location_and_all_sections() {
    if python_missing() {
        return;
    }
    let output = check("pub fn bare() {}\n");
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "src/nested/sample.rs:1",
        "bare",
        "# Usage",
        "# Examples",
        "# See also",
    ] {
        assert!(diagnostic.contains(expected), "{diagnostic}");
    }
    for section in ["Usage", "Examples", "See also"] {
        let source = format!(
            "{}pub fn incomplete() {{}}",
            DOCS.replace(&format!("/// # {section}\n"), "")
        );
        let output = check(&source);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stdout).contains(&format!("# {section}")));
    }
}

#[test]
fn given_result_when_checked_then_requires_errors_only_for_return_type() {
    if python_missing() {
        return;
    }
    for result in ["Result<(), E>", "core::result::Result<(), E>"] {
        let source = format!("{DOCS}pub fn checked(\n) ->\n{result}\n{{ body() }}");
        let output = check(&source);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stdout).contains("# Errors"));
        let output = check(&format!("/// # Errors\n{source}"));
        assert!(output.status.success(), "{output:?}");
    }
    let output = check(&format!("{DOCS}pub fn plain(x: Result<(), E>) {{}}"));
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_attributes_and_non_items_when_checked_then_only_checks_public_items() {
    if python_missing() {
        return;
    }
    let source = format!(
        "// pub fn comment() {{}}\n/* outer /* nested */ pub fn comment() {{}} */\n\
         const S: &str = r###\"pub fn string() {{}}\"###;\n\
         fn private() {{}}\npub(crate) fn internal() {{}}\n\
         {DOCS}#[must_use]\n#[cfg(\nfeature = \"std\"\n)]\n\
         pub const fn documented() -> usize {{ 0 }}"
    );
    let output = check(&source);
    assert!(output.status.success(), "{output:?}");
    let output = check(&format!("{DOCS}pub fn first() {{}}\npub fn second() {{}}"));
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("second"));
}

#[test]
fn given_example_headings_when_checked_then_do_not_count_as_sections() {
    if python_missing() {
        return;
    }
    let output = check(
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn bare() {}",
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn given_crate_when_checker_runs_then_all_public_functions_pass() {
    if python_missing() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run documentation checker");
    assert!(output.status.success(), "{output:?}");
}
