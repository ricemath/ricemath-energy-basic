"""Given the X24 rows of the Rust results, the ctypes and pyo3 functions give equal bits."""

import importlib.util
import os
import struct
import sys
from pathlib import Path
from types import ModuleType, SimpleNamespace

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "pyo3" / "tests"))
from test_package_layout import built

# isort: split

import pyrmathenergybasic as energy
from pyrmathenergybasic import _building, _native

NAMES = {f[0] for f in _building.FUNCTIONS}
STATE = ("mass_end", "mass_mean", "surface", "air")


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Load the built pyo3 module."""
    path = next((built()["site"] / "pyrmathenergybasic").glob("_native_pyo3*.so"))
    spec = importlib.util.spec_from_file_location("_native_pyo3", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


@pytest.fixture(scope="module")
def rows() -> list[list[str]]:
    """Return the X24 rows that the Rust core computes."""
    path = os.environ.get("RICEMATH_ENERGY_BASIC_X24_RESULTS")
    assert path, "RICEMATH_ENERGY_BASIC_X24_RESULTS must name the Rust results with --x24"
    output = Path(path).read_text(encoding="utf-8")
    found = [line.split("\t") for line in output.splitlines() if line.startswith("R\t")]
    return [row for row in found if row[2] in NAMES]


def decode(module: ModuleType, name: str, v: list[float]) -> tuple:
    """Build the Python arguments from the flat native arguments."""
    if name == "iso13790_gain_split":
        return tuple(v)
    if name.startswith("iso13790"):
        return (module.FiveRoneC(*v[:6]), v[6], v[7], module.FiveRoneCInput(*v[8:13]), *v[13:])
    n = int(v[0])
    at = 1 + n * (n + 2)
    matrix = [v[1 + 2 * n + i * n : 1 + 2 * n + (i + 1) * n] for i in range(n)]
    net = module.RcNetwork(v[1 : 1 + n], v[1 + n : 1 + 2 * n], matrix)
    rest = v[at:]
    if name == "rc_network_time_constants":
        return (net,)
    if name == "rc_network_steady":
        return (net, rest[0], rest[1:])
    return (net, rest[0], rest[1 : 1 + n], rest[1 + n], rest[2 + n :])


def flat(result: object) -> list[float]:
    """Return every number of a result."""
    if isinstance(result, float):
        return [result]
    if isinstance(result, tuple):
        return list(result)
    return [getattr(result, field) for field in STATE]


def check(module: ModuleType, rows: list[list[str]]) -> None:
    """Compare each row with one Python layer."""
    assert {(row[1], row[2]) for row in rows} == {(p, n) for p in ("f64", "f32") for n in NAMES}
    assert len(rows) == 2 * 76
    for _, precision, name, row_id, arguments, status, expected, _field in rows:
        values = [
            struct.unpack("<d", int(word, 16).to_bytes(8, "little"))[0]
            for word in arguments.split(",")
        ]
        function = getattr(module, name + ("_f32" if precision == "f32" else ""))
        got = flat(function(*decode(module, name, values)))
        assert status == "0"
        bits = ",".join(f"{int.from_bytes(struct.pack('<d', x), 'little'):016x}" for x in got)
        assert bits == expected, (precision, name, row_id)


def test_public_functions_match_rust(rows: list[list[str]]) -> None:
    """Given the public API, each X24 row has the bits of the Rust result."""
    check(energy, rows)


def test_pyo3_functions_match_rust(
    native: ModuleType,
    rows: list[list[str]],
) -> None:
    """Given the pyo3 module, each X24 row has the bits of the Rust result."""
    check(native, rows)


def outcome(module: ModuleType, name: str, args: tuple) -> tuple:
    """Return the exception class name, message and code of a failing call."""
    with pytest.raises((ValueError, module.EnergyBasicError)) as caught:
        getattr(module, name)(*args)
    error = caught.value
    return type(error).__name__, str(error), getattr(error, "code", None)


def bad(module: ModuleType) -> list[tuple[str, tuple]]:
    """Return calls that both layers must reject."""
    building = module.FiveRoneC(60.0, 0.0, 25.0, 1100.0, 90.0, 1.65e7)
    inputs = module.FiveRoneCInput(-5.0, -5.0, 0.0, 0.0, 0.0)
    nine = module.RcNetwork([1.0] * 9, [1.0] * 9, [[0.0] * 9] * 9)
    two = module.RcNetwork([1.0, 1.0], [1.0, 0.0], [[0.0, 1.0], [1.0, 0.0]])
    return [
        ("iso13790_5r1c_step_cn", (building, 1.0, 18.0, inputs)),
        ("iso13790_5r1c_demand_cn_f32", (building, 1.0, 18.0, inputs, 21.0)),
        ("iso13790_gain_split", (1.0, 1.0, 1.5, 1.0, 2.0, 0.0, 9.0)),
        ("rc_network_time_constants", (module.RcNetwork([], [], []),)),
        ("rc_network_time_constants", (nine,)),
        ("rc_network_steady", (two, 0.0, [0.0])),
        ("rc_network_step_cn", (two, -1.0, [0.0, 0.0], 0.0, [0.0, 0.0])),
    ]


def test_errors_match(native: ModuleType) -> None:
    """Given bad input, both layers raise the same error."""
    layer = SimpleNamespace(**vars(_building), EnergyBasicError=_native.EnergyBasicError)
    assert [outcome(layer, *c) for c in bad(layer)] == [outcome(native, *c) for c in bad(native)]
