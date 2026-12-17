//! Checks for the shared platform workflows, line ends and tool-test skips.

use std::ffi::c_char;
use std::fs;
use std::path::Path;
use std::process::Command;

const SHARED_TESTS: &str = "ricemath/ricemath-beams/.github/workflows/platform-tests.yml@6cf2475ec82d46cb8d273a26d73ce2a2e5d3d3cb";
const SHARED_WHEELS: &str = "ricemath/ricemath-beams/.github/workflows/platform-wheels.yml@6cf2475ec82d46cb8d273a26d73ce2a2e5d3d3cb";

fn read_repo(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full).unwrap_or_else(|_| panic!("read {}", full.display()))
}

fn tool_command(line: &str) -> bool {
    line.contains("Command::new(\"python") || line.contains("Command::new(\"git")
}

fn rust_sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|_| panic!("read {}", dir.display()));
    for entry in entries {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            let skip = path
                .file_name()
                .is_some_and(|name| name == "target" || name == "generated");
            if !skip {
                rust_sources(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn given_workflows_when_read_then_jobs_call_shared_workflows() {
    // Given release-ci.yml and wheels.yml, when they are read, then build and test jobs call the shared workflows.
    let release = read_repo(".github/workflows/release-ci.yml");
    assert!(
        release.contains(SHARED_TESTS),
        "release-ci must call the shared test workflow"
    );
    assert!(release.contains("crate-name: ricemath-energy-basic"));
    assert!(release.contains("c-library-package: ricemath-energy-basic-capi"));
    assert!(release.contains("wasm-package: ricemath-energy-basic-wasm"));
    assert!(release.contains("tags: ['v*']"));
    assert!(release.contains("workflow_dispatch:"));
    assert!(release.contains("contents: read"));
    assert!(!release.contains("secrets:"));

    let wheels = read_repo(".github/workflows/wheels.yml");
    let (build, publish) = wheels
        .split_once("\n  publish:\n")
        .expect("wheels.yml keeps a publish job");
    assert!(
        build.contains(SHARED_WHEELS),
        "the build job must call the shared wheel workflow"
    );
    for key in [
        "python-package: pyrmathenergybasic",
        "c-library-package: ricemath-energy-basic-capi",
        "replay-package: ricemath-energy-basic-wasm",
        "replay-results-variable: RICEMATH_ENERGY_BASIC_RESULTS",
        "library-stem: ricemath_energy_basic_capi",
    ] {
        assert!(build.contains(key), "missing {key}");
    }
    assert!(!build.contains("secrets."));
    assert!(!build.contains("id-token"));
    assert!(publish.contains("needs: wheels"));
    assert!(publish.contains("name: pypi"));
    assert!(publish.contains("url: https://pypi.org/p/pyrmathenergybasic"));
    assert!(publish.contains("id-token: write"));
    assert!(publish.contains("contents: read"));
    assert!(publish.contains("pattern: wheels-*"));
    assert!(publish.contains("packages-dir: dist"));
    assert!(publish.contains(
        "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3"
    ));
    assert_eq!(wheels.matches("id-token: write").count(), 1);
}

#[test]
fn given_gitattributes_when_text_is_checked_out_then_line_ends_are_lf() {
    // Given .gitattributes, when git checks out a text file, then the file uses LF line ends.
    let text = read_repo(".gitattributes");
    assert!(text.lines().any(|line| line == "* text=auto eol=lf"));
    for kind in [
        "a", "dll", "dylib", "gz", "lib", "pdf", "png", "so", "wasm", "whl", "zip",
    ] {
        assert!(
            text.contains(&format!("*.{kind} binary")),
            "missing binary type {kind}"
        );
    }
    let found = Command::new("git")
        .args(["check-attr", "text", "eol", "--", "README.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let Ok(output) = found else {
        eprintln!("skipped: git is not available, so the line-end attribute cannot be checked");
        return;
    };
    if !output.status.success() {
        eprintln!("skipped: git is not available, so the line-end attribute cannot be checked");
        return;
    }
    let reported = String::from_utf8_lossy(&output.stdout);
    assert!(reported.contains("text: auto"), "{reported}");
    assert!(reported.contains("eol: lf"), "{reported}");
}

#[test]
fn given_no_python_when_tool_tests_run_then_only_those_tests_skip() {
    // Given an environment without Python or git, when tests run, then only repository-tool tests skip, each with a reason.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for folder in ["src", "tests", "capi", "wasm"] {
        rust_sources(&root.join(folder), &mut files);
    }
    let mut tool_tests = 0_u32;
    for path in &files {
        let source = fs::read_to_string(path).unwrap_or_else(|_| panic!("read {}", path.display()));
        let calls_tool = source.lines().any(tool_command);
        let library = path.components().any(|part| part.as_os_str() == "src");
        if calls_tool {
            assert!(
                !library,
                "{} is a library test and must not call Python or git",
                path.display()
            );
            assert!(
                source.contains("skipped:"),
                "{} must skip with a reason when Python or git is missing",
                path.display()
            );
            tool_tests += 1;
        } else if library {
            assert!(
                !source.contains("skipped: python") && !source.contains("skipped: git"),
                "library test {} must not skip",
                path.display()
            );
        }
    }
    assert!(
        tool_tests >= 1,
        "the documentation checker test must be able to skip"
    );
    let _ = ricemath_energy_basic::VERSION;
}

#[test]
fn given_c_string_bytes_when_compared_then_round_trip_uses_u8() {
    // Given a C string byte, when it is stored in c_char, then the compare uses the same u8 on every platform.
    let byte = 0xff_u8;
    let character = c_char::from_ne_bytes([byte]);
    let [round_trip] = character.to_ne_bytes();
    assert_eq!(round_trip, byte);
}
