"""Gate check of the user pages (standard library only): python3 -I tools/check_pages.py.

docs/pages/functions.md holds the plain words of each public function of the crate root.
Each page that has the line `<!-- user-page -->` must have the Languages line, the footer and
`## Release notes`, no banned text outside a last `## Technical notes` section, and the exact
plain words of each function that it documents. A function that a page leaves out is named in
a line `Not in this language: <names>`. Use `--self-test` to run the self-test.
"""

import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-energy-basic/blob/main/"
LANGUAGES = (
    "**Languages:** [Rust](" + BASE + "README.md) | [Go](" + BASE + "go/README.md) | [Python]("
    + BASE + "python/README.md) | [JavaScript and TypeScript](" + BASE + "wasm/js/README.md) | [C]("
    + BASE + "docs/c-api.md) | [R](" + BASE
    + "r/README.md) | [Perl](" + BASE
    + "docs/perl.md) | [Java](" + BASE + "java/README.md) | [Ada]("
    + BASE + "docs/ada.md) | [COBOL](" + BASE + "cobol/README.md) | [Kotlin]("
    + BASE + "kotlin/README.md) | [Fortran](" + BASE + "fortran/README.md) | [MATLAB and Octave]("
    + BASE
    + "docs/matlab.md) | [C# and .NET](" + BASE + "csharp/README.md) | [Excel](" + BASE
    + "docs/excel.md) | [PHP](" + BASE + "php/README.md) | [Swift]("
    + BASE + "swift/README.md) | [Visual Basic](" + BASE + "vb/README.md)"
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + BASE
    + "LICENSE-MIT) or the [Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = (
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
    "route X", "not yet published", "names no overlap",
)
PAGES = (
    "README.md", "python/README.md", "wasm/js/README.md",
    "go/README.md", "fortran/README.md", "r/README.md", "java/README.md", "csharp/README.md",
    "cobol/README.md", "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
    "docs/guide/numbers-with-an-uncertainty.md",
)
STRICT = ("docs/c-api.md", "fortran/README.md", "go/README.md")  # all functions of functions.md
PAGE_GLOBS = ("docs/*.md", "docs/pages/*.md")
PLAIN = "**In plain words:**"
FUNCTION_FIELDS = (PLAIN, "**Inputs:**", "**Result:**", "**It fails when:**", "**Example:**")
SPECIAL = ("functions.md", "under-construction.md")
MULTI = re.MULTILINE
PREP = "<!-- package: in preparation -->"
LANG_PAGES = ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")


def norm(name: str) -> str:
    """Return a name without case, `_` and backticks."""
    return name.replace("_", "").replace("`", "").strip().lower().replace("fiveronec", "5r1c")


def squash(text: str) -> str:
    """Return text with each run of white space as one space."""
    return re.sub(r"\s+", " ", text)


def public_functions(root: Path) -> list[str]:
    """Return the function names that the crate root re-exports (`pub use` of lowercase names)."""
    text = (root / "src" / "lib.rs").read_text(encoding="utf-8")
    names: set[str] = set()
    for group in re.findall(r"^pub use \w+::\{?([^;]*?)\}?;", text, MULTI):
        names |= {n.strip() for n in group.split(",") if re.fullmatch(r"[a-z]\w*", n.strip())}
    # Generated number forms share the page of their plain function.
    generated = {
        name
        for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)\(", path.read_text(encoding="utf-8"), MULTI)
    }
    return sorted(names - generated)


def documented_names(root: Path) -> list[str]:
    """Return each function of functions.md (its `###` headers), plus the crate root names."""
    path = root / "docs/pages/functions.md"
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    names = [h.strip() for h in re.findall(r"^### (.+)$", text, MULTI)]
    known = {norm(n) for n in names}
    return names + [n for n in public_functions(root) if norm(n) not in known]


def plain_words(text: str) -> dict[str, str]:
    """Map each `###` header name to its In plain words line (empty when it is missing)."""
    found: dict[str, str] = {}
    for block in re.split(r"^### ", text, flags=MULTI)[1:]:
        head, _, rest = block.partition("\n")
        line = next((x for x in rest.split("\n") if x.startswith(PLAIN)), "")
        found[norm(head)] = line.strip()
    return found


def check_functions(root: Path, errors: list[str]) -> dict[str, str]:
    """Check the reference mark, required fields and crate-root coverage; return its plain words."""
    path = root / "docs/pages/functions.md"
    if not path.is_file():
        errors.append("docs/pages/functions.md: missing")
        return {}
    text = path.read_text(encoding="utf-8")
    if MARK not in text.splitlines():
        errors.append(f"docs/pages/functions.md: missing {MARK}")
    words = plain_words(text)
    for block in re.split(r"^### ", text, flags=MULTI)[1:]:
        name, _, body = block.partition("\n")
        body = re.split(r"^## ", body, maxsplit=1, flags=MULTI)[0]
        errors.extend(
            f"docs/pages/functions.md: missing or empty {field} for {name}"
            for field in FUNCTION_FIELDS
            if not any(
                line.startswith(field) and line[len(field):].strip() for line in body.splitlines()
            )
        )
    for name in public_functions(root):
        if norm(name) not in words:
            errors.append(f"docs/pages/functions.md: no ### header for {name}")
        elif len(words[norm(name)]) <= len(PLAIN) + 1:
            errors.append(f"docs/pages/functions.md: no In plain words paragraph for {name}")
    return words


def check_frame(text: str, base: str) -> list[str]:
    """Return the faults of the Languages line, footer, release notes and banned text."""
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer is missing or changed")
    if base not in SPECIAL and not re.search(r"^## Release notes\s*$", text, MULTI):
        faults.append("## Release notes is missing")
    body = text.split("\n## Technical notes", 1)[0]
    faults += [f"banned text '{word}'" for word in BANNED if word in body]
    return faults


def check_documented(text: str, names: list[str], words: dict[str, str]) -> list[str]:
    """Return the faults of the function sections of one page."""
    flat = squash(text)
    skipped: set[str] = set()
    for line in re.findall(r"^Not in this language:(.*)$", text, MULTI):
        skipped |= {norm(n) for n in re.split(r"[,\s]+", line) if n.strip()}
    heads = {norm(h) for h in re.findall(r"^#{2,6} (.+)$", text, MULTI)}
    faults = []
    for name in names:
        key = norm(name)
        if key in heads or "new" + key in heads:
            if words.get(key) and squash(words[key]) not in flat:
                faults.append(f"the In plain words paragraph of {name} differs from functions.md")
        elif key not in skipped and "new" + key not in skipped:
            faults.append(f"function {name} has no section and no 'Not in this language' line")
    return faults


def run(root: Path) -> list[str]:
    """Check every page. Return the list of faults, each with the page name."""
    errors: list[str] = []
    words = check_functions(root, errors)
    names = public_functions(root)
    strict = documented_names(root)
    files = [root / p for p in PAGES]
    for pattern in PAGE_GLOBS:
        files += sorted(root.glob(pattern))
    for path in files:
        text = path.read_text(encoding="utf-8") if path.is_file() else ""
        if MARK not in text:
            continue
        rel = path.relative_to(root).as_posix()
        faults = check_frame(text, path.name)
        if rel in LANG_PAGES and PREP not in text and "### " not in text:
            faults.append("no package line and no function text")
        if path.name not in SPECIAL and PREP not in text:
            use = strict if rel in STRICT else names
            faults += check_documented(text, use, words)
        errors += [f"{rel}: {fault}" for fault in faults]
    return errors


def one_case(page: str, rel: str = "README.md", reference: str | None = None) -> list[str]:
    """Run the check on a small repository with one page README.md. Return its faults."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "src").mkdir()
        (root / "docs/pages").mkdir(parents=True)
        (root / "src/lib.rs").write_text("pub use m::{alpha_fn, beta_fn, Thing};\n", "utf-8")
        both = f"# Functions\n\n{LANGUAGES}\n\n"
        for name, word in (("alpha_fn", "alpha"), ("beta_fn", "beta"), ("gamma_fn", "gamma")):
            both += (
                f"### {name}\n{PLAIN} Does {word}.\n"
                "**Inputs:** Temperature in K.\n**Result:** Temperature in K.\n"
                "**It fails when:** Temperature is not finite.\n**Example:** 1 K gives 1 K.\n\n"
            )
        both += FOOTER + "\n"
        (root / "docs/pages/functions.md").write_text(
            both if reference is None else reference, "utf-8",
        )
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(page, "utf-8")
        return run(root)


def self_test() -> int:
    """Run each fault case and one good case. Return 1 when a case fails."""
    ok = (
        f"# T\n\n{LANGUAGES}\n\n## Release notes\n\nNew.\n\n### alpha_fn\n{PLAIN} Does alpha.\n\n"
        f"Not in this language: beta_fn\n\n{FOOTER}\n"
    )
    cases = {
        "good page": (ok, ""),
        "missing function": (ok.replace("### alpha_fn", "### other"), "alpha_fn"),
        "changed words": (ok.replace("Does alpha.", "Does more."), "differs"),
        "missing footer": (ok.replace(FOOTER, MARK), "footer"),
        "banned text": (ok.replace("New.", "See PLAN.md."), "banned text 'PLAN.md'"),
        "banned text in technical notes": (
            ok.replace(FOOTER, "## Technical notes\n\nPLAN.md\n\n" + FOOTER), "",
        ),
        "missing languages": (ok.replace(LANGUAGES, ""), "Languages"),
        "missing release notes": (ok.replace("## Release notes", "## Other"), "Release notes"),
        "unlisted function": (ok.replace("Not in this language: beta_fn", ""), "beta_fn"),
    }
    strict_ok = ok.replace("beta_fn", "beta_fn, gamma_fn")
    bad = 0
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "src/generated").mkdir(parents=True)
        (root / "src/lib.rs").write_text(
            "pub use m::{alpha_fn, alpha_fn_ratio, alpha_fn_f32, beta_fn_ratio};\n", "utf-8"
        )
        (root / "src/generated/sample.rs").write_text(
            "pub fn alpha_fn_ratio() {}\npub fn alpha_fn_f32() {}\n", "utf-8"
        )
        passed = public_functions(root) == ["alpha_fn", "beta_fn_ratio"]
        print(("ok   " if passed else "FAIL ") + "only generated forms inherit pages")
        bad += not passed
    strict = {
        "strict page leaves out a function that is not exported": (ok, "gamma_fn"),
        "strict page lists every function": (strict_ok, ""),
    }
    prep = f"# K\n\n{LANGUAGES}\n\n{PREP}\nThe K package is in preparation.\n\n## Release notes\n\n"
    prep += f"No release yet.\n\n{FOOTER}\n"
    for label, page, want in (
        ("page in preparation needs no functions", prep, ""),
        ("language page with no package line", prep.replace(PREP, ""), "no package"),
    ):
        errors = [e for e in one_case(page, "kotlin/README.md") if e.startswith("kotlin/")]
        passed = any(want in e for e in errors) if want else not errors
        print(("ok   " if passed else "FAIL ") + label + ("" if passed else f": {errors}"))
        bad += not passed
    for label, (page, want) in strict.items():
        errors = [e for e in one_case(page, "go/README.md") if e.startswith("go/README.md")]
        passed = any(want in e for e in errors) if want else not errors
        print(("ok   " if passed else "FAIL ") + label + ("" if passed else f": {errors}"))
        bad += not passed
    for label, (page, want) in cases.items():
        errors = [e for e in one_case(page) if e.startswith("README.md")]
        passed = any(want in e for e in errors) if want else not errors
        print(("ok   " if passed else "FAIL ") + label + ("" if passed else f": {errors}"))
        bad += not passed
    reference = f"# Functions\n\n{LANGUAGES}\n\n"
    for name in ("alpha_fn", "beta_fn", "gamma_fn"):
        reference += f"### {name}\n" + "\n".join(
            f"{field} Content in K." for field in FUNCTION_FIELDS
        ) + "\n\n"
    reference += FOOTER + "\n"
    reference_cases = {
        "complete reference": (reference, ""),
        "missing reference mark": (reference.replace(MARK, ""), "missing " + MARK),
        "missing exported function": (reference.replace("### alpha_fn", "### other"), "alpha_fn"),
        "reference frame": (reference.replace(LANGUAGES, ""), "Languages"),
        "reference footer": (reference.replace(FOOTER, MARK), "footer"),
    }
    for field in FUNCTION_FIELDS:
        reference_cases[f"missing {field}"] = (
            reference.replace(f"{field} Content in K.\n", "", 1), field,
        )
        reference_cases[f"empty {field}"] = (
            reference.replace(f"{field} Content in K.", f"{field}   ", 1), field,
        )
    for label, (page, want) in reference_cases.items():
        errors = one_case("", reference=page)
        passed = any(want in e for e in errors) if want else not errors
        print(("ok   " if passed else "FAIL ") + label + ("" if passed else f": {errors}"))
        bad += not passed
    return 1 if bad else 0


def main() -> int:
    """Run the self-test or the check of this repository. Return the exit code."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    errors = run(Path(__file__).resolve().parent.parent)
    for error in errors:
        print("check_pages: ERROR: " + error)
    if not errors:
        print("check_pages: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
