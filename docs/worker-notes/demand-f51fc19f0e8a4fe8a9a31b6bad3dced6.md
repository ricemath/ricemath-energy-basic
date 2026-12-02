Implement the scalar WebAssembly C ABI crate from the assigned work packet.
Read the repository plan and C boundary first; keep formulas in the core and reuse C error details.
Write native tests before the dispatcher, then validate both precisions and boundary state.
Run the declared gate and, if available, build WebAssembly and inspect imports with Node.
Read C dispatch, error details and gate; target and Node are installed. Wrote native tests first; they fail before implementation because dispatcher and state do not exist.
Confirmed corrected tests fail with missing implementation. Added the one-table scalar dispatcher, thread-local buffers and ABI exports; running focused tests before documentation and lint checks.
