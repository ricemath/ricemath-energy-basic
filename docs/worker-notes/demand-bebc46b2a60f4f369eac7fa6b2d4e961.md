Start: check which of the missing functions are still missing in r/, perl/, excel/, excel-xll/ after merge; add them per language.
XLL: 20 functions left (R, Perl, excel addin done/under five_r1c). Adding to xll.c + udf_list.h + harness.
- 2026-12-24T23:17:11Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-bebc46b2a60f4f369eac7fa6b2d4e961.md.
XLL design: new shapes in xll.c (ranges to C slices), replay invokers in replay.h, harness signature table, udf_list.h rows, docs.
XLL code written (xll.c, udf_list.h, harness, replay.h); building with mingw+wine to test.
- 2026-12-24T23:20:43Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/worker-notes/demand-bebc46b2a60f4f369eac7fa6b2d4e961.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.h.
XLL builds & links; fixing replay diffs and docs/excel-xll.md table rows.
- 2026-12-24T23:24:15Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-bebc46b2a60f4f369eac7fa6b2d4e961.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.h, tools/gate.sh.
- 2026-12-24T23:25:46Z launcher: no commit for 60 s; 606 s elapsed. Files changed so far: docs/excel-xll.md, docs/worker-notes/demand-bebc46b2a60f4f369eac7fa6b2d4e961.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.h, tools/gate.sh.
invalid.h added, XLL harness green. Next: lint, check_pages, functions.md, CHANGELOG, excel-xll.md example.
Docs+changelog committed; XLL harness green. Final: summary.
