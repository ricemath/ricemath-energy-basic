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
        assert python is not None or not rust_present, f"{match.group(1)}: missing Python block"
        if python is None:
            continue
        result_block = RESULT_BLOCK.search(section)
        result_line = RESULT_LINE.search(section)
        assert result_block or result_line, f"{match.group(1)}: missing result text"
        expected = result_block.group(1) if result_block else result_line.group(1) + "\n"
        examples.append((match.group(1), python.group(1), expected))
    assert examples, "worked examples page has no examples"
    return examples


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
