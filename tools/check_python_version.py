"""Fail when python/pyproject.toml version differs from the root Cargo.toml version."""
import re
import sys


def version(text, table):
    """Return the version line of the given table, or None."""
    block = re.search(r"^\[%s\]\n(.*?)(?=^\[|\Z)" % re.escape(table), text, re.S | re.M)
    found = re.search(r'^version\s*=\s*"([^"]+)"', block.group(1), re.M) if block else None
    return found.group(1) if found else None


def check(cargo, pyproject):
    """Return an error text, or None when the versions match."""
    crate = version(cargo, "package")
    python = version(pyproject, "project")
    if crate is None or python is None:
        return "version not found (Cargo.toml: %s, pyproject.toml: %s)" % (crate, python)
    if crate != python:
        return "python/pyproject.toml version %s differs from Cargo.toml version %s" % (python, crate)
    return None


def self_test():
    cargo = '[package]\nname = "x"\nversion = "0.1.1"\n'
    assert check(cargo, '[project]\nversion = "0.1.1"\n') is None
    assert check(cargo, '[project]\nversion = "0.1.0"\n') is not None
    assert check(cargo, '[project]\nname = "p"\n') is not None


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        sys.exit(0)
    with open("Cargo.toml", encoding="utf-8") as c, open("python/pyproject.toml", encoding="utf-8") as p:
        error = check(c.read(), p.read())
    if error:
        print("gate: ERROR: " + error, file=sys.stderr)
        sys.exit(1)
