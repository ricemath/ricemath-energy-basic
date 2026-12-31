Check the function reference against the audit rule and the existing page checker.
Add the missing audit mark and regression coverage if the rule is not already enforced.
Keep generated content changes in its generator and changelog changes in a dedicated part.
Run focused page checks, affected Rust tests, formatting and clippy; leave the full gate to review.
The reference has function sections but lacks the user-page mark; the page checker currently checks only plain words. Added a Rust regression test before the fix.
Confirmed the Rust regression fails on the missing mark. The stronger checker also exposes absent explicit example fields and incomplete uncertainty sections; filling these from existing repository documentation.
Page checks and all 28 checker self-tests pass; the Rust regression now passes. Ruff found one list-append style issue, corrected without an exception. Next: joined-file generation and focused gate steps.
Focused Rust tests pass: 15 documentation examples, 2 function-page checks and 4 validation-coverage tests. Bibliography, parts, user-text and lint checks pass. Clippy is running; next verify unpacked-crate skips and final diff.
