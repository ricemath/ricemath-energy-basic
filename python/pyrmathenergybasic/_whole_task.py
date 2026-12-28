"""Heating energy of a building for a year in one call, over the C library."""

import ctypes as ct
from collections.abc import Sequence
from dataclasses import dataclass

from ._general import _array, _call
from ._native import LIB, ErrorDetail


@dataclass(frozen=True)
class HeatingYear:
    """Heating of one building for one year.

    Temperatures are in degC, degree days in K d, energy and heat in kWh, power in W. The
    two tuples have 12 values and start with January.

    Example:
        >>> y = heating_energy_year(
        ...     mean_temperatures=[5.0] * 12, daily_sigmas=[2.0] * 12, leap_year=True,
        ...     t_set=20.0, gains=0.0, ua=150.0, efficiency=3.0)
        >>> y.base_temperature
        20.0

    """

    base_temperature: float
    degree_days: tuple[float, ...]
    degree_days_year: float
    energy_kwh_months: tuple[float, ...]
    energy_kwh_year: float
    heat_kwh_year: float
    mean_power_w: float


@dataclass(frozen=True)
class HeatingDegreeDays:
    """Heat that the building needs and energy that the heating system uses, in kWh.

    Example:
        >>> heating_energy_from_degree_days(2000.0, 200.0, 0.8).energy_kwh
        12000.0

    """

    heat_kwh: float
    energy_kwh: float


def _year_type(real: type[ct.c_double] | type[ct.c_float]) -> type[ct.Structure]:
    fields = [("base_temperature", real), ("degree_days", real * 12), ("degree_days_year", real)]
    fields += [("energy_kwh_months", real * 12), ("energy_kwh_year", real)]
    fields += [("heat_kwh_year", real), ("mean_power_w", real)]
    return type("HeatingYearStruct", (ct.Structure,), {"_fields_": fields})


def _pair_type(real: type[ct.c_double] | type[ct.c_float]) -> type[ct.Structure]:
    fields = [("heat_kwh", real), ("energy_kwh", real)]
    return type("HeatingDegreeDaysStruct", (ct.Structure,), {"_fields_": fields})


_TYPES = {
    single: (_year_type(real), _pair_type(real))
    for single, real in ((False, ct.c_double), (True, ct.c_float))
}


def _declare(name: str, *, single: bool) -> None:
    real = ct.c_float if single else ct.c_double
    year, pair = _TYPES[single]
    native = getattr(LIB, "rm_energybasic_" + name + ("_f32" if single else ""))
    if name == "heating_energy_year":
        pointer = ct.POINTER(real)
        types = [pointer, ct.c_size_t, pointer, ct.c_size_t, ct.c_int32, real, real, real, real]
        types.append(ct.POINTER(year))
    else:
        types = [real, real, real, ct.POINTER(pair)]
    for attribute, value in (
        ("argtypes", [*types, ct.POINTER(ErrorDetail)]),
        ("restype", ct.c_int32),
    ):
        setattr(native, attribute, value)


for _single in (False, True):
    for _name in ("heating_energy_year", "heating_energy_from_degree_days"):
        _declare(_name, single=_single)


def _year(  # noqa: PLR0913, PLR0917 -- private helper; mirrors the public positional order
    mean_temperatures: Sequence[float],
    daily_sigmas: Sequence[float],
    leap_year: bool,  # noqa: FBT001 -- public positional signature stays unchanged
    t_set: float,
    gains: float,
    ua: float,
    efficiency: float,
    *,
    single: bool,
) -> HeatingYear:
    real = ct.c_float if single else ct.c_double
    means, sigmas = list(mean_temperatures), list(daily_sigmas)
    out = _TYPES[single][0]()

    def build(_real: type, _suffix: str) -> list:
        return [
            _array(real, means), ct.c_size_t(len(means)),
            _array(real, sigmas), ct.c_size_t(len(sigmas)),
            ct.c_int32(1 if leap_year else 0), real(t_set), real(gains), real(ua),
            real(efficiency),
        ]  # fmt: skip

    _call("heating_energy_year", build, out, single=single)
    return HeatingYear(
        out.base_temperature, tuple(out.degree_days), out.degree_days_year,
        tuple(out.energy_kwh_months), out.energy_kwh_year, out.heat_kwh_year, out.mean_power_w,
    )  # fmt: skip


def _degree_days(
    degree_days_year: float, ua: float, efficiency: float, *, single: bool
) -> HeatingDegreeDays:
    real = ct.c_float if single else ct.c_double
    out = _TYPES[single][1]()
    values = [degree_days_year, ua, efficiency]
    _call(
        "heating_energy_from_degree_days", lambda _r, _s: [real(v) for v in values], out,
        single=single,
    )  # fmt: skip
    return HeatingDegreeDays(out.heat_kwh, out.energy_kwh)


def heating_energy_year(  # noqa: PLR0913, PLR0917 -- public signature stays unchanged
    mean_temperatures: Sequence[float],
    daily_sigmas: Sequence[float],
    leap_year: bool,  # noqa: FBT001 -- public positional signature stays unchanged
    t_set: float,
    gains: float,
    ua: float,
    efficiency: float,
) -> HeatingYear:
    """Tell the heating energy of a building for a year from 12 monthly mean temperatures.

    Inputs: monthly means in degC (January first), the 12 sigmas of the daily means in K,
    `leap_year`, wanted indoor `t_set` in degC, `gains` in W, `ua` in W/K, `efficiency` as a
    fraction. Plain numbers only: a caller with measured inputs uses `degree_day_energy_u`,
    `balance_point_u` and `hdd_monthly_erbs_u`. Raises InvalidInputError that names the argument.
    Calls rm_energybasic_heating_energy_year.
    """
    return _year(
        mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency, single=False
    )


def heating_energy_year_f32(  # noqa: PLR0913, PLR0917 -- public signature stays unchanged
    mean_temperatures: Sequence[float],
    daily_sigmas: Sequence[float],
    leap_year: bool,  # noqa: FBT001 -- public positional signature stays unchanged
    t_set: float,
    gains: float,
    ua: float,
    efficiency: float,
) -> HeatingYear:
    """Single-precision form of `heating_energy_year`.

    Calls rm_energybasic_heating_energy_year_f32.
    """
    args = (mean_temperatures, daily_sigmas, leap_year, t_set, gains, ua, efficiency)
    return _year(*args, single=True)


def heating_energy_from_degree_days(
    degree_days_year: float, ua: float, efficiency: float
) -> HeatingDegreeDays:
    """Tell the heat and the energy of a year from its degree days (K d), `ua` and `efficiency`.

    Calls rm_energybasic_heating_energy_from_degree_days.
    """
    return _degree_days(degree_days_year, ua, efficiency, single=False)


def heating_energy_from_degree_days_f32(
    degree_days_year: float, ua: float, efficiency: float
) -> HeatingDegreeDays:
    """Single-precision form of `heating_energy_from_degree_days`.

    Calls rm_energybasic_heating_energy_from_degree_days_f32.
    """
    return _degree_days(degree_days_year, ua, efficiency, single=True)


NAMES = [
    function.__name__
    for function in (
        heating_energy_year,
        heating_energy_year_f32,
        heating_energy_from_degree_days,
        heating_energy_from_degree_days_f32,
    )
]
