Implement the four requested Perl and R language gaps using the existing binding conventions.
Read the repository plan and language rules, then check existing aliases before writing functions.
Add replay coverage in the language test suites and update their user documentation.
Regenerate language gap lists and run focused language, parity and lint checks; the factory runs the full gate.
Confirmed all four plain functions are absent, with no aliases; existing bindings support structured results. Reviewing the generators and record conventions before adding failing replay tests.
Added replay tests and confirmed the Perl export is missing on the base. Implemented the plain heating records in Perl and the R generator; single-precision gaps remain outside the task scope.
The native C library build passed. The mw-test wrapper selected Perl paths but collected zero Rust tests, so language checks use the project’s prove and R testthat commands directly. Gap regeneration and generated R documentation are being checked.
Perl whole-task replay now passes all 231 assertions. Corrected a test parser regex and matched the C length-error field; R package installation passed, and R replay plus language lint are running.
R reference tests passed 257 assertions with no warnings or skips. Both gap lists lost only the two requested plain names; running the remaining language replay, documentation and lint checks before final review.
The focused lint found the expanded Perl test main block exceeded its complexity limit. Moved whole-task assertions into a named test helper without adding a lint exception; rechecking lint and language parity.
Perl and R lint now pass without exceptions. All five Rust language-parity tests pass; native fixture replay data is being prepared for the complete language suites.
The full Perl suite found export-document spelling and stream-coverage accounting issues; corrected both while keeping new heating replay in the existing reference test. Re-running against the completed native stream; R also accepts logical leap-year inputs.
Final: all 11 Perl test files passed (2173 assertions), all R testthat files passed, language parity passed (5 tests), both language lints and R generator checks passed. The gap checker passes and comparison with the assigned base proves exactly four removals with no new gaps. Full tools/gate.sh was not run, as instructed; factory validation remains.
