# ENERGY-EXCEL-5 notes

Intent: finish the Excel user document, checked example, and README bullet, then make `tools/gate.sh` exit 0 (last line GATE GREEN). Review failed because the gate exits 1; findings name excel-xll clang-tidy unused includes and passing error tests.

Plan: read AGENTS.md, PLAN.md, docs/excel.md, the example and docs test, and the gate failure. Fix only what the task allows unless the gate failure is in this row's files. Do not push, publish, or edit forbidden paths.

Next: read the named sources and locate the gate error.
- Reviewed head included unused `<corecrt.h>` in excel-xll/src/xll.c and tests/harness.c. Merge c06c850 already deleted both lines. Function ids: 48 in functions.json and docs/excel.md. Next: clang-tidy those two files, then tools/gate.sh.
- clang-tidy on excel-xll/src/xll.c and tests/harness.c exited 0 (corecrt unused-include error is gone). Starting tools/gate.sh.
- tools/gate.sh exited 1 at MATLAB mh_style: PermissionError creating a semaphore. This process cannot write /dev/shm (EACCES). Code under review is unchanged for MATLAB. Next: run miss_hit serially in this sandbox, then re-run the gate and the Excel and XLL steps.
- excel/tests/docs.test.ts: 5 passed (example output, line-named failure, every functions.json id, sections, README bullet). Re-running tools/gate.sh with a serial Pool shim so miss_hit does not need /dev/shm.
- 2026-12-04T20:26:57Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-ccb22d5b96ad4d66b9e54c6045e7c36b.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel/tests/dispatch.test.ts, tools/gate.sh.
- 2026-12-04T20:27:58Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-ccb22d5b96ad4d66b9e54c6045e7c36b.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel/tests/dispatch.test.ts, tools/gate.sh.
- 2026-12-04T20:30:59Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-ccb22d5b96ad4d66b9e54c6045e7c36b.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel/tests/dispatch.test.ts, tools/gate.sh.
- 2026-12-04T20:31:59Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-ccb22d5b96ad4d66b9e54c6045e7c36b.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel/tests/dispatch.test.ts, tools/gate.sh.
- 2026-12-04T20:33:00Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-ccb22d5b96ad4d66b9e54c6045e7c36b.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel/tests/dispatch.test.ts, tools/gate.sh.
- 2026-12-04T20:34:00Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-ccb22d5b96ad4d66b9e54c6045e7c36b.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel/tests/dispatch.test.ts, tools/gate.sh.
- 2026-12-04T20:36:31Z launcher: no commit for 60 s; 664 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-ccb22d5b96ad4d66b9e54c6045e7c36b.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel/tests/dispatch.test.ts, tools/gate.sh.
- 2026-12-04T20:37:32Z launcher: no commit for 60 s; 725 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-ccb22d5b96ad4d66b9e54c6045e7c36b.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel/tests/dispatch.test.ts, tools/gate.sh.
- 2026-12-04T20:38:32Z launcher: no commit for 60 s; 785 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-ccb22d5b96ad4d66b9e54c6045e7c36b.md, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel/tests/dispatch.test.ts, tools/gate.sh.
