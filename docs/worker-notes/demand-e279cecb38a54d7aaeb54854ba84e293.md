Plan: make every capi/tests/*.rs file run in release-ci.yml platform jobs or list it as an exception with reason; add a check in tests/release_ci_capi_jobs.rs; fix gofmt diffs in that test; run focused tests only.
fmt fixed in tests/release_ci_capi_jobs.rs via rustfmt; next run focused test
Last: release_ci_capi_jobs 3/3 pass; committing fmt fix. Whole gate not run (budget).
