KEY_TAIL: SVERIF-FIX-R2-1-FRESH-POINTS-REST
TITLE: Energybasic SVERIF recheck fix 1: fresh points for the remaining spec functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D2.5 D2.6 D2.8 D2.10 D2.13 D2.15 D2.16 D2.18 D2.20 D2.22-D2.24). No test is ignored for it. Extend the fresh-point generator and replay to the cutoff sine, triangle, bins, hitchin, tracer gas, neutral level, wind profile, variable base and series functions. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the spec function list, when fresh points replay, then every function has 3 to 6 sets per variant that pass its route tolerance.
2. Given a function that fails its tolerance, when the replay runs, then the test names the function.

KEY_TAIL: SVERIF-FIX-R2-2-EDGE-AND-PROPERTY
TITLE: Energybasic SVERIF recheck fix 2: edge and property tests for D3 and D4
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D3.2-D3.4 D3.9-D3.11 D3.13 D3.14 D3.16-D3.22 and D4.1 D4.3 D4.4 D4.7 D4.9 D4.11-D4.15). No test is ignored for it. Add argument-table edge tests and property sweeps. Files it may change: tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each float argument of each function, when NaN, inf, zero, negative and the largest finite value are passed, then the result is accepted or rejected as the range_note says and the error names the argument.
2. Given 1000 random valid daily inputs, when each daily method runs, then HDD and CDD are not negative and a constant day gives max(base - t, 0).
3. Given the power law, stack, wind, series and wind-profile functions, when the identities of D4.9 and D4.11-D4.15 are applied, then they hold within the spec tolerance.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-AUDIT
TITLE: Energybasic SVERIF recheck fix 3: binding surface and doc audit
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D1.1 D1.2 D1.8, D5.1-D5.16 D5.18, D6.2 D6.4 D6.5, D7.3 D7.7). No test is ignored for it. Compare function names of src/, spec/, the C header, the wasm typings, go and python `__all__`, and list test tolerances. Files it may change: tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the spec `functions` fields, when each surface is listed, then every function exists in src/ and in each binding that the base has.
2. Given the test files, when tolerances are listed, then none is wider than the spec `k eps scale`.
