#!/usr/bin/env python3
"""Reject false registry absence claims and pinned pip/npm install commands."""

from __future__ import annotations

import re
import sys
from pathlib import Path

INSTALL = re.compile(r"\b(?:pip\s+install|npm\s+install)\b", re.IGNORECASE)
VERSION = re.compile(r"(?<![\w])v?\d+\.\d+\.\d+(?![\w])")
ABSENT = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io|a\s+package\s+index)\b",
    re.IGNORECASE,
)
PAGES = (
    Path("README.md"),
    *sorted(Path("csharp").rglob("*.md")),
    *sorted(Path("vb").rglob("*.md")),
    *sorted(Path("java").rglob("*.md")),
    *sorted(Path("kotlin").rglob("*.md")),
    *sorted(Path("perl").rglob("*.md")),
    *sorted(Path("wasm").rglob("*.md")),
    *sorted(Path("python").rglob("*.md")),
    *sorted(Path("excel").rglob("*.md")),
    Path("wasm/js/README.md"),
    Path("go/README.md"),
    Path("perl/README.md"),
    *sorted(Path("docs").rglob("*.md")),
)


def violations(path: str, text: str) -> list[str]:
    """Return false registry claims and pinned install-command lines."""
    faults = [
        f"{path}:{number}: version number on pip/npm install line"
        for number, line in enumerate(text.splitlines(), 1)
        if INSTALL.search(line) and VERSION.search(line)
    ]
    faults.extend(
        f"{path}:{number}: registry absence claim"
        for number, line in enumerate(text.splitlines(), 1)
        if ABSENT.search(line)
    )
    return faults


def main() -> int:
    """Check documented install commands for pinned registry versions."""
    if sys.argv[1:] == ["--self-test"]:
        assert not violations("page", "pip install package")
        assert not violations("page", "npm install @scope/package")
        assert violations("page", "pip install package (PyPI, release 0.1.1)")
        assert violations("page", "npm install @scope/package@0.1.1")
        assert violations("page", "pip install package (PyPI, release 0.0.0)")
        assert violations("page", "npm install @scope/package@0.0.0")
        assert violations("page", "The package is not on NuGet yet") == [
            "page:1: registry absence claim"
        ]
        for registry in (
            "NuGet", "Maven Central", "npm", "CPAN", "PyPI", "crates.io"
        ):
            assert violations("page", f"The package is not in {registry}")
        assert not violations("page", "Install with dotnet add package Demo")
        assert violations("page", "The package is not on a package index")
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
