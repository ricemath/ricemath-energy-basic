I will read the repository plan and the README guide links to select the first common tasks.
I will write 4–6 short guides using only crate specs, rustdoc, and validation evidence.
Each Rust example will have an identical runnable body in tests/doc_examples.rs.
I will run the focused example tests and the declared project gate before handoff.
Selected the first four README tasks; the new acceptance test fails because their guide files do not exist yet. Next: write the pages and copy their example bodies into tests.
Wrote four guides with input domains, errors, fixture accuracy, pitfalls, and related links. All nine doc_examples tests pass, including exact block matching; next run the full gate and inspect the final diff.
Full gate has passed fixture/spec checks, formatting, clippy, lint checks, and default-feature tests. All guide links resolve locally; no-default-feature tests and rustdoc checks are still running.
Completed: four guides and four matching runnable examples; nine documentation tests pass. Full tools/gate.sh finished with GATE GREEN, including no_std host tests, rustdoc, and the microcontroller build. All local guide links resolve.
