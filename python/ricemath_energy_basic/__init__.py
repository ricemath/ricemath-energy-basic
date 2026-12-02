"""Standard-library Python bindings for ricemath-energy-basic."""

from . import _scalar
from ._native import LIB, EnergyBasicError, InvalidInputError, LibraryNotFoundError, NoValueError

__all__ = ["EnergyBasicError", "InvalidInputError", "LibraryNotFoundError", "NoValueError"] + [
    name + suffix for name, _ in _scalar.SCALARS for suffix in ["", "_f32"]
]
__version__ = LIB.rm_energybasic_version().decode()
for _name, _parameters in _scalar.SCALARS:
    for _suffix in ["", "_f32"]:
        globals()[_name + _suffix] = getattr(_scalar, _name + _suffix)
