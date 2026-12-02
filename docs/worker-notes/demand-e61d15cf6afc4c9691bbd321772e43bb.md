Implement the neutral pressure level and per-opening stack flows in the assigned file set.
Start with failing Rust tests, generate independent reference data, then implement the prescribed bisection.
Validate focused tests and the project gate without changing shared files or fixtures.
Confirmed the new tests fail on missing public functions; added validated volume-balance bisection and flow output.
CodeGraph reports an empty index; direct repository reads are used without creating an index.
Generated both reference files independently; focused f32/f64 tests and volume-balance properties pass.
Gate reached strict lint checks; generator needs type annotations, bound loop closures and shorter header lines. Fixing those without lint exceptions.
Strict lint checks pass; the full gate is running. Compacting helpers to keep all additions within the row line budget.
The gate completed with GATE GREEN, including no_std tests and the microcontroller build. Final checks cover the compact helper revision and allowed paths.
Final: both float types, independent oracle/property tests, strict lint checks and the full gate pass; only the assigned six files and required notes differ, with 400 added lines total.
