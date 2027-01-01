This attempt addresses the two reported refurb findings in tools/gate_scope.py.
I will preserve scope-selection behavior and replace only the flagged expression forms.
I will run the scope self-test, its Rust integration tests, and focused lint checks.
The whole gate is reserved for the factory, as required by the task.
Both refurb expression fixes are written; focused refurb, scope self-test, and Rust integration checks are running.
Refurb, Ruff, and the scope self-test passed. mw-test failed because it passed unsupported --collect-only to Cargo; the focused Rust test was run directly instead.
Completed: gate_scope_self_test_passes passed (1 passed, 0 failed, 8.86 s). Both refurb findings are fixed without changing selection rules; the factory will run the whole gate.
