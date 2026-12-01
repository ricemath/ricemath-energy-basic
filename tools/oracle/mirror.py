"""A float64 and float32 mirror (numpy scalars) of the methods of the crate and the stub docs.

Each function follows the operation order of its Rust module doc, in the type of the file
(np.float64 or np.float32; numpy keeps the type of a scalar in every operation). The
generator uses the error of the mirror against the oracle to set the tolerance factor k of
each fixture row. The mirror is not code under test and the crate does not use it. numpy uses
the C library of the host for exp, log, asin and pow; the crate uses libm; the factor 4 of
the generator covers the difference.
"""

from __future__ import annotations

import math
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable


class MirrorNoValueError(Exception):
    """The method gives no value (the crate returns NoValue)."""


def fin(v: np.floating) -> np.floating:
    """Return v when it is finite, else raise MirrorNoValueError."""
    if not np.isfinite(v):
        msg = "not finite"
        raise MirrorNoValueError(msg)
    return v


def ppart(v: np.floating) -> np.floating:
    """Return v when it is greater than 0, else 0 of its type."""
    return v if v > 0 else type(v)(0)


def mean(tn: np.floating, tx: np.floating) -> np.floating:
    """Return 0.5 t_min + 0.5 t_max."""
    h = type(tn)(0.5)
    return h * tn + h * tx


def met_hdd(tn: np.floating, tx: np.floating, b: np.floating) -> np.floating:
    """Return the Met Office heating degree days."""
    t = type(tn)
    m = mean(tn, tx)
    if tx <= b:
        return b - m
    if m <= b:
        return t(0.5) * (b - tn) - t(0.25) * (tx - b)
    if tn < b:
        return t(0.25) * (b - tn)
    return t(0)


def met_cdd(tn: np.floating, tx: np.floating, b: np.floating) -> np.floating:
    """Return the Met Office cooling degree days."""
    t = type(tn)
    m = mean(tn, tx)
    if tn >= b:
        return m - b
    if m >= b:
        return t(0.5) * (tx - b) - t(0.25) * (b - tn)
    if tx > b:
        return t(0.25) * (tx - b)
    return t(0)


def sine(tn: np.floating, tx: np.floating, b: np.floating, *, heating: bool) -> np.floating:
    """Return the single sine degree days in the order of the stub doc."""
    t = type(tn)
    m = mean(tn, tx)
    amp = t(0.5) * tx - t(0.5) * tn
    if heating:
        if b >= tx:
            return b - m
        if b <= tn:
            return t(0)
    else:
        if b <= tn:
            return m - b
        if b >= tx:
            return t(0)
    s = (b - m) / amp
    th = np.arcsin(s)
    cs = np.sqrt((t(1) - s) * (t(1) + s))
    pi = t(math.pi)
    half_pi = pi * t(0.5)
    if heating:
        return ((b - m) * (half_pi + th) + amp * cs) / pi
    return ((m - b) * (half_pi - th) + amp * cs) / pi


def daily(kind: str, method: str, tn: np.floating, tx: np.floating,
          b: np.floating) -> np.floating:
    """Return the degree days of one day by a method."""
    heating = kind == "heating"
    if method == "mean":
        m = mean(tn, tx)
        return ppart(b - m) if heating else ppart(m - b)
    if method == "met_office":
        return met_hdd(tn, tx, b) if heating else met_cdd(tn, tx, b)
    return sine(tn, tx, b, heating=heating)


def series_sum(variant: str, a: list, lst: list) -> np.floating:
    """Return the left-to-right sum of the daily degree days."""
    kind, method = variant.split("/")
    acc = type(a[0])(0)
    days = lst[0]
    for tn, tx in zip(days[0::2], days[1::2], strict=True):
        acc = acc + fin(daily(kind, method, tn, tx, a[0]))
    return acc


def hourly(lst: list, b: np.floating, *, heating: bool) -> np.floating:
    """Return the left-to-right sum of the positive parts over 24."""
    t = type(b)
    acc = t(0)
    for v in lst[0]:
        d = b - v if heating else v - b
        if d > 0:
            acc = acc + d
    return acc / t(24)


def erbs(a: list, *, heating: bool) -> np.floating:
    """Return the monthly degree days of Erbs in the stable form of the stub doc."""
    tm, sig, b, n = a
    t = type(tm)
    rn = np.sqrt(n)
    h = (b - tm if heating else tm - b) / (sig * rn)
    two_a = t(3.396)
    x = np.log1p(np.exp(-(t(2) * t(1.698)) * np.abs(h))) / two_a
    br = h + x if h > 0 else x
    return sig * n * rn * br


def nbad(n: np.floating) -> bool:
    """Return True when the exponent n is outside (0, 1] (an input error, not a mirror case)."""
    return not 0 < n <= 1


def pw(x: np.floating, e: np.floating) -> np.floating:
    """Return pow(x, e) in the type of x."""
    return np.power(x, e)


def enhanced(a: list) -> np.floating:
    """Return the enhanced infiltration model."""
    c, n, dt, u, cs, cw, sh = a
    t = type(c)
    qs = c * cs * pw(np.abs(dt), n)
    qw = c * cw * pw(sh * u, t(2) * n)
    return np.sqrt(qs * qs + qw * qw)


def superpose(a: list) -> np.floating:
    """Return the superposition of the stack and the wind flow."""
    qs, qw, n, b = a
    t = type(qs)
    inv = t(1) / n
    inner = pw(qs, inv) + pw(qw, inv) + b * pw(qs * qw, inv * t(0.5))
    if inner < 0:
        msg = "negative sum"
        raise MirrorNoValueError(msg)
    return pw(inner, n)


def power_flow(a: list) -> np.floating:
    """Return sign(dp) c |dp|^n."""
    c, n, dp = a
    t = type(c)
    if dp == 0:
        return t(0)
    v = c * pw(np.abs(dp), n)
    return v if dp > 0 else -v


def leakage(a: list) -> np.floating:
    """Return c dp_ref^n sqrt(rho / (2 dp_ref)) / cd."""
    c, n, dpr, rho, cd = a
    t = type(c)
    return c * pw(dpr, n) * np.sqrt(rho / (t(2) * dpr)) / cd


def fit(variant: str, lst: list) -> np.floating:
    """Return c, n or r2 of the two-pass centred log-log fit."""
    dp, q = lst[0], lst[1]
    t = type(dp[0])
    m, sx, sy = t(0), t(0), t(0)
    for u, v in zip(dp, q, strict=True):
        m = m + t(1)
        sx = sx + np.log(u)
        sy = sy + np.log(v)
    mx, my = sx / m, sy / m
    sxx, sxy, syy = t(0), t(0), t(0)
    for u, v in zip(dp, q, strict=True):
        du = np.log(u) - mx
        dv = np.log(v) - my
        sxx = sxx + du * du
        sxy = sxy + du * dv
        syy = syy + dv * dv
    if sxx == 0:
        msg = "all dp equal"
        raise MirrorNoValueError(msg)
    n = sxy / sxx
    if variant == "n":
        return n
    if variant == "c":
        return np.exp(my - n * mx)
    if syy == 0:
        return t(1)
    r2 = (sxy * sxy) / (sxx * syy)
    return min(r2, t(1))


def rc1_step(a: list) -> np.floating:
    """Return the exact step of the one-node model."""
    r, c, dt, t0, tout, q = a
    tau = r * c
    tss = tout + r * q
    e = -np.expm1(-(dt / tau))
    return t0 + (tss - t0) * e


def rc1_set(a: list) -> np.floating:
    """Return the heat that reaches t_set at the end of the step."""
    r, c, dt, t0, tout, tset = a
    tau = r * c
    e = -np.expm1(-(dt / tau))
    tss = t0 + (tset - t0) / e
    return (tss - tout) / r


def two_node_parts(a: list) -> tuple:
    """Return a11, a12, a21, a22, det, s of the two-node model."""
    ca, cm, gao, gam, gmo = a[:5]
    det = gao * gam + gao * gmo + gam * gmo
    if not det > 0:
        msg = "a node has no path to the outside"
        raise MirrorNoValueError(msg)
    a11 = -(gao + gam) / ca
    a12 = gam / ca
    a21 = gam / cm
    a22 = -(gam + gmo) / cm
    d = a11 - a22
    s = np.sqrt(d * d + type(ca)(4) * (a12 * a21))
    return a11, a12, a21, a22, det, s


def two_node_steady(variant: str, a: list) -> np.floating:
    """Return the steady temperature of a node: t_out + (K^-1 q)."""
    _, _, gao, gam, gmo, tout, qa, qm = a
    *_, det, _ = two_node_parts(a)
    if variant == "air":
        return tout + ((gam + gmo) * qa + gam * qm) / det
    return tout + (gam * qa + (gao + gam) * qm) / det


def two_node_tau(variant: str, a: list) -> np.floating:
    """Return the long or the short time constant."""
    ca, cm = a[0], a[1]
    a11, _, _, a22, det, s = two_node_parts(a)
    t = type(ca)
    lam_fast = (a11 + a22 - s) * t(0.5)
    if variant == "short":
        return -(t(1) / lam_fast)
    return -lam_fast * ((ca * cm) / det)


def two_node_step(variant: str, a: list) -> np.floating:
    """Return the state after one step, divided differences of expm1."""
    net = a[:5]
    dt, s0, s1, tout, qa, qm = a[5:]
    ca, cm = a[0], a[1]
    t = type(ca)
    a11, a12, a21, a22, det, s = two_node_parts(a)
    xa = two_node_steady("air", [*net, tout, qa, qm])
    xm = two_node_steady("mass", [*net, tout, qa, qm])
    lam_fast = (a11 + a22 - s) * t(0.5)
    lam_slow = (det / (ca * cm)) / lam_fast
    mu1 = lam_slow * dt
    mu2 = lam_fast * dt
    delta = s * dt
    e1 = np.expm1(mu1)
    if delta == 0:
        dd = np.exp(mu2)
    elif delta < 1:
        dd = np.exp(mu2) * (np.expm1(delta) / delta)
    else:
        dd = (np.exp(mu1) - np.exp(mu2)) / delta
    y0 = s0 - xa
    y1 = s1 - xm
    if variant == "air":
        z = dt * (a11 * y0 + a12 * y1)
        return s0 + (e1 * y0 + dd * (z - mu1 * y0))
    z = dt * (a21 * y0 + a22 * y1)
    return s1 + (e1 * y1 + dd * (z - mu1 * y1))


def _a(f: Callable[[list], np.floating]) -> Callable[[str, list, list], np.floating]:
    return lambda _v, a, _l: f(a)


H = {"heating": True}
C = {"heating": False}


def _half(x: np.floating) -> np.floating:
    return type(x)(0.5) * x


MIRROR: dict[str, Callable[[str, list, list], np.floating]] = {
    "hdd_mean": _a(lambda a: ppart(a[2] - mean(a[0], a[1]))),
    "cdd_mean": _a(lambda a: ppart(mean(a[0], a[1]) - a[2])),
    "hdd_met_office": _a(lambda a: met_hdd(*a)),
    "cdd_met_office": _a(lambda a: met_cdd(*a)),
    "hdd_single_sine": _a(lambda a: sine(*a, **H)),
    "cdd_single_sine": _a(lambda a: sine(*a, **C)),
    "hdd_double_sine": _a(lambda a: _half(sine(a[0], a[1], a[3], **H))
                          + _half(sine(a[2], a[1], a[3], **H))),
    "cdd_double_sine": _a(lambda a: _half(sine(a[0], a[1], a[3], **C))
                          + _half(sine(a[2], a[1], a[3], **C))),
    "hdd_hourly": lambda _v, a, lst: hourly(lst, a[0], **H),
    "cdd_hourly": lambda _v, a, lst: hourly(lst, a[0], **C),
    "degree_day_sum": series_sum,
    "hdd_monthly_erbs": _a(lambda a: erbs(a, **H)),
    "cdd_monthly_erbs": _a(lambda a: erbs(a, **C)),
    "balance_point": _a(lambda a: a[0] - a[1] / a[2]),
    "degree_day_energy": _a(lambda a: type(a[0])(24) * a[0] * a[1] / a[2]),
    "ua_from_energy": _a(lambda a: a[0] * a[2] / (type(a[0])(24) * a[1])),
    "sherman_grimsrud_flow": _a(
        lambda a: a[0] * np.sqrt(a[3] * np.abs(a[1]) + a[4] * (a[2] * a[2]))),
    "enhanced_flow": _a(enhanced),
    "air_changes_per_hour": _a(lambda a: type(a[0])(3600) * a[0] / a[1]),
    "stack_pressure": _a(lambda a: a[0] * a[1] * a[2] * ((a[3] - a[4]) / a[3])),
    "wind_pressure": _a(lambda a: type(a[0])(0.5) * a[0] * a[1] * (a[2] * a[2])),
    "power_law_flow": _a(power_flow),
    "leakage_area": _a(leakage),
    "superpose_flows": _a(superpose),
    "power_law_fit": lambda v, _a, lst: fit(v, lst),
    "rc1_time_constant": _a(lambda a: a[0] * a[1]),
    "rc1_steady": _a(lambda a: a[1] + a[0] * a[2]),
    "rc1_step": _a(rc1_step),
    "rc1_heat_for_setpoint": _a(rc1_set),
    "two_node_steady": lambda v, a, _l: two_node_steady(v, a),
    "two_node_time_constants": lambda v, a, _l: two_node_tau(v, a),
    "two_node_step": lambda v, a, _l: two_node_step(v, a),
}


def run(function: str, variant: str, a: list, lst: list) -> np.floating:
    """Return the mirror value, or raise MirrorNoValueError (also for a value not finite)."""
    with np.errstate(all="ignore"):
        return fin(MIRROR[function](variant, a, lst))
