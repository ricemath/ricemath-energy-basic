"""Check that the text a user reads has no internal planning words.

Fails, with file and line, on:
  - `plan row` or `plan rows`;
  - a task name: `ENERGY-` followed by at least three more words in capitals joined by `-`;
  - `Row ` or `task ` before a word in capitals that starts with `ENERGY-`.

Checked: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/ (Markdown), the citation fields of spec/*.yaml (source, via, read, locator,
note) and the doc comments of src/ (lines starting with /// or //!).

Not checked: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/,
docs/sources/ (COBOL names such as RM-...-OK are real names there). The key `row:` of a spec
file is not a citation field and is not checked.

Run: python3 -I tools/check_user_text.py          (check the repository)
     python3 -I tools/check_user_text.py --self-test
"""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: relative path -> reason.
# The list is empty: no checked file carries these words today.
UNLINKED_WORK_NOTES: dict[str, str] = {}

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "`plan row` is an internal planning word"),
    (
        re.compile(r"\bENERGY-[A-Z0-9]+(?:-[A-Z0-9]+){2,}"),
        "task name (ENERGY- and three or more capital words)",
    ),
    (
        re.compile(r"\b(?:Row|row|Task|task)\s+`?ENERGY-"),
        "`Row ` or `task ` before a task name",
    ),
]

SPEC_KEY = re.compile(r"^(\s*)(?:- )?(source|via|read|locator|note):")


def problems_in_line(text: str) -> list[str]:
    """Return the reason for each pattern that the line matches."""
    return [reason for pattern, reason in PATTERNS if pattern.search(text)]


def check_markdown(path: Path, rel: str) -> list[str]:
    """Check the prose lines of a Markdown file, skipping fenced code blocks."""
    out = []
    in_fence = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        out += [f"{rel}:{number}: {reason}: {line.strip()}" for reason in problems_in_line(line)]
    return out


def check_spec(path: Path, rel: str) -> list[str]:
    """Check the citation fields of a spec file; the row key is not checked."""
    out = []
    field_indent = None  # indent of the citation key being read, or None
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        match = SPEC_KEY.match(line)
        if match:
            field_indent = len(match.group(1))
            text = line
        elif (
            field_indent is not None
            and line.strip()
            and (len(line) - len(line.lstrip())) > field_indent
        ):
            text = line  # continuation of a citation value
        else:
            field_indent = None
            continue
        out += [f"{rel}:{number}: {reason}: {line.strip()}" for reason in problems_in_line(text)]
    return out


def check_src(path: Path, rel: str) -> list[str]:
    """Check the doc comments of a Rust source file."""
    out = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        stripped = line.lstrip()
        if not stripped.startswith(("///", "//!")):
            continue
        out += [
            f"{rel}:{number}: {reason}: {stripped.strip()}"
            for reason in problems_in_line(stripped)
        ]
    return out


def collect(root: Path) -> list[str]:
    """Return every problem found under the repository root."""
    problems: list[str] = []
    md_files: set[Path] = set()
    for pattern in ("README.md", "CHANGELOG.md", "*/README.md", "docs/*.md"):
        md_files.update(root.glob(pattern))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        md_files.update((root / folder).rglob("*.md") if (root / folder).is_dir() else [])
    for path in sorted(md_files):
        rel = path.relative_to(root).as_posix()
        if rel.startswith(("cobol/", "docs/planning/", "docs/expansion/", "docs/sources/")):
            continue
        if path.name == "PROVENANCE.md" or rel in UNLINKED_WORK_NOTES:
            continue
        problems += check_markdown(path, rel)
    for path in sorted((root / "spec").glob("*.yaml")):
        problems += check_spec(path, path.relative_to(root).as_posix())
    for path in sorted((root / "src").rglob("*.rs")):
        problems += check_src(path, path.relative_to(root).as_posix())
    return problems


def self_test() -> int:
    """Run the built-in cases; return 0 when all pass."""
    cases = [
        ("plan row BUILD-6 is in the table", True),
        ("See the plan rows for this.", True),
        ("The task ENERGY-VARIABLE-BASE-REGRESSION fits it.", True),
        ("Row `ENERGY-TRACER-GAS-AIR` is done.", True),
        ("The RM-LOAD-OK name is a COBOL name.", False),
        ("ENERGY-ONLY-TWO is too short a name.", False),
        ("The specification is in spec/variable_base.yaml.", False),
    ]
    failures = []
    for text, should_fail in cases:
        found = bool(problems_in_line(text))
        if found != should_fail:
            failures.append(f"self-test: expected fail={should_fail} for: {text}")

    # A file-level check: a plan row in a code block is ignored, one outside is reported.
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        (base / "docs").mkdir()
        (base / "docs" / "page.md").write_text(
            "ok line\n```\nplan row inside code\n```\nplan row outside\n", encoding="utf-8"
        )
        (base / "src").mkdir()
        (base / "src" / "x.rs").write_text(
            "//! Task ENERGY-VARIABLE-BASE-REGRESSION here.\nfn f() {}\n", encoding="utf-8"
        )
        (base / "spec").mkdir()
        (base / "spec" / "s.yaml").write_text(
            "row: ENERGY-VARIABLE-BASE-REGRESSION\nsource:\n  - title: Plan row sample\n",
            encoding="utf-8",
        )
        found = collect(base)
        if not any("docs/page.md:5" in p for p in found):
            failures.append("self-test: missing report for docs/page.md:5")
        if any("docs/page.md:3" in p for p in found):
            failures.append("self-test: code block line was reported")
        if not any("src/x.rs:1" in p for p in found):
            failures.append("self-test: missing report for src/x.rs:1")
        if not any("spec/s.yaml:3" in p for p in found):
            failures.append("self-test: missing report for spec citation spec/s.yaml:3")
        if any("spec/s.yaml:1" in p for p in found):
            failures.append("self-test: the row: key was reported")

    if failures:
        print("\n".join(failures))
        return 1
    print("check_user_text self-test: ok")
    return 0


def main() -> int:
    """Run the self-test or check the repository."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    problems = collect(ROOT)
    if problems:
        print("\n".join(problems))
        print(f"check_user_text: {len(problems)} problem(s) in user-facing text")
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
