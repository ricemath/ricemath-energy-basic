I inspected the platform workflow and all top-level Rust integration test files in capi/tests/.
Three tests invoke host tools (C/C++ compilers or readelf): page_examples.rs, soname.rs, and uncertain_header.rs.
I will exclude those three from emulated with explicit reasons and list the remaining targets in its cross test command.
Next I am updating coverage to validate every job independently, then I will run the focused Rust test and lint.
The focused `release_ci_capi_jobs` test passed all four tests, `cargo fmt --all -- --check` passed after formatting the changed test, and `git diff --check` passed.
The full gate was not run because this packet explicitly forbids it in-session; the factory runs it after the session.
An operator must start release-ci by hand one time after the merge.
