"""Check the PyPI long description: example output, sections, links and the readme key."""

import re
import subprocess
import sys
from pathlib import Path

import tomllib

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
SECTIONS = (
    "Install",
    "Example",
    "What you can calculate",
    "Errors and number types",
    "Accuracy",
    "Rust core",
    "Licence",
)


def block(after: str, language: str) -> str:
    """Return the first fenced block of the language after the marker text."""
    start = README.index(after)
    match = re.search(rf"```{language}\n(.*?)```", README[start:], re.DOTALL)
    assert match, after
    return match.group(1)


def test_example_output_equals_readme_block() -> None:
    """Given the README example, when run, then its output equals the output block."""
    code = block("## Example", "python")
    result = subprocess.run(  # noqa: S603
        [sys.executable, "-c", code],
        cwd=ROOT / "python",
        check=True,
        capture_output=True,
        text=True,
        timeout=20,
    )
    assert result.stderr == ""
    assert result.stdout == block("Output:", "text")


def test_first_line_sections_and_links() -> None:
    """Given the README, when read, then title, seven sections and absolute links hold."""
    assert README.splitlines()[0] == "# pyrmathenergybasic"
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    assert tuple(headings) == SECTIONS
    for target in re.findall(r"\]\(([^)]*)\)", README):
        assert target.startswith("https://"), target
    for url in re.findall(r"https?://\S+", README):
        assert url.startswith("https://"), url


def test_pyproject_readme_description_and_urls() -> None:
    """Given pyproject.toml, when read, then readme, description and four URLs are set."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) < 120
    urls = project["urls"]
    assert set(urls) == {"Homepage", "Documentation", "Repository", "Issues"}
    for url in urls.values():
        assert url.startswith("https://github.com/ricemath/ricemath-energy-basic")
