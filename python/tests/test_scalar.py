"""Check scalar bindings against Rust bits, C examples, and caller-owned errors."""

import inspect
import math
import struct
from pathlib import Path

import pytest

# isort: split

import ricemath_energy_basic as energy

ROOT = Path(__file__).resolve().parents[2]

# Expected hex bits captured from one direct Rust-core run in each precision.
CASES = (
    ("hdd_monthly_erbs", (12.0, 4.0, 18.0, 30.0), 0x406E8BAF75286FD8, 0x43745D7C),
    ("cdd_monthly_erbs", (12.0, 4.0, 18.0, 30.0), 0x4050175EEA50DFB0, 0x4280BAF9),
    ("balance_point", (20.0, 500.0, 250.0), 0x4032000000000000, 0x41900000),
    ("degree_day_energy", (250.0, 1800.0, 0.85), 0x41683C0B4B4B4B4B, 0x4B41E05A),
    ("ua_from_energy", (12000000.0, 1800.0, 0.85), 0x406D838E38E38E39, 0x436C1C72),
    ("rc1_time_constant", (0.01, 2000000.0), 0x40D3880000000000, 0x469C4000),
    ("rc1_steady", (0.01, 5.0, 1000.0), 0x402E000000000000, 0x41700000),
    ("rc1_step", (0.01, 2000000.0, 3600.0, 20.0, 5.0, 1000.0), 0x40332D2557C6AC0F, 0x4199692B),
    (
        "rc1_heat_for_setpoint",
        (0.01, 2000000.0, 3600.0, 20.0, 5.0, 21.0),
        0x40A0761C07B0F890,
        0x4503B0E0,
    ),
    ("sherman_grimsrud_flow", (0.01, -20.0, 4.0, 0.05, 0.1), 0x3F9082F1EAE30D1F, 0x3C84178F),
    ("enhanced_flow", (0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6), 0x3FA806E74F8B765C, 0x3D40373B),
    ("air_changes_per_hour", (0.05, 300.0), 0x3FE3333333333333, 0x3F19999A),
    ("stack_pressure", (1.2, 9.81, 3.0, 293.15, 273.15), 0x4003467B5BCA2BE4, 0x401A33DC),
    ("wind_pressure", (1.2, -0.6, 4.0), 0xC0170A3D70A3D70A, 0xC0B851EC),
    ("power_law_flow", (0.1, 0.65, -4.0), 0xBFCF846D93326B75, 0xBE7C236D),
    ("leakage_area", (0.1, 0.65, 4.0, 1.2, 0.6), 0x3FC45825DC8DC00E, 0x3E22C12F),
    ("superpose_flows", (0.02, 0.03, 0.65, 0.5), 0x3FA753D8C027DCB8, 0x3D3A9EC6),
)


@pytest.mark.parametrize(("name", "arguments", "double", "single"), CASES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits(
    name: str, arguments: tuple[float, ...], double: int, single: int, suffix: str
) -> None:
    """Given valid inputs, when either precision runs, then its bits match Rust."""
    function = getattr(energy, name + suffix)
    packing = "<f" if suffix else "<d"
    result = function(*arguments)
    assert isinstance(result, float)
    assert int.from_bytes(struct.pack(packing, result), "little") == (single if suffix else double)
    assert (
        function(**dict(zip(inspect.signature(function).parameters, arguments, strict=True)))
        == result
    )


@pytest.mark.parametrize(
    ("name", "arguments"),
    [
        ("balance_point", (20.0, 500.0, 250.0)),
        ("enhanced_flow", (0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6)),
        ("rc1_step", (0.01, 2e6, 3600.0, 20.0, 5.0, 1500.0)),
    ],
)
def test_documented_output(name: str, arguments: tuple[float, ...]) -> None:
    """Given C example inputs, when evaluated, then 17-digit output matches the doc."""
    result = getattr(energy, name)(*arguments)
    assert f"{name} {result:.17g}" in (ROOT / "docs/c-api.md").read_text().splitlines()


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "arguments", "field", "position"),
    [
        ("balance_point", (20.0, 500.0, 0.0), "ua", 2),
        ("enhanced_flow", (-0.1, 0.65, -20.0, 4.0, 0.05, 0.1, 0.6), "c", 0),
    ],
)
def test_invalid_input(
    name: str, arguments: tuple[float, ...], field: str, position: int, suffix: str
) -> None:
    """Given invalid inputs, when called, then the C detail identifies the argument."""
    with pytest.raises(energy.InvalidInputError) as caught:
        getattr(energy, name + suffix)(*arguments)
    error = caught.value
    assert (error.code, error.position, error.name) == (1 + 256 * (position + 1), position, field)
    assert (error.status, error.status_name) == (1, "invalid_input")
    assert error.reason


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_no_value(suffix: str) -> None:
    """Given the fixture's negative sum, when superposed, then no value has no position."""
    lines = (ROOT / "tests/fixtures/values.tsv").read_text().splitlines()
    row = next(
        line.split("\t")
        for line in lines
        if line.startswith("superpose_flows\t") and "NoValue" in line
    )
    arguments = tuple(float(value) for value in row[2].split(";"))
    with pytest.raises(energy.NoValueError) as caught:
        getattr(energy, "superpose_flows" + suffix)(*arguments)
    assert (caught.value.code, caught.value.position) == (2, None)
    assert (caught.value.status, caught.value.status_name) == (2, "no_value")


@pytest.mark.parametrize(("name", "arguments", "_double", "_single"), CASES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("bad", [math.nan, math.inf, -math.inf])
def test_nonfinite(
    name: str, arguments: tuple[float, ...], _double: int, _single: int, suffix: str, bad: float
) -> None:
    """Given a nonfinite argument, when called, then its field and C position are reported."""
    function = getattr(energy, name + suffix)
    for position, parameter in enumerate(inspect.signature(function).parameters):
        values = list(arguments)
        values[position] = bad
        with pytest.raises(energy.InvalidInputError) as caught:
            function(*values)
        assert (caught.value.name, caught.value.position) == (parameter, position)
