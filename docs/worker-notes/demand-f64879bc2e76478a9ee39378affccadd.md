Plan: capi soname work already committed. Gate fails: clippy::panic in capi/tests/soname.rs. Replace panic! with expect, rerun focused tests and clippy on capi.
fixed clippy: panic/expect/unreachable replaced with Result tests; clippy+soname run
last: clippy+fmt+soname tests green; committing. ~5 min left
