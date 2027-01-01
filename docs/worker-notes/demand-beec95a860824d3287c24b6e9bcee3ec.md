Review the existing gate scope rules and their regression tests.
Keep the merge gate unchanged; change only review selection if needed.
Run the scope self-test, Rust regression tests, and relevant lint checks.
Verified checkout path; CodeGraph index is empty, so inspect the named files directly.
Added regression cases first; they fail on neutral docs, tests, language support files, and excess Excel dependencies. Implemented ownership and Rust-only selection; checking the generated review script next.
Found two indirect leaks: the notebook step pulled Python fixture tests into every review, and the gate-part loop always ran wasm checks and all language linters. The review copy now selects gate parts, scopes lint, and retains repository-wide checks.
Expanded self-tests now inspect every real language selection and repository checks. Fixed setup parsing so environment-prefixed test commands remain tests; split trailing directory, function, and PATH setup from unrelated test steps.
The scope self-test and direct Rust regression pass. The required mw-test wrapper cannot select this Rust test and sends pytest-only --collect-only to Cargo; use the direct focused Cargo command. Lint standard, user-text checks, and page checks pass.
Final review: only tools/gate_scope.py and this required note changed. Focused checks are complete; the merge gate remains unchanged and is reserved for the factory.
