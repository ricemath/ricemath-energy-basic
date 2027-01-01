I will inspect the existing Python number forms and repository rules.
I will reproduce the reported lint failure and fix its cause within the task scope.
I will run focused Python, generator, and lint checks; the factory runs the full gate.
The base already has generated scalar metadata, runtime dispatch, catalog tests and number-type documentation. Targeted Ruff and Refurb checks pass; testing broader Python behavior next.
Python tests passed: 449 passed, 1 wheel-only skip in 20.83 seconds. Refurb reports no source finding; Radon identifies the input walker and catalog coverage test as the highest-complexity additions. I will simplify those without changing dispatch behavior.
Simplified the recursive input walker (complexity 11 to 8) and split catalog coverage into parametrized scalar coverage and documented exceptions (maximum complexity 14 to 7). Existing assertions remain in place; running focused validation now.
Ruff, Refurb, generator consistency, cargo fmt, and workspace Clippy pass. The mw-test launcher routes Python paths to Cargo and collects zero tests, so I will use the gate's direct Python pytest command. One attempted selection also named a nonexistent building test; the full python/tests selection avoids that mistake.
The refactored Python suite passed (478 tests before the extra regression); the new focused number-form tests pass (130 tests). Fixed a Ruff boolean-positional finding in the added test. Built the actual package wheel from python/ and am checking its installed backend and replay tests in a fresh environment.
