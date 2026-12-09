"""Fail when python/pyproject.toml version differs from the root Cargo.toml version."""

import re
import sys
from pathlib import Path


def version(text: str, table: str) -> str | None:
    """Return the version value of the given table, or None."""
    pattern = rf"^\[{re.escape(table)}\]\n(.*?)(?=^\[|\Z)"
    block = re.search(pattern, text, re.DOTALL | re.MULTILINE)
    if block is None:
        return None
    found = re.search(r'^version\s*=\s*"([^"]+)"', block.group(1), re.MULTILINE)
    return found.group(1) if found else None


def check(cargo: str, pyproject: str) -> str | None:
    """Return an error text, or None when the versions match."""
    crate = version(cargo, "package")
    python = version(pyproject, "project")
    if crate is None or python is None:
        return f"version not found (Cargo.toml: {crate}, pyproject.toml: {python})"
    if crate != python:
        return f"python/pyproject.toml version {python} differs from Cargo.toml {crate}"
    return None


def self_test() -> None:
    """Prove that the check passes on equal versions and fails otherwise."""
    cargo = '[package]\nname = "x"\nversion = "0.1.1"\n'
    if check(cargo, '[project]\nversion = "0.1.1"\n') is not None:
        sys.exit("self-test: equal versions must pass")
    if check(cargo, '[project]\nversion = "0.1.0"\n') is None:
        sys.exit("self-test: different versions must fail")
    if check(cargo, '[project]\nname = "p"\n') is None:
        sys.exit("self-test: a missing version must fail")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        sys.exit(0)
    error = check(
        Path("Cargo.toml").read_text(encoding="utf-8"),
        Path("python/pyproject.toml").read_text(encoding="utf-8"),
    )
    if error:
        sys.exit(f"gate: ERROR: {error}")
