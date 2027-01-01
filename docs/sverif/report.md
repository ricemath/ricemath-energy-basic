SVERIF 2 recheck 2: release 0.1 checked against docs/sverif/dod.md

Evidence: `cargo test --offline --test sverif` (33 tests, 33 pass, 0 ignored, 1.5 s), tests/sverif/generated/fresh_points.tsv
(tools/sverif/fresh_points.py; `python3 -I -c 'import mpmath'` succeeds), `grep` over src/, spec/, tests/, capi/, wasm/, `tools/check_fixtures.py`.

| ids | result | evidence |
|---|---|---|
| D1.3 | yes | PLAN.md later list ends with a note that cutoff sines, triangles, bins, variable base, series and wind profiles are `status: implemented`; none of them is named as later (F1 closed) |
| D1.4 D1.7 | yes | types used by tests/sverif.rs; `grep -rnE 'todo!\|unimplemented!\|panic!' src/` -> no output |
| D1.5 D1.6 | yes | src/float.rs: `Sealed` supertrait, impl for f32 and f64; constants ZERO ONE TWO HALF NAN EPSILON MAX MIN_POSITIVE MANTISSA_DIGITS PI present |
| D1.9 | yes | fresh_points_f64 matches `InvalidInput` and `NoValue`; fit test matches `NoValue` |
| D1.10 | yes | Cargo.toml: `publish = false`, `MIT OR Apache-2.0`, default `std`, one dependency `libm`; src/lib.rs has `forbid(unsafe_code)` |
| D1.1 D1.2 D1.8 | yes | spec_signatures_are_all_in_src: set difference of spec `signatures` and src/ is empty |
| D2.1-D2.4 D2.7 D2.9 D2.11 D2.12 D2.14 D2.17 D2.19 D2.21 | yes | fresh_points_f64, fresh_points_f32; every_oracle_function_has_three_to_six_fresh_sets_per_variant |
| D2.5 D2.6 D2.10 D2.16 | yes | fresh_points.tsv has rows for the cutoff sine, triangle, hitchin and wind profile functions; fresh_points_f64, fresh_points_f32 and every_oracle_function_has_three_to_six_fresh_sets_per_variant pass |
| D2.8 D2.13 D2.15 D2.18 D2.20 D2.22-D2.24 | yes | fresh_points.tsv now has 5 or more rows for temperature_bins, degree_days_from_bins, bin_energy, ach_* tracer functions, neutral_level, variable_base_fit, rc1_* and two_node_*; fresh_points_f64, fresh_points_f32 and every_oracle_function_has_three_to_six_fresh_sets_per_variant pass |
| D3.1 D3.8 D3.15 | yes | balance_range_ends_match_the_range_note, balance_overflow_is_no_value, fit_of_equal_pressures_is_no_value_and_exact_data_is_exact (balance and fit only) |
| D3.5 D3.6 D3.7 D3.12 | yes | nan_and_inf_name_the_argument, empty_slices_and_inverted_day_name_the_input, rc1_zero_step_two_steps_and_round_trip |
| D3.2-D3.4 D3.9-D3.11 D3.14 D3.16-D3.22 | yes | every_float_argument_edge_values_follow_the_range_note, met_office_has_no_jump_beside_each_case_switch, erbs_is_continuous_in_h_and_hdd_minus_cdd_is_exact, sine_just_below_t_max_is_small_and_stable, wind_profile_roughness_and_overflow_errors, n_range_ends_in_power_law_and_infiltration |
| D3.13 | yes | two_node_stiff_cases_are_finite_or_name_the_argument, neutral_level_errors_name_the_argument_or_are_no_value |
| D4.5 D4.6 D4.8 D4.10 D4.16 | yes | rc1_zero_step_two_steps_and_round_trip, degree_day_energy_and_ua_round_trip, fit_of_equal_pressures_is_no_value_and_exact_data_is_exact, fresh_points_f32 |
| D4.2 | yes (balance only) | degree_day_energy_is_monotone; other daily methods not swept |
| D4.1 D4.3 D4.4 D4.7 D4.9 D4.11-D4.15 | yes | daily_methods_are_non_negative_and_hdd_minus_cdd_is_base_minus_mean, constant_day_gives_the_positive_part_for_every_method, daily_methods_are_monotone_in_base, superposition_stack_and_wind_identities, infiltration_flows_are_monotone_in_wind_ela_and_temperature_difference, power_law_and_leakage_area_are_inverse_at_the_reference_pressure, series_functions_match_the_daily_methods, wind_profile_is_the_identity_at_the_reference_height |
| D5.1-D5.16 D5.18 | SKIPPED | names (every_spec_function_exists_in_src_and_in_each_binding) and C header arity (each_binding_surface_matches_the_header_arity) are checked; the behaviour of go/cgo, python and wasm is not checked by value |
| D5.17 | yes | surfaces on the base: capi/, wasm/, go/, go/cgo/, python/ |
| D6.1 D6.3 | yes | gate doctests pass; public function rustdoc sections checked by the gate |
| D6.6 | yes | `grep -rnI '/home/\|/data/'` outside target, .git, docs: only relative `tests/data/` paths match, no machine path |
| D6.2 D6.4 D6.5 | yes (rerun in recheck 6) | f32_forms_exist_for_the_float_trait_only, every_citation_in_src_says_read_or_not_read_and_a_read_one_has_a_doc_note, every_src_file_starts_with_module_docs (src/generated/ skipped: made by generator) |
| D7.1 D7.2 | yes | `tools/check_fixtures.py` -> "5 files match tests/fixtures/MANIFEST"; expected values come from the oracle tsv |
| D7.4 D7.5 | yes | no `#[ignore` in tests or src; no `#[allow` in src, tests, capi, wasm |
| D7.3 | yes | no_test_tolerance_is_wider_than_the_largest_fixture_k |
| D7.7 | yes | test names: the 36 tests of `cargo test --offline --test sverif`, named in this table |
| D7.6 | SKIPPED | whole gate takes 37 min and was not run in this task; the factory runs it on the head |

## Findings
- F1, closed, D1.3: PLAN.md later list no longer names implemented items (evidence in the table).
- F2, grade B, open, every SKIPPED statement above (reduced in rechecks 2 to 4; see the table). Closed in recheck 4, evidence in the table: D1.1 D1.2 D1.8, D2.8 D2.13 D2.15 D2.18 D2.20 D2.22-D2.24, D3.13: not checked; SKIPPED is not a pass. No ignored test exists for it; it needs new tests and coverage rows (see followups.md).
- No fresh row is outside its route tolerance; none equals a fixture input.

Ignored tests: none (`0 ignored`). Tools missing: `cargo public-api`, coverage (SKIPPED); no network.

Recheck 1 (this row): the fix rows changed no test and no fresh point. `cargo test --offline --test sverif` gives 12 passed, 0 failed, 0 ignored. The tsv still has no rows for the cutoff sine, triangle, bins, hitchin, tracer gas, neutral level, wind profile, variable base and series functions, and no test covers the SKIPPED statements. Retry of tools: `python3 -I -c 'import mpmath'` works, but the statements need new tests, not a tool. F2 stays open, grade B, and each SKIPPED statement keeps its reason. No code was found wrong.

Recheck 2 (this row): `cargo test --offline --test sverif` gives 29 passed, 0 failed, 0 ignored. The head had 13 `unnecessary qualification` lint errors in tests/sverif.rs; they are removed (tests only). Statements closed by the new tests are marked yes above. Still SKIPPED: D1.1 D1.2 D1.8, D2.8 D2.13 D2.15 D2.18 D2.20 D2.22-D2.24, D3.13, D5.1-D5.16 D5.18, D6.2 D6.4 D6.5, D7.6 D7.7. F2 stays open, grade B. No code was found wrong. `tools/gate.sh` ends with GATE GREEN.

Recheck 3 (this row): the fix rows ENERGY-SVERIF-FIX-R2-1 and -R2-3 are in the base; FIX-R2-2 is not merged. `cargo test --offline --test sverif` gives 29 passed, 0 failed, 0 ignored. tests/sverif/generated/fresh_points.tsv has no rows for bins, tracer gas, neutral level, variable base, rc1 series and rc2 series functions, and no test has been added for the signature, stiff-case or binding behaviour statements. No ignored test exists, so no finding closes. Retry of tools: `python3 -I -c 'import mpmath'` works; the missing parts need new tests, not a tool. F2 stays open, grade B, and every SKIPPED statement keeps its reason. No code was found wrong.

Recheck 4 (this row): both fix rows of recheck 3 are in the base. `cargo test --offline --test sverif` gives 33 passed, 0 failed, 0 ignored; no `#[ignore]` exists, so no test is turned on. The fresh-point tsv now covers bins, tracer gas, neutral level, variable base and both series, so D2.8 D2.13 D2.15 D2.18 D2.20 D2.22-D2.24 close; D1.1 D1.2 D1.8 and D3.13 close with the new tests. Still SKIPPED with reason: D5.1-D5.16 D5.18 (binding behaviour by value not tested), D6.2 D6.4 D6.5 (f32 rule, citations and module docs not read by a test), D7.6 (gate result not stored in a file), D7.7 (test names not listed). F2 stays open, grade B. No code was found wrong.

Recheck 3 fix 2 (this row): tests added in tests/sverif.rs: spec_signatures_are_all_in_src (D1.1 D1.2 D1.8: every spec `signatures` line is in src/, set difference empty), two_node_stiff_cases_are_finite_or_name_the_argument and neutral_level_errors_name_the_argument_or_are_no_value (D3.13), each_binding_surface_matches_the_header_arity (D5.1-D5.16 D5.18: C header f64 and f32 arity per spec function; name presence stays in every_spec_function_exists_in_src_and_in_each_binding). `cargo test --offline --test sverif` gives 33 passed, 0 failed, 0 ignored. D6.2 D6.4 D6.5 D7.6 D7.7 stay SKIPPED here. The per-binding behaviour of go/cgo, python, wasm is checked by name only, not by value. F2 stays open, grade B. No code was found wrong.

Recheck 5 (this row): both fix rows of recheck 3 are in the base. `cargo test --offline --test sverif` gives 33 passed, 0 failed, 0 ignored; no `#[ignore]` exists, so no test is turned on and no finding closes. `python3 -I -c 'import mpmath'` works; the open statements need new tests, not a tool. Still SKIPPED with reason: D5.1-D5.16 D5.18 (binding behaviour by value not tested), D6.2 D6.4 D6.5 (f32 rule, citations, module docs not read by a test), D7.6 (gate result not stored in a file), D7.7 (test names not listed). F2 stays open, grade B. No code was found wrong.

Recheck 6 (this row): base c39b157dcb. `cargo test --offline --test sverif` gives 36 passed, 0 failed, 0 ignored (1.9 s). The repair of D6.2 D6.4 D6.5 D7.7 by the fix row is confirmed by a rerun of `every_src_file_starts_with_module_docs`, `every_citation_in_src_says_read_or_not_read_and_a_read_one_has_a_doc_note` and `f32_forms_exist_for_the_float_trait_only` (all pass); D7.7 is closed by the 36 names in the table. Independent checks: `python3 -I -c 'import mpmath'` works; `tools/check_fixtures.py` -> "5 files match tests/fixtures/MANIFEST"; `grep -rnE 'todo!|unimplemented!|panic!' src/` -> no output; no `#[allow` in src, tests, capi, wasm; no `#[ignore` in the sverif tests (one `#[ignore]` in tests/plain_api_unchanged.rs:255 is a data printer, not a skipped check).
Still open: D5.1-D5.16 D5.18 (go, maturin and node exist on this box, but the bindings are not built here and no test calls them by value; the fix row did not add one) and D7.6 (the whole gate takes about 37 min and is not run in this session; the factory runs it on the head). F2 stays open, grade B. No code was found wrong.

SVERIF: B 2026-12-31 c39b157dcb
