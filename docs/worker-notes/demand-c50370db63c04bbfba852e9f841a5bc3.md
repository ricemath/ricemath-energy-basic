Implement the twelve requested core functions as paired C exports using the existing boundary helpers.
Write unit coverage first for core-result bits, full errors, and null output handling.
Extend C smoke and fixture replay coverage, regenerate the header, and update the function documentation.
Run focused C library tests and the declared project gate; preserve all task path restrictions.
New typed boundary tests failed on all 24 missing symbols as expected; implemented paired exports with existing macros and regenerated the header.
Expanded replay to the triangle, tracer-gas, Hitchin and variable-base fixture formats, comparing C outputs and complete details against the core in both precisions.
Focused C package tests now pass (44 unit tests, four fixture replays and the concurrency test). Added both-precision C smoke calls and documented all twelve functions; checking lint before the full gate.
Kept the implementation within the 400-line budget using the repository's existing compact macro invocation style. Strengthened checks to verify the field for each null fit output; running the full gate.
Full gate caught C cognitive-complexity and declaration-style findings in the expanded smoke function. Split it into triangle, tracer, Hitchin and regression checks without adding exceptions.
C lint now passes after splitting smoke checks and removing a redundant expected-value cast flagged by cppcheck. The full gate is running again; no lint baseline changes were needed.
Workspace tests passed, including all new boundary and fixture replay checks. The gate is now checking no_std mode and the remaining binding/build validations; all requested functions were exported, with none skipped.
C-specific gate checks passed: generated header and symbols agree, C99/C++11 headers compile, microcontroller no_std static library builds, and smoke reports 195 checks. WebAssembly replay also passed all 5,052 rows.
Gate reached Go staticcheck after Python's 275 tests passed, then failed because its default cache is read-only. Rerunning with XDG/staticcheck/golangci caches in ignored target storage; no source change is needed.
- 2026-12-04T05:49:33Z launcher: no commit for 60 s; 545 s elapsed. Files changed so far: capi/include/ricemath_energybasic.h, capi/src/lib.rs, capi/tests/replay.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-c50370db63c04bbfba852e9f841a5bc3.md.
The cache-adjusted gate passed Go staticcheck and golangci-lint with zero issues and is running Go race tests and cross builds. All requested code, documentation, smoke tests and fixture replay are written.
Go race tests and benchmarks passed; cross-platform builds remain in progress. Waiting for the gate to finish before recording the final result.
Gate passed Go cross builds, then failed Perl lint on unchanged perl/t/00-dist.t: explicit package, two RequireCarping findings and RequireEndWithOne. Running perlcritic against that file from base commit 43c7fdf4b7d3 reproduces all four findings; perl/ is outside this task's scope.
Finished all twelve paired exports with no skips, generated declarations, typed unit checks, fixture replay, C smoke and documentation; no dependency or lint exception added. Focused tests, all C checks and Perl prove pass. Full gate cannot report GATE GREEN because unchanged perl/t/00-dist.t has four baseline perlcritic findings and a perltidy alignment mismatch; protected Perl files were left untouched. Final header and diff checks pass.
