Check the function reference against the audit rule and the existing page checker.
Add the missing audit mark and regression coverage if the rule is not already enforced.
Keep generated content changes in its generator and changelog changes in a dedicated part.
Run focused page checks, affected Rust tests, formatting and clippy; leave the full gate to review.
The reference has function sections but lacks the user-page mark; the page checker currently checks only plain words. Added a Rust regression test before the fix.
Confirmed the Rust regression fails on the missing mark. The stronger checker also exposes absent explicit example fields and incomplete uncertainty sections; filling these from existing repository documentation.
Page checks and all 28 checker self-tests pass; the Rust regression now passes. Ruff found one list-append style issue, corrected without an exception. Next: joined-file generation and focused gate steps.
Focused Rust tests pass: 15 documentation examples, 2 function-page checks and 4 validation-coverage tests. Bibliography, parts, user-text and lint checks pass. Clippy is running; next verify unpacked-crate skips and final diff.
Workspace clippy and fmt pass. Standalone compilation verifies both new tests skip when repository folders are absent, and a present docs/pages folder without its page fails. Final review checks the new examples against existing calculation tests; the full gate remains reserved for factory review.
Finished: all 79 function sections have the required fields and the reference has the user-page mark and footer. Passed 51 focused Rust tests, 28 checker self-tests, fmt, workspace all-target clippy, ruff, bibliography, parts, user-text, lint baseline and diff checks. Full tools/gate.sh was not run, as instructed; factory review must confirm criterion 2.
