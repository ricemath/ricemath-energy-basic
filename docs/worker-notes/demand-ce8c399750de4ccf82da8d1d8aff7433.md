Implement WebAssembly calls 29–35 using the existing C boundary and argument conventions.
Read the repository plan, wrapper, core APIs, and C example before editing.
Write failing unit tests first, then add dispatch and document the layouts.
Run the focused wasm tests and the declared gate; leave all work on disk for the launcher.
The scalar dispatcher and C layouts match the packet; extend dispatch with typed local buffers and validate structural integers before float conversion.
Added tests first for all seven calls, both precisions, selectors, documented C examples, malformed layouts, and empty slices; running against the scalar-only base.
The new tests failed on the base as expected. Dispatch now passes value/error tests; adjusted the header-order check for the separate scalar and general prototype groups and documented all layouts.
Replaced production indexing with slice patterns and separated network calls to satisfy the strict lint standard without exceptions; checking clippy before the full gate.
All 35 wasm tests pass, including both precisions and the C documentation examples. The gate passed formatting and clippy; reviewing the final change size and documentation while its remaining checks run.
Added direct C empty-hourly detail comparisons in both precisions and compacted example tests; final focused tests and gate are queued after the earlier gate finishes.
Final coverage includes all selector combinations and direct empty-hourly C details; consolidated redundant empty-slice cases to stay within the 400-line change limit.
Complete: final focused wasm tests passed (35 tests); final tools/gate.sh exited 0 with GATE GREEN. Only the two requested files and this required worker note changed; no git writes or publication.
