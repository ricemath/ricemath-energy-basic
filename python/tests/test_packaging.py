"""Packaging files: pyproject, wheels workflow and docs."""

import re
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_pyproject_maturin_and_wheel_contents() -> None:
    """Given pyproject.toml, the backend is maturin pyo3 abi3 and the wheel adds the C library."""
    data = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))
    assert data["build-system"]["build-backend"] == "maturin"
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathenergybasic._native_pyo3"
    manifest = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    assert "pyo3/abi3-py311" in manifest["features"]["abi3"]
    assert manifest["features"]["default"] == ["abi3"]
    wheel_paths = [i["path"] for i in maturin["include"] if i["format"] == "wheel"]
    assert "pyrmathenergybasic/_lib/*" in wheel_paths
    assert (ROOT / "python/pyrmathenergybasic/_native.py").is_file()


def test_wheels_workflow_maturin_no_publish() -> None:
    """Given wheels.yml, it builds with maturin, has no publish step and no secret."""
    whole = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    # The build job is the text before the separate tag-only publish job.
    text = whole.split("\n  publish:\n")[0]
    assert '"$py/python" -m maturin build --release --locked --out ../wheelhouse' in text
    assert text.count("-m maturin build --release --locked --out ../wheelhouse") == 2
    assert "pypa/cibuildwheel" not in text
    assert "gh-action-pypi-publish" not in text
    assert "secrets." not in text
    assert "id-token" not in text
    platforms = re.findall(r"name: (\S+), os:", text)
    assert platforms == [
        "linux-x86_64",
        "linux-aarch64",
        "linux-i686",
        "musllinux-x86_64",
        "musllinux-aarch64",
        "macos-x86_64",
        "macos-arm64",
        "windows-x64",
        "windows-arm64",
    ]


def test_docs_python_mentions_compiled_module() -> None:
    """Given docs/python.md, it names the compiled module and the call-overhead section."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    assert "pyrmathenergybasic._native_pyo3" in text
    assert re.search(r"^#+ .*call overhead", text, re.IGNORECASE | re.MULTILINE)
