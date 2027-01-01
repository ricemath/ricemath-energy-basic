Fix the reported Python number-form typing and lint findings without changing dispatch behavior.
Read repository rules and existing implementation, then make small type-narrowing changes.
Run focused Python tests, generator checks and applicable lint commands; the factory runs the full gate.
Applied small typing fixes in the dispatcher, generator and two test modules; started Python regression tests, reported lint tools and required Rust lint checks.
Ruff required a typed array protocol for optional NumPy traversal; added it without importing NumPy. Rust formatting/clippy passed. Pyright also found the existing BACKEND constant absent from the stub; declared it and reran checks.
