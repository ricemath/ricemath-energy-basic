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

/// Returns the newest rlib file under `root` whose name starts with `prefix`.
fn newest_rlib(root: &std::path::Path, prefix: &str) -> Option<std::path::PathBuf> {
    let mut best: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).ok()?.filter_map(Result::ok) {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                todo.push(path);
            } else if name.starts_with(prefix)
                && std::path::Path::new(&name)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("rlib"))
            {
                let time = entry.metadata().and_then(|m| m.modified()).ok()?;
                if best.as_ref().is_none_or(|(t, _)| time > *t) {
                    best = Some((time, path));
                }
            }
        }
    }
    best.map(|(_, path)| path)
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
        .find(|line| !line.trim().is_empty() && !line.starts_with("**Languages:**"))
        .expect("introduction");
    assert!(!first.starts_with('#'), "{first}");
    assert!(first.contains("small sums"), "{first}");
}

#[test]
fn sections_are_in_order() {
    // Given the README, when its headings are found, then they are in the order of the page plan.
    let mut last = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading_offset(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    let install = heading_offset("## Install").expect("install");
    let quick = heading_offset("## Quick start").expect("quick start");
    assert!(README[install..quick].contains("cargo add ricemath-energy-basic"));
}

#[test]
fn languages_line_and_description_come_before_install() {
    // Given the README, when its start is read, then the Languages line comes before Install.
    let install = heading_offset("## Install").expect("install");
    assert!(README[..install].contains("**Languages:**"));
    assert!(heading_offset("## Other languages").is_none());
}

#[test]
fn footer_and_release_notes_are_present() {
    // Given the README, when it is searched, then the footer and dated release notes exist.
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026"));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(README.contains("### Rust 0.1.2 (2026-12-14)"));
    assert!(README.contains("### Rust 0.1.1 (2026-12-08)"));
    assert!(README.contains("### Rust 0.1.0 (2026-12-07)"));
}

#[test]
fn each_function_section_has_all_parts() {
    // Given the README, when each function section is read, then it has every part.
    let start = heading_offset("## Functions").expect("functions");
    let end = heading_offset("## Errors").expect("errors");
    let mut count = 0;
    for section in README[start..end].split("\n### `").skip(1) {
        count += 1;
        for part in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            let name = section.lines().next().unwrap_or("");
            assert!(section.contains(part), "{name}: no {part}");
        }
    }
    assert_eq!(count, 32);
}

/// Compares the `host:` line of `rustc -vV` with this test program's processor and system.
/// Ok(None): same. Ok(Some(text)): differ, so skip with this text. Err: no host line.
fn host_mismatch(version: &str, arch: &str, os: &str) -> Result<Option<String>, String> {
    let host = version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .ok_or_else(|| "rustc -vV has no host line".to_string())?
        .trim();
    let mut parts = host.split('-');
    let host_arch = parts.next().unwrap_or("");
    let host_os = parts.nth(1).unwrap_or("");
    let host_os = if host_os == "darwin" {
        "macos"
    } else {
        host_os
    };
    if host_arch == arch && host_os == os {
        return Ok(None);
    }
    Ok(Some(format!(
        "rustc builds for {host} but the test runs on {arch}-{os}; examples are skipped here"
    )))
}

#[test]
fn host_line_decides_skip() {
    // Given rustc -vV text, when compared with the test system, then equal hosts pass, different ones skip, and a missing host line is an error.
    let linux = "rustc 1.90.0\nhost: x86_64-unknown-linux-gnu\n";
    assert_eq!(host_mismatch(linux, "x86_64", "linux"), Ok(None));
    assert!(matches!(
        host_mismatch(linux, "aarch64", "linux"),
        Ok(Some(_))
    ));
    assert!(matches!(
        host_mismatch(linux, "x86_64", "windows"),
        Ok(Some(_))
    ));
    let mac = "host: aarch64-apple-darwin\n";
    assert_eq!(host_mismatch(mac, "aarch64", "macos"), Ok(None));
    assert!(host_mismatch("rustc 1.90.0\n", "x86_64", "linux").is_err());
}

/// Runs `rustc -vV` and returns false (after printing SKIP) when it builds for another system.
/// Panics when the version text has no host line.
fn host_matches_or_skip() -> bool {
    use std::process::Command;
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let version = Command::new(&rustc).arg("-vV").output().expect("rustc -vV");
    let version_text = String::from_utf8_lossy(&version.stdout);
    match host_mismatch(&version_text, std::env::consts::ARCH, std::env::consts::OS) {
        Err(message) => panic!("{message}"),
        Ok(Some(message)) => {
            println!("SKIP: {message}");
            false
        }
        Ok(None) => true,
    }
}

#[test]
fn each_example_runs_and_prints_the_text_block() {
    // Given each README example, when it is compiled and run, then its output equals the next block.
    use core::fmt::Write;
    use std::process::Command;
    if !host_matches_or_skip() {
        return;
    }
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let mut examples = Vec::new();
    for part in README.split("```rust\n").skip(1) {
        let (code, rest) = part.split_once("```").expect("closed fence");
        if let Some(text) = rest.strip_prefix("\n\n```text\n") {
            let expected = text.split_once("```").expect("closed text").0;
            examples.push((code, expected));
        }
    }
    assert!(examples.len() >= 32, "{}", examples.len());
    let mut program = String::new();
    let mut main = String::new();
    for (i, (code, _)) in examples.iter().enumerate() {
        let _ = writeln!(program, "mod e{i} {{ pub fn run() {{\n{code}\n}} }}");
        let _ = writeln!(main, "e{i}::run(); println!(\"---\");");
    }
    let _ = writeln!(program, "fn main() {{\n{main}}}");
    let exe = std::env::current_exe().expect("test exe");
    let root = exe
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "build" || n == "deps"))
        .and_then(|p| p.parent())
        .expect("target folder");
    let rlib = newest_rlib(root, "libricemath_energy_basic-").expect("library rlib");
    let libm = newest_rlib(root, "liblibm-").expect("libm rlib");
    let core = newest_rlib(root, "libricemath_core-").expect("ricemath-core rlib");
    let dir = std::env::temp_dir().join(format!("readme_examples_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp folder");
    let source = dir.join("main.rs");
    std::fs::write(&source, program).expect("write source");
    let binary = dir.join("main_bin");
    let build = Command::new(&rustc)
        .args(["--edition", "2024", "-A", "warnings", "-L"])
        .arg(format!(
            "dependency={}",
            libm.parent().expect("folder").display()
        ))
        .arg("-L")
        .arg(format!(
            "dependency={}",
            core.parent().expect("folder").display()
        ))
        .arg("--extern")
        .arg(format!("ricemath_energy_basic={}", rlib.display()))
        .arg("-o")
        .arg(&binary)
        .arg(&source)
        .output()
        .expect("rustc");
    let build_errors = String::from_utf8_lossy(&build.stderr);
    if !build.status.success()
        && build_errors.contains("linker `")
        && build_errors.contains("not found")
        && std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1")
    {
        let _ = std::io::Write::write_fmt(
            &mut std::io::stderr(),
            format_args!(
                "{}\n",
                format_args!("SKIP: the linker of rustc is not installed")
            ),
        );
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    assert!(build.status.success(), "{build_errors}");
    let run = Command::new(&binary).output().expect("run examples");
    assert!(run.status.success());
    let out = String::from_utf8(run.stdout).expect("utf8");
    let outputs: Vec<&str> = out.split("---\n").collect();
    for (i, (_, expected)) in examples.iter().enumerate() {
        assert_eq!(outputs[i], *expected, "example {i}");
    }
    let _ = std::fs::remove_dir_all(&dir);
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
