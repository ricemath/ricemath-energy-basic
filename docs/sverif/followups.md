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
