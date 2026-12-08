//! Checks that README.md, the crates.io crate page, is written for Rust users.

const README: &str = include_str!("../README.md");

/// Returns the byte offset of a line that is exactly `heading`.
fn heading_offset(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn first_line_is_the_crate_name() {
    // Given the README, when its first line is read, then it is the crate name heading.
    assert_eq!(README.lines().next(), Some("# ricemath-energy-basic"));
}

#[test]
fn introduction_comes_before_install() {
    // Given the README, when the text after the title is read, then a description comes first.
    let after_title = README.split_once('\n').expect("title line").1;
    let first = after_title
        .lines()
        .find(|line| !line.trim().is_empty())
        .expect("introduction");
    assert!(!first.starts_with('#'), "{first}");
    assert!(first.contains("calculates"), "{first}");
}

#[test]
fn install_example_and_citations_are_in_order() {
    // Given the README, when its headings are found, then Install, Example and Citations are in order.
    let install = heading_offset("## Install").expect("## Install");
    let example = heading_offset("## Example").expect("## Example");
    let citations = heading_offset("## Citations and licence").expect("## Citations and licence");
    assert!(install < example, "Install must come before Example");
    assert!(example < citations, "Example must come before Citations");
    let install_text = &README[install..example];
    assert!(install_text.contains("cargo add ricemath-energy-basic"));
}

#[test]
fn other_languages_come_after_example() {
    // Given the README, when Other languages exists, then it comes after Example.
    let example = heading_offset("## Example").expect("## Example");
    if let Some(other) = heading_offset("## Other languages") {
        assert!(example < other, "Other languages must come after Example");
    }
}

#[test]
fn each_language_has_a_header_status_and_link() {
    // Given the README, when Other languages is read, then each language has a header, a status and a link.
    let other = heading_offset("## Other languages").expect("## Other languages");
    let citations = heading_offset("## Citations and licence").expect("citations");
    let section = &README[other..citations];
    let languages = [
        ("### Python", "(docs/python.md)"),
        ("### C", "(docs/c-api.md)"),
        ("### WebAssembly and JavaScript", "(docs/wasm.md)"),
        ("### Go", "(docs/go.md)"),
        ("### Perl", "(perl/)"),
        ("### Excel (Office add-in)", "(docs/excel.md)"),
        ("### Excel (XLL add-in)", "(docs/excel-xll.md)"),
        ("### MATLAB and Octave", "(docs/matlab.md)"),
    ];
    let mut last = 0;
    for (header, link) in languages {
        let start = section
            .lines()
            .scan(0, |offset, line| {
                let here = *offset;
                *offset += line.len() + 1;
                Some((here, line))
            })
            .find(|(_, line)| *line == header)
            .map(|(here, _)| here)
            .unwrap_or_else(|| panic!("missing {header}"));
        assert!(start >= last, "{header} is out of order");
        last = start;
        let body = section[start + header.len()..]
            .split("\n### ")
            .next()
            .expect("body");
        assert!(body.contains(link), "{header}: no link {link}");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header}: no status"
        );
    }
}

#[test]
fn no_repository_work_text() {
    // Given the README, when it is searched, then no text about the repository work remains.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}
