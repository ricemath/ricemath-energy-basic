"""Check public typing, version, and explicit library selection."""

import ast
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pyrmathenergybasic as energy

ROOT = Path(__file__).resolve().parents[2]


def test_public_stubs() -> None:
    """Given the public API, every export has a matching stub declaration."""
    stub = ast.parse((ROOT / "python/pyrmathenergybasic/__init__.pyi").read_text())
    declarations = {
        node.name: node for node in stub.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    stub_all = next(
        node.value
        for node in stub.body
        if isinstance(node, ast.Assign) and ast.unparse(node.targets[0]) == "__all__"
    )
    assert ast.literal_eval(stub_all) == sorted(energy.__all__)
    for name in energy.__all__:
        node = declarations[name]
        value = getattr(energy, name)
        if inspect.isfunction(value):
            assert isinstance(node, ast.FunctionDef)
            assert list(inspect.signature(value).parameters) == [arg.arg for arg in node.args.args]
            assert value.__name__ == value.__qualname__ == name
            assert f"rm_energybasic_{name}" in (value.__doc__ or "")
        else:
            assert isinstance(node, ast.ClassDef)
            # A class without an explicit base inherits object in Python.
            bases = [ast.unparse(base) for base in node.bases] or ["object"]
            assert bases == [base.__name__ for base in value.__bases__]
    assert (ROOT / "python/pyrmathenergybasic/py.typed").is_file()
    version = re.search(r'(?m)^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text())
    assert version is not None
    assert energy.__version__ == version[1]


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit missing library, importing fails with both locations named."""
    missing = tmp_path / "missing.so"
    environment = os.environ | {"RICEMATH_ENERGY_BASIC_LIB": str(missing)}
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathenergybasic"],
        env=environment,
        capture_output=True,
        text=True,
        check=False,
        timeout=5,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(missing) in result.stderr
    assert "target/release" in result.stderr
