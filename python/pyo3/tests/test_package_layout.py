"""The package layout: workspace exclusion, copied lint tables, and the pinned pyo3 manifest."""

import functools
import shutil
import subprocess
import sys
import tempfile
import tomllib
import zipfile
from pathlib import Path

import pytest

PYO3_DIR = Path(__file__).resolve().parents[1]
ROOT = PYO3_DIR.parents[1]


def load(path: Path) -> dict:
    """Parse a TOML file."""
    return tomllib.loads(path.read_text(encoding="utf-8"))


def test_workspace_excludes_pyo3_and_copies_lints() -> None:
    """Given the root manifest, python/pyo3 is no member and has the root lint tables."""
    root = load(ROOT / "Cargo.toml")
    members = "\n".join(root["workspace"].get("members", []))
    assert "python/pyo3" not in members
    assert (PYO3_DIR / "Cargo.lock").is_file()
    assert "python/pyo3" in root["workspace"]["exclude"]
    assert load(PYO3_DIR / "Cargo.toml")["lints"] == root["workspace"]["lints"]


def test_cargo_manifest_pins_pyo3_abi3() -> None:
    """Given the manifest, crate-type is cdylib and pyo3 is pinned with abi3 and no numpy."""
    manifest = load(PYO3_DIR / "Cargo.toml")
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert set(pyo3["features"]) == {"extension-module"}
    assert manifest["features"]["default"] == ["abi3"]
    assert manifest["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert manifest["features"]["free-threaded"] == []
    assert not any("numpy" in name for name in manifest["dependencies"])


@functools.cache
def built() -> dict:
    """Build the module once with maturin, unpack the wheel, and return its paths."""
    if shutil.which("maturin") is None:
        pytest.fail("maturin is not installed")
    subprocess.run(
        # A child interpreter resolves the maturin executable on PATH; the build is offline.
        [
            sys.executable,
            "-I",
            "-c",
            (
                "import shutil, subprocess, sys\n"
                "args = [shutil.which('maturin'), 'build', '--offline', '--locked']\n"
                "sys.exit(subprocess.run(args, check=False).returncode)\n"
            ),
        ],
        check=True,
        capture_output=True,
        cwd=PYO3_DIR,
    )
    out = Path(tempfile.mkdtemp(prefix="pyo3-wheel-"))
    wheel = max((PYO3_DIR / "target" / "wheels").glob("*.whl"), key=lambda p: p.stat().st_mtime)
    site = out / "site"
    package = site / "pyrmathenergybasic"
    package.mkdir(parents=True)
    # Only the native library and an empty package file: the ctypes layer needs the C library.
    (package / "__init__.py").write_text("", encoding="utf-8")
    with zipfile.ZipFile(wheel) as archive:
        for name in archive.namelist():
            if name.startswith("pyrmathenergybasic/_native_pyo3") and name.endswith(".so"):
                (package / Path(name).name).write_bytes(archive.read(name))
    return {"wheel": wheel, "site": site}


def run_python(site: Path, code: str) -> subprocess.CompletedProcess:
    """Run code in a fresh isolated interpreter that sees only the unpacked wheel."""
    return subprocess.run(
        [sys.executable, "-I", "-"],
        input=f"import sys; sys.path.insert(0, {str(site)!r})\n{code}",
        check=False,
        capture_output=True,
        text=True,
    )


def test_no_unsafe_no_numpy_gil_released() -> None:
    """Given the Rust source, it has no unsafe, no numpy, and every math call detaches the GIL."""
    text = "\n".join(p.read_text(encoding="utf-8") for p in (PYO3_DIR / "src").glob("*.rs"))
    code = "\n".join(line.split("//")[0] for line in text.splitlines())
    assert "unsafe" not in code
    assert "numpy" not in (PYO3_DIR / "Cargo.toml").read_text(encoding="utf-8")
    assert code.count("py.detach(") >= 9
