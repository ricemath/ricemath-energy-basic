I will inspect the existing Python number forms and repository rules.
I will reproduce the reported lint failure and fix its cause within the task scope.
I will run focused Python, generator, and lint checks; the factory runs the full gate.
The base already has generated scalar metadata, runtime dispatch, catalog tests and number-type documentation. Targeted Ruff and Refurb checks pass; testing broader Python behavior next.
Python tests passed: 449 passed, 1 wheel-only skip in 20.83 seconds. Refurb reports no source finding; Radon identifies the input walker and catalog coverage test as the highest-complexity additions. I will simplify those without changing dispatch behavior.
