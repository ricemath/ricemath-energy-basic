# Worker notes: ENERGY-ADA-TESTS-RUN-IN-THE-GATE-AND-PASS

Plan: make the gate run the Ada AUnit tests (adding gpr share folders to GPR_PROJECT_PATH),
fail when gprbuild/AUnit is missing, fail when any test fails (no OK-grep, no pipe status loss),
run the test program from its expected folder in a clean build folder.
Review finding: gate exits 1 on a gate prerequisite regression test (fails with "# fail 1").
First step: read gate.sh and ada/ to find the failing prerequisite test.
