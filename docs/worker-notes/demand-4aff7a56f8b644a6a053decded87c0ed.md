Plan: change macos-13->macos-15-intel and macos-14->macos-15 in wheels.yml; add gate check that fails on macos-13/14 in .github/workflows; run tools/gate.sh.
Edited wheels.yml runners, added tools/check_runners.py and gate.sh step. Next: run gate.
- 2026-12-09T18:34:49Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-4aff7a56f8b644a6a053decded87c0ed.md, tools/check_runners.py, tools/gate.sh.
- 2026-12-09T18:35:50Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-4aff7a56f8b644a6a053decded87c0ed.md, tools/check_runners.py, tools/gate.sh.
- 2026-12-09T18:36:50Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-4aff7a56f8b644a6a053decded87c0ed.md, tools/check_runners.py, tools/gate.sh.
- 2026-12-09T18:37:50Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-4aff7a56f8b644a6a053decded87c0ed.md, tools/check_runners.py, tools/gate.sh.
- 2026-12-09T18:38:51Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-4aff7a56f8b644a6a053decded87c0ed.md, tools/check_runners.py, tools/gate.sh.
- 2026-12-09T18:39:51Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-4aff7a56f8b644a6a053decded87c0ed.md, tools/check_runners.py, tools/gate.sh.
- 2026-12-09T18:40:52Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-4aff7a56f8b644a6a053decded87c0ed.md, tools/check_runners.py, tools/gate.sh.
- 2026-12-09T18:41:52Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-4aff7a56f8b644a6a053decded87c0ed.md, tools/check_runners.py, tools/gate.sh.
Gate: my steps pass (runners check, lint after annotations); long XLL/Excel steps running. Committed.
Final: tools/gate.sh exit 0, last line GATE GREEN. Work committed at 2e0d17a3.
