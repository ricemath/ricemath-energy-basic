# Release 0.1.0 checklist

## crates.io package

### Gate step output

The step `crates.io package: file list and size` of `tools/gate.sh` printed:

    crates.io package: 117 files, archive 591108 bytes

### Extra paths of the `include` list

These paths are outside `src/`, `tests/` and `examples/`. A test reads each one. The tuple `EXTRA`
of the gate step holds the same paths.

| Path | Test that reads it |
|---|---|
| `docs/guide/**` | `tests/doc_examples.rs` (`include_str!` of each guide; `readme_and_guide_links_resolve_and_index_covers_tasks` reads the folder) |
| `docs/metadata.toml` | `tests/doc_examples.rs` (`include_str!("../docs/metadata.toml")`) |
| `docs/validation-report.json` | `tests/validation_report.rs` (`report_equals_the_committed_file`) |
| `docs/c-api.md`, `docs/excel.md`, `docs/excel-xll.md`, `docs/go.md`, `docs/matlab.md`, `docs/python.md`, `docs/wasm.md` | `tests/doc_examples.rs` (`readme_and_guide_links_resolve_and_index_covers_tasks`: README links must resolve) |
| `spec/**` | `tests/doc_examples.rs` (`readme_and_guide_links_resolve_and_index_covers_tasks`: links to `spec/` and its files) |
| `PLAN.md` | `tests/doc_examples.rs` (`readme_and_guide_links_resolve_and_index_covers_tasks`: links to `PLAN.md`) |
| `tools/lint/check_fn_docs.py` | `tests/fn_docs.rs` (runs the script) |

### Trusted publishing (owner steps, after the first publish by hand)

1. Remove `publish = false` from `Cargo.toml` and publish 0.1.0 by hand.
2. crates.io: open the crate settings of `ricemath-energy-basic`, section Trusted Publishing, and add
   a GitHub publisher: repository `ricemath/ricemath-energy-basic-rust`, workflow `release.yml`,
   environment `crates-io`.
3. GitHub: in the repository settings, make the environment `crates-io` with required reviewers.
4. A later version: set the version in `Cargo.toml`, then push the tag `v<version>`. The job `check`
   of `release.yml` runs the gate and `cargo publish --dry-run --locked`; the job `publish-crate`
   publishes only a version that is not on crates.io. While `publish = false` is set, the dry run
   fails, so the workflow publishes nothing.

### Proof of the packed crate (run once, 2026-12-07)

`cargo package --allow-dirty --offline`, last line:

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.43s

`cargo test --offline` in a copy of `target/package/ricemath-energy-basic-0.1.0/` in a temporary
folder outside the repository (the folder was removed after the run), last line:

    error: test failed, to rerun pass `--test doc_examples`

Result: FAIL. One test fails; each other test passes (also with `--no-fail-fast`). The failing
test is `package_and_repository_metadata_meet_search_limits` in `tests/doc_examples.rs`
(`assertion failed: !keywords.is_empty() && keywords.len() <= 5`). A missing file does not cause
this failure. `cargo package` writes a normalized `Cargo.toml`, and that file has `keywords = [`
with one keyword on each of the next lines. The test reads `keywords` from one line only, so it
finds no keyword. A change to the `include` list cannot correct this. The correction is in
`tests/doc_examples.rs`, which this change must not edit. The owner question is in
`NEEDS_OWNER.json`.
