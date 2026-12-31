//! The function reference remains a checked user page with complete function sections.

use std::fs;
use std::path::Path;

#[test]
fn function_reference_has_mark_and_complete_sections() {
    // Given the reference, when its sections are read, then every function has the required fields.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        let _ = std::io::Write::write_all(
            &mut std::io::stderr(),
            b"SKIP: docs/pages is absent from the unpacked crate\n",
        );
        return;
    }
    let text = fs::read_to_string(root.join("docs/pages/functions.md"))
        .expect("the function reference must exist when docs/pages is present");
    assert!(text.lines().any(|line| line == "<!-- user-page -->"));
    let mut count = 0;
    for section in text.split("\n### ").skip(1) {
        let (name, body) = section.split_once('\n').expect("function section body");
        let body = body.split("\n## ").next().expect("function body");
        for field in [
            "**In plain words:**",
            "**Inputs:**",
            "**Result:**",
            "**It fails when:**",
            "**Example:**",
        ] {
            assert!(
                body.lines().any(|line| line
                    .strip_prefix(field)
                    .is_some_and(|value| !value.trim().is_empty())),
                "{name}: missing or empty {field}"
            );
        }
        count += 1;
    }
    assert!(count > 0, "the reference must contain function sections");
}
