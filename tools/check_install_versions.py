#!/usr/bin/env python3
"""Reject registry versions written beside pip or npm install commands."""

from __future__ import annotations

import re
import sys
from pathlib import Path

INSTALL = re.compile(r"\b(?:pip\s+install|npm\s+install)\b", re.IGNORECASE)
VERSION = re.compile(r"(?<![\w])v?\d+\.\d+\.\d+(?![\w])")
PAGES = (
    Path("README.md"),
    Path("python/README.md"),
    Path("wasm/js/README.md"),
    Path("go/README.md"),
    Path("perl/README.md"),
    *sorted(Path("docs").rglob("*.md")),
)


def violations(path: str, text: str) -> list[str]:
    """Return install-command lines that include a package version."""
    return [
        f"{path}:{number}: version number on pip/npm install line"
        for number, line in enumerate(text.splitlines(), 1)
        if INSTALL.search(line) and VERSION.search(line)
    ]


def main() -> int:
    """Check documented install commands for pinned registry versions."""
    if sys.argv[1:] == ["--self-test"]:
        assert not violations("page", "pip install package")
        assert not violations("page", "npm install @scope/package")
        assert violations("page", "pip install package (PyPI, release 0.1.1)")
        assert violations("page", "npm install @scope/package@0.1.1")
        assert violations("page", "pip install package (PyPI, release 0.0.0)")
        assert violations("page", "npm install @scope/package@0.0.0")
        return 0
    if sys.argv[1:]:
        print("usage: check_install_versions.py [--self-test]", file=sys.stderr)
        return 2

    errors = []
    for page in PAGES:
        if page.is_file():
            errors.extend(violations(str(page), page.read_text(encoding="utf-8")))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
