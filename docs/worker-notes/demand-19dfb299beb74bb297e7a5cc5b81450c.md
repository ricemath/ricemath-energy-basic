Implement the Python number forms from the existing number-form catalog and C ABI.
Read repository instructions, inspect existing generators and bindings, and preserve public names.
Run focused Python tests and applicable generator/lint checks; the factory runs the full gate.
Confirmed the catalog and C ratio ABI exist; Python has 29 scalar wrappers and existing f32 suffixes. Added initial exact-result and large-integer regression tests before implementation; building the C library for them.
The initial tests failed as expected. The shared dispatcher now selects C ratio calls and preserves plain backend calls; focused tests exposed C pair conversion rounding large integers, so Python must check integer exactness before calling that route. Updating typing and page examples next.
Focused catalog tests now pass (98 tests including README/stubs). Cargo fmt, workspace clippy and the lint baseline checker pass. Assistant examples needed explicit float arguments to retain their documented results; testing that adjustment and building the wheel next.
Catalog/README tests pass and the assistant checker is green. The mw-test wrapper selected cargo for Python paths and failed before running tests; reran the named tests directly with pytest. Added structured-input validation and automatic f32 selection using the existing binding paths.
