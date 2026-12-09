"""The package layout: workspace exclusion, copied lint tables, and the pinned pyo3 manifest."""

import json
import subprocess
import tomllib
from pathlib import Path

PYO3_DIR = Path(__file__).resolve().parents[1]
ROOT = PYO3_DIR.parents[1]


def load(path: Path) -> dict:
    """Parse a TOML file."""
    return tomllib.loads(path.read_text(encoding="utf-8"))


def test_workspace_excludes_pyo3_and_copies_lints() -> None:
    """Given the root manifest, python/pyo3 is no member and has the root lint tables."""
    metadata = json.loads(
        subprocess.run(  # noqa: S603
            ["cargo", "metadata", "--no-deps", "--offline", "--format-version", "1"],  # noqa: S607
            check=True,
            capture_output=True,
            text=True,
            cwd=ROOT,
        ).stdout
    )
    members = "\n".join(metadata["workspace_members"])
    assert "pyrmathenergybasic-native-pyo3" not in members
    assert (PYO3_DIR / "Cargo.lock").is_file()
    root = load(ROOT / "Cargo.toml")
    assert "python/pyo3" in root["workspace"]["exclude"]
    assert load(PYO3_DIR / "Cargo.toml")["lints"] == root["workspace"]["lints"]


def test_cargo_manifest_pins_pyo3_abi3() -> None:
    """Given the manifest, crate-type is cdylib and pyo3 is pinned with abi3 and no numpy."""
    manifest = load(PYO3_DIR / "Cargo.toml")
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    assert not any("numpy" in name for name in manifest["dependencies"])
