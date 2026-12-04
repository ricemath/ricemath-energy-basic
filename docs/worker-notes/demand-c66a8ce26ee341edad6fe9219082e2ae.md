This attempt fixes the two wrapper metadata findings reported by the author post-check.
I will preserve callable signatures, documentation, arithmetic, and the prior lint cleanup.
I will inspect the wrapper and its tests, make a narrow change, and run focused checks plus tools/gate.sh.
CodeGraph found no matching Python symbols; direct inspection showed both findings are public inspection metadata.
I reproduced the Vulture findings and extended the existing signature test to verify both metadata attributes in both precisions.
Focused tests exposed package initialization appending the native C symbol to each public docstring; the metadata assertion must include that existing suffix.
Ruff strict checks and lint baseline validation pass. The full gate is running.
Corrected the docstring expectation to include the package-provided native-symbol suffix; all 30 general-wrapper tests now pass in 0.18 seconds.
The first gate loaded the earlier assertion while it was being corrected; rerunning the complete gate against the final test.
The installed Vulture executable confirms both reported metadata findings are gone; its Python package is not on the system interpreter path, so validation uses the executable directly.
Only existing metadata assertions and worker notes changed; no production arithmetic, public signatures, fixtures, or lint exceptions changed.
The final Python suite passed all 287 tests, and Rust/C/WebAssembly checks passed, including 5052 WebAssembly rows with equal bits.
The gate stopped at staticcheck because its default cache is read-only; rerunning with XDG_CACHE_HOME in target/lint-cache.
Strict Ruff JSON output is an empty finding list. The gate now passes Go staticcheck and golangci-lint with the writable cache; race tests and cross builds are running.
Completed: both Vulture metadata findings are cleared by assertions in the existing API test; all 287 Python tests and the complete gate pass.
Final validation: XDG_CACHE_HOME set to target/lint-cache, tools/gate.sh ended with GATE GREEN; public APIs, arithmetic, and fixtures remain unchanged.
