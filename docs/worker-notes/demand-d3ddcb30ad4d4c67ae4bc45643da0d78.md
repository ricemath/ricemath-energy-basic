# ENERGY-X24 C and wasm port

Intent: keep the C ABI and wasm/JS exports for the eight ISO 13790 / RC-network functions, and make `tools/gate.sh` end with GATE GREEN.

Review left clippy failures in `capi` test `x24` (unwrap, 128 lines, indexing) and a lint-baseline count mismatch. I will read those files, fix only the named defects, then rerun the gate.

Next: open `capi/tests/x24.rs`, `capi/src/lib.rs`, and `tools/lint/baseline.txt`.
- 2026-12-17T04:14:18Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-d3ddcb30ad4d4c67ae4bc45643da0d78.md.
- 2026-12-17T04:15:18Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-d3ddcb30ad4d4c67ae4bc45643da0d78.md.
- 2026-12-17T04:16:18Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-d3ddcb30ad4d4c67ae4bc45643da0d78.md.
- 2026-12-17T04:17:19Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-d3ddcb30ad4d4c67ae4bc45643da0d78.md.
- 2026-12-17T04:18:19Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-d3ddcb30ad4d4c67ae4bc45643da0d78.md.
- 2026-12-17T04:19:20Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-d3ddcb30ad4d4c67ae4bc45643da0d78.md.
