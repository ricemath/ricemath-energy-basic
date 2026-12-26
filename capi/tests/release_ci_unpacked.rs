//! release-ci.yml tests the unpacked crate package in the native, Alpine and emulated jobs.
use std::fs;
use std::path::Path;

fn job(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml");
    let text = fs::read_to_string(path).expect("release-ci.yml is readable");
    let start = text.find(&format!("\n  {name}:\n")).expect("job exists");
    let rest = &text[start + 1..];
    let end = rest[1..]
        .find("\n  ")
        .and_then(|_| {
            ["native", "musl", "emulated"]
                .iter()
                .filter(|other| **other != name)
                .filter_map(|other| rest.find(&format!("\n  {other}:\n")))
                .min()
        })
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn each_job_tests_the_unpacked_package() {
    for name in ["native", "musl", "emulated"] {
        let text = job(name);
        assert!(
            text.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(text.contains("tar -xzf"), "{name}");
        assert!(text.contains("\"$LIB_CRATE\"-*"), "{name} uses LIB_CRATE");
    }
    assert!(job("native").contains("cargo test --release)"));
    assert!(job("musl").contains("cargo test --release)"));
    let emulated = job("emulated");
    assert!(emulated.contains("cross test --release --target ${{ matrix.target }}"));
    assert!(emulated.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    for name in ["native", "musl"] {
        assert!(
            job(name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    assert!(job("native").contains("cygpath -u"));
}

#[test]
fn cross_config_has_a_table_for_each_emulated_target() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/cross.toml");
    let config = fs::read_to_string(path).expect("cross.toml is readable");
    let emulated = job("emulated");
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(emulated.contains(target), "{target} in the job");
        assert!(
            config.contains(&format!("[target.{target}]")),
            "{target} in cross.toml"
        );
    }
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = config
            .split("[target.")
            .find(|t| t.starts_with(target))
            .unwrap();
        assert!(table.contains("runner = \"native\""), "{target}");
    }
}
