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
        [maturin, "build", "--offline", "--locked", "-m", str(PYO3_DIR / "Cargo.toml"), "-o", str(out)],
        check=True,
        capture_output=True,
        cwd=PYO3_DIR,
    )
    wheel = next(out.glob("*.whl"))
    site = out / "site"
    with zipfile.ZipFile(wheel) as archive:
        archive.extractall(site)
    return {"wheel": wheel, "site": site}


def run_python(site: Path, code: str) -> subprocess.CompletedProcess:
    """Run code in a fresh isolated interpreter that sees only the unpacked wheel."""
    return subprocess.run(  # noqa: S603
        [sys.executable, "-I", "-c", code],
        check=False,
        capture_output=True,
        text=True,
        env={"PYTHONPATH": str(site)},
    )
