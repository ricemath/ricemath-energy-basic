//! Each C example of `docs/c-api.md` runs, and its output equals the text block after it.
//!
//! A `c` block that is followed by a `text` block is an example. A block with `int main` is a
//! whole program. Any other block is a set of statements: the test puts each one in its own
//! scope in one program, so the printed lines come in page order.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

struct Example {
    code: String,
    expected: String,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn examples() -> Vec<Example> {
    let page = fs::read_to_string(root().join("docs/c-api.md")).unwrap_or_default();
    let mut blocks: Vec<(String, String)> = Vec::new();
    let mut open: Option<(String, String)> = None;
    for line in page.lines() {
        match (&mut open, line.strip_prefix("```")) {
            (None, Some(lang)) => open = Some((lang.to_string(), String::new())),
            (Some(_), Some("")) => blocks.extend(open.take()),
            (Some((_, text)), _) => {
                text.push_str(line);
                text.push('\n');
            }
            (None, None) => {}
        }
    }
    let mut found = Vec::new();
    for pair in blocks.windows(2) {
        if pair[0].0 == "c" && pair[1].0 == "text" {
            found.push(Example {
                code: pair[0].1.clone(),
                expected: pair[1].1.clone(),
            });
        }
    }
    found
}

fn library() -> Option<PathBuf> {
    let target = root().join("target");
    let name = "libricemath_energy_basic_capi.a";
    for profile in ["release", "debug"] {
        let path = target.join(profile).join(name);
        if path.is_file() {
            return Some(path);
        }
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args(["build", "--offline", "-p", "ricemath-energy-basic-capi"])
        .current_dir(root())
        .status();
    let path = target.join("debug").join(name);
    if status.is_ok_and(|s| s.success()) && path.is_file() {
        Some(path)
    } else {
        None
    }
}

fn run(dir: &Path, name: &str, source: &str, lib: &Path) -> String {
    let file = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    assert!(fs::write(&file, source).is_ok(), "write {name}.c");
    let compiled = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&file)
        .arg(lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output();
    let ok = compiled.as_ref().is_ok_and(|o| o.status.success());
    let message = compiled
        .map(|o| String::from_utf8_lossy(&o.stderr).into_owned())
        .unwrap_or_default();
    assert!(ok, "{name} does not compile:\n{message}");
    let ran = Command::new(&exe).output();
    assert!(ran.is_ok(), "{name} does not run");
    ran.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn page_examples_print_what_the_page_shows() {
    // Given docs/c-api.md, when each C example is built and run, then its output is the text block after it.
    let list_first = examples();
    if !tool_present("cc", "--version") {
        return;
    }
    let list = list_first;
    assert!(
        list.len() >= 60,
        "the page has an example for each function, found {}",
        list.len()
    );
    let lib = library();
    assert!(lib.is_some(), "the C library is not built");
    let lib = lib.unwrap_or_default();
    let dir = std::env::temp_dir().join(format!("c-api-page-{}", std::process::id()));
    assert!(fs::create_dir_all(&dir).is_ok(), "temporary folder");

    let mut joined = String::from(
        "#include \"ricemath_energybasic.h\"\n#include <stdio.h>\nint main(void)\n{\n",
    );
    let mut expected = String::new();
    let mut whole = 0;
    for example in &list {
        if example.code.contains("int main") {
            whole += 1;
            let printed = run(&dir, &format!("program{whole}"), &example.code, &lib);
            assert_eq!(printed, example.expected, "program {whole} of the page");
        } else {
            joined.push_str("{\n");
            joined.push_str(&example.code);
            joined.push_str("}\n");
            expected.push_str(&example.expected);
        }
    }
    joined.push_str("return 0;\n}\n");
    assert!(
        whole >= 2,
        "the page has a program that gets a result and one that shows an error"
    );
    let printed = run(&dir, "snippets", &joined, &lib);
    assert_eq!(printed, expected, "the function examples of the page");
    assert!(fs::remove_dir_all(&dir).is_ok(), "remove temporary folder");
}
