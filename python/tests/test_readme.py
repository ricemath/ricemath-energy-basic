"""Check the PyPI long description: examples, section order, function sections and links."""

import contextlib
import io
import re
import tomllib
import types
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
SECTIONS = (
    "Install",
    "Quick start",
    "Uncertain inputs",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
)
FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
EXAMPLE = re.compile(r"```python\n(.*?)```\s*\nOutput:\s*\n+```text\n(.*?)```", re.DOTALL)


def test_every_example_prints_the_output_on_the_page() -> None:
    """Given each page example, when it runs, then its output is the block after it."""
    # The uncertain part needs the optional pyrmathuncertain package, so it is not run here.
    page = re.sub(r"^## Uncertain inputs$.*?(?=^## )", "", README, flags=re.MULTILINE | re.DOTALL)
    found = EXAMPLE.findall(page)
    assert len(found) >= 40
    assert page.count("```python") == len(found)
    for code, expected in found:
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            types.FunctionType(compile(code, "readme_example", "exec"), {})()
        assert out.getvalue() == expected, code


def test_title_and_section_order() -> None:
    """Given the README, when read, then the title and the sections are in the new order."""
    assert README.splitlines()[0] == "# pyrmathenergybasic"
    assert tuple(re.findall(r"^## (.*)$", README, re.MULTILINE)) == SECTIONS


def test_each_function_has_a_full_section() -> None:
    """Given the public functions, when the page is read, then each has all seven fields."""
    stub = (ROOT / "python/pyrmathenergybasic/__init__.pyi").read_text(encoding="utf-8")
    names = [n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")]
    names = list(dict.fromkeys(names))
    assert len(names) == 44
    parts = re.split(r"^### `", README, flags=re.MULTILINE)[1:]
    sections = {p.split("`", 1)[0]: p for p in parts}
    for name in names:
        body = sections[name]
        for field in FIELDS:
            assert f"**{field}:**" in body, (name, field)
        assert f"`{name}_f32`" in body


def test_links_are_absolute_or_in_page() -> None:
    """Given the README, when its links are read, then each is absolute or a # link."""
    for target in re.findall(r"\]\(([^)]*)\)", README):
        assert target.startswith(
            ("https://github.com/ricemath/ricemath-energy-basic/", "https://justanyone.com", "#")
        ), target
    anchors = {
        re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-")
        for h in re.findall(r"^#+ (.*)$", README, re.MULTILINE)
    }
    for target in re.findall(r"\]\(#([^)]*)\)", README):
        assert target in anchors, target
    assert "<!-- user-page -->" in README


def test_pyproject_readme_description_and_urls() -> None:
    """Given pyproject.toml, when read, then readme, description, keywords and URLs are set."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    urls = project["urls"]
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= set(urls)
    for url in urls.values():
        assert url.startswith("https://github.com/ricemath/ricemath-energy-basic")
