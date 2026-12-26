Start: fix gate failures: bibliography Measured::* (functions.toml), ruff lint of check_core_snapshot.py, python sdist patch path.
sdist: added ricemath-core path dep to python/pyo3/Cargo.toml so maturin packs vendor; testing install
- 2026-12-26T13:55:34Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: capi/tests/propagate.rs, docs/worker-notes/demand-12ced0f6e6e7487bac9d97758f5d5a5e.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml.
sdist builds+installs offline; pytest failures here only from missing results tsv (earlier gate step). done.
