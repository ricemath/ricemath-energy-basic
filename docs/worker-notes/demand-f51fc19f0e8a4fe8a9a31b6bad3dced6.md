Implement the scalar WebAssembly C ABI crate from the assigned work packet.
Read the repository plan and C boundary first; keep formulas in the core and reuse C error details.
Write native tests before the dispatcher, then validate both precisions and boundary state.
Run the declared gate and, if available, build WebAssembly and inspect imports with Node.
Read C dispatch, error details and gate; target and Node are installed. Wrote native tests first; they fail before implementation because dispatcher and state do not exist.
Confirmed corrected tests fail with missing implementation. Added the one-table scalar dispatcher, thread-local buffers and ABI exports; running focused tests before documentation and lint checks.
Clippy exposes an owner-rule conflict: the mandated large Fault result requires a lint exception, but the task forbids both baseline and configuration edits. Keeping that decision isolated while finishing native validation and ABI documentation.
All 32 native tests pass, covering 29 scalar numbers in both precisions and state/error behavior. Release wasm32 build succeeds: imports [], module size 124061 bytes. Gate is being checked against the unchanged lint policy.
Final: 32 native tests and direct Node ABI smoke checks pass; imports [], release module 124061 bytes. Gate fails only on required Fault's clippy::result_large_err. NEEDS_OWNER.json records two concrete revisions; lint rules and protected tools files remain unchanged.
