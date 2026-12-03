"""Check the documented Python example and public API table."""

import subprocess
import sys
from pathlib import Path

import ricemath_energy_basic as energy

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Read the first text block after the exact marker, as the C gate step does."""
    marked = False
    block = False
    lines = []
    for line in document.splitlines():
        if line == f'<!-- expected output of {example} -->':
            marked = True
            continue
        if marked and line == '```text':
            block, marked = True, False
            continue
        if block and line == '```':
            break
        if block:
            lines.append(line)
    assert lines, f'empty expected output for {example}'
    return '\n'.join(lines) + '\n'


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented blocks."""
    document = (ROOT / 'docs/python.md').read_text(encoding='utf-8')
    expected = expected_output(document, 'python/examples/example.py')
    result = subprocess.run(  # The checked-in example inherits the gate's native library environment.
        [sys.executable, str(ROOT / 'python/examples/example.py')],
        check=True, capture_output=True, text=True, timeout=10,
    )
    assert result.stdout == expected
    assert result.stderr == ''
    c_document = (ROOT / 'docs/c-api.md').read_text(encoding='utf-8')
    assert expected == expected_output(c_document, 'capi/examples/example.c')


def test_document_sections_and_public_api() -> None:
    """Given the Python document, when checked, then sections and all exports are listed."""
    document = (ROOT / 'docs/python.md').read_text(encoding='utf-8')
    for section in ('Status', 'Why ctypes', 'Setup', 'API', 'Threads', 'Equal bits', 'Example'):
        assert f'## {section}\n' in document
    table = '\n'.join(line for line in document.splitlines() if line.startswith('|'))
    for name in energy.__all__:
        assert f'`{name}`' in table, name
