I will inspect the repository plan and the named Python and Swift lint sites.
I will preserve public signatures and arithmetic while fixing the reported post-check findings.
I will run focused lint and behavior checks; the session rules reserve the full gate for the factory.
The base already passes the named Ruff checks with documented public-signature exceptions and zero baselines. Replaced the metadata-writing function factory with the existing public entry points calling the shared helper; focused lint passes.
Focused checks passed: 341 Python tests (one installed-wheel-only skip), workspace Clippy, lint-baseline checker, fixture hashes, and Python Ruff/format. Vulture is unavailable. The initial signature comparison used separately created dataclass identities; I will compare their displayed signatures and result bits instead.
Final verification: public names, signatures, qualnames and docstrings match the specified base; all worked-example fields match bit for bit for f64 and f32. Swift example checker passes. Baselines and public API files are unchanged; the factory must run the full gate.
The in-process base comparison initially replaced ctypes declarations with separate struct classes. Re-declaring each version before its call fixes the comparison harness; the final signatures/metadata and bit comparison now passes.
