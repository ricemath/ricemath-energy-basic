SVERIF 2 report: release 0.1 checked against docs/sverif/dod.md

Evidence: tests/sverif.rs (6 tests, all pass, 2.3 s) and tests/sverif/generated/fresh_points.tsv
(tools/sverif/fresh_points.py, mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1 as route X), `grep` over src/
and spec/, `python3 -I tools/lint/check_fn_docs.py` ("public function rustdoc sections: ok").

| ids | result | evidence |
|---|---|---|
| D1.1 D1.2 D1.5 D1.6 D1.8 D1.10 | SKIPPED | signature, constant, doc-fail and Cargo.toml comparisons not done |
| D1.3 | no | specs mark implemented the items PLAN.md lists as later (F1) |
| D1.4 | yes | types used by tests/sverif.rs |
| D1.7 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` -> no output |
| D1.9 | yes | fresh_points_f64 matches `InvalidInput` and `NoValue`; fit test matches `NoValue` |
| D2.1-D2.4 D2.7 D2.9 D2.11 D2.12 D2.14 D2.17 D2.19 D2.21 | yes | fresh_points_f64, fresh_points_f32 |
| D2.5 D2.6 D2.8 D2.10 D2.13 D2.15 D2.16 D2.18 D2.20 D2.22-D2.24 | SKIPPED | generator and replay do not cover these functions |
| D3.5 D3.6 D3.7 D3.12 | yes | nan_and_inf_name_the_argument, empty_slices_and_inverted_day_name_the_input, rc1_zero_step_two_steps_and_round_trip |
| D3.1-D3.4 D3.8-D3.11 D3.13-D3.22 | SKIPPED | edge, overflow and error-path tests not written |
| D4.5 D4.6 D4.10 | yes | rc1_zero_step_two_steps_and_round_trip, fit_of_equal_pressures_is_no_value_and_exact_data_is_exact |
| D4.16 | yes | fresh_points_f32 against the same oracle values |
| D4.1-D4.4 D4.7-D4.9 D4.11-D4.15 | SKIPPED | property tests not written |
| D5.1-D5.16 D5.18 | SKIPPED | binding audit not done; gate binding tests pass |
| D5.17 | yes | surfaces on the base: capi/, wasm/, go/, go/cgo/, python/ |
| D6.1 | yes | check_fn_docs.py -> "public function rustdoc sections: ok" |
| D6.2 D6.4 D6.5 D6.6 | SKIPPED | f32 rule, citations, module docs, path grep not read |
| D6.3 | yes | gate doctests pass |
| D7.1 | yes | gate fixture check: files match tests/fixtures/MANIFEST |
| D7.2 | yes | expected values come from the tsv made by the oracle script |
| D7.3 D7.7 | SKIPPED | tolerances and test names not listed |
| D7.4 D7.5 | yes | no `#[ignore` in tests or src; no `#[allow` in src, tests, capi, wasm |
| D7.6 | SKIPPED | see Gate |

## Findings

- F1, grade B, D1.3: PLAN.md later list names items that specs mark `implemented`.
- F2, grade B, every SKIPPED statement above: not checked in this early run; SKIPPED is not a pass.
- No fresh row (f64 and f32) is outside its route tolerance; no fresh input equals a fixture input.

## Ignored tests

`cargo test --offline --test sverif -- --ignored` -> `running 0 tests`: no finding of grade C, D or F.

## Tools missing

`cargo public-api` not installed (SKIPPED). Coverage SKIPPED (not correctness evidence).
No network was used; the tsv header records the original generation.

## Gate

fmt, clippy and the Python lint run in the gate. Earlier gate runs stopped at the Wine harness
(read-only runtime directory), an environment fault.

SVERIF: B 2026-12-06 7783bc449b0cc1a0f74cbda3c129d2cf8ce45dd0
