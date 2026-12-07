SVERIF 2 report: release 0.1 checked against docs/sverif/dod.md

Evidence base: tests/sverif.rs (13 tests, all pass, 3.40 s), tests/sverif/generated/fresh_points.tsv
(made by tools/sverif/fresh_points.py with mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1 as route X),
`grep` over src/, spec/ and tests/, `python3 -I tools/lint/check_fn_docs.py` ("public function rustdoc
sections: ok"). No code outside the allowed files was changed.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | SKIPPED | signature-by-signature comparison with spec not done in this run |
| D1.2 | SKIPPED | same; every function of the fresh points call resolves, covering 32 functions; remaining spec functions need fresh-point checks |
| D1.3 | no | dod.md note: specs mark implemented the items PLAN.md lists as "later"; doc finding F1 |
| D1.4 | yes | types are used by tests/sverif.rs (Error, DegreeDayKind, DailyMethod, TwoNode, PowerLawFit) |
| D1.5 | SKIPPED | doc-fail snippet not tried |
| D1.6 | SKIPPED | constants not listed one by one |
| D1.7 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` -> no output; `grep -L 'status: implemented' spec/*.yaml` -> no output |
| D1.8 | SKIPPED | lib.rs vs binding comparison not done |
| D1.9 | yes | `bad_name` in tests/sverif.rs matches `Error::InvalidInput { name, .. }`; `NoValue` matched in several tests |
| D1.10 | SKIPPED | Cargo.toml and `grep unsafe` not read in this run |
| D2.1 | yes | fresh_points_f64, fresh_points_f32; mean_hdd_minus_cdd_is_base_minus_mean_and_nonnegative |
| D2.2 | yes | fresh_points_f64, fresh_points_f32 (rows of the tsv, route tolerances of tests/common) |
| D2.3 | yes | fresh_points_f64, fresh_points_f32 |
| D2.4 | yes | fresh_points_f64, fresh_points_f32 |
| D2.5 | SKIPPED | the current generator and replay dispatch do not cover these functions |
| D2.6 | SKIPPED | the current generator and replay dispatch do not cover these functions |
| D2.7 | yes | fresh_points_f64, fresh_points_f32 |
| D2.8 | SKIPPED | the current generator and replay dispatch do not cover these functions |
| D2.9 | yes | fresh_points_f64, fresh_points_f32 |
| D2.10 | SKIPPED | the current generator and replay dispatch do not cover these functions |
| D2.11 | yes | fresh_points_f64, fresh_points_f32 |
| D2.12 | yes | fresh_points_f64, fresh_points_f32 |
| D2.13 | SKIPPED | the current generator and replay dispatch do not cover these functions |
| D2.14 | yes | fresh_points_f64, fresh_points_f32; superposition_edge_cases |
| D2.15 | SKIPPED | the current generator and replay dispatch do not cover these functions |
| D2.16 | SKIPPED | the current generator and replay dispatch do not cover these functions |
| D2.17 | yes | fresh_points_f64, fresh_points_f32; fit_of_equal_pressures_is_no_value_and_exact_data_is_exact |
| D2.18 | SKIPPED | the current generator and replay dispatch do not cover these functions |
| D2.19 | yes | fresh_points_f64, fresh_points_f32; rc1_zero_step_two_steps_and_round_trip |
| D2.20 | SKIPPED | the current generator and replay dispatch do not cover these functions |
| D2.21 | yes | fresh_points_f64, fresh_points_f32 |
| D2.22 | SKIPPED | the current generator and replay dispatch do not cover these functions |
| D2.23 | SKIPPED | all 210 replayed rows pass `k * eps * scale`; unrepresented functions remain unchecked |
| D2.24 | SKIPPED | both float replays pass for 32 functions; remaining functions not compared |
| D3.1 | SKIPPED | range_note ends not called one by one |
| D3.2 | SKIPPED | nan_and_inf_name_the_argument passes for selected arguments, not every input |
| D3.3 | SKIPPED | nan_and_inf_name_the_argument passes for selected arguments, not every input |
| D3.4 | SKIPPED | zero, negative and subnormal inputs not swept |
| D3.5 | yes | first_bad_argument_in_signature_order_is_named |
| D3.6 | yes | empty_slices_and_inverted_day_name_the_input |
| D3.7 | yes | empty_slices_and_inverted_day_name_the_input |
| D3.8 | SKIPPED | f32 overflow versus f64 not compared |
| D3.9 | SKIPPED | Met Office ulp points not checked |
| D3.10 | SKIPPED | near-end sine point not checked |
| D3.11 | SKIPPED | Erbs h points not checked |
| D3.12 | yes | rc1_zero_step_two_steps_and_round_trip (dt = 0); small dt rows are in the tsv |
| D3.13 | SKIPPED | equal and stiff two-node networks not checked |
| D3.14 | yes | two_node_without_path_to_outside_is_no_value |
| D3.15 | yes | superposition_edge_cases; fit_of_equal_pressures_is_no_value_and_exact_data_is_exact |
| D3.16 | SKIPPED | 50 Pa fit point not checked |
| D3.17 | SKIPPED | n edge cases not checked |
| D3.18 | SKIPPED | neutral_level error cases not checked |
| D3.19 | SKIPPED | wind profile error cases not checked |
| D3.20 | SKIPPED | series output-length errors not checked |
| D3.21 | yes | both variants reached: bad_name (InvalidInput), two_node_without_path_to_outside_is_no_value (NoValue) |
| D3.22 | yes | overflow_is_an_error_never_infinity |
| D4.1 | yes | mean_hdd_minus_cdd_is_base_minus_mean_and_nonnegative (1000 points) |
| D4.2 | SKIPPED | monotone sweep not written |
| D4.3 | SKIPPED | same test sweeps mean, Met Office and single sine; remaining methods not swept |
| D4.4 | SKIPPED | constant_day_gives_the_plain_difference covers mean, Met Office and single sine only |
| D4.5 | yes | rc1_zero_step_two_steps_and_round_trip |
| D4.6 | yes | rc1_zero_step_two_steps_and_round_trip |
| D4.7 | SKIPPED | two-node properties not written |
| D4.8 | SKIPPED | round trip not written |
| D4.9 | SKIPPED | round trip not written |
| D4.10 | yes | fit_of_equal_pressures_is_no_value_and_exact_data_is_exact |
| D4.11 | yes | superposition_edge_cases |
| D4.12 | SKIPPED | not written |
| D4.13 | SKIPPED | not written |
| D4.14 | SKIPPED | not written |
| D4.15 | SKIPPED | not written |
| D4.16 | yes | fresh_points_f32 against the same oracle values |
| D5.1 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.2 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.3 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.4 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.5 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.6 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.7 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.8 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.9 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.10 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.11 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.12 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.13 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.14 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.15 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.16 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D5.17 | yes | surfaces on the base: capi/, wasm/, go/, go/cgo/, python/; no pyo3 or SIMD surface is checked |
| D5.18 | SKIPPED | gate binding tests pass; detailed per-function/error audit not completed |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py` -> "public function rustdoc sections: ok" |
| D6.2 | SKIPPED | f32 rule text not read per function |
| D6.3 | yes | gate workspace doctests: 61 passed, 0 failed, 0 ignored |
| D6.4 | SKIPPED | citations not read |
| D6.5 | SKIPPED | module docs not read |
| D6.6 | SKIPPED | historical evidence, not rerun: `grep -rl '/home/' README.md docs PLAN.md` -> only docs/sverif/dod.md, which quotes the grep pattern |
| D7.1 | yes | gate fixture integrity check: 5 files match tests/fixtures/MANIFEST |
| D7.2 | yes | tests/sverif.rs takes every expected value from the tsv made by the oracle script |
| D7.3 | SKIPPED | tolerances of older tests not listed |
| D7.4 | yes | `grep -rn '#\[ignore' tests src` -> no output |
| D7.5 | yes | `grep -rn '#\[allow' src tests capi wasm` -> no output; `#[expect]` reasons not listed |
| D7.6 | no | full gate exited 1 at Wine: read-only runtime directory; see Gate below |
| D7.7 | SKIPPED | test names not read per module |

## Findings

- F1, grade B, D1.3: PLAN.md "Later" list names items that the specs mark `implemented`. The doc
  and the code disagree. Proof: dod.md lines 8 to 10; `grep -L 'status: implemented' spec/*.yaml` is empty.
- F2, grade B, all statements marked SKIPPED above: they were not checked in this run (the run is early;
  the binding chains may still be open). A SKIPPED statement is not a pass. No finding of grade C, D or F
  was found by the checks that ran.

No wrong value was found in the 210 fresh rows covering 32 functions: f64 and f32
are inside the route tolerance. After f32 rounding, no fresh input row overlaps either fixture file.

- F3, grade B, D7.6: full gate validation is blocked by the execution environment.
  Proof: `tools/gate.sh` exited 1 at the XLL Wine harness with `Read-only file system`
  while creating its server directory under `/run/user`. No crate defect is established.

## Ignored tests

`cargo test --offline --test sverif -- --ignored` -> `running 0 tests ... 13 filtered out`. There is no
finding of grade C, D or F, so there is no ignored test.

## Tools missing

- `cargo public-api`: not installed, SKIPPED (the `pub use` lines were used).
- `cargo llvm-cov`: installed; coverage measurement SKIPPED while the gate runs
  (coverage is not correctness evidence).
- Fresh-point header records scipy 1.18.1 and numpy 2.5.5 from the original generation.
  System Python currently lacks mpmath; regeneration is SKIPPED pending a local package environment.
  No network was used. Existing generated references are retained until regeneration succeeds.

## Gate

`cargo fmt --all --check`, workspace Clippy with warnings as errors and the Python lint
standard all pass, including the previously reported SVERIF failures. The generator now
uses a seeded NumPy generator without a lint exception. Focused tests pass (13/13);
the ignored-test run executes zero tests because there is no grade C, D or F finding.

The first full gate used the prescribed `TMPDIR` under `target/`. Octave package tests
reject package output inside the checkout, and `tempname()` inherited that directory.
That run was interrupted after the assertion. The unchanged gate is being rerun with
a unique temporary directory under `/tmp` and `XDG_CACHE_HOME` under `target/sverif-cache`.
That run passed Octave (13,524 replay rows, zero differences), Excel (48 tests) and XLL
static analysis, then exited 1 because Wine could not create its server directory in
read-only `/run/user`. A final rerun also exports a private, mode-700 runtime directory. Inspection shows
the gate itself overrides that variable for Wine, so this export does not establish
that Wine can avoid the read-only `/run/user` path. The final rerun was interrupted during Octave at the session limit (exit 130); no full
`GATE GREEN` result is claimed.

SVERIF: B 2026-12-06 acee36999133a7e748f696a6b5d7afc709f46de8
