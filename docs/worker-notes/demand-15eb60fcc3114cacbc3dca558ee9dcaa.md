Implement the remaining 17 scalar Python bindings through the existing ctypes table.
Add matching exports and stubs, with Rust-derived bit checks and C error-detail tests.
Apply only the authorized stub-signature lint exception; keep fixtures and core unchanged.
Run focused Python tests, lint checks, and the full project gate; leave git writes to the launcher.
