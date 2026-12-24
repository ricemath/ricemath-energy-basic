# Release 0.1.0 checklist

## crates.io package

### Gate step output

The step `crates.io package: file list and size` of `tools/gate.sh` printed:

    crates.io package: 74 files, archive 523539 bytes

### Extra paths of the `include` list

none. The tuple `EXTRA` of the gate step is empty. The package holds the crate and the tests of its
functions; their data files are under `tests/` (`tests/data/`, `tests/fixtures/`).

### Files left out of the package

The `include` list ends with these `!` entries. Each test checks the repository, not the crate's
functions, and does not build or pass in the packed copy. Each still runs in the repository gate.

| File | Reason |
|---|---|
| `tests/doc_examples.rs` | `include_str!` of `docs/metadata.toml` and `docs/guide/*.md`; reads README links into `docs/`, `spec/` and `PLAN.md`; reads the `Cargo.toml` that cargo rewrites |
| `tests/fn_docs.rs` | runs the lint script `tools/lint/check_fn_docs.py` |
| `tests/validation_report.rs` | compares with the committed document `docs/validation-report.json` |

### Trusted publishing (owner steps, after the first publish by hand)

1. Remove `publish = false` from `Cargo.toml` and publish 0.1.0 by hand.
2. crates.io: open the crate settings of `ricemath-energy-basic`, section Trusted Publishing, and add
   a GitHub publisher: repository `ricemath/ricemath-energy-basic-rust`, workflow `release.yml`,
   environment `crates-io`.
3. GitHub: in the repository settings, make the environment `crates-io` with required reviewers.
4. A later version: set the version in `Cargo.toml`, then push the tag `v<version>`. A tag `v*` starts
   a light check in `release.yml` (tests, the tag against `Cargo.toml`, `cargo package --locked`).
   Trusted publishing sends the crate in the job `publish-crate`, and only for a version that is not
   on crates.io. While `publish = false` is set, `cargo publish` fails, so the workflow publishes nothing.

### Proof of the packed crate (run once, 2026-12-07)

`cargo package --allow-dirty --offline`, last line:

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.46s

`cargo test --offline` in a copy of `target/package/ricemath-energy-basic-0.1.0/` in a temporary
folder outside the repository (the folder was removed after the run), last line:

    all doctests ran in 0.68s; merged doctests compilation took 0.62s

Result: PASS. Each test target and the doc tests pass (26 lines `test result: ok`, no failure).
