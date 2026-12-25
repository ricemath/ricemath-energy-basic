//! Layout, guard, note-text and archive checks for the optional uncertainty header.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

const OTHER: &str = "#ifndef RM_MEASURED_DEFINED\n#define RM_MEASURED_DEFINED\ntypedef struct { double value, std_dev; } rm_measured;\n#endif\n#ifndef RM_MEASURED_OUT_DEFINED\n#define RM_MEASURED_OUT_DEFINED\ntypedef struct { double value, std_dev; int32_t note; } rm_measured_out;\n#endif\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_default()
}

fn compile(lang: &str, std: &str, source: &str, name: &str) {
    let dir = std::env::temp_dir().join(format!("rm_unc_hdr_{}_{name}", std::process::id()));
    assert!(fs::create_dir_all(&dir).is_ok());
    let ext = if lang == "c" { "c" } else { "cpp" };
    let file = dir.join(format!("t.{ext}"));
    assert!(fs::write(&file, source).is_ok());
    // A second library header: same types under the same guards, written by the test.
    assert!(fs::write(dir.join("other.h"), OTHER).is_ok());
    let cc = if lang == "c" { "cc" } else { "c++" };
    if !tool_present(cc, "--version") {
        return;
    }
    let out = Command::new(cc)
        .args([
            &format!("-std={std}"),
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-fsyntax-only",
        ])
        .arg("-I")
        .arg(root().join("capi/include"))
        .arg("-I")
        .arg(&dir)
        .arg(&file)
        .output();
    assert!(out.is_ok(), "compiler {cc} did not start");
    let Ok(out) = out else {
        return;
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

const LAYOUT: &str = r#"
#include <stddef.h>
#include <stdint.h>
#include "ricemath_energybasic_uncertain.h"
typedef char a1[sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8 ? 1 : -1];
typedef char a2[sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16 ? 1 : -1];
typedef char a3[sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4 ? 1 : -1];
typedef char a4[sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8 ? 1 : -1];
typedef char a5[offsetof(rm_measured_out, value) == 0 && offsetof(rm_measured_out_f32, value) == 0 ? 1 : -1];
"#;

#[test]
fn frozen_measured_layouts_c99() {
    compile("c", "c99", LAYOUT, "layout");
}

#[test]
fn shared_types_across_headers_c_and_cpp() {
    for (order, body) in [
        (
            "ab",
            "#include <stdint.h>\n#include \"ricemath_energybasic_uncertain.h\"\n#include \"other.h\"\n",
        ),
        (
            "ba",
            "#include <stdint.h>\n#include \"other.h\"\n#include \"ricemath_energybasic_uncertain.h\"\n",
        ),
    ] {
        let src =
            format!("{body}void f(rm_measured_out *o) {{ rm_measured_out p = *o; (void)p; }}\n");
        compile("c", "c99", &src, &format!("c{order}"));
        compile("c++", "c++11", &src, &format!("p{order}"));
    }
}

#[test]
fn plain_header_has_no_uncertainty_declarations() {
    let plain = read("capi/include/ricemath_energybasic.h");
    assert!(!plain.contains("rm_measured"));
    assert!(!plain.contains("note_text"));
    let src =
        "#include \"ricemath_energybasic.h\"\n#ifdef RM_MEASURED_DEFINED\n#error leak\n#endif\n";
    compile("c", "c99", src, "plain");
}

#[test]
fn note_text_documented_and_static() {
    let header = read("capi/include/ricemath_energybasic_uncertain.h");
    for word in [
        "near_limit",
        "unavailable",
        "kind + 256 * (input position + 1)",
    ] {
        assert!(header.contains(word), "{word}");
    }
    let text = |n: i32| {
        // SAFETY: the function returns a static nul-terminated text.
        unsafe { std::ffi::CStr::from_ptr(ricemath_energy_basic_capi::rm_energybasic_note_text(n)) }
            .to_string_lossy()
            .into_owned()
    };
    assert_eq!(text(0), "no note");
    assert!(text(1).starts_with("near_limit"));
    assert!(text(1 + 256 * 3).starts_with("near_limit"));
    assert!(text(2 + 256).starts_with("unavailable"));
    assert_eq!(text(7), "unknown note");
    assert_eq!(text(-1), "unknown note");
}

#[test]
fn export_checks_and_archive_read_both_headers() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains(
        "capi/include/ricemath_energybasic_uncertain.h | sort > target/capi/header.names"
    ));
    let wf = read(".github/workflows/c-release.yml");
    assert!(wf.contains("cp capi/include/ricemath_energybasic_uncertain.h"));
    assert!(wf.contains("include/ricemath_energybasic_uncertain.h\" listing.txt"));
    let plain = read("capi/include/ricemath_energybasic.h");
    assert!(plain.contains("define RM_ENERGYBASIC_UNKNOWN_ERROR 5"));
}
