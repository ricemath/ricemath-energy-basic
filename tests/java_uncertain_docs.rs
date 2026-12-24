//! Checks the Java page and the Java binding against `docs/uncertainty-scope.md`:
//! the plain call comes first, the uncertainty section comes later, and every in-scope function
//! has a same-name measured overload and a `Propagate` method.

const README: &str = include_str!("../java/README.md");
const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const BINDING: &str =
    include_str!("../java/src/main/java/com/ricemath/energybasic/EnergyBasic.java");

/// Lower camel case of a snake case name.
fn camel(name: &str) -> String {
    let mut out = String::new();
    for (i, part) in name.split('_').enumerate() {
        if i == 0 {
            out.push_str(part);
        } else {
            let mut chars = part.chars();
            if let Some(c) = chars.next() {
                out.extend(c.to_uppercase());
                out.push_str(chars.as_str());
            }
        }
    }
    out
}

fn in_scope() -> Vec<String> {
    SCOPE
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect::<Vec<_>>()
        })
        .filter(|r| r.len() == 4 && r[2] == "yes")
        .map(|r| r[0].trim_matches('`').to_string())
        .collect()
}

#[test]
fn the_page_opens_with_the_plain_call_and_keeps_uncertainty_for_a_later_section() {
    let section = README
        .find("\n## Uncertainty")
        .expect("uncertainty section");
    let functions = README.find("\n## Functions").expect("functions section");
    assert!(
        section > functions,
        "the uncertainty section must come later"
    );
    let opening = &README[..README.find("\n## Functions").unwrap_or(section)];
    let lower = opening.to_lowercase();
    for word in ["uncertain", "measured", "propagate", "std_dev", "stddev"] {
        assert!(!lower.contains(word), "opening text mentions {word}");
    }
    let later = &README[section..];
    assert!(later.contains("EnergyBasic.hddMean(5.0, 15.0, 18.0)"));
    assert!(later.contains("EnergyBasic.hddMean(\n    new Measured("));
    assert!(later.contains("Plain calls do not change"));
}

#[test]
fn every_in_scope_function_has_a_measured_overload_and_a_propagate_method() {
    let names = in_scope();
    assert!(
        names.len() > 20,
        "too few in-scope functions: {}",
        names.len()
    );
    let mut bad = Vec::new();
    for name in &names {
        let java = camel(name);
        let has_overload = BINDING.lines().any(|l| {
            l.contains("public static MeasuredResult") && l.contains(&format!(" {java}(Measured "))
        });
        let propagate =
            format!(" {java}Propagate(double[] value, double[] stdDev, double[][] corr)");
        if !has_overload {
            bad.push(format!("{java}: no Measured overload"));
        }
        if !BINDING.contains(&propagate) {
            bad.push(format!("{java}: no Propagate method"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
