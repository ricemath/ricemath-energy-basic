Fix the reported Python number-form typing and lint findings without changing dispatch behavior.
Read repository rules and existing implementation, then make small type-narrowing changes.
Run focused Python tests, generator checks and applicable lint commands; the factory runs the full gate.
Applied small typing fixes in the dispatcher, generator and two test modules; started Python regression tests, reported lint tools and required Rust lint checks.
Ruff required a typed array protocol for optional NumPy traversal; added it without importing NumPy. Rust formatting/clippy passed. Pyright also found the existing BACKEND constant absent from the stub; declared it and reran checks.
Python tests passed (449, one wheel-only skip), assistant checks and workspace clippy passed. Pyright/refurb passed; replaced the array protocol with standard attrgetter to avoid introducing a vulture unused-class finding. Preparing an offline wheel for the installed-backend check.
Final dispatcher version passes Pyright (zero findings), refurb and both Ruff checks. Vulture's reported signature finding is gone; its remaining ctypes metadata and installer reports predate this fix. Rebuilding the wheel from python/ so the package configuration is applied.
Installed wheel backend and fixture replay passed (13 tests), including site-packages ownership and plain-call bit equality. Wheel licence checks, Rust format/workspace clippy, repository Ruff and lint standard passed. Full gate is reserved for factory checks per task instructions.
Complete: installed-wheel number-form tests also passed (100 tests). All requested post-check fixes are written, with no added helper functions or lint suppressions; full-gate verification remains with the factory.
