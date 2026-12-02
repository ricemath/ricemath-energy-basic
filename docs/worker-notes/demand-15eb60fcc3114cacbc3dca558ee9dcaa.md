Implement the remaining 17 scalar Python bindings through the existing ctypes table.
Add matching exports and stubs, with Rust-derived bit checks and C error-detail tests.
Apply only the authorized stub-signature lint exception; keep fixtures and core unchanged.
Run focused Python tests, lint checks, and the full project gate; leave git writes to the launcher.
C library builds offline; selected nontrivial inputs for all 17 functions and captured expected bits directly from the Rust core in both precisions. Next: write failing tests before extending the table.
Initial direct Rust runner needed the actual Cargo artifact layout (build/*/out rather than deps); captured bits successfully. New test failed on missing hdd_monthly_erbs export; now added table entries, exports, stubs, and the authorized PLR0913/PLR0917 stub exception.
