"""Network, fit, hourly and degree-day-sum wrappers over the C library."""

import ctypes as ct
import enum
from collections.abc import Callable, Sequence
from typing import Any
from dataclasses import astuple, dataclass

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


def _call(name: str, single: bool, build: Callable[[Any, str], list], out: Any) -> Any:
    """Call one C function: `build` makes the leading arguments, `out` is the output object."""
    suffix = "_f32" if single else ""
    detail = ErrorDetail()
    arguments = build(ct.c_float if single else ct.c_double, suffix)
    native = getattr(LIB, "rm_energybasic_" + name + suffix)
    target = out if isinstance(out, ct.Array) else ct.byref(out)
    check(native(*arguments, target, ct.byref(detail)), detail)
    return out


def _net(net: TwoNode, suffix: str) -> Any:
    return ct.byref(STRUCTS["two_node" + suffix](*astuple(net)))


def _array(real: Any, values: Sequence[float]) -> Any:
    # At least one element: the C library rejects a null pointer even for length 0.
    return (real * max(len(values), 1))(*values)


def _pair_out(name: str, net: TwoNode, single: bool, *rest: float, state: Sequence[float] | None = None) -> tuple:
    """Run a two-node function whose output is one pair."""
    real = ct.c_float if single else ct.c_double

    def build(r: Any, suffix: str) -> list:
        lead = [_net(net, suffix)]
        if state is None:
            return lead + [r(v) for v in rest]
        return [*lead, r(rest[0]), _array(r, state), *(r(v) for v in rest[1:])]

    return tuple(_call(name, single, build, (real * 2)()))


def _fit(dp: Sequence[float], q: Sequence[float], single: bool) -> PowerLawFit:
    out = _call(
        "power_law_fit",
        single,
        lambda r, _suffix: [_array(r, dp), ct.c_size_t(len(dp)), _array(r, q), ct.c_size_t(len(q))],
        STRUCTS["fit_result" + ("_f32" if single else "")](),
    )
    return PowerLawFit(out.c, out.n, out.r_squared)


def _scalar_out(name: str, single: bool, build: Callable[[Any, str], list]) -> float:
    return _call(name, single, build, (ct.c_float if single else ct.c_double)()).value


def _hourly(name: str, temps: Sequence[float], base: float, single: bool) -> float:
    return _scalar_out(
        name,
        single,
        lambda r, _suffix: [_array(r, temps), ct.c_size_t(len(temps)), r(base)],
    )


def _sum(
    days: Sequence[Sequence[float]], base: float, kind: int, method: int, single: bool
) -> float:
    flat = [x for pair in days for x in pair]
    return _scalar_out(
        "degree_day_sum",
        single,
        lambda r, _suffix: [
            _array(r, flat),
            ct.c_size_t(len(days)),
            r(base),
            ct.c_int32(kind),
            ct.c_int32(method),
        ],
    )


def two_node_steady(net: TwoNode, t_out: float, q_air: float, q_mass: float) -> tuple[float, float]:
    """Return the steady (air, mass) temperatures."""
    return _pair_out("two_node_steady", net, False, t_out, q_air, q_mass)


def two_node_steady_f32(
    net: TwoNode, t_out: float, q_air: float, q_mass: float
) -> tuple[float, float]:
    """Return the steady (air, mass) temperatures in f32."""
    return _pair_out("two_node_steady", net, True, t_out, q_air, q_mass)


def two_node_time_constants(net: TwoNode) -> tuple[float, float]:
    """Return the (long, short) time constants."""
    return _pair_out("two_node_time_constants", net, False)


def two_node_time_constants_f32(net: TwoNode) -> tuple[float, float]:
    """Return the (long, short) time constants in f32."""
    return _pair_out("two_node_time_constants", net, True)


def two_node_step(
    net: TwoNode, dt: float, state: Sequence[float], t_out: float, q_air: float, q_mass: float
) -> tuple[float, float]:
    """Return the (air, mass) temperatures after one exact step."""
    return _pair_out("two_node_step", net, False, dt, t_out, q_air, q_mass, state=state)


def two_node_step_f32(
    net: TwoNode, dt: float, state: Sequence[float], t_out: float, q_air: float, q_mass: float
) -> tuple[float, float]:
    """Return the (air, mass) temperatures after one exact step in f32."""
    return _pair_out("two_node_step", net, True, dt, t_out, q_air, q_mass, state=state)


def power_law_fit(dp: Sequence[float], q: Sequence[float]) -> PowerLawFit:
    """Fit a power law to pressures and flows."""
    return _fit(dp, q, False)


def power_law_fit_f32(dp: Sequence[float], q: Sequence[float]) -> PowerLawFit:
    """Fit a power law to pressures and flows in f32."""
    return _fit(dp, q, True)


def hdd_hourly(temps: Sequence[float], base: float) -> float:
    """Return heating degree days from hourly temperatures."""
    return _hourly("hdd_hourly", temps, base, False)


def hdd_hourly_f32(temps: Sequence[float], base: float) -> float:
    """Return heating degree days from hourly temperatures in f32."""
    return _hourly("hdd_hourly", temps, base, True)


def cdd_hourly(temps: Sequence[float], base: float) -> float:
    """Return cooling degree days from hourly temperatures."""
    return _hourly("cdd_hourly", temps, base, False)


def cdd_hourly_f32(temps: Sequence[float], base: float) -> float:
    """Return cooling degree days from hourly temperatures in f32."""
    return _hourly("cdd_hourly", temps, base, True)


def degree_day_sum(
    days: Sequence[tuple[float, float]], base: float, kind: int, method: int
) -> float:
    """Return the sum of daily degree days for (t_min, t_max) pairs."""
    return _sum(days, base, kind, method, False)


def degree_day_sum_f32(
    days: Sequence[tuple[float, float]], base: float, kind: int, method: int
) -> float:
    """Return the sum of daily degree days for (t_min, t_max) pairs in f32."""
    return _sum(days, base, kind, method, True)
