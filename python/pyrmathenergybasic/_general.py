"""Network, fit, hourly and degree-day-sum wrappers over the C library."""

import ctypes as ct
import enum
from collections.abc import Callable, Sequence
from dataclasses import astuple, dataclass
from inspect import Parameter, Signature
from itertools import chain

from ._native import LIB, STRUCTS, ErrorDetail, check


@dataclass(frozen=True)
class TwoNode:
    """Two-node network: capacities, then conductances."""

    c_air: float
    c_mass: float
    g_air_out: float
    g_air_mass: float
    g_mass_out: float


@dataclass(frozen=True)
class PowerLawFit:
    """Fitted coefficient, exponent and R squared in log space."""

    c: float
    n: float
    r_squared: float


class DegreeDayKind(enum.IntEnum):
    """Selector codes `RM_ENERGYBASIC_KIND_*`."""

    HEATING = 0
    COOLING = 1


class DailyMethod(enum.IntEnum):
    """Selector codes `RM_ENERGYBASIC_METHOD_*`."""

    MEAN = 0
    MET_OFFICE = 1
    SINGLE_SINE = 2


def _call(
    name: str,
    build: Callable[[type[ct.c_float] | type[ct.c_double], str], list],
    out: ct.c_float | ct.c_double | ct.Array | ct.Structure,
    *,
    single: bool,
) -> None:
    """Call one C function: `build` makes the leading arguments, `out` is the output object."""
    suffix = "_f32" if single else ""
    detail = ErrorDetail()
    arguments = build(ct.c_float if single else ct.c_double, suffix)
    native = getattr(LIB, "rm_energybasic_" + name + suffix)
    target = out if isinstance(out, ct.Array) else ct.byref(out)
    check(native(*arguments, target, ct.byref(detail)), detail)


def _net(net: TwoNode, suffix: str) -> object:
    return ct.byref(STRUCTS["two_node" + suffix](*astuple(net)))


def _array(real: type[ct.c_float] | type[ct.c_double], values: Sequence[float]) -> ct.Array:
    # At least one element: the C library rejects a null pointer even for length 0.
    return (real * max(len(values), 1))(*values)


def _pair_out(
    name: str, net: TwoNode, *rest: float, single: bool, state: Sequence[float] | None = None
) -> tuple:
    """Run a two-node function whose output is one pair."""
    real = ct.c_float if single else ct.c_double

    def build(r: type[ct.c_float] | type[ct.c_double], suffix: str) -> list:
        lead = [_net(net, suffix)]
        if state is None:
            return lead + [r(v) for v in rest]
        return [*lead, r(rest[0]), _array(r, state), *(r(v) for v in rest[1:])]

    out = (real * 2)()
    _call(name, build, out, single=single)
    return tuple(out)


def _fit(dp: Sequence[float], q: Sequence[float], *, single: bool) -> PowerLawFit:
    out = STRUCTS["fit_result" + ("_f32" if single else "")]()
    _call(
        "power_law_fit",
        lambda r, _suffix: [_array(r, dp), ct.c_size_t(len(dp)), _array(r, q), ct.c_size_t(len(q))],
        out,
        single=single,
    )
    return PowerLawFit(out.c, out.n, out.r_squared)


def _scalar_out(
    name: str,
    build: Callable[[type[ct.c_float] | type[ct.c_double], str], list],
    *,
    single: bool,
) -> float:
    out = (ct.c_float if single else ct.c_double)()
    _call(name, build, out, single=single)
    return out.value


def _hourly(name: str, temps: Sequence[float], base: float, *, single: bool) -> float:
    return _scalar_out(
        name, lambda r, _suffix: [_array(r, temps), ct.c_size_t(len(temps)), r(base)], single=single
    )


def _sum(
    days: Sequence[Sequence[float]], base: float, kind: int, method: int, *, single: bool
) -> float:
    flat = list(chain.from_iterable(days))
    return _scalar_out(
        "degree_day_sum",
        lambda r, _suffix: [
            _array(r, flat),
            ct.c_size_t(len(days)),
            r(base),
            ct.c_int32(kind),
            ct.c_int32(method),
        ],
        single=single,
    )


def two_node_steady(net: TwoNode, t_out: float, q_air: float, q_mass: float) -> tuple[float, float]:
    """Return the steady (air, mass) temperatures."""
    return _pair_out("two_node_steady", net, t_out, q_air, q_mass, single=False)


def two_node_steady_f32(
    net: TwoNode, t_out: float, q_air: float, q_mass: float
) -> tuple[float, float]:
    """Return the steady (air, mass) temperatures in f32."""
    return _pair_out("two_node_steady", net, t_out, q_air, q_mass, single=True)


def two_node_time_constants(net: TwoNode) -> tuple[float, float]:
    """Return the (long, short) time constants."""
    return _pair_out("two_node_time_constants", net, single=False)


def two_node_time_constants_f32(net: TwoNode) -> tuple[float, float]:
    """Return the (long, short) time constants in f32."""
    return _pair_out("two_node_time_constants", net, single=True)


def _make_step(*, single: bool) -> Callable[..., tuple[float, float]]:
    """Build a step wrapper with the same argument binding as its public signature."""
    signature = Signature(
        [
            Parameter(name, Parameter.POSITIONAL_OR_KEYWORD, annotation=annotation)
            for name, annotation in (
                ("net", TwoNode),
                ("dt", float),
                ("state", Sequence[float]),
                ("t_out", float),
                ("q_air", float),
                ("q_mass", float),
            )
        ],
        return_annotation=tuple[float, float],
    )

    def call(*args: object, **kwargs: object) -> tuple[float, float]:
        bound = signature.bind(*args, **kwargs).arguments
        return _pair_out(
            "two_node_step",
            bound["net"],
            bound["dt"],
            bound["t_out"],
            bound["q_air"],
            bound["q_mass"],
            state=bound["state"],
            single=single,
        )

    call.__name__ = call.__qualname__ = "two_node_step" + ("_f32" if single else "")
    call.__doc__ = "Return the (air, mass) temperatures after one exact step" + (
        " in f32." if single else "."
    )
    call.__annotations__ = {
        **{name: parameter.annotation for name, parameter in signature.parameters.items()},
        "return": signature.return_annotation,
    }
    call.__signature__ = signature
    return call


two_node_step = _make_step(single=False)
two_node_step_f32 = _make_step(single=True)


def power_law_fit(dp: Sequence[float], q: Sequence[float]) -> PowerLawFit:
    """Fit a power law to pressures and flows."""
    return _fit(dp, q, single=False)


def power_law_fit_f32(dp: Sequence[float], q: Sequence[float]) -> PowerLawFit:
    """Fit a power law to pressures and flows in f32."""
    return _fit(dp, q, single=True)


def hdd_hourly(temps: Sequence[float], base: float) -> float:
    """Return heating degree days from hourly temperatures."""
    return _hourly("hdd_hourly", temps, base, single=False)


def hdd_hourly_f32(temps: Sequence[float], base: float) -> float:
    """Return heating degree days from hourly temperatures in f32."""
    return _hourly("hdd_hourly", temps, base, single=True)


def cdd_hourly(temps: Sequence[float], base: float) -> float:
    """Return cooling degree days from hourly temperatures."""
    return _hourly("cdd_hourly", temps, base, single=False)


def cdd_hourly_f32(temps: Sequence[float], base: float) -> float:
    """Return cooling degree days from hourly temperatures in f32."""
    return _hourly("cdd_hourly", temps, base, single=True)


def degree_day_sum(
    days: Sequence[tuple[float, float]], base: float, kind: int, method: int
) -> float:
    """Return the sum of daily degree days for (t_min, t_max) pairs."""
    return _sum(days, base, kind, method, single=False)


def degree_day_sum_f32(
    days: Sequence[tuple[float, float]], base: float, kind: int, method: int
) -> float:
    """Return the sum of daily degree days for (t_min, t_max) pairs in f32."""
    return _sum(days, base, kind, method, single=True)
