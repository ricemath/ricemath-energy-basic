"""Parity of the pyo3 module with the ctypes layer: names, bits, errors, buffers, stubs."""

import array
import ast
import importlib.util
import inspect
import math
import struct
import sys
from pathlib import Path
from types import ModuleType

import pytest
from test_whole_task import BOILER, PUMP

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "pyo3" / "tests"))
from test_package_layout import built

# isort: split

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


def functions() -> list[str]:
    """Return every public function name of the ctypes layer."""
    return [n for n in ctypes_layer.__all__ if inspect.isfunction(getattr(ctypes_layer, n))]


def test_public_names_and_signatures_match(native: ModuleType) -> None:
    """Given the ctypes layer, each public name exists in pyo3 with the same parameters."""
    assert len(functions()) == len(names()) + 34
    for name in ctypes_layer.__all__:
        if name not in ("LibraryNotFoundError", "NearLimitWarning"):
            assert hasattr(native, name), name
    for name in functions():
        a = inspect.signature(getattr(ctypes_layer, name))
        b = inspect.signature(getattr(native, name))
        assert [(p.name, p.default, p.kind) for p in a.parameters.values()] == [
            (p.name, p.default, p.kind) for p in b.parameters.values()
        ], name
    for name in ("EnergyBasicError", "InvalidInputError", "NoValueError"):
        got, want = getattr(native, name), getattr(ctypes_layer, name)
        assert [c.__name__ for c in got.__mro__[1:3]] == [c.__name__ for c in want.__mro__[1:3]]
    for name in ("DailyMethod", "DegreeDayKind"):
        got, want = getattr(native, name), getattr(ctypes_layer, name)
        assert {m.name: m.value for m in got} == {m.name: m.value for m in want}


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


NET = (1e6, 2e7, 100.0, 500.0, 20.0)
CASES = {
    "two_node_steady": lambda m: (net(m), 5.0, 1000.0, 200.0),
    "two_node_time_constants": lambda m: (net(m),),
    "two_node_step": lambda m: (net(m), 600.0, [20.0, 19.0], 5.0, 1000.0, 200.0),
    "power_law_fit": lambda _m: ([10.0, 20.0, 30.0, 50.0], [0.4, 0.62, 0.8, 1.1]),
    "hdd_hourly": lambda _m: ([10.0, 12.0, 18.0, 20.0], 15.0),
    "cdd_hourly": lambda _m: ([10.0, 12.0, 18.0, 20.0], 15.0),
    "degree_day_sum": lambda _m: ([(5.0, 15.0), (8.0, 22.0), (12.0, 30.0)], 15.5, 0, 2),
}


def net(module: ModuleType) -> object:
    """Return a two-node network of the module."""
    return module.TwoNode(*NET)


def flat(value: object) -> list[float]:
    """Return every number of a result: a float, a tuple, or a fit."""
    if isinstance(value, float):
        return [value]
    if isinstance(value, tuple):
        return list(value)
    return [value.c, value.n, value.r_squared]


def test_general_results_equal_bits(native: ModuleType) -> None:
    """Given valid inputs, the general functions give equal bits through both layers."""
    for base, case in CASES.items():
        for suffix in ("", "_f32"):
            single = suffix == "_f32"
            want = getattr(ctypes_layer, base + suffix)(*case(ctypes_layer))
            have = getattr(native, base + suffix)(*case(native))
            assert [bits(x, single=single) for x in flat(have)] == [
                bits(x, single=single) for x in flat(want)
            ], base + suffix
    # The ctypes dataclass network is accepted by pyo3 too.
    a = native.two_node_steady(ctypes_layer.TwoNode(*NET), 5.0, 1000.0, 200.0)
    assert a == native.two_node_steady(native.TwoNode(*NET), 5.0, 1000.0, 200.0)


@pytest.mark.parametrize("inputs", [BOILER, PUMP], ids=["boiler", "heat_pump"])
@pytest.mark.parametrize("suffix", ["", "_f32"], ids=["f64", "f32"])
def test_heating_records_equal_bits(native: ModuleType, inputs: dict, suffix: str) -> None:
    """Given either worked example, both Python backends return identical record bits."""
    single = suffix == "_f32"
    want = getattr(ctypes_layer, "heating_energy_year" + suffix)(**inputs)
    have = getattr(native, "heating_energy_year" + suffix)(**inputs)
    for field in ctypes_layer.HeatingYear.__dataclass_fields__:
        expected, actual = getattr(want, field), getattr(have, field)
        if isinstance(expected, tuple):
            assert tuple(bits(x, single=single) for x in actual) == tuple(
                bits(x, single=single) for x in expected
            ), field
        else:
            assert bits(actual, single=single) == bits(expected, single=single), field
    args = (want.degree_days_year, inputs["ua"], inputs["efficiency"])
    pair_want = getattr(ctypes_layer, "heating_energy_from_degree_days" + suffix)(*args)
    pair_have = getattr(native, "heating_energy_from_degree_days" + suffix)(*args)
    for field in ("heat_kwh", "energy_kwh"):
        assert bits(getattr(pair_have, field), single=single) == bits(
            getattr(pair_want, field), single=single
        ), field


def bad_cases() -> list[tuple[str, tuple]]:
    """Return (name, arguments) pairs that the ctypes layer rejects."""
    nan = math.nan
    good = [10.0, 12.0, 18.0, 20.0]
    return [
        ("hdd_hourly", ([], 15.0)),
        ("cdd_hourly", ([nan, 1.0], 15.0)),
        ("hdd_hourly", (good, nan)),
        ("power_law_fit", ([], [])),
        ("power_law_fit", ([1.0, 2.0, 3.0], [1.0, 2.0])),
        ("power_law_fit", ([1.0, nan], [1.0, 2.0])),
        ("degree_day_sum", ([], 15.0, 0, 0)),
        ("degree_day_sum", ([(1.0, 2.0)], 15.0, 7, 0)),
        ("degree_day_sum", ([(1.0, 2.0)], 15.0, 0, 9)),
        ("degree_day_sum", ([(nan, 2.0)], 15.0, 0, 0)),
        ("two_node_steady", (None, nan, 1.0, 1.0)),
        ("two_node_time_constants", (None,)),
        ("two_node_step", (None, -1.0, [1.0, 2.0], 1.0, 1.0, 1.0)),
        ("two_node_step", (None, 1.0, [nan, 2.0], 1.0, 1.0, 1.0)),
    ]


def test_general_error_paths_match_ctypes(native: ModuleType) -> None:
    """Given invalid inputs, pyo3 raises the same class, message and fields as ctypes."""
    zero = (0.0, 0.0, 0.0, 0.0, 0.0)
    for base, args in bad_cases():
        for suffix in ("", "_f32"):
            errors = []
            for module in (ctypes_layer, native):
                use = list(args)
                if use[0] is None:
                    use[0] = module.TwoNode(*(zero if base == "two_node_time_constants" else NET))
                with pytest.raises(module.EnergyBasicError) as got:
                    getattr(module, base + suffix)(*use)
                errors.append(got.value)
            want, have = errors
            assert type(have).__name__ == type(want).__name__, (base, suffix)
            assert str(have) == str(want), (base, suffix)
            for field in ("code", "status", "status_name", "position", "name", "reason"):
                assert getattr(have, field) == getattr(want, field), (base, field)


def test_buffer_protocol_inputs(native: ModuleType) -> None:
    """Given array, memoryview and bytes-like slices, pyo3 matches ctypes for each of them."""
    values = [10.0, 12.0, 18.0, 20.0]
    wide = array.array("d", values)
    narrow = array.array("f", values)
    strided = memoryview(array.array("d", [10.0, 0.0, 12.0, 0.0, 18.0, 0.0, 20.0, 0.0]))[::2]
    assert strided.contiguous is False
    inputs = [
        wide,
        narrow,
        memoryview(wide),
        memoryview(narrow),
        strided,
        array.array("i", [10, 12, 18, 20]),
        bytes([10, 12, 18, 20]),
        bytearray([10, 12, 18, 20]),
        values,
        tuple(values),
    ]
    for name in ("hdd_hourly", "cdd_hourly", "hdd_hourly_f32", "cdd_hourly_f32"):
        single = name.endswith("f32")
        for item in inputs:
            want = getattr(ctypes_layer, name)(item, 15.0)
            have = getattr(native, name)(item, 15.0)
            assert bits(have, single=single) == bits(want, single=single), (name, item)
    for item in ("text", [object()], 3.0):
        with pytest.raises((TypeError, ValueError, ctypes_layer.EnergyBasicError)) as want:
            ctypes_layer.hdd_hourly(item, 15.0)
        with pytest.raises((TypeError, ValueError, ctypes_layer.EnergyBasicError)) as have:
            native.hdd_hourly(item, 15.0)
        assert type(have.value) is type(want.value), item


STUB = Path(__file__).resolve().parents[1] / "pyrmathenergybasic" / "_native_pyo3.pyi"


def test_stubs_declare_every_public_name(native: ModuleType) -> None:
    """Given the stub, each public function is declared with the same parameters."""
    tree = ast.parse(STUB.read_text(encoding="utf-8"))
    declared = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    classes = {node.name for node in tree.body if isinstance(node, ast.ClassDef)}
    for name in functions():
        assert declared[name] == list(inspect.signature(getattr(native, name)).parameters), name
    for name in ("TwoNode", "PowerLawFit", "DailyMethod", "DegreeDayKind", "NoValueError"):
        assert name in classes, name
