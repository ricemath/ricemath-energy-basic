#!/usr/bin/env python3
"""Checks the user pages of the repository (standard library only).

Usage: tools/check_pages.py [--self-test]

docs/pages/functions.md holds the plain words of each public function of the crate root.
Each page that has the line `<!-- user-page -->` must have the Languages line, the footer and
`## Release notes`, no banned text outside a last `## Technical notes` section, and the exact plain
words of each function that it documents. A function that a page leaves out is named in a line
`Not in this language: <names>`.
"""
import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-energy-basic/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
LANGUAGES = (
    "**Languages:** [Rust](" + BASE + "README.md) | [Go](" + BASE + "go/README.md) | [Python](" + BASE
    + "python/README.md) | [JavaScript and TypeScript](" + BASE + "wasm/js/README.md) | [C](" + BASE
    + "docs/c-api.md) | [R (under construction)](" + UC + "r) | [Perl](" + BASE
    + "docs/perl.md) | [Java (under construction)](" + UC + "java) | [Ada (under construction)](" + UC
    + "ada) | [Kotlin (under construction)](" + UC + "kotlin) | [Fortran (under construction)](" + UC
    + "fortran) | [MATLAB and Octave](" + BASE + "docs/matlab.md) | [C# and .NET (under construction)]("
    + UC + "csharp) | [Excel](" + BASE + "docs/excel.md) | [PHP (under construction)](" + UC
    + "php) | [Swift (under construction)](" + UC + "swift) | [Visual Basic (under construction)](" + UC
    + "vb)"
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap")
PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")
PAGE_GLOBS = ("docs/*.md", "docs/pages/*.md")
PLAIN = "**In plain words:**"
NO_RELEASE_NOTES = ("functions.md", "under-construction.md")


def norm(name):
    return name.replace("_", "").replace("`", "").strip().lower()


def public_functions(root):
    """The function names that the crate root re-exports (lowercase names of `pub use`)."""
    text = (root / "src" / "lib.rs").read_text(encoding="utf-8")
    names = []
    for group in re.findall(r"^pub use \w+::\{?([^;]*?)\}?;", text, re.M):
        names += [n.strip() for n in group.split(",") if re.fullmatch(r"[a-z][a-z0-9_]*", n.strip())]
    return sorted(set(names))


def plain_words(text):
    """Maps each `###` header name to its In plain words paragraph (None if missing)."""
    found = {}
    for block in re.split(r"^### ", text, flags=re.M)[1:]:
        head, _, rest = block.partition("\n")
        line = next((x for x in rest.split("\n") if x.startswith(PLAIN)), None)
        found[norm(head)] = line.strip() if line else None
    return found


def check_functions(root, errors):
    path = root / "docs/pages/functions.md"
    if not path.is_file():
        errors.append("docs/pages/functions.md: missing")
        return {}
    words = plain_words(path.read_text(encoding="utf-8"))
    for name in public_functions(root):
        if norm(name) not in words:
            errors.append(f"docs/pages/functions.md: no ### header for {name}")
        elif not words[norm(name)] or len(words[norm(name)]) <= len(PLAIN) + 1:
            errors.append(f"docs/pages/functions.md: no In plain words paragraph for {name}")
    return words


def check_page(rel, text, names, words, errors):
    def fail(msg):
        errors.append(f"{rel}: {msg}")

    base = rel.rsplit("/", 1)[-1]
    if LANGUAGES not in text:
        fail("the Languages line is missing or changed")
    if FOOTER not in text:
        fail("the footer is missing or changed")
    if base not in NO_RELEASE_NOTES and not re.search(r"^## Release notes\s*$", text, re.M):
        fail("## Release notes is missing")
    body = text.split("\n## Technical notes", 1)[0]
    for word in BANNED:
        if word in body:
            fail(f"banned text '{word}'")
    if base in NO_RELEASE_NOTES:
        return
    flat = re.sub(r"\s+", " ", text)
    skipped = set()
    for line in re.findall(r"^Not in this language:(.*)$", text, re.M):
        skipped |= {norm(n) for n in re.split(r"[,\s]+", line) if n.strip()}
    heads = {re.sub(r"^new", "", norm(h)) if norm(h) not in map(norm, names) else norm(h)
             for h in re.findall(r"^#{2,6} (.+)$", text, re.M)}
    for name in names:
        key = norm(name)
        if key in heads or "new" + key in {norm(h) for h in re.findall(r"^#{2,6} (.+)$", text, re.M)}:
            want = words.get(key)
            if want and re.sub(r"\s+", " ", want) not in flat:
                fail(f"the In plain words paragraph of {name} differs from functions.md")
        elif key not in skipped and "new" + key not in skipped:
            fail(f"function {name} has no section and no 'Not in this language' line")


def run(root):
    errors = []
    words = check_functions(root, errors)
    names = public_functions(root)
    files = [root / p for p in PAGES]
    for pattern in PAGE_GLOBS:
        files += sorted(root.glob(pattern))
    for path in files:
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8")
        if MARK in text:
            check_page(path.relative_to(root).as_posix(), text, names, words, errors)
    return errors


def self_test():
    ok = ("# T\n\n" + LANGUAGES + "\n\n## Release notes\n\nNew.\n\n### alpha_fn\n" + PLAIN + " Does alpha.\n\n"
          "Not in this language: beta_fn\n\n" + FOOTER + "\n")
    cases = {
        "good page": (ok, None),
        "missing function": (ok.replace("### alpha_fn", "### other"), "alpha_fn"),
        "changed words": (ok.replace("Does alpha.", "Does more."), "differs"),
        "missing footer": (ok.replace(FOOTER, MARK), "footer"),
        "banned text": (ok.replace("New.", "See PLAN.md."), "banned text 'PLAN.md'"),
        "banned text in technical notes": (ok.replace(FOOTER, "## Technical notes\n\nPLAN.md\n\n" + FOOTER), None),
        "missing languages": (ok.replace(LANGUAGES, ""), "Languages"),
        "missing release notes": (ok.replace("## Release notes", "## Other"), "Release notes"),
        "unlisted function": (ok.replace("Not in this language: beta_fn", ""), "beta_fn"),
    }
    bad = 0
    for label, (page, want) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "src").mkdir()
            (root / "docs/pages").mkdir(parents=True)
            (root / "src/lib.rs").write_text("pub use m::{alpha_fn, beta_fn, Thing};\n", encoding="utf-8")
            fns = "### alpha_fn\n" + PLAIN + " Does alpha.\n\n### beta_fn\n" + PLAIN + " Does beta.\n"
            (root / "docs/pages/functions.md").write_text(fns, encoding="utf-8")
            (root / "README.md").write_text(page, encoding="utf-8")
            # The page file is checked as README.md; functions.md has no user-page line here.
            errors = [e for e in run(root) if e.startswith("README.md")]
        passed = (not errors) if want is None else any(want in e for e in errors)
        print(("ok   " if passed else "FAIL ") + label + ("" if passed else f": {errors}"))
        bad += not passed
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "src").mkdir()
        (root / "src/lib.rs").write_text("pub use m::{alpha_fn};\n", encoding="utf-8")
        (root / "docs/pages").mkdir(parents=True)
        (root / "docs/pages/functions.md").write_text("### alpha_fn\n", encoding="utf-8")
        passed = any("In plain words" in e for e in run(root))
        print(("ok   " if passed else "FAIL ") + "functions.md without plain words")
        bad += not passed
    return 1 if bad else 0


def main():
    if "--self-test" in sys.argv[1:]:
        return self_test()
    errors = run(Path(__file__).resolve().parent.parent)
    for e in errors:
        print("check_pages: ERROR: " + e)
    if not errors:
        print("check_pages: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
