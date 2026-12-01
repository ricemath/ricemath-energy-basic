//! Runnable README examples and documentation acceptance checks.

#[test]
fn readme_has_ordered_sections_and_complete_root_function_index() {
    // Given the crate root, when reading the README, then every exported function has a row.
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "## What you can compute",
        "## Install and compute heating degree days",
        "## Find a function",
        "## Handle errors and choose units",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        remaining = remaining.split_once(heading).expect("ordered section").1;
    }
    let root = include_str!("../src/lib.rs");
    for export in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((module, names)) = export.split_once("::{") else {
            continue;
        };
        if module == "pub use kinds" {
            continue;
        }
        for name in names.trim_end_matches("};").split(", ") {
            assert!(readme.contains(&format!("| `{name}` |")), "{name}");
        }
    }
}
