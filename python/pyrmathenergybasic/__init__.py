"""Standard-library Python bindings for ricemath-energy-basic."""

from . import _building, _general, _scalar
from ._native import LIB, LibraryNotFoundError
from ._uncertain import NearLimitWarning

try:
    from . import _native_pyo3 as _backend
except ImportError:
    # No compiled module (a checkout without a wheel build): the ctypes layer serves every name.
    from . import _native as _backend
    from ._building import FiveRoneC, FiveRoneCInput, FiveRoneCState, RcNetwork
    from ._general import DailyMethod, DegreeDayKind, PowerLawFit, TwoNode
    from ._whole_task import (
        HeatingDegreeDays,
        HeatingYear,
        heating_energy_from_degree_days,
        heating_energy_from_degree_days_f32,
        heating_energy_year,
        heating_energy_year_f32,
    )

    BACKEND = "ctypes"
else:
    DailyMethod = _backend.DailyMethod
    DegreeDayKind = _backend.DegreeDayKind
    PowerLawFit = _backend.PowerLawFit
    TwoNode = _backend.TwoNode
    FiveRoneC = _backend.FiveRoneC
    FiveRoneCInput = _backend.FiveRoneCInput
    FiveRoneCState = _backend.FiveRoneCState
    RcNetwork = _backend.RcNetwork
    HeatingYear = _backend.HeatingYear
    HeatingDegreeDays = _backend.HeatingDegreeDays
    heating_energy_from_degree_days = _backend.heating_energy_from_degree_days
    heating_energy_from_degree_days_f32 = _backend.heating_energy_from_degree_days_f32
    heating_energy_year = _backend.heating_energy_year
    heating_energy_year_f32 = _backend.heating_energy_year_f32
    BACKEND = "pyo3"
EnergyBasicError = _backend.EnergyBasicError
InvalidInputError = _backend.InvalidInputError
NoValueError = _backend.NoValueError

GENERAL = [
    "two_node_steady",
    "two_node_time_constants",
    "two_node_step",
    "power_law_fit",
    "hdd_hourly",
    "cdd_hourly",
    "degree_day_sum",
]
# Pyright cannot follow the generated names; tests/test_package.py checks them against the stub.
__all__ = [  # pyright: ignore[reportUnsupportedDunderAll]
    "DailyMethod",
    "DegreeDayKind",
    "EnergyBasicError",
    "FiveRoneC",
    "FiveRoneCInput",
    "FiveRoneCState",
    "HeatingDegreeDays",
    "HeatingYear",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoValueError",
    "PowerLawFit",
    "RcNetwork",
    "TwoNode",
] + [name + suffix for name in GENERAL for suffix in ("", "_f32")]
__all__ += [name + suffix for name, _ in _scalar.SCALARS for suffix in ("", "_f32")]
__all__ += [
    "heating_energy_from_degree_days",
    "heating_energy_from_degree_days_f32",
    "heating_energy_year",
    "heating_energy_year_f32",
]
__all__ += [f[0] + suffix for f in _building.FUNCTIONS for suffix in ("", "_f32")]
__version__ = LIB.rm_energybasic_version().decode()
if BACKEND == "ctypes":
    for _name in GENERAL:
        for _suffix in ("", "_f32"):
            _function = getattr(_general, _name + _suffix)
            _function.__doc__ = f"{_function.__doc__} Calls rm_energybasic_{_name + _suffix}."
            globals()[_name + _suffix] = _function
    for _name, _parameters in _scalar.SCALARS:
        for _suffix in ("", "_f32"):
            globals()[_name + _suffix] = getattr(_scalar, _name + _suffix)
    for _name, *_ in _building.FUNCTIONS:
        for _suffix in ("", "_f32"):
            _function = getattr(_building, _name + _suffix)
            _function.__doc__ = f"{_function.__doc__} Calls rm_energybasic_{_name + _suffix}."
            globals()[_name + _suffix] = _function
else:
    for _name in __all__:
        if _name not in globals():
            globals()[_name] = getattr(_backend, _name)

from ._number_forms import _install

_install(globals())
