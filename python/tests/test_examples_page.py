"""Run the Python blocks on the worked examples page."""

import contextlib
import io
import re
import types
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs/pages/examples.md"
HEADING = re.compile(r"^## (.+)$", re.MULTILINE)
PYTHON_BLOCK = re.compile(r"```python\n(.*?)```", re.DOTALL)
RESULT_LINE = re.compile(r"^Result:\s*`([^`]+)`.*$", re.MULTILINE)
RESULT_BLOCK = re.compile(r"^Result:\s*\n+```text\n(.*?)```", re.MULTILINE | re.DOTALL)


def _examples(document: str) -> list[tuple[str, str, str]]:
    """Return each heading, Python block, and the result text in its section."""
    headings = list(HEADING.finditer(document))
    examples = []
    for index, match in enumerate(headings):
        end = headings[index + 1].start() if index + 1 < len(headings) else len(document)
        section = document[match.end() : end]
        python = PYTHON_BLOCK.search(section)
        rust_present = "```rust\n" in section
        assert python is not None, f"{match.group(1)}: missing Python block (Rust present: {rust_present})"
        result_block = RESULT_BLOCK.search(section)
        result_line = RESULT_LINE.search(section)
        assert result_block or result_line, f"{match.group(1)}: missing result text"
        expected = result_block.group(1) if result_block else result_line.group(1) + "\n"
        examples.append((match.group(1), python.group(1), expected))
    assert examples, "worked examples page has no examples"
    return examples


def test_missing_python_block_names_example_heading() -> None:
    """Given an example without Python, when parsed, then its heading is in the failure."""
    try:
        _examples("## Missing Python\n\n```rust\nOk(())\n```\n")
    except AssertionError as error:
        assert "Missing Python" in str(error)
    else:
        raise AssertionError("example without Python block was accepted")


def test_page_without_examples_fails() -> None:
    """Given a page without headings, when parsed, then it fails as an empty examples page."""
    try:
        _examples("# Worked examples\n")
    except AssertionError as error:
        assert "no examples" in str(error)
    else:
        raise AssertionError("page without examples was accepted")


def test_worked_examples_python_blocks_match_page_results() -> None:
    """Given the page, when each Python block runs, then it prints the stated result."""
    if not (ROOT / "docs").exists():
        print("docs/ is not in this package; worked examples page check skipped")
        return
    assert PAGE.is_file(), "docs/pages/examples.md is missing"
    document = PAGE.read_text(encoding="utf-8")
    for heading, code, expected in _examples(document):
        output = io.StringIO()
        try:
            with contextlib.redirect_stdout(output):
                types.FunctionType(compile(code, "examples_page", "exec"), {})()
        except Exception as error:
            raise AssertionError(heading) from error
        assert output.getvalue() == expected, heading
