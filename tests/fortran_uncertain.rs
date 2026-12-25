//! Fortran measured generics: the generated files are current, the Fortran test program
//! (fortran/test/uncertain.f90) passes, and the Fortran page puts plain usage before uncertainty.
//! The Fortran program checks the reference table `tests/data/uncertain_reference.tsv`.

use std::path::Path;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Scenario: Fortran gate and scope. The generated Fortran files equal the generator output.
#[cfg(unix)]
#[test]
fn generated_fortran_files_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/gen_fortran_uncertain.py", "--check"])
        .current_dir(root())
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// Scenario: Fortran reference results, optional correlations, errors and limit notes, seams.
#[cfg(unix)]
#[test]
fn fortran_program_passes() {
    let lib = root().join("target/release/libricemath_energy_basic_capi.a");
    let gfortran = Command::new("gfortran")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    // gfortran is optional in the gate (it skips the Fortran build when it is missing).
    if !gfortran {
        let _ = std::io::Write::write_fmt(
            &mut std::io::stderr(),
            format_args!("{}\n", format_args!("SKIP: gfortran is not installed")),
        );
    }
    if !gfortran || !tool_present("bash", "--version") || !lib.exists() {
        return;
    }
    let out = Command::new("bash")
        .args(["fortran/test/run.sh", "target/fortran-uncertain"])
        .current_dir(root())
        .output()
        .expect("bash runs");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{}\n{}",
        text,
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("FORTRAN UNCERTAIN TESTS PASSED"), "{text}");
}

/// Scenario: Fortran usage documentation. Plain usage first; the later section has both calls.
#[test]
fn fortran_page_puts_plain_usage_first() {
    let page = std::fs::read_to_string(root().join("fortran/README.md")).expect("page");
    let first_section = page
        .split("\n## Numbers with a measured deviation")
        .next()
        .unwrap();
    // The plain-words lines copy functions.md, and the batch note names the module.
    let first_section: String = first_section
        .lines()
        .filter(|l| !l.starts_with("**In plain words:**") && !l.starts_with("The batch functions"))
        .collect::<Vec<_>>()
        .join("\n");
    for word in ["uncertain", "measured", "std_dev", "deviation"] {
        assert!(
            !first_section.contains(word),
            "plain section mentions {word}"
        );
    }
    let later = page
        .split("\n## Numbers with a measured deviation")
        .nth(1)
        .expect("section");
    assert!(later.contains("call hdd_mean(5.0_c_double, 15.0_c_double, 12.0_c_double, plain"));
    assert!(later.contains("measured(5.0_c_double"));
    assert!(later.contains("note_text"));
    assert!(later.contains("plain calls above do\nnot change"));
}

/// Scenario: Fortran gate and scope. Plain procedures stay: the plain module is not edited here.
#[test]
fn plain_module_has_no_uncertain_names() {
    let text =
        std::fs::read_to_string(root().join("fortran/src/ricemath_energybasic.f90")).expect("src");
    assert!(!text.contains("measured"));
    assert!(!text.contains("_propagate"));
}
