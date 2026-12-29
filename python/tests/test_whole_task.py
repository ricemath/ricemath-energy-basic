"""Given/When/Then: heating energy of a year in Python.

It agrees with the rows of tests/data/whole_task.tsv, raises an error that names the argument,
and has a frozen record.
"""

import dataclasses
import inspect
import math
from pathlib import Path

import pytest

# isort: split

import pyrmathenergybasic as rm

DATA = Path(__file__).resolve().parents[2] / "tests/data/whole_task.tsv"
BOILER = {
    "mean_temperatures": [0.5, 1.5, 5, 9, 14, 17, 19, 18.5, 14.5, 9.5, 4.5, 1.5],
    "daily_sigmas": [3.0] * 12,
    "leap_year": False,
    "t_set": 20.0,
    "gains": 500.0,
    "ua": 200.0,
    "efficiency": 0.9,
}
PUMP = {
    "mean_temperatures": [5.0] * 12,
    "daily_sigmas": [2.0] * 12,
    "leap_year": True,
    "t_set": 20.0,
    "gains": 0.0,
    "ua": 150.0,
    "efficiency": 3.0,
}


def reference(case: str, field: str) -> float:
    """Read one reference value made by the oracle generator."""
    for line in DATA.read_text().splitlines():
        row = line.split("\t")
        if len(row) == 4 and row[:3] == ["heating_energy_year", case, field]:
            return float(row[3])
    raise KeyError(field)


@pytest.mark.parametrize(("case", "inputs"), [("house_boiler", BOILER), ("heat_pump_leap", PUMP)])
def test_year_agrees_with_reference(case: str, inputs: dict) -> None:
    """Given a worked example, when the year is called, then each field agrees to 1e-9."""
    y = rm.heating_energy_year(**inputs)
    for field in ("base_temperature", "degree_days_year", "energy_kwh_year", "heat_kwh_year"):
        assert math.isclose(getattr(y, field), reference(case, field), rel_tol=1e-9)
    for i in range(12):
        assert math.isclose(y.degree_days[i], reference(case, f"degree_days_{i + 1}"), rel_tol=1e-9)
        want = reference(case, f"energy_kwh_months_{i + 1}")
        assert math.isclose(y.energy_kwh_months[i], want, rel_tol=1e-9)
    single = rm.heating_energy_year_f32(**inputs)
    assert math.isclose(single.energy_kwh_year, y.energy_kwh_year, rel_tol=1e-5)


def test_from_degree_days_and_frozen_record() -> None:
    """Given degree days, when called, then heat and energy are plain numbers in a frozen record."""
    r = rm.heating_energy_from_degree_days(2000.0, 200.0, 0.8)
    assert (r.heat_kwh, r.energy_kwh) == (9600.0, 12000.0)
    with pytest.raises(dataclasses.FrozenInstanceError):
        r.heat_kwh = 1.0  # type: ignore[misc]
    assert rm.heating_energy_from_degree_days_f32(2000.0, 200.0, 0.8).energy_kwh == 12000.0


@pytest.mark.parametrize(
    ("change", "name"),
    [
        ({"ua": 0.0}, "ua"),
        ({"t_set": math.nan}, "t_set"),
        ({"efficiency": math.inf}, "efficiency"),
        ({"mean_temperatures": [1.0]}, "mean_temperatures_len"),
        ({"daily_sigmas": [0.0] * 12}, "daily_sigmas"),
    ],
)
def test_bad_input_names_the_argument(change: dict, name: str) -> None:
    """Given a bad input, when called, then the error names the argument."""
    with pytest.raises(rm.InvalidInputError) as caught:
        rm.heating_energy_year(**(BOILER | change))
    assert caught.value.name == name
    with pytest.raises(rm.InvalidInputError) as again:
        rm.heating_energy_from_degree_days(math.nan, 1.0, 1.0)
    assert again.value.name == "degree_days_year"


@pytest.mark.parametrize("suffix", ["", "_f32"], ids=["f64", "f32"])
def test_year_public_signature_and_call_styles(suffix: str) -> None:
    """Given either precision, calls keep the public signature and argument binding."""
    function = getattr(rm, "heating_energy_year" + suffix)
    signature = inspect.signature(function)
    assert list(signature.parameters) == list(BOILER)
    assert signature.return_annotation is rm.HeatingYear
    for name, parameter in signature.parameters.items():
        assert parameter.kind is inspect.Parameter.POSITIONAL_OR_KEYWORD
        assert parameter.default is inspect.Parameter.empty
        assert parameter.annotation == function.__annotations__[name]
    assert function.__annotations__["leap_year"] is bool
    assert function.__name__ == function.__qualname__ == "heating_energy_year" + suffix
    assert function.__doc__
    values = tuple(BOILER.values())
    expected = function(**BOILER)
    assert function(*values) == expected
    assert function(*values[:3], **dict(list(BOILER.items())[3:])) == expected
    for args, kwargs in (
        (values[:-1], {}),
        ((*values, 1.0), {}),
        (values, {"ua": 200.0}),
        ((), BOILER | {"unknown": 1.0}),
    ):
        with pytest.raises(TypeError):
            function(*args, **kwargs)
