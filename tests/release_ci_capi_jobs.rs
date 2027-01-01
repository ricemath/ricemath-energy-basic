//! Given every test file of capi/tests/, when release-ci.yml is read, then each file runs in a
//! platform job or is named with a reason in the exception list of the workflow. A file in
//! neither place is a fault.
use std::fs;
use std::path::Path;

const JOBS: [&str; 3] = ["native", "musl", "emulated"];
const FULL_RUN: &str = "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"";
const EXCEPTION_HEADER: &str = "# capi-test-exceptions:";

// True when the file name has a .rs extension (any letter case).
fn is_rs(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap_or_default()
}

// The text of one job: from its "  name:" line to the next job's line (or the end).
fn job_text(workflow: &str, name: &str) -> String {
    let Some(start) = workflow.find(&format!("\n  {name}:\n")) else {
        return String::new();
    };
    let rest = workflow.get(start + 1..).unwrap_or_default();
    let end = JOBS
        .iter()
        .filter(|other| **other != name)
        .filter_map(|other| rest.find(&format!("\n  {other}:\n")))
        .filter(|at| *at > 0)
        .min()
        .unwrap_or(rest.len());
    rest.get(..end).unwrap_or_default().to_string()
}

// The file names of the exception list: comment lines under the header, each "#   name.rs: reason"
// with a non-empty reason.
fn exceptions(workflow: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut in_list = false;
    for line in workflow.lines() {
        if line.starts_with(EXCEPTION_HEADER) {
            in_list = true;
            continue;
        }
        if !in_list || !line.starts_with('#') {
            if in_list {
                break;
            }
            continue;
        }
        let body = line.trim_start_matches('#').trim();
        if let Some((name, reason)) = body.split_once(':') {
            let name = name.trim();
            if is_rs(name) && !reason.trim().is_empty() {
                names.push(name.to_string());
            }
        }
    }
    names
}

// True when this job runs the whole C package with no --test list.
fn runs_whole_package(workflow: &str, job: &str) -> bool {
    job_text(workflow, job).lines().any(|line| {
        let line = line.trim();
        line == FULL_RUN
            || (line.contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                && !line.split_whitespace().any(|word| word == "--test"))
    })
}

// True when some job names the test target with --test.
fn named_by_test_flag(workflow: &str, job: &str, stem: &str) -> bool {
    job_text(workflow, job).lines().any(|line| {
        let words: Vec<&str> = line.split_whitespace().collect();
        words
            .windows(2)
            .any(|pair| pair[0] == "--test" && pair[1] == stem)
    })
}

// The file names this job neither runs nor names in the exception list.
fn uncovered(workflow: &str, job: &str, files: &[String]) -> Vec<String> {
    let whole = runs_whole_package(workflow, job);
    let listed = exceptions(workflow);
    files
        .iter()
        .filter(|file| {
            let stem = file.trim_end_matches(".rs");
            !(whole || named_by_test_flag(workflow, job, stem) || listed.contains(file))
        })
        .cloned()
        .collect()
}

fn capi_test_files() -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/tests");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| is_rs(name))
        .collect();
    names.sort();
    names
}

#[test]
fn every_capi_test_file_runs_in_a_job_or_is_an_exception() {
    let workflow_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/release-ci.yml");
    if !workflow_path.exists() {
        eprintln!(
            "release-ci workflow absent in unpacked package; skipping repository workflow check"
        );
        return;
    }
    let files = capi_test_files();
    assert!(!files.is_empty(), "capi/tests has test files");
    let workflow = read(".github/workflows/release-ci.yml");
    for job in JOBS {
        let missing = uncovered(&workflow, job, &files);
        assert!(
            missing.is_empty(),
            "job {job} does not run or exempt: {missing:?}"
        );
    }
}

#[test]
fn a_new_test_file_in_neither_place_is_a_fault() {
    let workflow = "name: t\n\njobs:\n  native:\n    steps:\n      - run: cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\" --test replay\n  musl:\n    steps:\n      - run: echo\n";
    let files = vec!["replay.rs".to_string(), "new_file.rs".to_string()];
    assert_eq!(
        uncovered(workflow, "native", &files),
        vec!["new_file.rs".to_string()]
    );
}

#[test]
fn an_exception_needs_a_reason() {
    let workflow =
        "# capi-test-exceptions:\n#   a.rs: needs the repository files\n#   b.rs:\nname: t\n";
    assert_eq!(exceptions(workflow), vec!["a.rs".to_string()]);
    let files = vec!["a.rs".to_string(), "b.rs".to_string()];
    assert_eq!(
        uncovered(workflow, "native", &files),
        vec!["b.rs".to_string()]
    );
}

#[test]
fn emulated_job_runs_named_tests_and_reports_omissions() {
    let workflow = "name: t\n\njobs:\n  emulated:\n    steps:\n      - run: cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target target --test replay\n";
    let files = vec!["replay.rs".to_string(), "new_file.rs".to_string()];
    assert_eq!(
        uncovered(workflow, "emulated", &files),
        vec!["new_file.rs".to_string()]
    );
}
