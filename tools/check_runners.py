"""Fail when a workflow in .github/workflows names a retired macOS runner.

GitHub retired macos-13 and macos-14. A workflow that names them never ends.
Usage: check_runners.py [--self-test] [folder]
"""
import pathlib
import re
import sys

RETIRED = re.compile(r"\bmacos-1[34]\b")
DEFAULT_FOLDER = ".github/workflows"


def find_retired(text: str) -> list[tuple[int, str]]:
    """Return (line number, line) for every line that names a retired runner."""
    hits = []
    for number, line in enumerate(text.splitlines(), 1):
        if RETIRED.search(line):
            hits.append((number, line.strip()))
    return hits


def check_folder(folder: str) -> list[str]:
    """Return one error per workflow line that names a retired runner."""
    errors = []
    for path in sorted(pathlib.Path(folder).glob("*.yml")):
        for number, line in find_retired(path.read_text(encoding="utf-8")):
            errors.append(f"{path}:{number}: retired macOS runner: {line}")
    return errors


def self_test() -> None:
    """Check the matcher on lines that must and must not match."""
    assert find_retired("runs-on: macos-13\n") == [(1, "runs-on: macos-13")]
    assert find_retired("os: macos-14, arch: arm64\n") != []
    assert find_retired("os: macos-15-intel\nos: macos-15\n") == []
    assert find_retired("name: macos-130\n") == []
    print("check_runners: self-test OK")


def main(argv: list[str]) -> int:
    """Run the self-test or check a folder; return the exit status."""
    if argv[1:2] == ["--self-test"]:
        self_test()
        return 0
    folder = argv[1] if len(argv) > 1 else DEFAULT_FOLDER
    errors = check_folder(folder)
    for error in errors:
        print("gate: ERROR: " + error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
