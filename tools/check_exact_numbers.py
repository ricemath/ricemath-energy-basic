# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Check decimal Rust literals without rounding their decimal values."""

from __future__ import annotations

import argparse
import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEXEME = re.compile(
    r'(?P<raw>\b(?:br|cr|r)(?P<hashes>\#*)".*?"(?P=hashes))'
    r'|(?P<string>(?:b|c)?"(?:\\.|[^"\\])*")'
    r"|(?P<char>(?:b)?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<comment>//[^\n]*)|(?P<block>/\*)|(?P<word>[A-Za-z_][A-Za-z_0-9]*)",
    re.DOTALL,
)
BLOCK = re.compile(r"/\*|\*/")
NUMBER = re.compile(
    r"0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[A-Za-z][A-Za-z_0-9]*)?"
    r"|[0-9][0-9_]*(?:\.(?![.A-Za-z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:[A-Za-z][A-Za-z_0-9]*)?"
    r"|[A-Za-z_][A-Za-z_0-9]*|\.\.|\.",
)
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?(?::(.*))?$", re.DOTALL)


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, counting nested comments."""
    depth = 1
    for token in BLOCK.finditer(text, start):
        depth += 1 if token[0] == "/*" else -1
        if depth == 0:
            return token.end()
    return len(text)


def mask_rust(text: str) -> tuple[str, dict[int, str]]:
    """Blank non-code while preserving offsets, newlines and line comments."""
    masked = list(text)
    comments: dict[int, str] = {}
    position = 0
    while match := LEXEME.search(text, position):
        end = block_end(text, match.end()) if match.lastgroup == "block" else match.end()
        if match.lastgroup == "comment":
            comments[text.count("\n", 0, match.start()) + 1] = match[0][2:].strip()
        if match.lastgroup != "word":
            masked[match.start() : end] = [
                "\n" if char == "\n" else " " for char in text[match.start() : end]
            ]
        position = end
    return "".join(masked), comments


def line_marks(comment: str, active: set[str]) -> tuple[bool, str]:
    """Update region marks and report empty reasons without interpreting other comments."""
    match = MARK.fullmatch(comment)
    if match is None:
        return bool(active), ""
    kind, action, reason = match.groups()
    if reason is not None and not reason.strip():
        return bool(active), f"mark {kind}{action or ''} requires text after the colon"
    if action == "-end":
        active.discard(kind)
        return bool(active), ""
    if reason is None or not reason.strip():
        return bool(active), f"mark {kind}{action or ''} requires text after the colon"
    if action == "-begin":
        active.add(kind)
    return True, ""


def decimal_literal(token: str) -> str:
    """Return a normalized decimal float, or empty text for other Rust tokens."""
    if not token[0].isdigit() or token.startswith(("0x", "0o", "0b")):
        return ""
    normalized = token.replace("_", "")
    if normalized.endswith(("f32", "f64")):
        return normalized[:-3]
    if re.search(r"[A-DF-Za-df-z]", normalized):
        return ""
    return normalized if any(char in normalized for char in ".eE") else ""


def inexact_literals(code: str) -> list[str]:
    """Find floats whose reduced decimal denominator has an odd factor."""
    bad = []
    previous = ""
    for match in NUMBER.finditer(code):
        token = match[0]
        value = decimal_literal(token) if previous != "." else ""
        if value:
            denominator = Fraction(value).denominator
            if denominator & (denominator - 1):
                bad.append(token)
        previous = token
    return bad


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked inexact literals in Rust text."""
    code, comments = mask_rust(text)
    errors = []
    active: set[str] = set()
    for line, content in enumerate(code.splitlines(), 1):
        if content.strip() == "#[cfg(test)]":
            break
        marked, error = line_marks(comments.get(line, ""), active)
        if error:
            errors.append(f"{path}:{line}: {error}")
        if not marked:
            errors.extend(
                f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
                for literal in inexact_literals(content)
            )
    return errors


def check_scope(root: Path) -> list[str]:
    """Check the repository-relative files listed in the scope, including existence."""
    errors = []
    for entry in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = root / entry
        if not path.is_file():
            errors.append(f"{entry}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def main() -> int:
    """Run the in-memory tests or check all listed source files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


def self_test() -> None:
    """Exercise every required passing and failing form in memory."""
    passing = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'a'; b'.'; '\\n'; '\\u{31}'; '\\x31'",
        'r##"quote " 0.1 // cited: x ""##; br#"0.2"#; c"0.3"',
        '"escaped \\" 0.1"; b"0.2"',
        "/* outer /* nested */ 0.1 */ 0.5",
        "0.25_f64 + 1E3 + 0.000_976_562_5 + 1. + 2u64",
        "// exact-ok-begin: generated constants\n0.3\n// exact-ok-end\n0.5",
        "// cited-begin: source\n// exact-ok-begin: formula\n// cited-end\n0.1",
        "// exact-ok-end\n0.5",
        "/* #[cfg(test)] */ 0.5",
        '"#[cfg(test)]"; 0.5',
    )
    failing = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: x\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// cited:   ",
        "// cited-end:",
        "// exact-ok-end:",
        "// exact-ok-begin: x\n0.3\n// exact-ok-end\n0.1",
        "/* // cited: x */ 0.1",
        '"// cited: x"; 0.1',
        'r#"// cited-begin: x"#; 0.1',
        "/* #[cfg(test)] */ 0.1",
        '"#[cfg(test)]"; 0.1',
        "1E-7",
        "let value_0_1 = 0.1;",
    )
    for source in passing:
        assert not check_text(source, "memory.rs"), f"passing case rejected: {source!r}"
    for source in failing:
        assert check_text(source, "memory.rs"), f"failing case accepted: {source!r}"
    expected = "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("\n0.3333333333333333", "memory.rs") == [expected]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    sys.exit(main())
