"""Scalar wrappers built from one parameter table."""

import ctypes as ct
import importlib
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

SCALARS = [
    *DAILY,
    ("hdd_monthly_erbs", "t_mean sigma base days"),
    ("cdd_monthly_erbs", "t_mean sigma base days"),
    ("balance_point", "t_set gains ua"),
    ("degree_day_energy", "ua degree_days efficiency"),
    ("ua_from_energy", "energy degree_days efficiency"),
    ("rc1_time_constant", "r c"),
    ("rc1_steady", "r t_out q"),
    ("rc1_step", "r c dt t0 t_out q"),
    ("rc1_heat_for_setpoint", "r c dt t0 t_out t_set"),
    ("sherman_grimsrud_flow", "ela dt wind c_stack c_wind"),
    ("enhanced_flow", "c n dt wind c_stack c_wind shelter"),
    ("air_changes_per_hour", "flow volume"),
    ("stack_pressure", "rho_out g height t_in t_out"),
    ("wind_pressure", "rho cp speed"),
    ("power_law_flow", "c n dp"),
    ("leakage_area", "c n dp_ref rho cd"),
    ("superpose_flows", "q_stack q_wind n b"),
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
    names = parameters.split()
    real = ct.c_float if single else ct.c_double
    native = getattr(LIB, "rm_energybasic_" + name)

    def call(*args: float, **kwargs: float) -> float:
        bound = signature.bind(*args, **kwargs)
        output, detail = real(), ErrorDetail()
        try:
            code = native(*bound.arguments.values(), ct.byref(output), ct.byref(detail))
        except ct.ArgumentError:
            # Only now look for nominal and std_dev; a plain call never gets here.
            # The module loads on first use; plain calls skip it.
            uncertain = importlib.import_module("._uncertain", __package__)
            result = uncertain.propagate(name, names, bound.arguments, single=single)
            if result is None:
                raise
            return result  # pyright: ignore[reportReturnType]
        check(code, detail)
        return output.value

    call.__name__ = call.__qualname__ = name
    call.__doc__ = f"Return the result of rm_energybasic_{name}."
    call.__signature__ = signature
    return call


for _name, _parameters in SCALARS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = make(_name + _suffix, _parameters, single=bool(_suffix))
