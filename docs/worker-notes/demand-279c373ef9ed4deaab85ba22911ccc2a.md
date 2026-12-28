I will inspect the repository plan and the named Python and Swift lint sites.
I will preserve public signatures and arithmetic while fixing the reported post-check findings.
I will run focused lint and behavior checks; the session rules reserve the full gate for the factory.
The base already passes the named Ruff checks with documented public-signature exceptions and zero baselines. Replaced the metadata-writing function factory with the existing public entry points calling the shared helper; focused lint passes.
Focused checks passed: 341 Python tests (one installed-wheel-only skip), workspace Clippy, lint-baseline checker, fixture hashes, and Python Ruff/format. Vulture is unavailable. The initial signature comparison used separately created dataclass identities; I will compare their displayed signatures and result bits instead.
