//! The review gate script `tools/gate_scope.py` checks its own rules against `tools/gate.sh`
//! (`--self-test`). This test runs that check. It passes with a message when `python3` or the
//! script is not there, because the crate package has no `tools/` folder.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "gate_scope.py must exist in the gate"
        );
        println!("gate_scope self-test skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = Command::new("python3").arg("--version").output();
    if python.map_or(true, |out| !out.status.success()) {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: python3"
        );
        println!("gate_scope self-test skipped: python3 is not installed");
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("python3 runs the self-test");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "gate_scope self-test failed:\n{text}");
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}
