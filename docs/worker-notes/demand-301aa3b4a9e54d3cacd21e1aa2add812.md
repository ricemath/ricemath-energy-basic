I will inspect the repository plan and existing WASM implementation against packet revision 2.
I will preserve the assigned scope and complete missing scalar dispatch, ABI, documentation, and native tests.
I will run the focused WASM tests, attempt the target build/import inspection, and run tools/gate.sh.
The launcher owns commits; verification results and any environment limits will be recorded here.

Progress: Existing crate and docs are present; Fault::Code still needs the owner-required box. Running native tests and clippy before the fix.

Progress: Reproduced clippy::result_large_err and a failing regression assertion for the oversized Fault. Boxed the C detail and copied it back through the box; focused verification and WASM target build are running.
