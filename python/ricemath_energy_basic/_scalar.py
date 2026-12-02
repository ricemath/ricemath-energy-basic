"""Daily scalar wrappers built from one parameter table."""

import ctypes as ct
from collections.abc import Callable
from inspect import Parameter, Signature

from ._native import LIB, ErrorDetail, check

DAILY = [
    ("hdd_mean", "t_min t_max base"),
    ("cdd_mean", "t_min t_max base"),
    ("hdd_met_office", "t_min t_max base"),
    ("cdd_met_office", "t_min t_max base"),
    ("hdd_single_sine", "t_min t_max base"),
    ("cdd_single_sine", "t_min t_max base"),
    ("hdd_double_sine", "t_min t_max t_min_next base"),
    ("cdd_double_sine", "t_min t_max t_min_next base"),
    ("cdd_single_sine_horizontal", "t_min t_max base upper"),
    ("cdd_single_sine_vertical", "t_min t_max base upper"),
    ("cdd_double_sine_horizontal", "t_min t_max t_min_next base upper"),
    ("cdd_double_sine_vertical", "t_min t_max t_min_next base upper"),
]


def make(name: str, parameters: str, *, single: bool) -> Callable[..., float]:
    """Build a named scalar function with positional and keyword argument checking."""
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for p in parameters.split()
        ],
        return_annotation=float,
    )
    real = ct.c_float if single else ct.c_double
    native = getattr(LIB, "rm_energybasic_" + name)

    def call(*args: float, **kwargs: float) -> float:
        bound = signature.bind(*args, **kwargs)
        output, detail = real(), ErrorDetail()
        check(native(*bound.arguments.values(), ct.byref(output), ct.byref(detail)), detail)
        return output.value

    call.__name__ = call.__qualname__ = name
    call.__doc__ = f"Return the result of rm_energybasic_{name}."
    call.__signature__ = signature
    return call


for _name, _parameters in DAILY:
    for _suffix in ["", "_f32"]:
        globals()[_name + _suffix] = make(_name + _suffix, _parameters, single=bool(_suffix))
