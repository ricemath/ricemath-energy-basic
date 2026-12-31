//! Given the workflow files, when they are read, then each `$LIB_` name that is used is defined,
//! each job with `cpanm` or `pytest` installs it earlier (`cpanm` with `PERL5LIB` in `GITHUB_ENV`),
//! and each job with `javac`, `java` or `mvn` has the setup-java step.
//! The folder `.github/workflows` is absent from the unpacked crate: then the test passes.
use std::fs;
use std::path::Path;

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder here: nothing to check");
        return None;
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = fs::read_to_string(&path).expect("read workflow");
            out.push((
                path.file_name()
                    .expect("name")
                    .to_string_lossy()
                    .into_owned(),
                text,
            ));
        }
    }
    out.sort();
    Some(out)
}

// Jobs: (job name, text) from the `jobs:` key; a job starts at a two-space key line.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_key =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

// Code lines only: comments and `name:` lines removed.
fn code_lines(job: &str) -> Vec<&str> {
    job.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#') && !l.starts_with("- name:") && !l.starts_with("name:"))
        .collect()
}

fn has_word(line: &str, word: &str) -> bool {
    line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-'))
        .any(|w| w == word)
}

fn lib_names(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while i + 4 <= b.len() {
        if text.get(i..i + 4) == Some("LIB_")
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
        {
            let mut j = i + 4;
            while j < b.len()
                && (b[j].is_ascii_uppercase() || b[j].is_ascii_digit() || b[j] == b'_')
            {
                j += 1;
            }
            out.push(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| !text.contains(&format!("{n}:")))
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

// Faults of one job text, as messages.
fn job_faults(job: &str) -> Vec<String> {
    let mut faults = Vec::new();
    let lines = code_lines(job);
    let uses = |w: &str| {
        lines
            .iter()
            .any(|l| !l.starts_with("- uses:") && has_word(l, w))
    };
    let installs = |w: &str, pat: &str| lines.iter().any(|l| has_word(l, w) && (l.contains(pat)));
    if uses("javac") || uses("java") || uses("mvn") {
        if !job.contains("actions/setup-java@") {
            faults.push("javac, java or mvn without the setup-java step".to_string());
        }
        if job.contains("JAVA_HOME_") {
            faults.push("a JAVA_HOME_ machine name is used".to_string());
        }
    }
    if uses("pytest") && !installs("pytest", "pip install") {
        faults.push("pytest without a pip install of it".to_string());
    }
    if lines.iter().any(|l| has_word(l, "cpanm")) {
        let apt = lines
            .iter()
            .any(|l| l.contains("install") && has_word(l, "cpanminus"));
        if !apt {
            faults.push("cpanm is not installed in the job".to_string());
        }
        if !job.contains("PERL5LIB=") || !job.contains("GITHUB_ENV") {
            faults.push("cpanm without PERL5LIB in GITHUB_ENV".to_string());
        }
    }
    faults
}

#[test]
fn every_lib_name_is_defined() {
    let Some(all) = workflows() else { return };
    for (name, text) in &all {
        let bad = undefined_lib_names(text);
        assert!(bad.is_empty(), "{name}: undefined names {bad:?}");
    }
}

#[test]
fn every_job_installs_its_programs() {
    let Some(all) = workflows() else { return };
    let mut seen_java = false;
    for (name, text) in &all {
        for (job, body) in jobs(text) {
            seen_java |= body.contains("actions/setup-java@");
            let faults = job_faults(&body);
            assert!(faults.is_empty(), "{name} job {job}: {faults:?}");
        }
    }
    assert!(seen_java, "no job has the setup-java step");
}

#[test]
fn an_undefined_lib_name_is_named() {
    let bad = undefined_lib_names(
        "env:\n  LIB_A: x\njobs:\n  j:\n    run: echo \"$LIB_A $LIB_MISSING\"\n",
    );
    assert_eq!(bad, vec!["LIB_MISSING".to_string()]);
}

#[test]
fn faults_are_found_in_a_bad_job() {
    let job = "    steps:\n      - run: cpanm Foo\n      - run: python -m pytest x\n      - run: mvn package\n";
    assert_eq!(job_faults(job).len(), 4);
}
