Plan: make the ada/ crate (alire.toml, gpr, gnatcheck.rules), a package with Version, error records, Message and kinds; AUnit tests; Ada gate steps in tools/gate.sh with SKIPPED lines; one AGENTS.md item.
Why: owner decision D49, Ada port part 1.
- Read src/error.rs, kinds.rs, batch.rs. The gate ends after the XLL steps; the Ada steps go after the Go steps.
