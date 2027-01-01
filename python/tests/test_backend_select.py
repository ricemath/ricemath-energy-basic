"""Backend selection: the compiled pyo3 module when present, else the ctypes layer."""

import importlib
import json
import os
import struct
import subprocess
import sys
import sysconfig
from pathlib import Path

import pytest
from gil_probe import agree

# isort: split

import pyrmathenergybasic as energy

PACKAGE = Path(__file__).resolve().parents[1]
WHEEL_ENV = "RICEMATH_WHEEL_INSTALLED"


@pytest.mark.skipif(WHEEL_ENV not in os.environ, reason="runs in the gate wheel step only")
def test_installed_wheel_uses_native_pyo3() -> None:
    """Given the installed wheel, when the package imports, then the pyo3 module is in use."""
    _native_pyo3 = importlib.import_module("pyrmathenergybasic._native_pyo3")

    assert energy.BACKEND == "pyo3"
    site = Path(sysconfig.get_path("platlib")).resolve()
    module_file = _native_pyo3.__file__
    assert module_file is not None
    assert Path(module_file).resolve().is_relative_to(site)
    args = (5.0, 15.0, 18.0)
    assert struct.pack("d", energy.hdd_mean(*args)) == struct.pack(
        "d", _native_pyo3.hdd_mean(*args)
    )
    assert energy.TwoNode is _native_pyo3.TwoNode
    assert energy.EnergyBasicError is _native_pyo3.EnergyBasicError


def test_falls_back_to_ctypes_without_native() -> None:
    """Given no importable pyo3 module, when the package imports, then ctypes serves every name."""
    code = (
        "import sys\n"
        "sys.modules['pyrmathenergybasic._native_pyo3'] = None\n"
        "import pyrmathenergybasic as e\n"
        "assert e.BACKEND == 'ctypes'\n"
        "assert all(hasattr(e, name) for name in e.__all__)\n"
        "assert e.hdd_mean.__module__.endswith('_scalar')\n"
    )
    result = subprocess.run(
        [sys.executable, "-I", "-"],
        input=f"import sys; sys.path.insert(0, {str(PACKAGE)!r})\n{code}",
        check=False,
        capture_output=True,
        text=True,
        env={k: v for k, v in os.environ.items() if k != "PYTHONPATH"},
        timeout=30,
    )
    assert result.returncode == 0, result.stderr


def test_plain_import_does_not_import_numpy() -> None:
    """Given no numpy import, the numeric dispatcher leaves that optional module unloaded."""
    code = f"import sys; sys.path.insert(0, {str(PACKAGE)!r}); "
    code += "import pyrmathenergybasic as e; assert 'numpy' not in sys.modules; "
    code += "assert e.balance_point(21.0, 600.0, 200.0) == 18.0"
    result = subprocess.run(
        [sys.executable, "-I", "-c", code],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert result.returncode == 0, result.stderr


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, importing the package retains the build's GIL state."""
    probe = PACKAGE / "tests/gil_probe.py"
    done = subprocess.run(
        [sys.executable, str(probe)],
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    build = "free" if sysconfig.get_config_var("Py_GIL_DISABLED") else "locked"
    assert agree(tuple(json.loads(done.stdout)), build)
