KEY_TAIL: SVERIF-FIX-R3-1-FRESH-POINTS-REST
TITLE: Energybasic SVERIF recheck 3 fix 1: fresh points for bins, tracer, neutral level, variable base, series
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D2.8 D2.13 D2.15 D2.18 D2.20 D2.22-D2.24). No test is ignored for it. Extend the fresh-point generator and replay to the bins, tracer gas, neutral level, variable base, rc1 series and two-node series functions, and to the f32 comparison. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the spec function list of these modules, when fresh points replay, then every function has 3 to 6 sets per variant inside its route tolerance.
2. Given a function that fails its tolerance, when the replay runs, then the test names the function.
3. Given the same points in f32 and f64, when compared, then f32 equals f64 rounded within the f32 spec tolerance.

KEY_TAIL: SVERIF-FIX-R3-2-AUDIT-AND-EDGE
TITLE: Energybasic SVERIF recheck 3 fix 2: signature, binding and stiff-case audit
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D1.1 D1.2 D1.8, D3.13, D5.1-D5.16 D5.18, D6.2 D6.4 D6.5, D7.6 D7.7). No test is ignored for it. Compare signatures of src/ against the spec `signatures`, test the two-node stiff cases and neutral level errors, audit each binding, and list the test names. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the spec `signatures`, when compared with src/, then the set difference is empty.
2. Given the two-node stiff inputs, when the step runs, then the result is finite and inside tolerance or the error names the argument.
3. Given each binding that the base has, when its surface is listed, then each spec function behaves as D5 states.
