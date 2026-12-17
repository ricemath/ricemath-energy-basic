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
    assert "abi3-py311" in manifest["dependencies"]["pyo3"]["features"]
    wheel_paths = [i["path"] for i in maturin["include"] if i["format"] == "wheel"]
    assert "pyrmathenergybasic/_lib/*" in wheel_paths
    assert (ROOT / "python/pyrmathenergybasic/_native.py").is_file()


def test_wheels_workflow_calls_shared_and_build_has_no_secret() -> None:
    """Given wheels.yml, when the build job is read, then it calls the shared workflow."""
    whole = (ROOT / ".github/workflows/wheels.yml").read_text(encoding="utf-8")
    # The build job is the text before the separate tag-only publish job.
    text = whole.split("\n  publish:\n")[0]
    shared = (
        "ricemath/ricemath-beams/.github/workflows/"
        "platform-wheels.yml@6cf2475ec82d46cb8d273a26d73ce2a2e5d3d3cb"
    )
    assert shared in text
    assert "pypa/cibuildwheel" not in text
    assert "gh-action-pypi-publish" not in text
    assert "secrets." not in text
    assert "id-token" not in text
    for key in (
        "python-package: pyrmathenergybasic",
        "c-library-package: ricemath-energy-basic-capi",
        "replay-package: ricemath-energy-basic-wasm",
        "replay-results-variable: RICEMATH_ENERGY_BASIC_RESULTS",
        "library-stem: ricemath_energy_basic_capi",
        "replay-example: fixture_results",
    ):
        assert key in text


def test_docs_python_mentions_compiled_module() -> None:
    """Given docs/python.md, it names the compiled module and the call-overhead section."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    assert "pyrmathenergybasic._native_pyo3" in text
    assert re.search(r"^#+ .*call overhead", text, re.IGNORECASE | re.MULTILINE)
