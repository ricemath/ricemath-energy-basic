"""Standard-library Python bindings for ricemath-energy-basic."""

from . import _general, _scalar
from ._native import LIB, LibraryNotFoundError

try:
    from . import _native_pyo3 as _backend
except ImportError:
    # No compiled module (a checkout without a wheel build): the ctypes layer serves every name.
    from . import _native as _backend
    from ._general import DailyMethod, DegreeDayKind, PowerLawFit, TwoNode

    BACKEND = "ctypes"
else:
    DailyMethod = _backend.DailyMethod
    DegreeDayKind = _backend.DegreeDayKind
    PowerLawFit = _backend.PowerLawFit
    TwoNode = _backend.TwoNode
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
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "PowerLawFit",
    "TwoNode",
] + [name + suffix for name in GENERAL for suffix in ("", "_f32")]
__all__ += [name + suffix for name, _ in _scalar.SCALARS for suffix in ("", "_f32")]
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
else:
    for _name in __all__:
        if _name not in globals():
            globals()[_name] = getattr(_backend, _name)
