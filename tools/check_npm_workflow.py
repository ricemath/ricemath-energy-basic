#!/usr/bin/env python3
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

DEFAULT = ".github/workflows/npm.yml"
TAG_GATE = "github.ref_type == 'tag'"
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP_RE = re.compile(r"^( *)- ")
PUBLISH = "npm publish"
PIN_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA_RE = re.compile(r"[0-9a-fA-F]{40}")


def check(text, name):
    """Return a list of failure strings, each naming the file and line."""
    lines = text.splitlines()
    failures = []

    def fail(number, rule):
        failures.append(f"{name}:{number}: {rule}")

    job_starts = [i for i, line in enumerate(lines) if JOB_RE.match(line)]

    def job_span(i):
        before = [j for j in job_starts if j <= i]
        if not before:
            return None
        start = before[-1]
        after = [j for j in job_starts if j > start]
        return start, (after[0] if after else len(lines))

    for i, line in enumerate(lines):
        if PUBLISH not in line or "--dry-run" in line:
            continue
        span = job_span(i)
        # The step is the nearest step line above the publish line.
        step_line = next((j for j in range(i, -1, -1) if STEP_RE.match(lines[j])), None)
        step_if = ""
        if step_line is not None and (span is None or step_line > span[0]):
            indent = len(STEP_RE.match(lines[step_line]).group(1))
            # The step ends at the next line that is not indented past the step's "- " marker.
            end = next((k for k in range(step_line + 1, len(lines))
                        if lines[k].strip() and len(lines[k]) - len(lines[k].lstrip()) <= indent),
                       len(lines))
            step_if = "\n".join(lines[step_line:end])
        job_block = "\n".join(lines[span[0]:span[1]]) if span else ""
        job_if = next((ln for ln in job_block.splitlines() if re.match(r"^    if:", ln)), "")
        if TAG_GATE not in step_if and TAG_GATE not in job_if:
            fail(i + 1, "npm publish without --dry-run can run on workflow_dispatch; "
                        "guard it with github.ref_type == 'tag'")
        if span is not None and not re.search(r"^    environment:\s*npm\s*$", job_block, re.M):
            fail(i + 1, "the publish job has no environment: npm")

    tag_lines = [i for i, line in enumerate(lines) if re.match(r"^\s*tags:", line)]
    if not tag_lines:
        fail(1, "no tag trigger; the tag pattern must be npm-v*")
    for i in tag_lines:
        if "npm-v*" not in lines[i]:
            fail(i + 1, "tag pattern is not npm-v*")

    if not re.search(r"npm-v\$version", text) or "package.json" not in text:
        fail(1, "tag/version check is missing: the tag must equal npm-v + the package.json version")

    for i, line in enumerate(lines):
        match = PIN_RE.match(line)
        if not match:
            continue
        ref = match.group(1)
        action, _, sha = ref.partition("@")
        if not action or not SHA_RE.fullmatch(sha or ""):
            fail(i + 1, f"action {ref} is not pinned by a 40-character sha")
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


def self_test():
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


def main(argv):
    if argv and argv[0] == "--self-test":
        return self_test()
    path = argv[0] if argv else DEFAULT
    with open(path, encoding="utf-8") as handle:
        failures = check(handle.read(), path)
    for failure in failures:
        print(failure, file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
