# Worker notes: ENERGY-ADA-TESTS-RUN-IN-THE-GATE-AND-PASS

Plan: make the gate run the Ada AUnit tests (adding gpr share folders to GPR_PROJECT_PATH),
fail when gprbuild/AUnit is missing, fail when any test fails (no OK-grep, no pipe status loss),
run the test program from its expected folder in a clean build folder.
Review finding: gate exits 1 on a gate prerequisite regression test (fails with "# fail 1").
First step: read gate.sh and ada/ to find the failing prerequisite test.
Found: gate.sh already had the AUnit path, Test_Runner_With_Status and the exit-status check.
The failing test counted SKIPPED lines. The gprbuild build step still skipped; it now fails.
Changed gate.sh gprbuild step to fail; the regression test now expects 8 skips and no gprbuild/AUnit skip.
node --test gate-prerequisites.mjs: 129 of 129 pass.
Running tools/gate.sh directly was refused by the permission layer; not retried. Not yet verified: full gate, Ada test count.
Last line (about 5 minutes left): committed the gate and test change; the gate run is still unverified here.
- 2026-12-23T22:51:17Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, ada/tests/run_tests.adb, docs/worker-notes/commit-msg-demand-c529a49e7b6e4c0ba6d2cec89b1255d2.txt, docs/worker-notes/demand-c529a49e7b6e4c0ba6d2cec89b1255d2.md, tools/gate.sh.
