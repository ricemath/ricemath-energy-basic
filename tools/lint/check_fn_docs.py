"""Require Usage, Examples, See also, and (for Result returns) Errors on public functions.

Run with python3 -I tools/lint/check_fn_docs.py. Only src/**/*.rs is checked.
This checks explicit pub function items, including methods and qualified functions;
restricted visibility and implicit trait methods are outside this rule.
"""

from __future__ import annotations

import pathlib
import re
import sys

FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)\b")
TOKEN = re.compile(
    r'//[^\n]*|/\*|r(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)


def mask_non_code(text: str) -> str:
    """Blank comments and literals, preserving offsets and newlines for diagnostics."""
    parts = []
    end = 0
    while match := TOKEN.search(text, end):
        parts.append(text[end : match.start()])
        end = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and end < len(text):
                marker = re.search(r"/\*|\*/", text[end:])
                if marker is None:
                    end = len(text)
                    break
                depth += 1 if marker.group() == "/*" else -1
                end += marker.end()
        parts.append(re.sub(r"[^\n]", " ", text[match.start() : end]))
    parts.append(text[end:])
    return "".join(parts)


def doc_lines(text: str, code: str, start: int) -> list[str]:
    """Read the preceding /// block, skipping whitespace and outer attributes."""
    end = start
    while end:
        while end and code[end - 1].isspace():
            end -= 1
        if not end or code[end - 1] != "]":
            break
        depth = 1
        end -= 1
        while end and depth:
            end -= 1
            depth += {"[": -1, "]": 1}.get(code[end], 0)
        if end and code[end - 1] == "#":
            end -= 1
    # Masked comments are whitespace: use the original prefix before the attributes.
    prefix = text[:start]
    attribute = re.search(r"#\[", code[end:start])
    if attribute:
        prefix = text[: end + attribute.start()]
    lines = []
    for line in reversed(prefix.rstrip().splitlines()):
        stripped = line.lstrip()
        if not stripped.startswith("///") or stripped.startswith("////"):
            break
        lines.append(stripped[3:].strip())
    return list(reversed(lines))


def headings(lines: list[str]) -> set[str]:
    """Collect level-one Markdown headings outside fenced code blocks."""
    found = set()
    fence = ""
    for line in lines:
        if fence:
            if re.fullmatch(re.escape(fence[0]) + "{" + str(len(fence)) + r",}\s*", line):
                fence = ""
        elif marker := re.match(r"(`{3,}|~{3,})", line):
            fence = marker.group()
        elif heading := re.fullmatch(r"#\s+(.+?)(?:\s+#+)?\s*", line):
            found.add(heading.group(1))
    return found


def check_source(text: str, path: pathlib.Path) -> list[str]:
    """Return file:line diagnostics for missing sections on public function items."""
    code = mask_non_code(text)
    faults = []
    for match in FUNCTION.finditer(code):
        signature = re.split(r"[;{]", code[match.end() :], maxsplit=1)[0]
        # Skip arrows inside parameter types; the return type follows the parameter list.
        parameters = signature.find("(")
        depth = 1
        end = parameters + 1
        while depth and end < len(signature):
            depth += {"(": 1, ")": -1}.get(signature[end], 0)
            end += 1
        returns = signature[end:].split("where", 1)[0]
        required = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*(?:[\w]+\s*::\s*)*Result\s*<", returns):
            required.append("Errors")
        present = headings(doc_lines(text, code, match.start()))
        missing = [f"# {section}" for section in required if section not in present]
        if missing:
            line = text.count("\n", 0, match.start()) + 1
            faults.append(f"{path}:{line}: {match.group(1)}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check the crate source tree, returning a failing status for any missing section."""
    root = pathlib.Path(__file__).resolve().parents[2]
    faults = []
    for path in sorted((root / "src").rglob("*.rs")):
        # Number forms receive documentation from their plain function.
        if path.parent.name == "generated":
            continue
        faults.extend(check_source(path.read_text(encoding="utf-8"), path.relative_to(root)))
    if faults:
        print("\n".join(faults))
        return 1
    print("public function rustdoc sections: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
