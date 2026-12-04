"""Check network, fit, hourly and degree-day-sum bindings against Rust bits and the C example."""

import inspect
import math
import struct
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest

# isort: split

import ricemath_energy_basic as energy

ROOT = Path(__file__).resolve().parents[2]
NET = energy.TwoNode(1e6, 2e7, 100, 500, 20)
DAYS = [(5.0, 15.0), (8.0, 22.0), (12.0, 30.0)]
TEMPS = [10.0 + (i % 12) for i in range(24)]
DP, Q = [10.0, 20.0, 30.0, 50.0], [0.4, 0.62, 0.8, 1.1]

# Expected bits: hex printed by one run of the Rust core in each precision, in the order of the
# flattened results (pairs and the fit fields expand in place).
CASES: tuple[tuple[str, Callable[[], Any], tuple[int, ...], tuple[int, ...]], ...] = (
    (
        "two_node_steady",
        lambda: (NET, 5.0, 1000.0, 200.0),
        (0x402E000000000000, 0x402E000000000000),
        (0x41700000, 0x41700000),
    ),
    (
        "two_node_time_constants",
        lambda: (NET,),
        (0x4108742997785E55, 0x40992923BFAFCDBD),
        (0x4843A14C, 0x44C9491E),
    ),
    (
        "two_node_step",
        lambda: (NET, 3600.0, (20.0, 19.0), 5.0, 1000.0, 200.0),
        (0x4032868B6E230086, 0x4032FCA9E76D78D0),
        (0x4194345C, 0x4197E54F),
    ),
    (
        "power_law_fit",
        lambda: (DP, Q),
        (0x3FB81A7D19686A02, 0x3FE41E7977D51089, 0x3FEFFFE63D12DBF5),
        (0x3DC0D3EC, 0x3F20F3CA, 0x3F7FFF30),
    ),
    ("hdd_hourly", lambda: (TEMPS, 15.5), (0x3FF8000000000000,), (0x3FC00000,)),
    ("cdd_hourly", lambda: (TEMPS, 15.5), (0x3FF8000000000000,), (0x3FC00000,)),
    ("degree_day_sum", lambda: (DAYS, 15.5, 0, 2), (0x40214E1307CC90F1,), (0x410A7098,)),
)


def flatten(value: float | tuple[float, ...] | energy.PowerLawFit) -> list[float]:
    """Return the real values of a float, a pair or a fit."""
    if isinstance(value, energy.PowerLawFit):
        return [value.c, value.n, value.r_squared]
    if isinstance(value, tuple):
        return list(value)
    return [value]


@pytest.mark.parametrize(("name", "arguments", "double", "single"), CASES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits(
    name: str,
    arguments: Callable[[], Any],
    double: tuple[int, ...],
    single: tuple[int, ...],
    suffix: str,
) -> None:
    """Given valid inputs, when either precision runs, then its bits match Rust."""
    packing = "<f" if suffix else "<d"
    values = flatten(getattr(energy, name + suffix)(*arguments()))
    bits = [int.from_bytes(struct.pack(packing, v), "little") for v in values]
    assert bits == list(single if suffix else double)


def test_documented_output() -> None:
    """Given the C example inputs, when evaluated, then 17-digit output matches the doc."""
    lines = (ROOT / "docs/c-api.md").read_text().splitlines()
    days = [(5.0, 15.0), (8.0, 22.0), (12.0, 30.0)]
    total = energy.degree_day_sum(
        days, 15.5, energy.DegreeDayKind.HEATING, energy.DailyMethod.SINGLE_SINE
    )
    assert f"degree_day_sum {total:.17g}" in lines
    fit = energy.power_law_fit(DP, Q)
    assert f"power_law_fit {fit.c:.17g} {fit.n:.17g} {fit.r_squared:.17g}" in lines
    air, mass = energy.two_node_step(NET, 3600, [20, 19], 5, 1000, 200)
    assert f"two_node_step {air:.17g} {mass:.17g}" in lines


def raised(function: Callable[..., Any], *arguments: object) -> energy.InvalidInputError:
    """Return the invalid input error that the call raises."""
    with pytest.raises(energy.InvalidInputError) as caught:
        function(*arguments)
    return caught.value


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(suffix: str) -> None:
    """Given bad inputs, when called, then code, position and name come from the C detail."""
    bad_net = energy.TwoNode(0.0, 2e7, 100, 500, 20)
    error = raised(getattr(energy, "two_node_steady" + suffix), bad_net, 5, 1000, 200)
    assert (error.code, error.position, error.name) == (257, 0, "c_air")
    assert error.reason == "must be finite and greater than 0"
    error = raised(getattr(energy, "power_law_fit" + suffix), DP[:3], Q)
    assert (error.code, error.position) == (769, 2)
    assert error.name
    error = raised(getattr(energy, "hdd_hourly" + suffix), [], 15.5)
    assert (error.code & 255, error.position) == (1, 0)
    error = raised(getattr(energy, "degree_day_sum" + suffix), DAYS, 15.5, 7, 0)
    assert (error.code, error.position, error.name) == (1025, 3, "kind")
    error = raised(getattr(energy, "degree_day_sum" + suffix), DAYS, 15.5, 0, 3)
    assert (error.code, error.position, error.name) == (1281, 4, "method")
    error = raised(getattr(energy, "degree_day_sum" + suffix), [(5.0, math.nan)], 15.5, 0, 0)
    assert (error.code, error.position) == (257, 0)
    assert error.name


def test_f32_results_exact() -> None:
    """Given f32 calls, when they return, then each value is an exact f32 value."""
    for value in flatten(energy.two_node_step_f32(NET, 3600, [20, 19], 5, 1000, 200)):
        assert struct.unpack("<f", struct.pack("<f", value))[0] == value


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_step_signature_and_keywords(suffix: str) -> None:
    """Given either step wrapper, when inspected or called by keyword, then its API is unchanged."""
    function = getattr(energy, "two_node_step" + suffix)
    signature = inspect.signature(function)
    assert signature == function.__signature__
    assert (
        inspect.getdoc(function)
        == function.__doc__
        == (
            "Return the (air, mass) temperatures after one exact step"
            + (" in f32." if suffix else ".")
        )
    )
    assert tuple(signature.parameters) == ("net", "dt", "state", "t_out", "q_air", "q_mass")
    for parameter in signature.parameters.values():
        assert parameter.kind == inspect.Parameter.POSITIONAL_OR_KEYWORD
        assert parameter.default is inspect.Parameter.empty
    assert signature.parameters["net"].annotation is energy.TwoNode
    assert signature.parameters["state"].annotation == energy.two_node_step.__annotations__["state"]
    for name in ("dt", "t_out", "q_air", "q_mass"):
        assert signature.parameters[name].annotation is float
    assert signature.return_annotation == tuple[float, float]
    assert function.__name__ == function.__qualname__ == "two_node_step" + suffix
    assert function.__module__ == "ricemath_energy_basic._general"
    assert function.__annotations__ == {
        **{name: parameter.annotation for name, parameter in signature.parameters.items()},
        "return": signature.return_annotation,
    }
    expected = function(NET, 3600.0, (20.0, 19.0), 5.0, 1000.0, 200.0)
    assert (
        function(q_mass=200.0, q_air=1000.0, t_out=5.0, state=(20.0, 19.0), dt=3600.0, net=NET)
        == expected
    )
    assert function(NET, 3600.0, (20.0, 19.0), q_mass=200.0, t_out=5.0, q_air=1000.0) == expected


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("arguments", "keywords"),
    [
        ((), {}),
        ((NET, 3600.0, (20.0, 19.0), 5.0, 1000.0), {}),
        ((NET, 3600.0, (20.0, 19.0), 5.0, 1000.0, 200.0, 0.0), {}),
        ((NET, 3600.0, (20.0, 19.0), 5.0, 1000.0, 200.0), {"net": NET}),
        ((NET, 3600.0, (20.0, 19.0), 5.0, 1000.0, 200.0), {"unknown": 0.0}),
    ],
)
def test_step_argument_errors(suffix: str, arguments: tuple, keywords: dict) -> None:
    """Given invalid argument binding, when called, then raise TypeError."""
    with pytest.raises(TypeError):
        getattr(energy, "two_node_step" + suffix)(*arguments, **keywords)
