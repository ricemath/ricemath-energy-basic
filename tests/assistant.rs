//! Assistant catalogue checks through the public Python package.

use std::process::Command;

fn python(arguments: &[&str]) {
    let root = env!("CARGO_MANIFEST_DIR");
    let output = Command::new("python3")
        .args(arguments)
        .current_dir(root)
        .env("PYTHONPATH", format!("{root}/python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .expect("Python must be available for the assistant catalogue checks");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_function_and_wrong_example_are_rejected() {
    // Given a missing entry or wrong result, when checked, then its function is named.
    python(&["tools/check_assistant.py", "pyrmathenergybasic", "--self-test"]);
}

#[test]
fn questions_find_functions_and_examples_match() {
    // Given all questions and examples, when checked, then ranks and results agree.
    python(&["tools/check_assistant.py", "pyrmathenergybasic"]);
}

#[test]
fn package_resource_equals_documentation() {
    // Given an importable package, when its resource is opened, then it equals the docs.
    python(&[
        "-c",
        "from importlib.resources import files; from pathlib import Path; \
         assert files('pyrmathenergybasic').joinpath('assistant.json').read_bytes() == \
         Path('docs/assistant/functions.json').read_bytes()",
    ]);
}
