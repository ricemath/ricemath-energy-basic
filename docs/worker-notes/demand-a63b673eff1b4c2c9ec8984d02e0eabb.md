Start: gate red on 'tools/lint/ruff.toml differs from lint standard v1'. Inspect diff vs base and check_lints.py.
Reverted ruff.toml to standard (cause of red gate); fixed I001 imports. Left public-signature lints (cannot change API) and S603.
