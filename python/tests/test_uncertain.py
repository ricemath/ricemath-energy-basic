"""Check uncertain scalar inputs against the reference table, with offline test doubles."""

import ast
import inspect
import math
import struct
import warnings
from pathlib import Path

import pytest

# isort: split

import pyrmathenergybasic as energy
from pyrmathenergybasic import _uncertain

ROOT = Path(__file__).resolve().parents[2]
HIDDEN = ("nominal", "std_dev")


class Lin:
    """Offline test double: a value with independent unit sources, and `+ - *` by a number."""

    def __init__(self, nominal: float, sources: dict | None = None) -> None:
        """Keep the nominal value and the weight of each independent source."""
        self.nominal, self.sources = nominal, dict(sources or {})

    @classmethod
    def measured(cls, nominal: float, std_dev: float, key: object) -> "Lin":
        """Build an input that owns one source."""
        return cls(nominal, {key: std_dev})

    @property
    def std_dev(self) -> float:
        """Return the combined deviation of the sources."""
        return math.sqrt(sum(w * w for w in self.sources.values()))

    def _combine(self, other: "Lin | float", sign: float) -> "Lin":
        o = other if isinstance(other, Lin) else Lin(float(other))
        sources = self.sources.copy()
        for key, weight in o.sources.items():
            sources[key] = sources.get(key, 0.0) + sign * weight
        return Lin(self.nominal + sign * o.nominal, sources)

    def __add__(self, other: "Lin | float") -> "Lin":
        """Add."""
        return self._combine(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: "Lin | float") -> "Lin":
        """Subtract."""
        return self._combine(other, -1.0)

    def __mul__(self, k: float) -> "Lin":
        """Scale by a number."""
        return Lin(self.nominal * k, {key: w * k for key, w in self.sources.items()})

    __rmul__ = __mul__


class Corr(Lin):
    """Test double that reports full correlation with every other input."""

    def correlation(self, other: object) -> float:
        """Return the correlation with another input."""
        del other
        return 1.0


class Bad:
    """Test double with a chosen nominal and deviation."""

    def __init__(self, nominal: object, std_dev: object) -> None:
        """Keep both attributes."""
        self.nominal, self.std_dev = nominal, std_dev


def _floats(text: str) -> list[float]:
    return [float(v) for v in text.split(",")]


def _reference() -> list[tuple[str, list[float], list[float], list[float], float]]:
    rows = []
    text = (ROOT / "tests/data/uncertain_reference.tsv").read_text()
    for line in text.splitlines():
        if line.startswith("#"):
            continue
        name, values, devs, grad, sd = line.split("\t")
        rows.append((name, _floats(values), _floats(devs), _floats(grad), float(sd)))
    return [r for r in rows if hasattr(energy, r[0])]


ROWS = _reference()


def bits(x: float) -> int:
    """Return the IEEE bits of a double."""
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def test_reference_rows_match() -> None:
    """Given the reference table, when every input is measured, then deviation and bits match."""
    assert ROWS
    for name, values, devs, _grad, sd in ROWS:
        function = getattr(energy, name)
        args = [Lin.measured(v, u, i) for i, (v, u) in enumerate(zip(values, devs, strict=True))]
        with warnings.catch_warnings():
            warnings.simplefilter("ignore", energy.NearLimitWarning)
            result = function(*args)
        assert bits(result.nominal) == bits(function(*values)), name
        assert result.std_dev == pytest.approx(sd, rel=1e-9, abs=1e-12), name


def test_mixed_inputs_and_exact_zero() -> None:
    """Given mixed inputs, when one is measured, then only its deviation counts."""
    name, values, devs, grad, _ = ROWS[0]
    function = getattr(energy, name)
    args: list[object] = values.copy()
    args[0] = Lin.measured(values[0], devs[0], "a")
    result = function(*args)
    assert result.std_dev == pytest.approx(abs(grad[0]) * devs[0], rel=1e-9)
    exact = function(*[Lin(v) for v in values])
    assert exact.std_dev == 0.0
    assert exact.nominal == function(*values)


def test_shared_measurement_cancels() -> None:
    """Given one measurement used in two calls, when the results are subtracted, then it cancels."""
    shared = Lin.measured(21.0, 0.0021, "s")
    one = energy.balance_point(shared, 600.0, 200.0)  # pyright: ignore[reportCallIssue]
    two = energy.balance_point(shared, 600.0, 200.0)  # pyright: ignore[reportCallIssue]
    assert (one - two).std_dev == 0.0
    other = Lin.measured(21.0, 0.0021, "o")
    assert (one - energy.balance_point(other, 600.0, 200.0)).std_dev > 0.0  # pyright: ignore[reportCallIssue]


PROTOTYPE_NAME = "_prototype"


def test_correlation_is_passed_to_native(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given correlated inputs, when called, then the matrix reaches native propagate."""
    name, values, devs, grad, _ = ROWS[0]
    function = getattr(energy, name)
    seen = []
    real_prototype = vars(_uncertain)[PROTOTYPE_NAME]  # spy on the native call

    def spy(*args: object, **kwargs: object) -> object:
        native = real_prototype(*args, **kwargs)  # pyright: ignore[reportCallIssue]

        def call(value: object, std_dev: object, corr: object, *rest: object) -> int:
            seen.append(None if corr is None else list(corr))  # pyright: ignore[reportArgumentType]
            return native(value, std_dev, corr, *rest)

        return call

    monkeypatch.setattr(_uncertain, PROTOTYPE_NAME, spy)
    shared = Lin.measured(values[0], devs[0], "x")
    twice = function(shared, shared, values[2])
    assert seen[-1] == [1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0]
    assert twice.std_dev == pytest.approx(abs(grad[0] + grad[1]) * devs[0], rel=1e-6)
    function(Corr(values[0], {"a": devs[0]}), Corr(values[1], {"b": devs[1]}), values[2])
    assert seen[-1][1] == 1.0
    function(
        Lin.measured(values[0], devs[0], "p"), Lin.measured(values[1], devs[1], "q"), values[2]
    )
    assert seen[-1] is None


def test_invalid_measurements() -> None:
    """Given bad deviations, nominals or batch elements, then the named error is raised."""
    for bad in (-1.0, math.inf, math.nan):
        with pytest.raises(energy.InvalidInputError, match="std_dev"):
            energy.balance_point(Bad(20.0, bad), 600.0, 200.0)  # pyright: ignore[reportArgumentType, reportCallIssue]
    with pytest.raises(energy.InvalidInputError):
        energy.balance_point(Bad(math.nan, 0.1), 600.0, 200.0)  # pyright: ignore[reportArgumentType, reportCallIssue]
    with pytest.raises(TypeError, match="t_set"):
        energy.balance_point(Bad("x", 0.1), 600.0, 200.0)  # pyright: ignore[reportArgumentType, reportCallIssue]
    with pytest.raises(TypeError, match="batch"):
        energy.balance_point([Lin.measured(1.0, 0.1, 0)], 600.0, 200.0)  # pyright: ignore[reportArgumentType, reportCallIssue]


def test_near_limit_warning() -> None:
    """Given an input within two deviations of a limit, then the result comes with a warning."""
    assert issubclass(energy.NearLimitWarning, UserWarning)
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        energy.hdd_mean(Lin.measured(0.0, 0.1, 0), 10.0, Lin.measured(8.0, 0.1, 1))
        assert not caught
        energy.hdd_single_sine(Lin.measured(2.0, 0.5, 0), 12.0, Lin.measured(2.5, 0.5, 1))
    assert any(issubclass(w.category, energy.NearLimitWarning) for w in caught)


def test_unavailable_raises_named_error() -> None:
    """Given an output with no finite deviation, then a single output raises NoValueError."""
    with pytest.raises(energy.NoValueError):
        energy.power_law_flow(0.1, 0.65, Lin.measured(0.0, 0.1, 0))


def test_plain_path_unchanged() -> None:
    """Given plain numbers, then the signature and result are unchanged and no attribute is read."""
    parameters = list(inspect.signature(energy.balance_point).parameters.values())
    assert [p.name for p in parameters] == ["t_set", "gains", "ua"]
    assert all(p.annotation is float for p in parameters)

    class Watch(float):
        def __getattribute__(self, key: str) -> object:
            assert key not in HIDDEN
            return super().__getattribute__(key)

    assert energy.balance_point(Watch(20.0), 500.0, 250.0) == energy.balance_point(
        20.0, 500.0, 250.0
    )
    with pytest.raises(energy.InvalidInputError):
        energy.balance_point(20.0, 500.0, -1.0)


def test_stub_overload_order() -> None:
    """Given the stubs, then the plain overload comes first for every scalar function."""
    tree = ast.parse((ROOT / "python/pyrmathenergybasic/__init__.pyi").read_text())
    seen: dict[str, list[ast.FunctionDef]] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef) and node.name in ("balance_point", "enhanced_flow"):
            seen.setdefault(node.name, []).append(node)
    assert len(seen) == 2
    for nodes in seen.values():
        assert len(nodes) == 2
        first, second = (ast.unparse(n.args) for n in nodes)
        assert "Measurement" not in first
        assert "Measurement" in second
