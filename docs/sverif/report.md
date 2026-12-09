SVERIF 2 recheck 1: release 0.1 checked against docs/sverif/dod.md

Evidence: `cargo test --offline --test sverif` (12 tests, 12 pass, 0 ignored, 1.5 s), tests/sverif/generated/fresh_points.tsv
(tools/sverif/fresh_points.py; `python3 -I -c 'import mpmath'` succeeds), `grep` over src/, spec/, tests/, capi/, wasm/, `tools/check_fixtures.py`.

| ids | result | evidence |
|---|---|---|
| D1.3 | yes | PLAN.md later list ends with a note that cutoff sines, triangles, bins, variable base, series and wind profiles are `status: implemented`; none of them is named as later (F1 closed) |
| D1.4 D1.7 | yes | types used by tests/sverif.rs; `grep -rnE 'todo!\|unimplemented!\|panic!' src/` -> no output |
| D1.5 D1.6 | yes | src/float.rs: `Sealed` supertrait, impl for f32 and f64; constants ZERO ONE TWO HALF NAN EPSILON MAX MIN_POSITIVE MANTISSA_DIGITS PI present |
| D1.9 | yes | fresh_points_f64 matches `InvalidInput` and `NoValue`; fit test matches `NoValue` |
| D1.10 | yes | Cargo.toml: `publish = false`, `MIT OR Apache-2.0`, default `std`, one dependency `libm`; src/lib.rs has `forbid(unsafe_code)` |
| D1.1 D1.2 D1.8 | SKIPPED | signature set-difference against spec `signatures` not run |
| D2.1-D2.4 D2.7 D2.9 D2.11 D2.12 D2.14 D2.17 D2.19 D2.21 | yes | fresh_points_f64, fresh_points_f32; every_oracle_function_has_three_to_six_fresh_sets_per_variant |
| D2.5 D2.6 D2.8 D2.10 D2.13 D2.15 D2.16 D2.18 D2.20 D2.22-D2.24 | SKIPPED | fresh_points.tsv has no rows for the cutoff, triangle, bins, hitchin, tracer gas, neutral level, wind profile, variable base and series functions |
| D3.1 D3.8 D3.15 | yes | balance_range_ends_match_the_range_note, balance_overflow_is_no_value, fit_of_equal_pressures_is_no_value_and_exact_data_is_exact (balance and fit only) |
| D3.5 D3.6 D3.7 D3.12 | yes | nan_and_inf_name_the_argument, empty_slices_and_inverted_day_name_the_input, rc1_zero_step_two_steps_and_round_trip |
| D3.2-D3.4 D3.9-D3.11 D3.13 D3.14 D3.16-D3.22 | SKIPPED | no test over every argument, Met Office ulp points, Erbs h sweep, two-node stiff cases, neutral level or wind profile errors |
| D4.5 D4.6 D4.8 D4.10 D4.16 | yes | rc1_zero_step_two_steps_and_round_trip, degree_day_energy_and_ua_round_trip, fit_of_equal_pressures_is_no_value_and_exact_data_is_exact, fresh_points_f32 |
| D4.2 | yes (balance only) | degree_day_energy_is_monotone; other daily methods not swept |
| D4.1 D4.3 D4.4 D4.7 D4.9 D4.11-D4.15 | SKIPPED | property tests not written |
| D5.1-D5.16 D5.18 | SKIPPED | binding audit not done; gate binding tests pass |
| D5.17 | yes | surfaces on the base: capi/, wasm/, go/, go/cgo/, python/ |
| D6.1 D6.3 | yes | gate doctests pass; public function rustdoc sections checked by the gate |
| D6.6 | yes | `grep -rnI '/home/\|/data/'` outside target, .git, docs: only relative `tests/data/` paths match, no machine path |
| D6.2 D6.4 D6.5 | SKIPPED | f32 rule, citations, module docs not read |
| D7.1 D7.2 | yes | `tools/check_fixtures.py` -> "5 files match tests/fixtures/MANIFEST"; expected values come from the oracle tsv |
| D7.4 D7.5 | yes | no `#[ignore` in tests or src; no `#[allow` in src, tests, capi, wasm |
| D7.3 D7.7 | SKIPPED | tolerances and test names not listed |
| D7.6 | SKIPPED | gate result is reported in the run message, not in this file |

## Findings
- F1, closed, D1.3: PLAN.md later list no longer names implemented items (evidence in the table).
- F2, grade B, open, every SKIPPED statement above: not checked; SKIPPED is not a pass. No ignored test exists for it; it needs new tests and coverage rows (see followups.md).
- No fresh row is outside its route tolerance; none equals a fixture input.

Ignored tests: none (`0 ignored`). Tools missing: `cargo public-api`, coverage (SKIPPED); no network.

Recheck 1 (this row): the fix rows changed no test and no fresh point. `cargo test --offline --test sverif` gives 12 passed, 0 failed, 0 ignored. The tsv still has no rows for the cutoff sine, triangle, bins, hitchin, tracer gas, neutral level, wind profile, variable base and series functions, and no test covers the SKIPPED statements. Retry of tools: `python3 -I -c 'import mpmath'` works, but the statements need new tests, not a tool. F2 stays open, grade B, and each SKIPPED statement keeps its reason. No code was found wrong.

SVERIF: B 2026-12-09 540ede03
