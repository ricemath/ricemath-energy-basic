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

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_energy_basic::Error> {
    // README_BLOCK_1_START
    use ricemath_energy_basic::{Error, degree_day_energy, hdd_met_office};
    let minimum = 5.0_f64;
    let maximum = 20.0;
    let base = 15.5;
    let hdd = hdd_met_office(minimum, maximum, base)?;
    let heat_loss_coefficient = 100.0; // W/K
    let energy = degree_day_energy(heat_loss_coefficient, hdd, 1.0)?;
    assert_eq!(hdd.to_bits(), 4.125_f64.to_bits());
    assert!(energy > 0.0);
    Ok::<(), Error>(())
    // README_BLOCK_1_END
}

#[test]
fn readme_rust_blocks_match_runnable_examples() {
    // Given README Rust blocks, when compared with their tests, then their bodies match.
    let blocks: Vec<_> = include_str!("../README.md")
        .split("```rust\n")
        .skip(1)
        .collect();
    assert_eq!(blocks.len(), 1);
    let block = blocks
        .first()
        .expect("quick start")
        .split_once("```")
        .expect("closed fence")
        .0;
    assert_eq!(block.lines().count(), 10);
    let source = include_str!("doc_examples.rs");
    let body = source
        .split_once("// README_BLOCK_1_START\n")
        .expect("start")
        .1
        .split_once("// README_BLOCK_1_END")
        .expect("end")
        .0;
    let normalized = |text: &str| {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(normalized(block), normalized(body));
}

fn field<'a>(text: &'a str, name: &str) -> &'a str {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .find_map(|(key, value)| (key.trim() == name).then_some(value.trim()))
        .expect("metadata field")
}

fn quoted_values(text: &str) -> Vec<&str> {
    text.split('"')
        .enumerate()
        .filter_map(|(index, value)| (index % 2 == 1).then_some(value))
        .collect()
}

#[test]
fn package_and_repository_metadata_meet_search_limits() {
    // Given package and repository metadata, when inspected, then limits and slugs hold.
    let package = include_str!("../Cargo.toml");
    assert!(field(package, "description").trim_matches('"').len() <= 200);
    let keywords = quoted_values(field(package, "keywords"));
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    assert!(keywords.iter().all(|word| *word == word.to_lowercase()));
    let categories = quoted_values(field(package, "categories"));
    assert_ne!(categories.len(), 0);
    for category in categories {
        assert!(["science", "mathematics", "no-std"].contains(&category));
    }
    let metadata = include_str!("../docs/metadata.toml");
    assert!(field(metadata, "description").trim_matches('"').len() <= 350);
    let topics = metadata
        .split_once("topics = [")
        .expect("topics")
        .1
        .split_once(']')
        .expect("topics end")
        .0;
    let topics = quoted_values(topics);
    assert!(!topics.is_empty() && topics.len() <= 20);
    for topic in topics {
        assert!(
            topic
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        );
    }
    let phrases = metadata
        .split_once("search_phrases = [")
        .expect("phrases")
        .1
        .split_once(']')
        .expect("phrases end")
        .0;
    assert!((10..=20).contains(&quoted_values(phrases).len()));
}
