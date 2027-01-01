This attempt addresses the two reported refurb findings in tools/gate_scope.py.
I will preserve scope-selection behavior and replace only the flagged expression forms.
I will run the scope self-test, its Rust integration tests, and focused lint checks.
The whole gate is reserved for the factory, as required by the task.
Both refurb expression fixes are written; focused refurb, scope self-test, and Rust integration checks are running.
