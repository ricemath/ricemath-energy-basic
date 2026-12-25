//! Coverage of the Go uncertainty forms: each function of the C header that has a `_u` or
//! `_propagate` form (the `_f32` form counts with its f64 form) has a `U` and a `Propagate`
//! function in `go/*.go`, or is in `REASONED`. The test reads the header, `go/`, `tools/gate.sh`
//! and `docs/go.md` only. It reads no logfile and keeps no state in a file.

use std::collections::BTreeSet;
use std::path::Path;

/// Functions that cannot have a Go form, each with its reason. Empty: none lacks one.
/// "Not written yet" is not a reason: `bad_reasons` reports such an entry.
const REASONED: &[(&str, &str)] = &[];

const HEADER: &str = "capi/include/ricemath_energybasic_uncertain.h";

fn read(rel: &str) -> Result<String, String> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))
}

/// Text of all non-test Go files of `go/`.
fn go_source() -> Result<String, String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("go");
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.extension().is_some_and(|x| x == "go")
                && !p.to_string_lossy().ends_with("_test.go")
        })
        .collect();
    names.sort();
    let mut all = String::new();
    for p in names {
        all.push_str(&std::fs::read_to_string(&p).map_err(|e| e.to_string())?);
        all.push('\n');
    }
    Ok(all)
}

/// Base names of the functions with a `_u` or `_propagate` form in the header text.
fn header_functions(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in header.lines() {
        let Some(rest) = line.split("rm_energybasic_").nth(1) else {
            continue;
        };
        let name = rest.split('(').next().unwrap_or("");
        for suffix in ["_f32_u", "_u", "_propagate"] {
            if let Some(base) = name.strip_suffix(suffix) {
                out.insert(base.to_string());
                break;
            }
        }
    }
    out
}

/// `snake_case` to the Go exported name.
fn camel(base: &str) -> String {
    base.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect()
}

/// True when the source has a top-level `func <name>` (a generic form has `[` after the name).
fn has_func(src: &str, name: &str) -> bool {
    let key = format!("func {name}");
    src.lines().any(|l| {
        l.strip_prefix(&key)
            .and_then(|r| r.chars().next())
            .is_some_and(|c| c == '[' || c == '(')
    })
}

/// Names of the missing `U` and `Propagate` forms.
fn missing(header: &str, src: &str, reasoned: &[(&str, &str)]) -> Vec<String> {
    let mut out = Vec::new();
    for base in header_functions(header) {
        if reasoned.iter().any(|(n, _)| *n == base) {
            continue;
        }
        for suffix in ["U", "Propagate"] {
            let go = format!("{}{suffix}", camel(&base));
            if !has_func(src, &go) {
                out.push(format!("{base} ({go})"));
            }
        }
    }
    out
}

/// Entries whose reason is empty, too short, or says the work is not written.
fn bad_reasons(reasoned: &[(&str, &str)]) -> Vec<String> {
    reasoned
        .iter()
        .filter(|(_, why)| {
            let low = why.trim().to_lowercase();
            low.len() < 15 || low.contains("not written") || low.contains("todo")
        })
        .map(|(n, _)| (*n).to_string())
        .collect()
}

// Scenario: Every C uncertainty form has a Go form
#[test]
fn each_uncertainty_function_has_a_go_form_or_a_reason() -> Result<(), String> {
    let header = read(HEADER)?;
    assert!(
        header_functions(&header).len() >= 40,
        "header scan found too few"
    );
    let m = missing(&header, &go_source()?, REASONED);
    assert!(m.is_empty(), "no Go uncertainty form for: {}", m.join(", "));
    Ok(())
}

// Scenario: A removed form fails the check
#[test]
fn a_removed_form_fails_and_is_named() -> Result<(), String> {
    let header = read(HEADER)?;
    // Temporary copy in memory: the repository is not touched.
    let copy = go_source()?.replace("func BalancePointU", "func Removed");
    let m = missing(&header, &copy, REASONED);
    assert!(
        m.iter().any(|o| o.starts_with("balance_point (BalancePointU)")),
        "removed form not named: {m:?}"
    );
    Ok(())
}

// Scenario: An entry without a real reason fails the check
#[test]
fn an_entry_without_a_real_reason_fails() {
    let real = bad_reasons(REASONED);
    assert_eq!(real.len(), 0, "bad reasons: {real:?}");
    let bad = bad_reasons(&[("empty_one", ""), ("lazy_one", "Not written yet")]);
    assert_eq!(bad, ["empty_one", "lazy_one"]);
}

// Scenario: The gate runs the coverage test
#[test]
fn the_gate_runs_the_coverage_test() -> Result<(), String> {
    let gate = read("tools/gate.sh")?;
    assert!(gate.contains("set -euo pipefail"));
    assert!(
        gate.lines()
            .any(|l| l.starts_with("cargo test ") && l.ends_with("--test go_uncertain_coverage")),
        "gate does not run the Go coverage test"
    );
    Ok(())
}

// Scenario: The user page shows the uncertainty forms
#[test]
fn the_user_page_shows_the_forms() -> Result<(), String> {
    let page = read("docs/go.md")?;
    for base in header_functions(&read(HEADER)?) {
        for suffix in ["U", "Propagate"] {
            let name = format!("`{}{suffix}`", camel(&base));
            assert!(page.contains(&name), "page lacks {name}");
        }
    }
    assert!(page.contains("energybasic.BalancePoint("));
    assert!(page.contains("energybasic.BalancePointU("));
    Ok(())
}
