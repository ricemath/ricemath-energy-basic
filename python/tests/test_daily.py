"""Check daily wrappers against native bits, documented output, and error details."""

import inspect
import math
import struct
from pathlib import Path

import pytest

# isort: split

import ricemath_energy_basic as energy
from ricemath_energy_basic._scalar import DAILY

ROOT = Path(__file__).resolve().parents[2]


def test_documented_output() -> None:
    """Given example inputs, results and the invalid range match the C document."""
    document = (ROOT / "docs/c-api.md").read_text()
    for name, precision in [
        ("hdd_met_office", 17),
        ("hdd_single_sine", 17),
        ("hdd_single_sine_f32", 9),
    ]:
        value = getattr(energy, name)(5.0, 20.0, 15.5)
        assert f"{name} {value:.{precision}g}" in document.splitlines()
    with pytest.raises(energy.InvalidInputError) as caught:
        energy.hdd_mean(10.0, 5.0, 18.0)
    error = caught.value
    assert (error.code, error.position, error.name) == (513, 1, "t_max")
    assert (error.status, error.status_name) == (1, "invalid_input")
    assert f"field=t_max reason={error.reason}" in document


@pytest.mark.parametrize("name", [name + suffix for name, _ in DAILY for suffix in ("", "_f32")])
@pytest.mark.parametrize("bad", [math.nan, math.inf, -math.inf])
def test_nonfinite(name: str, bad: float) -> None:
    """Given nonfinite inputs, report the first bad parameter with its C position."""
    function = getattr(energy, name)
    parameters = list(inspect.signature(function).parameters)
    values = dict.fromkeys(parameters, 15.0)
    values.update(t_min=5.0, t_max=25.0)
    for position, parameter in enumerate(parameters):
        arguments = values | {parameter: bad}
        with pytest.raises(energy.InvalidInputError) as caught:
            function(**arguments)
        assert caught.value.name == parameter
        assert caught.value.position == position
        assert caught.value.code == 1 + 256 * (position + 1)
        assert "finite" in caught.value.reason


# Expected hex bits were captured from one direct Rust-core run in each precision.
@pytest.mark.parametrize(
    ("name", "double", "single"),
    [
        ("hdd_mean", 0x3FE0000000000000, 0x3F000000),
        ("cdd_mean", 0x0, 0x0),
        ("hdd_met_office", 0x4007000000000000, 0x40380000),
        ("cdd_met_office", 0x4003000000000000, 0x40180000),
        ("hdd_single_sine", 0x400B7F230BF29DBA, 0x405BF917),
        ("cdd_single_sine", 0x40077F230BF29DBA, 0x403BF918),
        ("hdd_double_sine", 0x4006A555597B62FD, 0x40352AAA),
        ("cdd_double_sine", 0x4008A555597B62FD, 0x40452AAA),
        ("cdd_single_sine_horizontal", 0x3FFD8DB98551C96E, 0x3FEC6DCD),
        ("cdd_single_sine_vertical", 0x3FD636E6154725B8, 0x3EB1B734),
        ("cdd_double_sine_horizontal", 0x3FFF1080113BCB91, 0x3FF88402),
        ("cdd_double_sine_vertical", 0x3FD7B5DD4B8DCBC6, 0x3EBDAEEE),
    ],
)
@pytest.mark.parametrize(("suffix", "packing"), [("", "<d"), ("_f32", "<f")])
def test_core_bits(name: str, double: int, single: int, suffix: str, packing: str) -> None:
    """Given valid inputs, both wrapper precisions return the exact Rust core bits."""
    function = getattr(energy, name + suffix)
    values = {"t_min": 5.0, "t_max": 25.0, "t_min_next": 8.0, "base": 15.5, "upper": 20.0}
    arguments = [values[p] for p in inspect.signature(function).parameters]
    result = function(*arguments)
    assert isinstance(result, float)
    assert int.from_bytes(struct.pack(packing, result), "little") == (single if suffix else double)
    if suffix:
        assert struct.unpack("<f", struct.pack("<f", result))[0] == result
