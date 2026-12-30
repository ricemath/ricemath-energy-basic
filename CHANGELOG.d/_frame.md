# Release notes

Each release below is in a package registry. The date is the day of the release.

## Unreleased

<!-- parts -->
- Pages: Kotlin, PHP, Swift and Visual Basic have their own pages (package in preparation), and the Languages line links to them.
- C library: the shared library names itself by its short name (SONAME on Linux, install name `@rpath/...` on macOS), so a program linked with it starts on another machine and does not look for the build folder. The release workflow checks the name and runs the staged library from a new folder.
- CI: the native and Alpine jobs of `release-ci.yml` run all tests of the C package (`cargo test -p` with no `--test` list), so the tests added after the old list (`whole_task`, `measured`, `uncertain_header`, `page_examples`, `c_release_workflow`, `release_ci_unpacked`) now run there. The emulated job runs the crate package only; the exception list in the workflow is empty. `tests/release_ci_capi_jobs.rs` fails for a test file of `capi/tests/` that is in neither place. The CI runs were not started here (offline).
- Tests: the f64 to f32 rounding test (`float::tests::from_f64_f32_matches_the_hardware_rounding`) checks a NaN input only as a NaN, because IEEE 754 leaves the sign and payload of a NaN from a conversion open (RISC-V and x86-64 differ). Other inputs still compare bits. A new test checks that a NaN gives a NaN and that -0.0 keeps its sign. No result changes.
- Rust API: new module `whole_task` (not re-exported at the crate root) with `heating_energy_year` (the heating energy of a building for a year in one record, `HeatingYear`), `heating_energy_from_degree_days` and `heating_energy_from_degree_days_u`. The other languages do not have them yet. `tools/oracle/gen_whole_task.py` makes `tests/data/whole_task.tsv`. No existing result changes.
- Tests: the package of the crate leaves out the tests of the repository itself (documents, generators, lint), and the gate and the platform runs (native, Alpine, emulated) run `cargo test` in the unpacked package.
- Rust API (for release 0.2.0; the package version does not change): the types `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are the shared types of `ricemath-core` (module `measured`), exported again at the same paths, so a measured value goes between ricemath libraries with no conversion. `Measured::new` now returns the shared error; `From` makes the error of this library from it, with the same texts. `Measured::from_fraction` and `Fraction` are available. The `Float` trait has `MeasuredFloat` as a supertrait. `Measured::value` and `Measured::std_dev` take `&self`. No result, warning or error text changes.
- Gate: the gnatcheck step puts `$HOME/.local/opt/gnatcheck/gate-bin` first on PATH when that folder exists, reads `ada/gnatcheck.rules` by absolute path, and no longer skips where the tool is installed. Four subprograms above complexity 20 are divided into private helpers; no result changes.
- Gate: the `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated on our own computers, and a newer run of the same ref cancels the older one.
- Room model: sources are free papers (Michalak, Energies 15(10):3709 and 15(11):4175; NIST TN 1297), the exact step is derived in the methods page, and the `iso13790_gain_split` examples use `h_surface` 9.1 instead of 3.45. No result changes.
- Gate: when the Ada `gnatcheck` step fails, it prints the source file, line, column and rule text of each finding from `gnatcheck.out`, and an old `gnatcheck.out` is removed before the step.
- Tests: the README example test skips when `rustc -vV` names a different host processor or system than the test program (emulated systems); a `rustc -vV` text with no `host:` line is an error.
- Tests: `cargo test` skips a test that needs another program (python3, cc, c++, cobc, octave, gfortran) when the program is missing; the gate (`RICEMATH_REPO_TESTS=1`) still fails.

Changes after the last release. These parts are in this repository only. They are in no package registry. Build them from a checkout:

- Go: a test reads `capi/include/ricemath_energybasic.h` and fails when a C function has no Go function in `go/`. The three ISO 13790 5R1C functions are in Go under the names `Iso13790FiveRoneCStepCn`, `Iso13790FiveRoneCStepExact` and `Iso13790FiveRoneCDemandCn`.
- Python: `wheels.yml` builds a source package (no built library; the pyo3 module keeps the C exports) and wheels for free-threaded Python 3.14t, as `extra-` artifacts that are not published
- C archives: the release has an archive for Windows on ARM64 and archives for x86-64-v3 and x86-64-v4 (Linux and Windows, built with `-fma` off and replayed against the baseline results); the normal archives stay baseline
- Go: `U` and `Propagate` forms for the first half of the functions that had none (`cdd_*`, `hdd_double_*`, `hdd_mean`, `enhanced_flow`); native Go, same bits as the plain call. Plain calls do not change.
- Go: `U` and `Propagate` forms for the remaining 13 functions (`hdd_single_triangle`, `hdd_met_office`, `hdd_single_sine`, `sherman_grimsrud_flow`, the power-law group and `superpose_flows`); native Go, same bits as the plain call. With these, go/ has every `_u` and `_propagate` form of the C header (the `_f32` forms are the `float32` instance of each generic function). Plain calls do not change.
- Gate: `tests/go_uncertain_coverage.rs` (a Rust test) reads the C header and `go/` and fails, with the function names, when a function with a `_u` or `_propagate` form has no Go `U` or `Propagate` form and no reason in its list. The list is empty. `docs/go.md` lists all 42 functions with their forms.
- Excel: each function that takes numbers has a `_U` form in the add-in and in the XLL. It takes the inputs, then one standard deviation for each input, and gives a row of value, std_dev and note. The plain functions do not change. See the Uncertainty section of `docs/excel.md`.
- C#: each method that the uncertainty scope lists as in scope has an overload with `Measured` for each input and a `Propagate` method with spans and a correlation matrix. Plain calls do not change.
- Excel XLL: `_U` forms for 13 more functions (triangle and Hitchin degree days, wind speed and pressure at height, tracer air change rate, gain split), so the XLL has all 42 uncertainty forms of the C header. The gate runs `tools/check_xll_uncertain.py`.
- Tests and docs: `tests/plain_api_unchanged.rs` pins the plain signatures and result bits; `docs/uncertainty-scope.md` lists the functions, limits and seams for uncertain numbers; bench `plain_calls`. No library change.
- Ada: `Measured`, `Measured_Result` with gradient and `Note`, `Notes.Image` and the `Unavailable_Value` exception; measured overloads of `Balance_Point`, `Degree_Day_Energy`, `Ua_From_Energy`, `Air_Changes_Per_Hour`, `Ach_From_Decay` and `Ach_From_Constant_Injection` (the other in-scope functions follow). Plain calls do not change.
- Ada: measured overloads of `Time_Constant`, `Steady`, `Step` and `Heat_For_Setpoint` (1R1C), and of `Stack_Pressure`, `Wind_Pressure`, `Wind_Speed_Power_Law`, `Wind_Speed_Site` and `Wind_Pressure_At_Height`.
- Ada: measured overloads of the daily degree-day functions (mean, Met Office, single and double triangle), the sine functions (single and double, horizontal and vertical cutoffs) and the monthly Erbs and Hitchin functions. Every function with an uncertainty form in the C header now has an Ada form. The user page `docs/ada.md` has a plain and a measured example for each.
- Gate: `tests/ada_uncertain_coverage.rs` reads the C header and `ada/src` and fails, with the function names, when a function with a `_u` or `_propagate` form has no Ada measured form and no reason in its list. The list is empty, because no function lacks an Ada form.
- Fortran: module `ricemath_energybasic_uncertain` (made by `tools/gen_fortran_uncertain.py`) with the types `measured` and `measured_result` (gradient, note kind, note input, note text) and same-name generics for every in-scope function, over the C `_propagate` functions; optional `corr` and `field` arguments. Plain calls do not change. Page: `fortran/README.md`.
- COBOL: `cobol/README.md` is the user page. The gate builds and runs the tests of `cobol/` (`cobc` is a required tool). New tests replay `tests/data/bins.tsv`, `tracer_gas.tsv` and `variable_base.tsv` for `temperature_bins`, `degree_days_from_bins`, `bin_energy`, `ach_from_decay_series`, `degree_day_regression` and `variable_base_fit`, and `tests/data/neutral_level.tsv` for `neutral_level` and `stack_flows`. The replay of `values.tsv` now reads `nan`, `inf` and lists that start with a negative number.
- COBOL: copybooks `RMEBUDAT` and `RMEBUNC` (made by `tools/gen_cobol_uncertain.py`) with one entry ending in `-U` for each function in scope; it passes measured inputs in plain-call order and arrays by reference to the C `_propagate` export, with `NOTE-TEXT-U` for the note. The example is `cobol/example/uncertain.cob`; the user page is `cobol/README.md`. The plain calls do not change.
- COBOL: tests in `cobol/test/funcs.cob` replay `rc_network.tsv`, `iso13790.tsv`, `rc1_series.tsv`, `rc2_series.tsv` and `hitchin.tsv` for `rc_network_steady`, `rc_network_time_constants`, `rc_network_step_exact`, `rc_network_step_cn`, `iso13790_5r1c_step_exact`, `iso13790_5r1c_step_cn`, `iso13790_5r1c_demand_cn`, `rc1_simulate`, `rc1_heat_for_setpoints`, `two_node_simulate` and `degree_days_hitchin_months`, each with a bad-input check. `iso13790_gain_split` is a plain COBOL call too; the `split` rows of `iso13790.tsv` replay it with one bad-input check.
- Ada: native `Neutral_Level` and `Stack_Flows` for Float and Long_Float, with checked inputs and per-opening flows.
- Gate: the Ada AUnit tests run in `tools/gate.sh` and are no longer skipped. A missing `gprbuild` or AUnit fails the gate and names the tool. A failed test fails the gate.
- Rust batch functions: optional `simd` selects AVX2 at run time on x86-64 with `std`.
  ARM64 uses NEON with or without `std`. Results keep the scalar bits.
  Other targets use scalar kernels. x86-64 without `std` also uses scalar kernels.
- Go package: `go get ricemath.com/energy-basic@v0.1.2` installs v0.1.2 (released). Build unreleased changes from a checkout, as `docs/go.md` shows.
- C library: build it from a checkout, as `docs/c-api.md` shows.
- Perl, MATLAB and Octave, and Excel: each is in this repository. Build each from a checkout, as `docs/perl.md`, `docs/matlab.md` and `docs/excel.md` show.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

Crate `ricemath-energy-basic` on crates.io and package `pyrmathenergybasic` on PyPI.

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: new batch functions `balance_point_batch`, `degree_day_energy_batch`, `ua_from_energy_batch` and `air_changes_per_hour_batch`. Each one computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- Rust: if a slice has the wrong length, a batch call gives `BatchError` and writes nothing. `batch_kernel` gives the name of the code that the batch functions use.
- No change to the other functions or their results. The Python package has no batch functions.

## JavaScript and TypeScript 0.1.1 (2026-12-12)

Package `@ricemath/energy-basic` on npm.

- New: the library as a WebAssembly module with a JavaScript wrapper.
- The results have the same bits as the Rust library.

## Python 0.1.1 (2026-12-11)

Package `pyrmathenergybasic` on PyPI.

- New: the library as a Python package. It needs only the Python standard library.
- The wheels hold the compiled C library. The wheels exist for Linux, macOS and Windows.
- The results have the same bits as the Rust library.

## Rust 0.1.1 (2026-12-08)

Crate `ricemath-energy-basic` on crates.io.

- Better text for users in the crate page and in the documentation of each function.

## Rust 0.1.0 (2026-12-07)

Crate `ricemath-energy-basic` on crates.io. The first release.

- Degree days of one day: mean method, Met Office method, single sine and double sine.
- Degree days of many days and of hourly temperatures. Monthly degree days by the method of Erbs.
- Balance point, degree-day energy and the heat loss coefficient from metered energy.
- Air infiltration: Sherman-Grimsrud flow, enhanced flow and air changes per hour.
- Power law: stack pressure, wind pressure, flow, leakage area, superposition of flows and the blower-door fit.
- Thermal models: one node (1R1C) and two nodes (2R2C and 3R2C).
- All 32 functions work for `f32` and `f64`. Every function checks its inputs.
- The library has no dependency except `libm`. It can run without the standard library.
- You give each coefficient yourself. The library holds no table from a handbook or a standard.

Uncertainty work in progress: checked measured values and paired Rust forms for balance, daily
degree days and infiltration, with analytic gradients and optional correlations. Plain calls retain
their signatures and arithmetic. The smooth triangle seam sampling criterion remains unresolved.
