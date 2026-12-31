I will inspect the gate and called scripts for missing-tool paths.
I will add early dependency validation and focused regression tests without changing the task plan.
I will run focused tests and lint checks; the factory runs the full gate because this session forbids it.
Added a regression for aggregate missing-tool reports; it fails on the original gate as expected. Next I will replace early-exit and skip branches.
Implemented aggregate preflight, enabled repository-test enforcement before Rust tests, and changed language-script missing commands to errors. Updating isolated tests for the new diagnostics next.
The prerequisite suite is running with isolated command stubs. The gate now checks Ada tooling, maturin executable, language compilers and modules up front; optional maturin/build Python modules remain optional.
Added isolated missing-tool tests for each called language gate and QEMU alternatives. Running the prerequisite and lint selection suites; checking formatting and Rust gate-scope enforcement next.
165 focused Node tests passed. The packed-crate test is building in a temporary folder; lint and gate-scope self-tests are in progress. No full gate was run.
Packaged gate-scope test passed; gate-scope and lint self-tests passed. Focused Rust suites passed (16 tests). Standalone language lint found a missing Perl search path; I will rerun with the same PERL5LIB that the gate exports.
All focused Rust and C binding tests passed (23 tests), as did clippy, formatting, shell syntax and Perl lint with the gate environment. Added cmp to the required commands and removed the bootstrap dependency on dirname before preflight.
Final verification: 166 Node tests passed; 23 focused Rust/C binding tests and the packed-crate test passed. Gate-scope, lint standard/self-test, formatting and shell checks passed. Full gate remains for factory verification as required by the session rules.
