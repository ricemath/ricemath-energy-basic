Implement the four requested Perl and R language gaps using the existing binding conventions.
Read the repository plan and language rules, then check existing aliases before writing functions.
Add replay coverage in the language test suites and update their user documentation.
Regenerate language gap lists and run focused language, parity and lint checks; the factory runs the full gate.
Confirmed all four plain functions are absent, with no aliases; existing bindings support structured results. Reviewing the generators and record conventions before adding failing replay tests.
Added replay tests and confirmed the Perl export is missing on the base. Implemented the plain heating records in Perl and the R generator; single-precision gaps remain outside the task scope.
The native C library build passed. The mw-test wrapper selected Perl paths but collected zero Rust tests, so language checks use the project’s prove and R testthat commands directly. Gap regeneration and generated R documentation are being checked.
