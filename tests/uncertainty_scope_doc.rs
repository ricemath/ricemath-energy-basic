//! Keeps `docs/uncertainty-scope.md` complete: each public function of `src/` is in its table,
//! with `yes` (in scope) or `no` and a reason.

use std::path::Path;

const DOC: &str = include_str!("../docs/uncertainty-scope.md");

/// Given Rust-only measured forms, when binding scope is read, then each has an explicit reason.
#[test]
fn rust_only_measured_forms_have_a_binding_scope_reason() {
    for name in [
        "two_node_steady_u",
        "two_node_step_u",
        "iso13790_5r1c_step_cn_u",
        "iso13790_5r1c_step_exact_u",
        "iso13790_5r1c_demand_cn_u",
        "heating_energy_year_u",
    ] {
        let row = DOC
            .lines()
            .find(|line| line.starts_with(&format!("| `{name}` |")))
            .expect("the Rust form is listed");
        assert!(row.contains("| no |"), "{row}");
        assert!(row.contains("the C form comes with its own task"), "{row}");
    }
}

/// Names of the public functions at the start of a line in `src/*.rs`.
fn public_names() -> Result<Vec<String>, String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if path.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        for line in text.lines() {
            let rest = line
                .strip_prefix("pub const fn ")
                .or_else(|| line.strip_prefix("pub fn "));
            if let Some(rest) = rest {
                names.push(rest.split(['<', '(']).next().unwrap_or(rest).to_string());
            }
        }
    }
    Ok(names)
}

#[test]
fn each_public_function_is_in_the_table_with_scope_or_reason() -> Result<(), String> {
    let rows: Vec<Vec<&str>> = DOC
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .filter(|r: &Vec<&str>| r.len() == 4)
        .collect();
    let names = public_names()?;
    assert!(
        names.len() > 60,
        "too few public functions found: {}",
        names.len()
    );
    let mut bad = Vec::new();
    for name in &names {
        let key = format!("`{name}`");
        match rows.iter().find(|r| r.first() == Some(&key.as_str())) {
            None => bad.push(format!("{name}: not in the table")),
            Some(r) => {
                let scope = r.get(2).copied().unwrap_or("");
                let reason = r.get(3).copied().unwrap_or("");
                let ok = scope == "yes" || (scope == "no" && !reason.is_empty());
                if !ok {
                    bad.push(format!("{name}: needs yes, or no with a reason"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    Ok(())
}
