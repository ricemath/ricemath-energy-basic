Implement the scalar C API workspace member and its stateless error mapping.
Read PLAN.md and AGENTS.md first, then inspect the existing C API and core signatures.
Keep changes within the task file set, with this required worker note as the session exception.
Verify focused C API tests, the requested no_std build, and tools/gate.sh.
Confirmed the focused base test fails because the C API package is absent; all 29 named signatures remain available and later additions stay out of scope.
Wrote failing scalar tests first, then the 29 paired exports, stateless error handling and metadata functions. Initial compilation exposed a test-macro fragment mismatch and redundant paths; corrected both and started focused checks.
Focused tests passed. Clippy found assertion-macro expansion exceeded cognitive complexity; moved equality assertions into a shared test helper without a lint exception. The firmware target is installed, so verify its release staticlib build.
Refined the equality helper to require Copy for scalar status and bit values, satisfying needless_pass_by_value; the full gate has started.
Strict workspace clippy and lint self-tests now pass without new exceptions. The requested thumbv7em-none-eabihf no_std release staticlib build passed with warnings denied; the gate is running workspace tests. Verified 29 paired single-line exports and the one public Rust helper.
The export-shape check and whitespace check passed. The full gate remains in workspace test compilation; no additional source changes are pending.
Complete: tools/gate.sh exited 0 with final line GATE GREEN; focused C API tests and the requested no_std thumbv7em-none-eabihf release staticlib build passed. No lint exceptions, fixture changes, missing named functions, or signature deviations. Changes are left on disk for the launcher to commit.
