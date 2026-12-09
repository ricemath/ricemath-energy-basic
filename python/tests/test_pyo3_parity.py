"""Parity of the pyo3 module with the ctypes layer, for the scalar functions of _scalar.py."""

import importlib.util
import inspect
import math
import struct
import sys
from pathlib import Path
from types import ModuleType

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "pyo3" / "tests"))
from test_package_layout import built

import pyrmathenergybasic as ctypes_layer
from pyrmathenergybasic import _scalar


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Load the built pyo3 module next to the ctypes package."""
    path = next((built()["site"] / "pyrmathenergybasic").glob("_native_pyo3*.so"))
    spec = importlib.util.spec_from_file_location("_native_pyo3", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def names() -> list[str]:
    """Return the scalar names, f64 and f32."""
    return [n + s for n, _ in _scalar.SCALARS for s in ("", "_f32")]


def bits(x: float, *, single: bool) -> bytes:
    """Return the bytes of a float in the given width."""
    return struct.pack("<f" if single else "<d", x)


def test_public_names_and_signatures_match(native: ModuleType) -> None:
    """Given the scalar names, each exists in both with the same parameter names and order."""
    for name in names():
        a = inspect.signature(getattr(ctypes_layer, name))
        b = inspect.signature(getattr(native, name))
        assert list(a.parameters) == list(b.parameters), name


def test_results_equal_bits_f64_f32(native: ModuleType) -> None:
    """Given valid inputs, ctypes and pyo3 results are equal bit for bit."""
    compared = 0
    for name in names():
        single = name.endswith("_f32")
        count = len(inspect.signature(getattr(ctypes_layer, name)).parameters)
        for seed in (1.0, 2.5, 7.25):
            args = [seed + 0.5 * i for i in range(count)]
            try:
                want = getattr(ctypes_layer, name)(*args)
            except ctypes_layer.EnergyBasicError as e:
                message = str(e)
            else:
                have = getattr(native, name)(*args)
                assert bits(have, single=single) == bits(want, single=single), name
                compared += 1
                continue
            with pytest.raises(native.EnergyBasicError) as got:
                getattr(native, name)(*args)
            assert str(got.value) == message
    assert compared > 50


def test_error_paths_match_ctypes(native: ModuleType) -> None:
    """Given NaN for each scalar, pyo3 raises the same class, message and fields as ctypes."""
    for name in names():
        count = len(inspect.signature(getattr(ctypes_layer, name)).parameters)
        args = [math.nan] * count
        with pytest.raises(ctypes_layer.EnergyBasicError) as want:
            getattr(ctypes_layer, name)(*args)
        with pytest.raises(native.EnergyBasicError) as got:
            getattr(native, name)(*args)
        assert type(got.value).__name__ == type(want.value).__name__, name
        assert str(got.value) == str(want.value), name
        for field in ("code", "status", "status_name", "position", "name", "reason"):
            assert getattr(got.value, field) == getattr(want.value, field), (name, field)
