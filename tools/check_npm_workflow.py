"""Check .github/workflows/npm.yml against the npm publish rules.

Usage:
  python3 tools/check_npm_workflow.py [FILE]   check FILE (default .github/workflows/npm.yml)
  python3 tools/check_npm_workflow.py --self-test

Standard library only. The file is read line by line: the rules need only the job
keys, the step keys and the `uses:` and `tags:` lines, so no YAML parser is used.
Each failure prints file:line and the rule that failed. Exit status 1 means a failure.
"""

import re
import sys
from collections.abc import Callable
from pathlib import Path

DEFAULT = ".github/workflows/npm.yml"
TAG_GATE = "github.ref_type == 'tag'"
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP_RE = re.compile(r"^( *)- ")
PUBLISH = "npm publish"
PIN_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA_RE = re.compile(r"[0-9a-fA-F]{40}")
ENV_RE = re.compile(r"^    environment:\s*npm\s*$", re.MULTILINE)


def job_span(lines: list[str], job_starts: list[int], i: int) -> tuple[int, int] | None:
    """Return the (start, end) line indexes of the job that holds line i."""
    before = [j for j in job_starts if j <= i]
    if not before:
        return None
    start = before[-1]
    after = [j for j in job_starts if j > start]
    return start, (after[0] if after else len(lines))


def step_text(lines: list[str], i: int, span: tuple[int, int] | None) -> str:
    """Return the text of the step that holds line i, or an empty string."""
    step_line: int | None = None
    step_match = None
    for j in range(i, -1, -1):
        step_match = STEP_RE.match(lines[j])
        if step_match is not None:
            step_line = j
            break
    if step_match is None or step_line is None or (span is not None and step_line <= span[0]):
        return ""
    marker = STEP_RE.match(lines[step_line])
    if marker is None:
        return ""
    indent = len(marker.group(1))
    # The step ends at the next line that is not indented past the step's "- " marker.
    end = next((k for k in range(step_line + 1, len(lines))
                if lines[k].strip() and len(lines[k]) - len(lines[k].lstrip()) <= indent),
               len(lines))
    return "\n".join(lines[step_line:end])


def check_publish_lines(lines: list[str], fail: Callable[[int, str], None]) -> None:
    """Check each npm publish line: it needs the tag gate, and its job needs environment npm."""
    job_starts = [i for i, line in enumerate(lines) if JOB_RE.match(line)]
    for i, line in enumerate(lines):
        if PUBLISH not in line or "--dry-run" in line:
            continue
        span = job_span(lines, job_starts, i)
        step_if = step_text(lines, i, span)
        job_block = "\n".join(lines[span[0]:span[1]]) if span else ""
        job_if = next((ln for ln in job_block.splitlines() if re.match(r"^    if:", ln)), "")
        if TAG_GATE not in step_if and TAG_GATE not in job_if:
            fail(i + 1, "npm publish without --dry-run can run on workflow_dispatch; "
                        "guard it with github.ref_type == 'tag'")
        if span is not None and not ENV_RE.search(job_block):
            fail(i + 1, "the publish job has no environment: npm")


def check_tags(lines: list[str], fail: Callable[[int, str], None]) -> None:
    """Check the tag trigger pattern is npm-v*."""
    tag_lines = [i for i, line in enumerate(lines) if re.match(r"^\s*tags:", line)]
    if not tag_lines:
        fail(1, "no tag trigger; the tag pattern must be npm-v*")
    for i in tag_lines:
        if "npm-v*" not in lines[i]:
            fail(i + 1, "tag pattern is not npm-v*")


def check_pins(lines: list[str], fail: Callable[[int, str], None]) -> None:
    """Check every uses: line pins its action by a 40-character commit sha."""
    for i, line in enumerate(lines):
        match = PIN_RE.match(line)
        if not match:
            continue
        ref = match.group(1)
        action, _, sha = ref.partition("@")
        if not action or not SHA_RE.fullmatch(sha or ""):
            fail(i + 1, f"action {ref} is not pinned by a 40-character sha")


def check(text: str, name: str) -> list[str]:
    """Return a list of failure strings, each naming the file and line."""
    lines = text.splitlines()
    failures: list[str] = []

    def fail(number: int, rule: str) -> None:
        failures.append(f"{name}:{number}: {rule}")

    check_publish_lines(lines, fail)
    check_tags(lines, fail)
    if "npm-v$version" not in text or "package.json" not in text:
        fail(1, "tag/version check is missing: the tag must equal npm-v + the package.json version")
    check_pins(lines, fail)
    return failures


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag matches the package version
        if: github.ref_type == 'tag'
        env:
          REF_NAME: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$REF_NAME" != "npm-v$version" ]; then exit 1; fi
      - name: Dry run of the publish
        if: github.ref_type != 'tag'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    needs: build
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish with provenance
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test() -> int:
    """Run the built-in cases: one good file and one case per failure rule."""
    cases = [
        ("the good file", GOOD, None),
        ("publish runs on dispatch",
         GOOD.replace("run: npm publish --dry-run --access public",
                      "run: npm publish --access public"), "workflow_dispatch"),
        ("publish job has no environment",
         GOOD.replace("    environment: npm\n", ""), "environment: npm"),
        ("tag pattern is not npm-v*",
         GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern"),
        ("tag/version check missing",
         GOOD.replace("npm-v$version", "NPMV"), "tag/version check"),
        ("action not pinned by sha",
         GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                      "actions/checkout@v4"), "40-character sha"),
    ]
    for label, text, expected in cases:
        failures = check(text, "sample.yml")
        if expected is None:
            if failures:
                print(f"self-test FAILED: {label}: {failures}", file=sys.stderr)
                return 1
        elif not any(expected in f for f in failures):
            print(f"self-test FAILED: {label}: got {failures}", file=sys.stderr)
            return 1
        elif not any(f.startswith("sample.yml:") for f in failures):
            print(f"self-test FAILED: {label}: no file and line", file=sys.stderr)
            return 1
    print("self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the file named in argv (default the npm workflow)."""
    if argv and argv[0] == "--self-test":
        return self_test()
    path = argv[0] if argv else DEFAULT
    failures = check(Path(path).read_text(encoding="utf-8"), path)
    for failure in failures:
        print(failure, file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
