I will port daily degree days and the power-law fit into the existing generic Ada library.
I will first inspect the Rust definitions, Ada error types, and fixture replay harness.
Tests will cover both real types, fixture errors, and the Rust property cases.
I will keep edits in ada/ apart from this required work record and run the declared gate.
The current Rust modules also contain triangle methods and variable-base regression; these public functions are included in the port. Existing Ada replay support can validate the main fixtures; supplementary data needs column adaptation in the new test unit.
Added the AUnit replay test before implementation, including the supplementary triangle and variable-base fixture files. The first build checks that the new test requires the missing packages; next I will implement both generic units.
- 2026-12-15T06:32:55Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: ada/src/ricemath_energy_basic-generic_daily.adb, ada/src/ricemath_energy_basic-generic_daily.ads, ada/tests/daily_fit_tests.adb, ada/tests/daily_fit_tests.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-666c0e71ebec4dcc873110cf387f0fbf.md.
Both generic packages now implement all public functions, including ordered validation and centred regression. The first test build failed on the intentionally absent packages; subsequent builds exposed Ada style and test typing issues, which are corrected. Running the full AUnit replay next.
Added library-level Float and Long_Float instances so static error texts retain library lifetime. Local test instantiations triggered GNAT accessibility warnings; tests now use the public instances instead.
The first replay reached a row-count assertion: variable-base fixtures intentionally have 74 f64 rows and 66 f32 rows. Corrected the precision-specific count without changing any fixture. Added identity, scaling, order, and noise-free fit properties; started the project gate.
All fixture replays and property tests pass in both precisions. Added explicit Met Office joins and f32/f64 comparisons; the full gate has passed prerequisite, provenance, format, and lint checks and is running the language test suites.
