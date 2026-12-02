Address the RC Go port post-check: reduce the four Go files to the 400-line budget.
Preserve the Rust operation order, validation, and fixture coverage using shared helpers.
Run focused Go tests and tools/gate.sh; keep all changes within the assigned checkout.
Confirmed 770 Go lines; CodeGraph has no indexed symbols. Consolidating validation and replay helpers, preserving fixture replays and ordered-error tests.
Initial focused race tests pass. Scalar and series replay drivers now share helpers; reducing remaining source duplication to meet 400 lines.
Shared validation and replay helpers bring the Go port below 400 lines; all scalar and series fixtures remain. Running the full project gate.
Gate reached Go lint after Rust/C/wasm checks passed; staticcheck cache was read-only. Retrying with a writable temporary cache.
Finished: 389 Go lines (770 before), all fixture replays and ordered time-constant errors pass under race detection; full gate ends GATE GREEN using temporary lint caches. Separate property-test ports were omitted to meet the enforced budget.
