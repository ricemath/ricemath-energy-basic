"""The public name selects the catalog's number form from its real arguments."""

import ast
import csv
import operator
import struct
from fractions import Fraction
from pathlib import Path

import pytest

import pyrmathenergybasic as energy
from pyrmathenergybasic import _forms_generated, _scalar
from pyrmathenergybasic._forms_generated import FORMS


def test_exact_integer_and_fraction() -> None:
    """Given exact inputs, when an exact form runs, then its result stays exact."""
    result = energy.balance_point(21, 600, 200)
    assert isinstance(result, Fraction)
    assert result == Fraction(18)
    assert energy.balance_point(Fraction(21), Fraction(1, 3), Fraction(2)) == Fraction(125, 6)


def test_large_rounded_integer() -> None:
    """Given 2**53+1, when a rounded form runs, then it refuses lost bits."""
    with pytest.raises((ValueError, OverflowError)):
        energy.hdd_mean(0, 2**53 + 1, 18)


def _catalog() -> dict[str, dict[str, str]]:
    """Read the shared form definitions for coverage and formula checks."""
    root = Path(__file__).resolve().parents[2]
    with (root / "docs/number-forms.tsv").open() as stream:
        return {r["function"]: r for r in csv.DictReader(stream, delimiter="\t")}


@pytest.mark.parametrize("name", [name for name, _ in _scalar.SCALARS])
def test_catalog_coverage(name: str) -> None:
    """Given each scalar catalog entry, every available form is bound."""
    row = _catalog()[name]
    assert hasattr(energy, name)
    if row["f32"] != "-":
        assert hasattr(energy, name + "_f32")
    if row["ratio"] != "-":
        assert name in _forms_generated.FORMS
        assert _forms_generated.FORMS[name][1] == row["ratio"]


def test_catalog_exceptions() -> None:
    """Given other public bindings, the page explains their unsupported forms."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    section = page.split("## Number types")[1].split("## Accuracy")[0]
    missing = _catalog().keys() & set(energy.__all__) - _forms_generated.FORMS.keys()
    for name in missing:
        assert f"`{name}`" in section
    assert not any(n.endswith(("_ratio", "_i64")) for n in energy.__all__)


@pytest.mark.parametrize("name", sorted(FORMS))
def test_catalog_examples(name: str) -> None:
    """Given each catalog example, its plain, integer, fraction and f32 forms agree."""
    _, kind, texts = FORMS[name]
    exact = tuple(Fraction(t) for t in texts)
    floats = tuple(map(float, exact))
    plain = getattr(energy, name)
    result = plain(*exact)
    assert isinstance(result, Fraction if kind == "exact" else float)
    assert float(result) == pytest.approx(plain(*floats), rel=1e-14)
    whole = tuple(round(x) for x in exact)
    try:
        expected = plain(*map(float, whole))
    except energy.EnergyBasicError as expected_error:
        with pytest.raises(type(expected_error)):
            plain(*whole)
    else:
        assert float(plain(*whole)) == pytest.approx(expected, rel=1e-14)
    single = getattr(energy, name + "_f32")
    rounded = tuple(struct.unpack("f", struct.pack("f", v))[0] for v in floats)
    assert single(*rounded) == single(*floats)


@pytest.mark.parametrize("name", sorted(FORMS))
def test_numpy_float32_dispatch(name: str) -> None:
    """Given all numpy float32 inputs, the existing single-precision backend runs."""
    numpy = pytest.importorskip("numpy")
    values = tuple(numpy.float32(t) for t in FORMS[name][2])
    assert getattr(energy, name)(*values) == getattr(energy, name + "_f32")(*values)


@pytest.mark.parametrize("name", sorted(FORMS))
def test_rounded_large_integer_and_mixed_float(name: str) -> None:
    """Given an unrepresentable integer, rounded and mixed forms refuse it."""
    values: list[int | float | Fraction] = [Fraction(t) for t in FORMS[name][2]]
    values[0] = 2**53 + 1
    if FORMS[name][1] != "exact":
        with pytest.raises(ValueError, match="cannot be represented"):
            getattr(energy, name)(*values)
    values[-1] = float(values[-1])
    with pytest.raises(ValueError, match="cannot be represented"):
        getattr(energy, name)(*values)


def test_edges_and_keyword_calls() -> None:
    """Given invalid numeric inputs or keywords, dispatch retains input checks."""
    with pytest.raises(TypeError):
        energy.balance_point(t_set=True, gains=600, ua=200)
    with pytest.raises(ZeroDivisionError):
        energy.balance_point(Fraction(1, 0), 600, 200)
    assert energy.balance_point(2**53 + 1, 0, 1) == Fraction(2**53 + 1)
    assert energy.balance_point(t_set=21, gains=600, ua=200) == Fraction(18)
    assert energy.balance_point(21.0, Fraction(1, 3), 2) == 21.0 - float(Fraction(1, 3)) / 2
    with pytest.raises(energy.EnergyBasicError):
        energy.rc1_time_constant_f32(1e40, 1.0)
    with pytest.raises(OverflowError):
        energy.balance_point(2**64, 0, 1)


def test_structured_float32_and_bool() -> None:
    """Given a sequence of float32 values, the scalar real arguments select f32 too."""
    numpy = pytest.importorskip("numpy")
    values = [numpy.float32(5), numpy.float32(20)]
    base = numpy.float32(15.5)
    assert energy.hdd_hourly(values, base) == energy.hdd_hourly_f32(values, base)
    with pytest.raises(TypeError, match="bool"):
        energy.hdd_hourly([False], 18.0)
    with pytest.raises(TypeError, match="bool"):
        energy.balance_point_f32(t_set=True, gains=600, ua=200)


@pytest.mark.skipif(
    energy.BACKEND != "ctypes", reason="compiled records convert fields to f64 at construction"
)
def test_float32_records_and_nested_arrays() -> None:
    """Given float32 record fields or nested arrays, dispatch selects the f32 backend."""
    numpy = pytest.importorskip("numpy")
    net = energy.TwoNode(*map(numpy.float32, (1e6, 2e7, 100, 500, 20)))
    assert energy.two_node_time_constants(net) == energy.two_node_time_constants_f32(net)
    network = energy.RcNetwork(
        numpy.array([1e6], dtype=numpy.float32),
        numpy.array([100], dtype=numpy.float32),
        [numpy.array([0], dtype=numpy.float32)],
    )
    assert energy.rc_network_time_constants(network) == energy.rc_network_time_constants_f32(
        network
    )
    for values in (numpy.array([5, 20], dtype=numpy.float32), memoryview(network.g_out)):
        assert energy.hdd_hourly(values, numpy.float32(18)) == energy.hdd_hourly_f32(values, 18)
    with pytest.raises(TypeError, match="bool"):
        energy.two_node_time_constants(
            energy.TwoNode(c_air=False, c_mass=2e7, g_air_out=100, g_air_mass=500, g_mass_out=20)
        )


def _formula(node: ast.expr, inputs: dict[str, Fraction]) -> Fraction:
    """Evaluate the catalog arithmetic independently with Python fractions."""
    operations = {
        ast.Add: operator.add,
        ast.Sub: operator.sub,
        ast.Mult: operator.mul,
        ast.Div: operator.truediv,
    }
    if isinstance(node, ast.Name):
        return inputs[node.id]
    if isinstance(node, ast.Constant):
        return Fraction(str(node.value))
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Pow):
        return _formula(node.left, inputs) ** int(_formula(node.right, inputs))
    if isinstance(node, ast.BinOp):
        return operations[type(node.op)](_formula(node.left, inputs), _formula(node.right, inputs))
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
        return -_formula(node.operand, inputs)
    raise AssertionError(ast.dump(node))


@pytest.mark.parametrize("name", [n for n in FORMS if FORMS[n][1] == "exact"])
def test_exact_catalog_formula(name: str) -> None:
    """Given an exact catalog form, its result equals independent fraction arithmetic."""
    row = _catalog()[name]
    params, _, texts = FORMS[name]
    inputs = dict(zip(params.split(), map(Fraction, texts), strict=True))
    expected = _formula(ast.parse(row["formula"], mode="eval").body, inputs)
    assert getattr(energy, name)(**inputs) == expected
