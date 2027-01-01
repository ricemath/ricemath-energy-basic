Continue the existing C number-form implementation and preserve its public contracts.
Inspect repository rules and retained cross-language coverage findings before editing.
Fix remaining coverage/documentation gaps and run focused tests and relevant lint steps.
The factory will run the full gate; this session must not invoke it.
The retained PHP page check requires each excluded C name on the page; its generator omitted the exclusion list. Added generated names and reasons without changing wrappers.
Generated the PHP page from its named exclusions. Number-form generator checks and Ruff pass; Rust replay and coverage checks are running. mw-test treats PHP paths as Cargo filters, so PHP tests must run directly.
PHP header coverage passes (394 names, 82 named exclusions), and php/tests/page.php now passes. C fixture replay and generated forms pass all 48 tests. Running API-name checks, lint and rustdoc.
Focused checks pass: PHP page/coverage/errors/loader; 48 C replay tests; 8 API-name/number-form/CI-job tests; all C-header reader generator checks; PHP lint, Ruff, rustfmt, workspace Clippy and rustdoc with warnings as errors.
Finished: the PHP generator now renders all 82 named exclusions and reasons on its page. No public behavior or fixture changed; the full gate is reserved for the factory.
