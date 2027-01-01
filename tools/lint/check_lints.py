"""Lint standard v1 check (standard library only).

Run: python3 -I tools/lint/check_lints.py [--self-test].

The rules R1 to R6 of the ricemath lint standard v1 (ricemathplan file 29, section 1.9):
R1 the root Cargo.toml holds the two [workspace.lints.*] tables exactly; every Cargo.toml has
   [lints] workspace = true and no [lints.*] table; src/lib.rs has the SIMD unsafe policy.
R2 tools/lint/clippy.toml, ruff.toml, clang-tidy.yaml and .cargo/config.toml equal the texts
   here (blank and # lines ignored); tsconfig.lint.json has the compilerOptions here;
   tools/lint/golangci.yml equals its text when the crate has Go.
R3 no allow lint attribute (also in cfg_attr) in .rs files; each expect attribute has a
   reason; no noqa comment in .py files.
R4 per file, the lint names of the expect attributes plus each NOLINT, NOLINTNEXTLINE,
   cppcheck-suppress and //nolint: marker, counted, equal tools/lint/baseline.txt.
R5 tools/lint/ruff-baseline.toml holds only extend = "ruff.toml" and
   [lint.extend-per-file-ignores]; with ruff on PATH, the (file, code) pairs of ruff over the
   .py files of tools/ and tests/ equal its pairs.
R6 --self-test: a copy of the repository (no target/) passes, and fails after each of: an
   allow attribute in src/lib.rs; pedantic set to "warn"; an unlisted expect in src.
Prints "check_lints: <path>: <fault>" per fault and exits 1; else
"lint standard v1: ok, <N> baseline exceptions".
"""

from __future__ import annotations

import json
import os
import pathlib
import re
import shutil
import sys
import tempfile
import tomllib

SKIP = {"target", ".git", "node_modules"}

RUST_LINTS = {
    "rust_2018_idioms": {"level": "deny", "priority": -1},
    "missing_docs": "deny",
    "missing_debug_implementations": "deny",
    "unreachable_pub": "deny",
    "trivial_casts": "deny",
    "trivial_numeric_casts": "deny",
    "unused_qualifications": "deny",
    "unsafe_op_in_unsafe_fn": "deny",
}
CLIPPY_LINTS = {
    "all": {"level": "deny", "priority": -1},
    "pedantic": {"level": "deny", "priority": -1},
    "many_single_char_names": "allow",
    **dict.fromkeys(
        [
            "allow_attributes",
            "allow_attributes_without_reason",
            "cognitive_complexity",
            "dbg_macro",
            "expect_used",
            "float_cmp_const",
            "indexing_slicing",
            "lossy_float_literal",
            "multiple_unsafe_ops_per_block",
            "panic",
            "print_stderr",
            "print_stdout",
            "std_instead_of_core",
            "todo",
            "undocumented_unsafe_blocks",
            "unimplemented",
            "unreachable",
            "unwrap_used",
        ],
        "deny",
    ),
}

TEXTS = {
    "tools/lint/clippy.toml": """
cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": (
        'line-length = 100\n[lint]\nselect = ["ALL"]\nignore = ["D203", "D213", "COM812", '
        '"ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,"
        "readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,"
        "-readability-magic-numbers,-readability-math-missing-parentheses,"
        "-readability-uppercase-literal-suffix,-cert-err33-c,"
        "-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        """WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
"""
    ),
    ".cargo/config.toml": """
[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
}
GOLANGCI = """
# ricemath lint standard v1: Go. Run: golangci-lint run -c tools/lint/golangci.yml ./...
version: "2"
run:
  tests: true
linters:
  default: none
  enable:
    - bodyclose
    - errcheck
    - errorlint
    - exhaustive
    - funlen
    - gocritic
    - gocyclo
    - gosec
    - govet
    - misspell
    - nilerr
    - nolintlint
    - prealloc
    - revive
    - staticcheck
    - unparam
    - unused
  settings:
    errcheck:
      check-type-assertions: true
      check-blank: true
    funlen:
      lines: 80
      statements: -1
    gocritic:
      enabled-tags: [diagnostic, performance, style]
    gocyclo:
      min-complexity: 20
    govet:
      enable-all: true
      disable: [fieldalignment]
    misspell:
      locale: US
    nolintlint:
      require-explanation: true
      require-specific: true
      allow-unused: false
    staticcheck:
      checks: ["all"]
  exclusions:
    generated: strict
    presets: []
issues:
  max-issues-per-linter: 0
  max-same-issues: 0
formatters:
  enable:
    - gofumpt
    - goimports
"""
TSCONFIG = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}
UNSAFE_POLICY = (
    '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]\n'
    '#![cfg_attr(feature = "simd", deny(unsafe_code))]'
)
SIMD_MODULE = """#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;"""
MARKERS = re.compile(r"NOLINTNEXTLINE|NOLINT|cppcheck-suppress|//nolint:")


def files(root: pathlib.Path, suffixes: tuple[str, ...]) -> list[pathlib.Path]:
    """Return the files of the repository with one of the suffixes (target/, .git/ skipped)."""
    out = []
    for directory, children, names in os.walk(root):
        children[:] = [name for name in children if name not in SKIP]
        out.extend(
            pathlib.Path(directory) / name
            for name in names
            if pathlib.Path(name).suffix in suffixes
        )
    return sorted(out)


def significant(text: str) -> list[str]:
    """Return the lines of a text without blank lines and # comment lines."""
    return [
        ln.rstrip() for ln in text.splitlines() if ln.strip() and not ln.lstrip().startswith("#")
    ]


def attributes(text: str) -> list[str]:
    """Return the text of each attribute #[..] or #![..] (brackets balanced, may span lines)."""
    out = []
    for m in re.finditer(r"#!?\[", text):
        depth, i = 0, m.end() - 1
        while i < len(text):
            depth += {"[": 1, "]": -1}.get(text[i], 0)
            if depth == 0:
                out.append(text[m.end() : i])
                break
            i += 1
    return out


def expect_lints(attr: str) -> int:
    """Return the number of lint names of an expect attribute (0 if it is not one)."""
    m = re.search(r"\bexpect\s*\((.*)", attr, re.DOTALL)
    if m is None:
        return 0
    names = m.group(1).split("reason", 1)[0]
    return len(re.findall(r"[A-Za-z_][\w:]*", names))


def rule_r1(root: pathlib.Path) -> list[str]:
    """R1: the lint tables of the root Cargo.toml, the [lints] of each member, forbid(unsafe)."""
    faults = []
    top = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    lints = top.get("workspace", {}).get("lints", {})
    if lints.get("rust") != RUST_LINTS:
        faults.append("Cargo.toml: [workspace.lints.rust] differs from lint standard v1")
    if lints.get("clippy") != CLIPPY_LINTS:
        faults.append("Cargo.toml: [workspace.lints.clippy] differs from lint standard v1")
    for path in files(root, (".toml",)):
        if path.name != "Cargo.toml":
            continue
        data = tomllib.loads(path.read_text(encoding="utf-8"))
        if path.relative_to(root).as_posix() == "python/pyo3/Cargo.toml":
            # Excluded from the workspace, so it cannot inherit: it must copy the root tables.
            if data.get("lints") != {"rust": RUST_LINTS, "clippy": CLIPPY_LINTS}:
                faults.append(f"{path.relative_to(root)}: lint tables differ from the root")
        elif "package" in data and data.get("lints") != {"workspace": True}:
            faults.append(
                f"{path.relative_to(root)}: needs [lints] workspace = true and no [lints.*]"
            )
    return faults + unsafe_policy(root)


def unsafe_policy(root: pathlib.Path) -> list[str]:
    """Require the single feature-gated exception on the SIMD module."""
    faults = []
    lib = root / "src" / "lib.rs"
    text = lib.read_text(encoding="utf-8") if lib.is_file() else ""
    if UNSAFE_POLICY not in text or SIMD_MODULE not in text:
        faults.append("src/lib.rs: needs the exact feature-gated SIMD unsafe policy and module")
    for path in files(root / "src", (".rs",)):
        content = path.read_text(encoding="utf-8")
        if path == lib:
            content = content.replace(UNSAFE_POLICY, "", 1).replace(SIMD_MODULE, "", 1)
        if any("unsafe_code" in attr for attr in attributes(content)):
            faults.append(f"{path.relative_to(root)}: unsafe policy outside the SIMD exception")
    return faults


def rule_r2(root: pathlib.Path) -> list[str]:
    """R2: the lint configuration files equal the texts of the standard."""
    faults = []
    texts = dict(TEXTS)
    if files(root, (".mod",)):
        texts["tools/lint/golangci.yml"] = GOLANGCI
    for rel, want in texts.items():
        path = root / rel
        if not path.is_file() or significant(path.read_text(encoding="utf-8")) != significant(want):
            faults.append(f"{rel}: differs from lint standard v1")
    ts = root / "tools" / "lint" / "tsconfig.lint.json"
    try:
        options = json.loads(ts.read_text(encoding="utf-8")).get("compilerOptions")
    except (OSError, ValueError):
        options = None
    if options != TSCONFIG:
        faults.append("tools/lint/tsconfig.lint.json: compilerOptions differ from lint standard v1")
    return faults


def rule_r3_r4(root: pathlib.Path) -> tuple[list[str], dict[str, int]]:
    """R3 and R4: no allow, a reason on each expect, no noqa; count the exceptions per file."""
    faults = []
    counts: dict[str, int] = {}
    for path in files(root, (".rs",)):
        rel = path.relative_to(root).as_posix()
        for attr in attributes(path.read_text(encoding="utf-8")):
            if re.search(r"\ballow\s*\(", attr):
                faults.append(f"{rel}: an allow lint attribute (use expect with a reason)")
            n = expect_lints(attr)
            if n and 'reason = "' not in attr:
                faults.append(f"{rel}: an expect attribute without reason")
            if n:
                counts[rel] = counts.get(rel, 0) + n
    faults.extend(
        f"{path.relative_to(root).as_posix()}: a noqa comment"
        for path in files(root, (".py",))
        if re.search(r"#\s*noqa", path.read_text(encoding="utf-8"))
    )
    for path in files(root, (".c", ".h", ".go")):
        n = len(MARKERS.findall(path.read_text(encoding="utf-8")))
        if n:
            rel = path.relative_to(root).as_posix()
            counts[rel] = counts.get(rel, 0) + n
    return faults, counts


def read_baseline(root: pathlib.Path) -> dict[str, int]:
    """Return the counts of tools/lint/baseline.txt."""
    out = {}
    for line in significant((root / "tools" / "lint" / "baseline.txt").read_text(encoding="utf-8")):
        path, count = line.split()
        out[path] = int(count)
    return out


def run_ruff(ruff: str, args: list[str]) -> tuple[str, str]:
    """Run the ruff binary with args; return its stdout and stderr as text."""
    with tempfile.TemporaryDirectory() as tmp:
        out_path = pathlib.Path(tmp) / "out"
        err_path = pathlib.Path(tmp) / "err"
        flags = os.O_WRONLY | os.O_CREAT
        out_fd = os.open(out_path, flags, 0o600)
        err_fd = os.open(err_path, flags, 0o600)
        try:
            pid = os.posix_spawn(
                ruff,
                [ruff, *args],
                os.environ,
                file_actions=[
                    (os.POSIX_SPAWN_DUP2, out_fd, 1),
                    (os.POSIX_SPAWN_DUP2, err_fd, 2),
                ],
            )
            os.waitpid(pid, 0)
        finally:
            os.close(out_fd)
            os.close(err_fd)
        return (
            out_path.read_text(encoding="utf-8"),
            err_path.read_text(encoding="utf-8"),
        )


def rule_r5(root: pathlib.Path) -> list[str]:
    """R5: the ruff baseline holds only its two parts and equals the findings of ruff."""
    path = root / "tools" / "lint" / "ruff-baseline.toml"
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    lint = data.get("lint", {})
    if (
        set(data) - {"extend", "lint"}
        or data.get("extend") != "ruff.toml"
        or set(lint) - {"extend-per-file-ignores"}
    ):
        return [
            (
                "tools/lint/ruff-baseline.toml: holds more than extend and"
                " [lint.extend-per-file-ignores]"
            )
        ]
    ruff = shutil.which("ruff")
    if ruff is None:
        return ["MISSING TOOL: ruff"]
    want = {(f, c) for f, codes in lint.get("extend-per-file-ignores", {}).items() for c in codes}
    py = [
        p.relative_to(root).as_posix()
        for p in files(root, (".py",))
        if p.relative_to(root).parts[0] in {"tools", "tests"}
    ]
    if not py:
        return []
    stdout, stderr = run_ruff(
        ruff,
        [
            "check",
            "--config",
            str(root / "tools" / "lint" / "ruff.toml"),
            "--output-format",
            "json",
            "--exit-zero",
            "--",
            *(str(root / p) for p in py),
        ],
    )
    try:
        found = {
            (
                pathlib.Path(d["filename"]).resolve().relative_to(root.resolve()).as_posix(),
                d["code"],
            )
            for d in json.loads(stdout or "[]")
        }
    except (ValueError, KeyError):
        return [f"ruff: no JSON output: {stderr.strip()[:200]}"]
    if found != want:
        extra = sorted(found - want)
        gone = sorted(want - found)
        return [
            f"tools/lint/ruff-baseline.toml: ruff finds {extra}, the baseline has unused {gone}"
        ]
    return []


def check(root: pathlib.Path) -> tuple[list[str], int]:
    """Return the faults of the rules R1 to R5 and the number of baseline exceptions."""
    faults = rule_r1(root) + rule_r2(root)
    f34, counts = rule_r3_r4(root)
    faults += f34
    base = read_baseline(root)
    if counts != base:
        faults.append(f"tools/lint/baseline.txt: counts {counts} differ from the baseline {base}")
    faults += rule_r5(root)
    return faults, sum(base.values())


def self_test(root: pathlib.Path) -> list[str]:
    """R6: a copy passes, and each prohibited mutation makes it fail."""
    faults = []
    mutations = [
        ("src/lib.rs", lambda t: t + "\n#[allow(dead_code)]\nfn self_test_probe() {}\n"),
        (
            "Cargo.toml",
            lambda t: t.replace('pedantic = { level = "deny"', 'pedantic = { level = "warn"'),
        ),
        (
            "src/lib.rs",
            lambda t: (
                t + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn self_test_probe() {}\n'
            ),
        ),
        (
            "src/lib.rs",
            lambda t: t + "\n#[cfg_attr(test, allow(dead_code))]\nfn self_test_probe() {}\n",
        ),
        (
            "src/lib.rs",
            lambda t: t + "\n#[expect(dead_code)]\nfn self_test_probe() {}\n",
        ),
        (
            "tools/lint/ruff.toml",
            lambda t: t + '\n[lint.per-file-ignores]\n"example.py" = ["ALL"]\n',
        ),
        ("tools/lint/baseline.txt", lambda t: t + "src/batch.rs 1\n"),
        (
            "tools/lint/ruff-baseline.toml",
            lambda t: t + '\n[format]\nquote-style = "single"\n',
        ),
        ("src/batch.rs", lambda t: t + '\n#[expect(unsafe_code, reason = "x")]\nmod probe {}\n'),
        ("src/lib.rs", lambda t: t.replace(UNSAFE_POLICY, "#![deny(unsafe_code)]")),
        ("src/lib.rs", lambda t: t.replace('#[cfg(feature = "simd")]\n', "")),
        ("src/lib.rs", lambda t: t.replace(UNSAFE_POLICY.splitlines()[1], "")),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        for i, (rel, change) in enumerate([("", None), *mutations]):
            copy = pathlib.Path(tmp) / f"copy{i}"
            shutil.copytree(root, copy, ignore=shutil.ignore_patterns(*SKIP))
            if change is not None:
                path = copy / rel
                path.write_text(change(path.read_text(encoding="utf-8")), encoding="utf-8")
            got, _ = check(copy)
            if change is None and got:
                faults.append(f"self-test: the clean copy fails: {got}")
            if change is not None and not got:
                faults.append(f"self-test: mutation {i} of {rel} is not found")
    return faults


def main() -> None:
    """Run the check (or the self-test) on the repository two folders up."""
    root = pathlib.Path(__file__).resolve().parent.parent.parent
    if "--self-test" in sys.argv[1:]:
        faults = self_test(root)
        for f in faults:
            print(f"check_lints: {f}")
        if faults:
            sys.exit(1)
        print("lint standard v1: self-test ok (a clean copy passes; 12 mutations fail)")
        return
    faults, n = check(root)
    for f in faults:
        print(f"check_lints: {f}")
    if faults:
        sys.exit(1)
    print(f"lint standard v1: ok, {n} baseline exceptions")


if __name__ == "__main__":
    main()
