Resolve the merge conflict in excel/tests/docs.test.ts while preserving both branches' documentation checks.
Read the repository plan and relevant test inputs before choosing the combined assertions.
Run the focused documentation tests, then tools/gate.sh and investigate any failure within scope.
Leave resolved files on disk for the launcher; do not write Git metadata.
The supplied tree already contains the merged documentation test and has no unmerged index entries; checking its behavior and reproducing the reported gate timeout before making changes.
All six focused docs tests passed. Strengthened the merged README test to retain the base branch's grouping intent: both absolute guide links must share the build bullet, as well as each occurring once. The full gate is running.
The strengthened six-test suite passed in under half a second. Prettier requested wrapping of the new predicate; applied its formatter while the gate continues through the Rust checks.
- 2026-12-14T02:40:04Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .scratch/assemble.py, .scratch/examples.txt, .scratch/fill.py, .scratch/gen.py, .scratch/sections.md, .scratch/sections_filled.md, capi/tests/page_examples.rs, docs/c-api.md, docs/excel-xll.md, docs/excel.md, docs/matlab.md, docs/worker-notes/demand-7f7b4c04a7a540c3ac70c6db211cfe65.md.
The gate passed WebAssembly examples, 315 Python ctypes tests, 11 wheel tests and 7 pyo3 tests, and reached Go. It printed existing Python ruff findings but continued; no unrelated Python files were changed.
Gate exited at the Go standalone-copy check: tar reported an invalid archive after Go tests passed. Investigating the exact command and environment; documentation tests remain green.
Confirmed the gate blocker independently: git archive exits zero but emits an archive rejected for bad checksum by Python tarfile and GNU tar. This prevents a full green run in this environment; no gate or Git metadata changes were made. Excel TypeScript, ESLint and Prettier checks passed; all Excel tests are now running directly.
