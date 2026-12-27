//! Checks that the shared C library names itself by its short name, not by the build folder.
//! Linux only: it reads the SONAME and the NEEDED list with `readelf -d`.
#![cfg(target_os = "linux")]

use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LIB: &str = "libricemath_energy_basic_capi.so";

/// Returns the value of a step, or fails the test with the step's name and the error.
fn ok<T, E: Display>(result: Result<T, E>, what: &str) -> T {
    let msg = match &result {
        Ok(_) => String::new(),
        Err(e) => format!("{what}: {e}"),
    };
    assert!(msg.is_empty(), "{msg}");
    match result {
        Ok(value) => value,
        Err(_) => unreachable!("checked above"),
    }
}

fn readelf(path: &Path) -> String {
    let out = ok(
        Command::new("readelf").arg("-d").arg(path).output(),
        "readelf failed to start",
    );
    assert!(
        out.status.success(),
        "readelf -d failed on {}",
        path.display()
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn tags_named(dump: &str, tag: &str) -> Vec<String> {
    dump.lines()
        .filter(|line| line.contains(tag))
        .filter_map(|line| line.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

/// The shared library is built by cargo into the debug profile folder.
/// Integration tests do not build the cdylib, so this builds the library first.
fn shared_library() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("target")
        },
        PathBuf::from,
    );
    let profile = target.join("debug");
    let status = ok(
        Command::new(env!("CARGO"))
            .args([
                "build",
                "--offline",
                "--locked",
                "-p",
                "ricemath-energy-basic-capi",
                "--lib",
            ])
            .status(),
        "cargo build failed to start",
    );
    assert!(status.success(), "cargo build of the C library failed");
    let path = profile.join(LIB);
    assert!(
        path.is_file(),
        "shared library not built at {}",
        path.display()
    );
    path
}

#[test]
fn soname_is_short_name() {
    // Given a Linux build, when the library is read, then its SONAME is lib<name>.so.
    let dump = readelf(&shared_library());
    assert_eq!(tags_named(&dump, "(SONAME)"), vec![LIB.to_string()]);
}

#[test]
fn program_linked_by_full_path_needs_short_name() {
    // Given a program linked with the full path of the library, when it is read,
    // then its NEEDED list has the short name only, without a folder.
    let lib = shared_library();
    let folder = std::env::temp_dir().join(format!("soname-{}", std::process::id()));
    ok(fs::create_dir_all(&folder), "cannot make folder");
    let exe = folder.join("smoke");
    let status = ok(
        Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
            .arg("-I")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("include"))
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/smoke.c"))
            .arg(&lib)
            .args(["-lm", "-ldl", "-lpthread", "-o"])
            .arg(&exe)
            .status(),
        "cc failed to start",
    );
    assert!(
        status.success(),
        "cc could not link smoke.c with {}",
        lib.display()
    );
    let needed = tags_named(&readelf(&exe), "(NEEDED)");
    let _ = fs::remove_dir_all(&folder);
    assert!(needed.contains(&LIB.to_string()), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}

#[test]
fn workflow_checks_name_and_runs_from_new_folder() {
    // Given the release workflow, when it is read, then it checks the name on Unix
    // and runs the staged library from a folder with no build folder.
    let text = ok(
        fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
        ),
        "cannot read workflow",
    );
    assert!(text.contains("Check the name of the staged shared library"));
    assert!(text.contains("Run the staged library from a folder with no build folder"));
    assert!(text.contains("otool -D"));
    assert!(text.contains("readelf -d"));
    assert!(text.contains("moved-release-"));
}
