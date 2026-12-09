KEY_TAIL: SVERIF-FIX-1-EDGE-AND-PROPERTY-TESTS
TITLE: Energybasic SVERIF fix 1: add the edge, property and binding tests that SVERIF 2 skipped
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D3, D4, D5 SKIPPED statements). Add tests for range ends, special values, f32 overflow, round trips, monotone sweeps and binding coverage. Files it may change: tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each range_note end of each spec, when the function is called at the end, then the result is accepted or rejected as the note says.
2. Given `degree_day_energy` and `ua_from_energy`, when one is applied after the other, then the start value returns within the spec tolerance.

KEY_TAIL: SVERIF-FIX-2-DOC-SCOPE-AND-COVERAGE
TITLE: Energybasic SVERIF fix 2: PLAN.md later list and fresh-point coverage
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and F2 (D1, D2, D6, D7 SKIPPED). Bring the PLAN.md later list in line with the specs and extend fresh points to every spec function. Files it may change: PLAN.md, tests/sverif.rs, tools/sverif/fresh_points.py. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when its later list is read, then no item that a spec marks implemented is named as later.
2. Given the spec function list, when fresh points replay, then every function has 3 to 6 sets that pass its route tolerance.
