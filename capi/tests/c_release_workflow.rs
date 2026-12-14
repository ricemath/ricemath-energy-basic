//! Offline checks for C archive builds and tag-only release uploads.
use std::fs;
use std::path::Path;

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
        .unwrap_or_default()
}

fn pinned(text: &str) -> bool {
    let mut count = 0;
    for line in text.lines() {
        if let Some(action) = line.trim().trim_start_matches("- ").strip_prefix("uses:") {
            count += 1;
            let reference = action.split_whitespace().next().unwrap_or_default();
            let sha = reference.rsplit_once('@').map_or("", |(_, sha)| sha);
            if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    count >= 4
}

fn tag_only(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let job_fields = release.split("    steps:\n").next().unwrap_or_default();
    job_fields
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .eq([RELEASE_IF])
        && job_fields.contains("    needs: build\n")
        && job_fields.contains("    permissions:\n      contents: write\n")
        && !build.contains("gh release")
        && !build.contains("contents: write")
}

#[test]
fn workflow_builds_five_targets_and_releases_only_tag_pushes() {
    // Given the workflow, when checked offline, then builds cover all targets and uploads require a tag push.
    let text = read(".github/workflows/c-release.yml");
    assert!(text.contains("on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:\n"));
    assert!(text.contains("\npermissions:\n  contents: read\n"));
    assert!(text.contains("fail-fast: false"));
    assert!(pinned(&text), "every action must have a full commit pin");
    assert!(tag_only(&text), "release must require a tag push");
    for target in TARGETS {
        assert!(text.contains(target), "missing {target}");
    }
    for required in [
        "cargo build --offline --locked --release",
        "-p ricemath-energy-basic-capi",
        "capi/include/ricemath_energybasic.h",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "libricemath_energy_basic_capi.so",
        "libricemath_energy_basic_capi.a",
        "libricemath_energy_basic_capi.dylib",
        "ricemath_energy_basic_capi.dll",
        "ricemath_energy_basic_capi.dll.lib",
        "ricemath_energy_basic_capi.lib",
        "sha256sum -- *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "${{ secrets.GITHUB_TOKEN }}",
        "Cargo.toml",
        "${GITHUB_REF_NAME#c-}",
    ] {
        assert!(text.contains(required), "missing {required}");
    }
}

#[test]
fn workflow_check_rejects_manual_release_and_unpinned_actions() {
    // Given unsafe edits, when checked, then manual release and removed pins fail.
    let text = read(".github/workflows/c-release.yml");
    assert!(tag_only(&text));
    assert!(pinned(&text));
    for condition in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
    ] {
        assert!(!tag_only(&text.replace(RELEASE_IF, condition)));
    }
    assert!(!tag_only(&text.replace(RELEASE_IF, "")));
    assert!(!pinned(&text.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    )));
}

#[test]
fn page_describes_prebuilt_archives_and_checksum_verification() {
    // Given the C page, when read, then archive names, targets and checksum instructions are present.
    let text = read("docs/c-api.md");
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-energy-basic/releases",
        "ricemath-energy-basic-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(text.contains(required), "missing {required}");
    }
}
