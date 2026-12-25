//! Coverage of the Ada measured forms: each function of the C header that has an uncertainty
//! form (`_u` or `_propagate`; the `_f32` form counts with its f64 form) has a measured
//! overload in `ada/src/*.ads`, or is in `REASONED`. The test reads the header and the Ada
//! specs only. It reads no logfile and keeps no state in a file.

use std::collections::BTreeSet;
use std::path::Path;

/// Functions that cannot have an Ada measured form, each with its reason.
/// "Not written yet" is not a reason: such a function is reported as missing.
const REASONED: &[(&str, &str)] = &[];

fn read(rel: &str) -> Result<String, String> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))
}

fn ada_sources() -> Result<String, String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("ada/src");
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "ads"))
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

/// `snake_case` to the Ada `Title_Case` name.
fn ada_name(base: &str) -> String {
    base.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join("_")
}

/// True when a subprogram of that name has a `Measured` parameter in its specification.
fn has_measured_form(ada: &str, base: &str) -> bool {
    // The Ada package already names the module, so `rc1_steady` is `Steady` in `Generic_Rc1`
    // and `iso13790_gain_split` is `Gain_Split` in `Generic_Iso13790`.
    let short = ["rc1_", "iso13790_"]
        .iter()
        .find_map(|p| base.strip_prefix(p));
    has_form_named(ada, base) || short.is_some_and(|s| has_form_named(ada, s))
}

fn has_form_named(ada: &str, base: &str) -> bool {
    let key = format!("function {}", ada_name(base)).to_ascii_lowercase();
    let lower = ada.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(&key) {
        let at = from + i;
        from = at + key.len();
        let after = &lower[from..];
        if after
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            continue;
        }
        let spec = after.split(';').next().unwrap_or("");
        if spec.contains("measured") {
            return true;
        }
    }
    false
}

fn missing(header: &str, ada: &str) -> Vec<String> {
    header_functions(header)
        .into_iter()
        .filter(|b| !REASONED.iter().any(|(n, _)| n == b))
        .filter(|b| !has_measured_form(ada, b))
        .collect()
}

#[test]
fn each_uncertainty_function_has_an_ada_form_or_a_reason() -> Result<(), String> {
    let header = read("capi/include/ricemath_energybasic_uncertain.h")?;
    let ada = ada_sources()?;
    assert!(
        header_functions(&header).len() >= 40,
        "header scan found too few"
    );
    let m = missing(&header, &ada);
    assert!(m.is_empty(), "no Ada measured form for: {}", m.join(", "));
    Ok(())
}

#[test]
fn removing_one_ada_form_fails_and_names_it() -> Result<(), String> {
    let header = read("capi/include/ricemath_energybasic_uncertain.h")?;
    let ada = ada_sources()?;
    assert!(has_measured_form(&ada, "balance_point"));
    // Rename the measured overload only: the plain function stays.
    let broken = ada.replace(
        "(T_Set, Gains, Ua : U.Measured;",
        "(T_Set, Gains, Ua : Float;",
    );
    assert!(missing(&header, &broken).contains(&"balance_point".to_string()));
    Ok(())
}

#[test]
fn reasons_are_real() {
    for (name, why) in REASONED {
        let w = why.to_ascii_lowercase();
        assert!(
            why.len() > 15 && !w.contains("not written") && !w.contains("todo"),
            "{name}"
        );
    }
}
