# ENERGY-X24 C and wasm port

Intent: keep the C ABI and wasm/JS exports for the eight ISO 13790 / RC-network functions, and make `tools/gate.sh` end with GATE GREEN.

Review left clippy failures in `capi` test `x24` (unwrap, 128 lines, indexing) and a lint-baseline count mismatch. I will read those files, fix only the named defects, then rerun the gate.

Next: open `capi/tests/x24.rs`, `capi/src/lib.rs`, and `tools/lint/baseline.txt`.
