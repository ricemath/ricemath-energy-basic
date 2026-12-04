The task is to remove the listed Python and Go lint findings without changing public signatures or arithmetic order.
I will inspect the current findings, apply scoped refactors, and shrink only the matching lint baselines.
I will run focused Python and Go validation, then the declared project gate.
Fixtures, dependencies, public API files, and the repository plan will remain unchanged.

Initial findings reproduced: nine Python diagnostics; listed baseline entries are already absent. Inspecting API-preserving wrapper construction and Go diagnostics next.

Python wrappers now use explicit signature binding, matching the scalar wrapper pattern; focused general binding tests run next. The first standard Go lint run overlapped another invocation; rerunning sequentially.

Focused Python checks passed (18 tests, 0.10 seconds); added signature, keyword-binding, and invalid-argument regressions for both step precisions.

All nine Go sites are fixed with grouped parameters, pointer-based test rows, a checked assertion, named internal results, and an internal rates struct. Arithmetic expressions remain unchanged.

Both scoped Ruff configurations pass; all 30 focused Python tests pass in 0.08 seconds. The full gate is running, including Rust/C/JavaScript fixture replay and package consumers.

Go package and cgo tests pass. Strict Go lint exposed one additional unnamed-result diagnostic after pointer conversion; result names are now explicit. Gate clippy, fixture checks, and lint self-tests pass.

Strict lint standard v1 Go configuration now reports zero issues. Existing baseline entries for all task files were already absent, so neither baseline needs an edit.

Gate Rust and no_std suites, C checks, and all 287 Python tests pass. Node replay confirms 5,052 fixture rows with equal bits. Final Go race tests and cross builds remain in progress.

The gate stopped because staticcheck tried to write its cache outside the writable sandbox. Rerunning the unchanged gate with XDG_CACHE_HOME directed to /tmp.

The gate rerun has passed the repeated Rust checks with writable cache settings. No source or configuration files changed for the cache workaround.

The gate reached Go lint and found the checked assertion pushed invoke past the local 40-statement limit. Extracted assertion checking into a small helper; running both Go lint configurations before the final gate.

Both Go lint configurations report zero issues after helper extraction. Final gate rerun is underway with writable caches; no remaining source changes are planned.

Final gate passes both lint configurations, Rust/C/Node validation, and 287 Python tests. Go race tests and cross builds are the remaining gate steps.

Go race tests and benchmark smoke runs pass. The gate is completing its cross-platform builds; no code or fixture changes are needed.

Completed: tools/gate.sh ends with GATE GREEN, including Go race tests and all cross builds. Scoped Ruff and strict Go lint report zero findings; 30 focused API tests pass. Public signatures, arithmetic order, and fixture bytes are preserved. Matching baseline entries were already absent at task start, so baselines are unchanged.
