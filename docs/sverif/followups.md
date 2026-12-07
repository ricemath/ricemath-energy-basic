KEY_TAIL: SVERIF-FIX-1-EDGE-AND-PROPERTY-TESTS
TITLE: Energybasic SVERIF fix 1: add the edge and property tests that SVERIF 2 skipped
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md. Add tests for the statements marked SKIPPED in the D3 and D4 groups (range ends, zero and negative inputs, f32 overflow, round trips, monotone sweeps). Files it may change: tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each range_note end of each spec, when the function is called at the end, then the result is accepted or rejected as the note says.
2. Given `degree_day_energy` and `ua_from_energy`, when one is applied after the other at 100 points, then the start value returns within the spec tolerance.
3. Given the daily methods, when the base rises, then HDD does not fall and CDD does not rise.

KEY_TAIL: SVERIF-FIX-2-BINDING-CHECKS
TITLE: Energybasic SVERIF fix 2: check the binding surfaces against the function list
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D5 statements). Compare capi/, wasm/, go/, go/cgo/ and python/ with the spec function list and name any function or error variant that a replay test does not cover. Files it may change: capi/tests/replay.rs, capi/tests/mutants_1_slice_length.rs, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the C header, when its function names are compared with the spec functions, then no function is missing.
2. Given each C error code 1 to 5, when a call causes it, then the binding reports that code.

KEY_TAIL: SVERIF-FIX-3-DOC-SCOPE-LIST
TITLE: Energybasic SVERIF fix 3: bring the PLAN.md later list in line with the specs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. PLAN.md names as later some items that the specs mark implemented. Files it may change: PLAN.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when its later list is read, then no item that a spec marks implemented is named as later.
2. Given the gate, when it runs, then it exits 0.

KEY_TAIL: SVERIF-FIX-4-FRESH-ORACLE-COVERAGE
TITLE: Energybasic SVERIF fix 4: cover the remaining functions with fresh oracle points
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2, D2 statements marked SKIPPED in docs/sverif/report.md. Extend the generator and replay dispatcher to every spec function and check fresh-point bounds and both float types. No ignored tests exist to enable. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Never type reference values or change the library. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the spec function list, when fresh_points_f64 and fresh_points_f32 in tests/sverif.rs replay generated points, then every function has 3 to 6 distinct input sets and passes its route tolerance.
2. Given the generated input sets, when tests/sverif.rs compares both rounded float representations with the fixture inputs, then no set overlaps a fixture input.

KEY_TAIL: SVERIF-FIX-5-API-AND-DOC-EVIDENCE
TITLE: Energybasic SVERIF fix 5: complete the API and documentation checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2, remaining D1, D6 and D7 statements marked SKIPPED in docs/sverif/report.md. Record signature, type, sealing, citation and per-function precision-policy evidence. No ignored tests exist to enable. Files it may change: tests/sverif.rs, docs/sverif/report.md. Report any library defect without fixing it. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public signature and spec, when tests/sverif.rs checks API availability and the report records the comparison, then every scoped function is accounted for with evidence.
2. Given every public function's documentation, when its units, range, citation and f32 rule are checked, then docs/sverif/report.md identifies each omission or records the supporting item.


KEY_TAIL: SVERIF-FIX-6-GATE-ENVIRONMENT
TITLE: Energybasic SVERIF fix 6: finish gate validation with a writable Wine runtime
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 in docs/sverif/report.md. Run the unchanged gate in an environment with writable Wine runtime storage and package temporary output outside the checkout. No ignored tests exist to enable. Files it may change: docs/sverif/report.md. Do not weaken the gate or alter library code. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given writable runtime storage and external temporary output, when tools/gate.sh runs, then the Wine harness completes without a filesystem permission error.
2. Given a completed gate run, when docs/sverif/report.md is read, then it records the exit status and final GATE GREEN marker supported by that run.
