//! Tests of `tools/check_language_functions.py` on a temporary tree: one gap file for each
//! language. They pass with a message when `python3` or the script is not there.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const HEAD: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

fn script() -> Option<PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    let python = Command::new("python3").arg("--version").output();
    (path.is_file() && python.is_ok_and(|o| o.status.success())).then_some(path)
}

fn tree(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("rm_lang_parity_{}_{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("capi/include")).unwrap();
    fs::create_dir_all(root.join("go")).unwrap();
    fs::create_dir_all(root.join("java")).unwrap();
    fs::write(
        root.join("capi/include/ricemath_energybasic.h"),
        "int rm_energybasic_alpha(void);\nint rm_energybasic_beta(void);\nint rm_energybasic_gamma(void);\n",
    )
    .unwrap();
    fs::write(root.join("go/a.go"), "alpha\n").unwrap();
    fs::write(root.join("java/A.java"), "alpha\n").unwrap();
    root
}

fn run(script: &Path, root: &Path, arg: &str) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg("--root")
        .arg(root)
        .arg(arg)
        .output()
        .unwrap()
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn gaps(root: &Path, language: &str) -> String {
    fs::read_to_string(root.join(format!("tools/language_gaps/{language}.txt"))).unwrap_or_default()
}

fn seed(root: &Path) {
    fs::create_dir_all(root.join("tools/language_gaps")).unwrap();
    for language in ["go", "java"] {
        fs::write(
            root.join(format!("tools/language_gaps/{language}.txt")),
            format!("{HEAD}beta\ngamma\n"),
        )
        .unwrap();
    }
}

#[test]
fn two_languages_with_the_same_function_give_two_files() {
    let Some(s) = script() else { return };
    let root = tree("two");
    let out = run(&s, &root, "--write");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(gaps(&root, "go"), format!("{HEAD}beta\ngamma\n"));
    assert_eq!(gaps(&root, "go"), gaps(&root, "java"));
    assert!(run(&s, &root, "--none").status.success());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_present_function_is_reported_and_write_changes_one_file() {
    let Some(s) = script() else { return };
    let root = tree("one");
    seed(&root);
    fs::write(root.join("go/b.go"), "beta\n").unwrap();
    let out = run(&s, &root, "--none");
    assert!(!out.status.success());
    assert!(
        text(&out).contains("go: beta is there: run --write"),
        "{}",
        text(&out)
    );
    let java = gaps(&root, "java");
    let out = run(&s, &root, "--write");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(gaps(&root, "go"), format!("{HEAD}gamma\n"));
    assert_eq!(gaps(&root, "java"), java);
    fs::write(root.join("go/c.go"), "gamma\n").unwrap();
    assert!(run(&s, &root, "--write").status.success());
    assert!(!root.join("tools/language_gaps/go.txt").exists());
    assert_eq!(gaps(&root, "java"), java);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn write_adds_no_line() {
    let Some(s) = script() else { return };
    let root = tree("add");
    seed(&root);
    fs::write(
        root.join("tools/language_gaps/go.txt"),
        format!("{HEAD}gamma\n"),
    )
    .unwrap();
    let out = run(&s, &root, "--write");
    assert!(text(&out).contains("go: beta is absent"), "{}", text(&out));
    assert_eq!(gaps(&root, "go"), format!("{HEAD}gamma\n"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_wrong_file_name_and_the_old_list_are_errors() {
    let Some(s) = script() else { return };
    let root = tree("bad");
    seed(&root);
    fs::write(root.join("tools/language_gaps/klingon.txt"), HEAD).unwrap();
    let out = run(&s, &root, "--none");
    assert!(
        !out.status.success() && text(&out).contains("klingon.txt"),
        "{}",
        text(&out)
    );
    fs::remove_file(root.join("tools/language_gaps/klingon.txt")).unwrap();
    fs::write(root.join("tools/language_gaps.txt"), "beta: go\n").unwrap();
    let out = run(&s, &root, "--none");
    assert!(!out.status.success());
    assert!(
        text(&out).contains("tools/language_gaps.txt must not exist"),
        "{}",
        text(&out)
    );
    assert!(text(&out).contains("--write"));
    let _ = fs::remove_dir_all(&root);
}

fn git(root: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
}

#[test]
fn two_branches_in_two_languages_merge_without_a_conflict() {
    let Some(s) = script() else { return };
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let root = tree("merge");
    seed(&root);
    assert!(git(&root, &["init", "-q"]).status.success());
    git(&root, &["checkout", "-q", "-b", "base"]);
    git(&root, &["add", "-A"]);
    assert!(git(&root, &["commit", "-q", "-m", "base"]).status.success());
    git(&root, &["checkout", "-q", "-b", "one"]);
    fs::write(root.join("go/b.go"), "beta\n").unwrap();
    assert!(run(&s, &root, "--write").status.success());
    git(&root, &["add", "-A"]);
    assert!(git(&root, &["commit", "-q", "-m", "go"]).status.success());
    git(&root, &["checkout", "-q", "base"]);
    git(&root, &["checkout", "-q", "-b", "two"]);
    fs::write(root.join("java/B.java"), "beta\n").unwrap();
    assert!(run(&s, &root, "--write").status.success());
    git(&root, &["add", "-A"]);
    assert!(git(&root, &["commit", "-q", "-m", "java"]).status.success());
    let merged = git(&root, &["merge", "-q", "--no-edit", "one"]);
    assert!(merged.status.success(), "{}", text(&merged));
    assert!(run(&s, &root, "--none").status.success());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn last_functions_have_names_or_reasons_and_no_gap() {
    let Some(s) = script() else {
        println!("language coverage check unavailable in this package; skipping repository test");
        return;
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let targets: &[(&str, &[&str])] = &[
        (
            "csharp",
            &["heating_energy_from_degree_days", "heating_energy_year"],
        ),
        (
            "excel",
            &[
                "iso13790_5r1c_demand_cn",
                "iso13790_5r1c_step_cn",
                "iso13790_5r1c_step_exact",
            ],
        ),
        (
            "excel-xll",
            &[
                "heating_energy_from_degree_days",
                "heating_energy_year",
                "version",
            ],
        ),
        (
            "fortran",
            &["heating_energy_from_degree_days", "heating_energy_year"],
        ),
        (
            "go",
            &[
                "heating_energy_from_degree_days",
                "heating_energy_year",
                "iso13790_5r1c_demand_cn",
                "iso13790_5r1c_step_cn",
                "iso13790_5r1c_step_exact",
            ],
        ),
    ];
    for (language, functions) in targets {
        let list = gaps(root, language);
        for function in *functions {
            assert!(
                !list.lines().any(|line| line == *function),
                "{language}: {function} remains in the gap list"
            );
        }
    }
    let out = run(&s, root, "--none");
    assert!(out.status.success(), "{}", text(&out));
}
