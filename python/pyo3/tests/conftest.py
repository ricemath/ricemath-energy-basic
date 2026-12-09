"""Shared fixtures: build the module once and give each test the repository paths."""

import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

import pytest

PYO3_DIR = Path(__file__).resolve().parents[1]
ROOT = PYO3_DIR.parents[1]


@pytest.fixture(scope="session")
def built(tmp_path_factory: pytest.TempPathFactory) -> dict:
    """Build the module with maturin, unpack the wheel, and return its paths."""
    maturin = shutil.which("maturin")
    if maturin is None:
        pytest.fail("maturin is not installed")
    out = tmp_path_factory.mktemp("wheel")
    subprocess.run(  # noqa: S603
        [
            maturin,
            "build",
            "--offline",
            "--locked",
            "-m",
            str(PYO3_DIR / "Cargo.toml"),
            "-o",
            str(out),
        ],
        check=True,
        capture_output=True,
        cwd=PYO3_DIR,
    )
    wheel = next(out.glob("*.whl"))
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
    return subprocess.run(  # noqa: S603
        [sys.executable, "-I", "-c", f"import sys; sys.path.insert(0, {str(site)!r})\n{code}"],
        check=False,
        capture_output=True,
        text=True,
    )
