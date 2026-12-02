Implement the scalar C API workspace member and its stateless error mapping.
Read PLAN.md and AGENTS.md first, then inspect the existing C API and core signatures.
Keep changes within the task file set, with this required worker note as the session exception.
Verify focused C API tests, the requested no_std build, and tools/gate.sh.
Confirmed the focused base test fails because the C API package is absent; all 29 named signatures remain available and later additions stay out of scope.
