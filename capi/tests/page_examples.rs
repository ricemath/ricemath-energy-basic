//! Each C example of docs/c-api.md is compiled and run. Its output must equal the text block
//! that follows it on the page. A block that has `int main` is a whole program. Any other block
//! is the body of `main`.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const OPEN_C: &str = "```c\n";
const OPEN_TEXT: &str = "```text\n";
const CLOSE: &str = "```\n";

const PRELUDE: &str = "#include \"ricemath_energybasic.h\"\n#include <inttypes.h>\n#include <stdio.h>\n\nint main(void)\n{\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Return each pair (C source, expected output): a `c` block directly followed by a `text` block.
fn pairs(page: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = page;
    while let Some(start) = rest.find(OPEN_C) {
        let after = &rest[start + OPEN_C.len()..];
        let Some(end) = after.find(CLOSE) else { break };
        let source = &after[..end];
        let tail = &after[end + CLOSE.len()..];
        if let Some(text) = tail
            .strip_prefix('\n')
            .unwrap_or(tail)
            .strip_prefix(OPEN_TEXT)
        {
            let stop = text.find(CLOSE).expect("a text block is not closed");
            found.push((source.to_string(), text[..stop].to_string()));
        }
        rest = tail;
    }
    found
}

#[test]
fn each_c_example_of_the_page_prints_the_block_after_it() {
    let root = root();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let built = Command::new(cargo)
        .current_dir(&root)
        .args([
            "build",
            "--release",
            "--offline",
            "--locked",
            "-p",
            "ricemath-energy-basic-capi",
        ])
        .status()
        .unwrap();
    assert!(built.success(), "the C library does not build");
    let lib = root.join("target/release/libricemath_energy_basic_capi.a");
    let work = root.join("target/page-examples");
    fs::create_dir_all(&work).unwrap();
    let all = pairs(&page);
    // 32 functions and 2 quick start programs.
    assert!(all.len() == 34, "found only {} examples", all.len());
    for (index, (source, expected)) in all.iter().enumerate() {
        let program = if source.contains("int main") {
            source.clone()
        } else {
            format!("{PRELUDE}{source}\n    return 0;\n}}\n")
        };
        let file = work.join(format!("example{index}.c"));
        let exe = work.join(format!("example{index}"));
        fs::write(&file, program).unwrap();
        let compiled = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(&file)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .unwrap();
        assert!(
            compiled.status.success(),
            "example {index} does not compile:\n{source}\n{}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let run = Command::new(&exe).output().unwrap();
        assert!(run.status.success(), "example {index} fails:\n{source}");
        assert_eq!(
            &String::from_utf8_lossy(&run.stdout),
            expected,
            "example {index}:\n{source}"
        );
    }
}

#[test]
fn page_has_a_section_with_an_example_for_each_public_function() {
    let root = root();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    let lib = fs::read_to_string(root.join("src/lib.rs")).unwrap();
    let mut count = 0;
    for line in lib.lines().filter(|l| l.starts_with("pub use ")) {
        let names = line.split_once("::").map_or("", |(_, names)| names);
        for name in names
            .trim_matches(|c| c == '{' || c == '}' || c == ';')
            .split(',')
            .map(str::trim)
        {
            if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_lowercase()) {
                continue;
            }
            count += 1;
            let head = format!("### `{name}`\n");
            let at = page
                .find(&head)
                .unwrap_or_else(|| panic!("no section for {name}"));
            let section = &page[at..];
            let section = &section[..section[head.len()..]
                .find("\n### ")
                .map_or(section.len(), |n| n + head.len())];
            for label in [
                "**In plain words:**",
                "**Call:**",
                "**Inputs:**",
                "**Result:**",
                "**Errors:**",
                "**Example:**",
                "**Method:**",
            ] {
                assert!(section.contains(label), "{name} has no {label}");
            }
            assert!(
                section.contains(&format!("rm_energybasic_{name}(")),
                "{name}: no call"
            );
        }
    }
    assert!(count == 32, "found only {count} function names");
}
