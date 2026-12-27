Plan: make release-ci.yml run all capi/tests via cargo test -p capi package, list exceptions with reasons, add a tests/ check that every capi/tests/*.rs is in a job or the exception list.
Will read AGENTS.md, workflow, capi/tests listing, then edit.
Found: native+musl run only 5 --test names; 6 capi test files missing. Plan: run full -p in native+musl, exception list header in workflow, new root check tests/release_ci_capi_jobs.rs.
Workflow edited: full -p in native+musl, exception header added.
Wrote tests/release_ci_capi_jobs.rs; running focused test.
CHANGELOG added; native/musl full run; check tests pass; old workflow fails. Next: commit.
Committed fbdd6b91. Running native changed command (full capi package) now.
Done: full capi package run exit 0 (all binaries ok). Not run: whole gate (per budget), musl docker, cross, GitHub workflow. Stopping.
