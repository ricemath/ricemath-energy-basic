"""Check the PyPI documents: files, links, project URLs, banned words and code blocks."""

import re
import runpy
from pathlib import Path

import pytest
import tomllib

ROOT = Path(__file__).resolve().parents[2]
DOCS = ["python-install.md", "python-wheels.md", "python-notes.md"]
BASE = "https://github.com/ricemath/ricemath-energy-basic/blob/main/"
BANNED = ["factory-progress", "dev-0", "owner", "path/to/"]


def text(name: str) -> str:
    """Return the text of one document."""
    return (ROOT / "docs" / name).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", DOCS)
def test_document_exists_and_starts_with_heading(name: str) -> None:
    """Given a document, when it is read, then it starts with a level-one heading."""
    assert text(name).startswith("# ")


@pytest.mark.parametrize("name", DOCS)
def test_relative_links_exist(name: str) -> None:
    """Given a document, when its relative links are followed, then each file exists."""
    for target in re.findall(r"\]\(([^)]+)\)", text(name)):
        if target.startswith(("http://", "https://", "#", "mailto:")):
            continue
        assert (ROOT / "docs" / target.split("#")[0]).exists(), target


def test_project_urls() -> None:
    """Given pyproject.toml, when read, then the URL keys are absolute https URLs."""
    data = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))
    urls = data["project"]["urls"]
    assert urls["Install"] == BASE + "docs/python-install.md"
    assert urls["Wheels"] == BASE + "docs/python-wheels.md"
    assert urls["Python notes"] == BASE + "docs/python-notes.md"
    if (ROOT / "CHANGELOG.md").is_file():
        assert urls["Changelog"] == BASE + "CHANGELOG.md"
    assert "Repository" in urls
    assert all(value.startswith("https://") for value in urls.values())


def test_readme_links_documents() -> None:
    """Given python/README.md, when read, then it links the three documents."""
    readme = (ROOT / "python/README.md").read_text(encoding="utf-8")
    for name in DOCS:
        assert BASE + "docs/" + name in readme


@pytest.mark.parametrize("name", DOCS)
def test_banned_strings_absent(name: str) -> None:
    """Given a document, when searched, then no banned string occurs."""
    content = text(name)
    for word in BANNED:
        assert word not in content, word


@pytest.mark.parametrize("name", ["python-install.md", "python-notes.md"])
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given a python block, when run, then it raises no error."""
    blocks = re.findall(r"```python\n(.*?)```", text(name), re.DOTALL)
    for number, block in enumerate(blocks):
        if block.startswith("# not run"):
            continue
        script = tmp_path / f"block_{number}.py"
        script.write_text(block, encoding="utf-8")
        runpy.run_path(str(script))
