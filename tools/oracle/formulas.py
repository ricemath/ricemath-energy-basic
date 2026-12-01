"""The oracle of the fixtures: routes O, S and X of every function of the plan.

Route O: each method in mpmath at 70 digits, in the closed form of the stub module doc.
Route S: a second calculation at 100 digits that does not use the closed form where one
exists: the sine degree days by mpmath.quad of the daily sine, the monthly form of Erbs with
cosh, the fit by the normal equations (mpmath.lu_solve), the one-node step by mpmath.expm of
the augmented matrix and the heat for a set temperature from the step at two heat inputs,
the two-node model by mpmath.expm of the augmented matrix, mpmath.lu_solve and mpmath.eig.
Where a method is a short algebraic rule (the mean and Met Office degree days, the
infiltration and power-law forms) route S is the rule written a second time in another
arrangement: a check of the text of route O.
Route X: scipy (integrate.quad, integrate.solve_ivp, linalg.expm) and numpy (polyfit,
linalg) in float64 where they give an independent value; elsewhere the plain textbook form in
numpy float64, a coarse check only (PLAN.md, PROVENANCE.md).

No code of another building-energy library was read or copied: the methods are written from
the mathematics and from the public descriptions of the methods (PLAN.md, PROVENANCE.md).
"""

from __future__ import annotations

import math
import warnings
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
from scipy import integrate, linalg

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

mp.mp.dps = 70
S_DIGITS = 100
ERBS_A = "1.698"


class NoValueError(Exception):
    """The inputs are valid, but no value exists (the function must return NoValue)."""


def ppart(v: mp.mpf) -> mp.mpf:
    """Return max(v, 0)."""
    return v if v > 0 else mp.mpf(0)


# ---------------------------------------------------------------------------------------
# Degree days of one day.


def day_mean(a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the mean of t_min and t_max (the first two arguments)."""
    return (a[0] + a[1]) / 2


def met_hdd(tn: mp.mpf, tx: mp.mpf, b: mp.mpf) -> mp.mpf:
    """Return the heating degree days of the Met Office method."""
    m = (tn + tx) / 2
    if tx <= b:
        return b - m
    if m <= b:
        return (b - tn) / 2 - (tx - b) / 4
    if tn < b:
        return (b - tn) / 4
    return mp.mpf(0)


def met_cdd(tn: mp.mpf, tx: mp.mpf, b: mp.mpf) -> mp.mpf:
    """Return the cooling degree days of the Met Office method."""
    m = (tn + tx) / 2
    if tn >= b:
        return m - b
    if m >= b:
        return (tx - b) / 2 - (b - tn) / 4
    if tx > b:
        return (tx - b) / 4
    return mp.mpf(0)


def sine_dd(tn: mp.mpf, tx: mp.mpf, b: mp.mpf, *, heating: bool) -> mp.mpf:
    """Return the single sine degree days, closed form."""
    m = (tn + tx) / 2
    amp = (tx - tn) / 2
    if heating:
        if b >= tx:
            return b - m
        if b <= tn:
            return mp.mpf(0)
    else:
        if b <= tn:
            return m - b
        if b >= tx:
            return mp.mpf(0)
    s = (b - m) / amp
    th = mp.asin(s)
    cs = mp.sqrt((1 - s) * (1 + s))
    if heating:
        return ((b - m) * (mp.pi / 2 + th) + amp * cs) / mp.pi
    return ((m - b) * (mp.pi / 2 - th) + amp * cs) / mp.pi


def sine_quad(tn: mp.mpf, tx: mp.mpf, b: mp.mpf, *, heating: bool) -> mp.mpf:
    """Return the single sine degree days by mpmath.quad of the daily sine."""
    m = (tn + tx) / 2
    amp = (tx - tn) / 2
    sign = 1 if heating else -1

    def f(t: mp.mpf) -> mp.mpf:
        return ppart(sign * (b - m - amp * mp.sin(t)))

    pts = [-mp.pi / 2, mp.pi * 3 / 2]
    if amp > 0 and abs(b - m) < amp:
        th = mp.asin((b - m) / amp)
        pts = sorted({-mp.pi / 2, th, mp.pi - th, mp.pi * 3 / 2})
    return mp.quad(f, pts) / (2 * mp.pi)


def sine_scipy(tn: float, tx: float, b: float, *, heating: bool) -> float:
    """Return the single sine degree days by scipy.integrate.quad (route X)."""
    m = 0.5 * (tn + tx)
    amp = 0.5 * (tx - tn)
    sign = 1.0 if heating else -1.0

    def f(t: float) -> float:
        return max(sign * (b - m - amp * math.sin(t)), 0.0)

    pts = None
    if amp > 0 and abs(b - m) < amp:
        th = math.asin((b - m) / amp)
        pts = [th, math.pi - th]
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", integrate.IntegrationWarning)
        val, _ = integrate.quad(f, -math.pi / 2, 1.5 * math.pi, points=pts, epsabs=0.0,
                                epsrel=1e-13, limit=200)
    return val / (2 * math.pi)


# ---------------------------------------------------------------------------------------
# Monthly degree days (Erbs), balance point and energy.


def erbs(a: Sequence[mp.mpf], *, heating: bool) -> mp.mpf:
    """Return the monthly degree days of Erbs, the stable form."""
    tm, sig, b, n = a
    ca = mp.mpf(ERBS_A)
    h = (b - tm if heating else tm - b) / (sig * mp.sqrt(n))
    x = mp.log1p(mp.exp(-2 * ca * abs(h))) / (2 * ca)
    br = h + x if h > 0 else x
    return sig * n * mp.sqrt(n) * br


def erbs_cosh(a: Sequence[mp.mpf], *, heating: bool) -> mp.mpf:
    """Return the monthly degree days of Erbs, the textbook form with cosh."""
    tm, sig, b, n = a
    ca = mp.mpf(ERBS_A)
    h = (b - tm if heating else tm - b) / (sig * mp.sqrt(n))
    return sig * n**1.5 * (h / 2 + mp.log(2 * mp.cosh(ca * h)) / (2 * ca))


def erbs_np(a: Sequence[float], *, heating: bool) -> float | None:
    """Return the textbook form of Erbs in float64 (route X, coarse), or None on overflow."""
    tm, sig, b, n = a
    h = (b - tm if heating else tm - b) / (sig * math.sqrt(n))
    ah = 1.698 * h
    if abs(ah) > 300:
        return None
    return sig * n**1.5 * (h / 2 + math.log(math.exp(-ah) + math.exp(ah)) / (2 * 1.698))


# ---------------------------------------------------------------------------------------
# Power law and infiltration.


def power_flow(c: mp.mpf, n: mp.mpf, dp: mp.mpf) -> mp.mpf:
    """Return sign(dp) c |dp|^n."""
    if dp == 0:
        return mp.mpf(0)
    return mp.sign(dp) * c * abs(dp) ** n


def superpose(a: Sequence[mp.mpf]) -> mp.mpf:
    """Return (qs^(1/n) + qw^(1/n) + b (qs qw)^(1/(2n)))^n."""
    qs, qw, n, b = a
    inner = qs ** (1 / n) + qw ** (1 / n) + b * (qs * qw) ** (1 / (2 * n))
    if inner < 0:
        msg = "negative sum"
        raise NoValueError(msg)
    return inner**n


def superpose_s(a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the superposition written with the ratio of the larger flow."""
    qs, qw, n, b = a
    big, small = max(qs, qw), min(qs, qw)
    if big == 0:
        return mp.mpf(0)
    r = small / big
    inner = 1 + r ** (1 / n) + b * r ** (1 / (2 * n))
    if inner < 0:
        msg = "negative sum"
        raise NoValueError(msg)
    return big * inner**n


# ---------------------------------------------------------------------------------------
# Power-law fit.


def fit_o(variant: str, dp: Sequence[mp.mpf], q: Sequence[mp.mpf]) -> mp.mpf:
    """Return c, n or r2 of the log-log least-squares fit, centred sums."""
    x = [mp.log(v) for v in dp]
    y = [mp.log(v) for v in q]
    m = len(x)
    mx = mp.fsum(x) / m
    my = mp.fsum(y) / m
    sxx = mp.fsum((u - mx) ** 2 for u in x)
    sxy = mp.fsum((u - mx) * (v - my) for u, v in zip(x, y, strict=True))
    syy = mp.fsum((v - my) ** 2 for v in y)
    if sxx == 0:
        msg = "all dp equal"
        raise NoValueError(msg)
    n = sxy / sxx
    if variant == "n":
        return n
    if variant == "c":
        return mp.exp(my - n * mx)
    return mp.mpf(1) if syy == 0 else min(sxy * sxy / (sxx * syy), mp.mpf(1))


def fit_s(variant: str, dp: Sequence[mp.mpf], q: Sequence[mp.mpf]) -> mp.mpf:
    """Return c, n or r2 by the normal equations (mpmath.lu_solve) and the residual sum."""
    x = [mp.log(v) for v in dp]
    y = [mp.log(v) for v in q]
    m = len(x)
    lhs = mp.matrix([[m, mp.fsum(x)], [mp.fsum(x), mp.fsum(u * u for u in x)]])
    rhs = mp.matrix([mp.fsum(y), mp.fsum(u * v for u, v in zip(x, y, strict=True))])
    sol = mp.lu_solve(lhs, rhs)
    lnc, n = sol[0], sol[1]
    if variant == "n":
        return n
    if variant == "c":
        return mp.exp(lnc)
    my = mp.fsum(y) / m
    tot = mp.fsum((v - my) ** 2 for v in y)
    res = mp.fsum((v - lnc - n * u) ** 2 for u, v in zip(x, y, strict=True))
    return mp.mpf(1) if tot == 0 else 1 - res / tot


def fit_x(variant: str, dp: Sequence[float], q: Sequence[float]) -> float:
    """Return c, n or r2 by numpy.polyfit and numpy.corrcoef in float64."""
    x = np.log(np.asarray(dp, dtype=np.float64))
    y = np.log(np.asarray(q, dtype=np.float64))
    n, lnc = np.polyfit(x, y, 1)
    if variant == "n":
        return float(n)
    if variant == "c":
        return float(np.exp(lnc))
    return float(np.corrcoef(x, y)[0, 1] ** 2)


# ---------------------------------------------------------------------------------------
# The one-node model.


def rc1_step_o(a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the exact step of the one-node model."""
    r, c, dt, t0, tout, q = a
    tss = tout + r * q
    return tss + (t0 - tss) * mp.exp(-dt / (r * c))


def rc1_step_s(a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the step of the one-node model by mpmath.expm of the augmented 2 x 2 matrix."""
    r, c, dt, t0, tout, q = a
    big = mp.matrix([[-dt / (r * c), (tout / r + q) / c * dt], [0, 0]])
    return (mp.expm(big) * mp.matrix([t0, 1]))[0]


def rc1_set_o(a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the heat that reaches t_set at the end of the step, closed form."""
    r, c, dt, t0, tout, tset = a
    e = -mp.expm1(-dt / (r * c))
    return (t0 + (tset - t0) / e - tout) / r


def rc1_set_s(a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the heat that reaches t_set from the step at q = 0 and q = 1 (affine in q)."""
    r, c, dt, t0, tout, tset = a
    f0 = rc1_step_o([r, c, dt, t0, tout, mp.mpf(0)])
    f1 = rc1_step_o([r, c, dt, t0, tout, mp.mpf(1)])
    return (tset - f0) / (f1 - f0)


def rc1_step_x(a: Sequence[float]) -> float:
    """Return the step of the one-node model by scipy.integrate.solve_ivp (route X)."""
    r, c, dt, t0, tout, q = a
    if dt == 0:
        return t0
    sol = integrate.solve_ivp(lambda _t, y: [((tout - y[0]) / r + q) / c], (0.0, dt), [t0],
                              method="DOP853", rtol=1e-13, atol=1e-13 * max(abs(t0), 1.0))
    return float(sol.y[0][-1])


# ---------------------------------------------------------------------------------------
# The two-node model.


def two_node_parts(a: Sequence[mp.mpf]) -> tuple[mp.matrix, mp.mpf]:
    """Return the matrix A of the two-node model and det = gao gam + gao gmo + gam gmo."""
    ca, cm, gao, gam, gmo = a[:5]
    det = gao * gam + gao * gmo + gam * gmo
    if det == 0:
        msg = "a node has no path to the outside"
        raise NoValueError(msg)
    amat = mp.matrix([[-(gao + gam) / ca, gam / ca], [gam / cm, -(gam + gmo) / cm]])
    return amat, det


def two_node_steady_o(variant: str, a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the steady temperature of the air or the mass node, Cramer's rule."""
    _, _, gao, gam, gmo, tout, qa, qm = a
    _, det = two_node_parts(a)
    if variant == "air":
        return tout + ((gam + gmo) * qa + gam * qm) / det
    return tout + (gam * qa + (gao + gam) * qm) / det


def two_node_steady_s(variant: str, a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the steady temperature by mpmath.lu_solve of the conductance system."""
    _, _, gao, gam, gmo, tout, qa, qm = a
    two_node_parts(a)
    k = mp.matrix([[gao + gam, -gam], [-gam, gam + gmo]])
    x = mp.lu_solve(k, mp.matrix([gao * tout + qa, gmo * tout + qm]))
    return x[0] if variant == "air" else x[1]


def two_node_tau_o(variant: str, a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the long or the short time constant, closed form of the eigenvalues."""
    amat, _ = two_node_parts(a)
    a11, a12, a21, a22 = amat[0, 0], amat[0, 1], amat[1, 0], amat[1, 1]
    s = mp.sqrt((a11 - a22) ** 2 + 4 * a12 * a21)
    lam_fast = (a11 + a22 - s) / 2
    lam_slow = (a11 + a22 + s) / 2
    return -1 / lam_slow if variant == "long" else -1 / lam_fast


def two_node_tau_s(variant: str, a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the long or the short time constant by mpmath.eig."""
    amat, _ = two_node_parts(a)
    ev, _ = mp.eig(amat)
    taus = sorted((-1 / mp.re(v) for v in ev), reverse=True)
    return taus[0] if variant == "long" else taus[1]


def two_node_step_o(variant: str, a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the state after one step: x_ss + e^(A dt) (x0 - x_ss), Sylvester's formula."""
    net = list(a[:5])
    dt, s0, s1, tout, qa, qm = a[5:]
    amat, _ = two_node_parts(net)
    xa = two_node_steady_o("air", [*net, tout, qa, qm])
    xm = two_node_steady_o("mass", [*net, tout, qa, qm])
    a11, a12, a21, a22 = amat[0, 0], amat[0, 1], amat[1, 0], amat[1, 1]
    s = mp.sqrt((a11 - a22) ** 2 + 4 * a12 * a21)
    l1 = (a11 + a22 + s) / 2
    l2 = (a11 + a22 - s) / 2
    eye = mp.eye(2)
    if s == 0:
        e = mp.exp(l1 * dt) * eye
    else:
        e = (mp.exp(l1 * dt) * (amat - l2 * eye) - mp.exp(l2 * dt) * (amat - l1 * eye)) / s
    y = mp.matrix([s0 - xa, s1 - xm])
    z = e * y
    return xa + z[0] if variant == "air" else xm + z[1]


def two_node_step_s(variant: str, a: Sequence[mp.mpf]) -> mp.mpf:
    """Return the state after one step by mpmath.expm of the augmented 3 x 3 matrix."""
    ca, cm, gao, gam, gmo = a[:5]
    dt, s0, s1, tout, qa, qm = a[5:]
    two_node_parts(a)
    big = mp.matrix(
        [
            [-(gao + gam) / ca * dt, gam / ca * dt, (gao * tout + qa) / ca * dt],
            [gam / cm * dt, -(gam + gmo) / cm * dt, (gmo * tout + qm) / cm * dt],
            [0, 0, 0],
        ]
    )
    x = mp.expm(big) * mp.matrix([s0, s1, 1])
    return x[0] if variant == "air" else x[1]


def two_node_x(function: str, variant: str, a: Sequence[float]) -> float:
    """Return route X of the two-node functions: numpy.linalg and scipy.linalg.expm."""
    ca, cm, gao, gam, gmo = a[:5]
    amat = np.array([[-(gao + gam) / ca, gam / ca], [gam / cm, -(gam + gmo) / cm]])
    idx = 0 if variant in {"air", "long"} else 1
    if function == "two_node_steady":
        tout, qa, qm = a[5:]
        k = np.array([[gao + gam, -gam], [-gam, gam + gmo]])
        return float(np.linalg.solve(k, np.array([gao * tout + qa, gmo * tout + qm]))[idx])
    if function == "two_node_time_constants":
        taus = sorted((-1.0 / float(np.real(v)) for v in np.linalg.eigvals(amat)), reverse=True)
        return taus[idx]
    dt, s0, s1, tout, qa, qm = a[5:]
    big = np.zeros((3, 3))
    big[:2, :2] = amat * dt
    big[0, 2] = (gao * tout + qa) / ca * dt
    big[1, 2] = (gmo * tout + qm) / cm * dt
    return float((linalg.expm(big) @ np.array([s0, s1, 1.0]))[idx])


# ---------------------------------------------------------------------------------------
# The table of routes: function -> (O, S, X). O and S take (variant, args, list) as mpf;
# X takes the same as float and returns a float or None (no route X value).


def _daily(kind: str, method: str, day: tuple[mp.mpf, mp.mpf, mp.mpf]) -> mp.mpf:
    """Return the degree days of one day (t_min, t_max, base) by a method, route O."""
    tn, tx, b = day
    heating = kind == "heating"
    if method == "mean":
        m = (tn + tx) / 2
        return ppart(b - m) if heating else ppart(m - b)
    if method == "met_office":
        return met_hdd(tn, tx, b) if heating else met_cdd(tn, tx, b)
    return sine_dd(tn, tx, b, heating=heating)


def _daily_s(kind: str, method: str, day: tuple[mp.mpf, mp.mpf, mp.mpf]) -> mp.mpf:
    """Return the degree days of one day by route S."""
    tn, tx, b = day
    heating = kind == "heating"
    m = (tn + tx) / 2
    if method == "mean":
        d = b - m if heating else m - b
        return (abs(d) + d) / 2
    if method == "met_office":
        return (b - m) + met_cdd(tn, tx, b) if heating else met_hdd(tn, tx, b) - (b - m)
    return sine_quad(tn, tx, b, heating=heating)


def series_sum(variant: str, a: list, lst: list, f: Callable[..., mp.mpf]) -> mp.mpf:
    """Return the sum of the daily degree days of the (t_min, t_max) pairs of the list."""
    kind, method = variant.split("/")
    days = lst[0]
    pairs = zip(days[0::2], days[1::2], strict=True)
    return mp.fsum(f(kind, method, (tn, tx, a[0])) for tn, tx in pairs)


def hourly(variant: str, a: list, lst: list) -> mp.mpf:
    """Return the hourly degree days, sum of the positive parts over 24."""
    b = a[0]
    return mp.fsum(ppart(b - t if variant == "heating" else t - b) for t in lst[0]) / 24


def hourly_s(variant: str, a: list, lst: list) -> mp.mpf:
    """Return the hourly degree days by the absolute-value form."""
    b = a[0]
    d = [b - t if variant == "heating" else t - b for t in lst[0]]
    return mp.fsum((abs(v) + v) / 2 for v in d) / 24


def plain(f: Callable[..., float]) -> Callable[[str, list, list], float | None]:
    """Wrap a plain float64 form of the arguments as a route X function."""

    def g(_v: str, a: list, _lst: list) -> float | None:
        with np.errstate(all="ignore"):
            try:
                out = float(f(*a))
            except (ZeroDivisionError, OverflowError, ValueError):
                return None
        return out if math.isfinite(out) else None

    return g


def sine_double(a: list, f: Callable[..., mp.mpf], *, heating: bool) -> mp.mpf:
    """Return the double sine degree days: the mean of two single sine values."""
    tn, tx, tn2, b = a
    return (f(tn, tx, b, heating=heating) + f(tn2, tx, b, heating=heating)) / 2


def sine_x(a: list, *, heating: bool) -> float:
    """Return the single or double sine degree days by scipy (route X)."""
    if len(a) == 3:
        return sine_scipy(*a, heating=heating)
    tn, tx, tn2, b = a
    return 0.5 * (sine_scipy(tn, tx, b, heating=heating) + sine_scipy(tn2, tx, b, heating=heating))


def fit_split(lst: list) -> tuple[list, list]:
    """Return the dp slice and the q slice of a fit row."""
    return lst[0], lst[1]


def leakage(a: list) -> mp.mpf:
    """Return c dp_ref^n sqrt(rho / (2 dp_ref)) / cd."""
    c, n, dpr, rho, cd = a
    return c * dpr**n * mp.sqrt(rho / (2 * dpr)) / cd


def leakage_s(a: list) -> mp.mpf:
    """Return the leakage area written with dp_ref^(n - 1/2)."""
    c, n, dpr, rho, cd = a
    return c * mp.exp((n - mp.mpf(1) / 2) * mp.log(dpr)) * mp.sqrt(rho / 2) / cd


def enhanced(a: list) -> mp.mpf:
    """Return sqrt(qs^2 + qw^2) of the enhanced model."""
    c, n, dt, u, cs, cw, sh = a
    qs = c * cs * abs(dt) ** n
    qw = c * cw * (sh * u) ** (2 * n)
    return mp.sqrt(qs * qs + qw * qw)


def enhanced_s(a: list) -> mp.mpf:
    """Return the enhanced model by mpmath.hypot and exp/log powers."""
    c, n, dt, u, cs, cw, sh = a

    def pw(x: mp.mpf, e: mp.mpf) -> mp.mpf:
        return mp.mpf(0) if x == 0 else mp.exp(e * mp.log(x))

    return mp.hypot(c * cs * pw(abs(dt), n), c * cw * pw(sh * u, 2 * n))


def _o(f: Callable[[list], mp.mpf]) -> Callable[[str, list, list], mp.mpf]:
    """Wrap a function of the arguments only."""
    return lambda _v, a, _l: f(a)


H = {"heating": True}
C = {"heating": False}
ROUTES: dict[str, tuple] = {
    "hdd_mean": (_o(lambda a: ppart(a[2] - day_mean(a))),
                 _o(lambda a: (abs(a[2] - day_mean(a)) + a[2] - day_mean(a)) / 2),
                 plain(lambda tn, tx, b: max(b - (tn + tx) / 2, 0.0))),
    "cdd_mean": (_o(lambda a: ppart(day_mean(a) - a[2])),
                 _o(lambda a: (abs(day_mean(a) - a[2]) + day_mean(a) - a[2]) / 2),
                 plain(lambda tn, tx, b: max((tn + tx) / 2 - b, 0.0))),
    "hdd_met_office": (_o(lambda a: met_hdd(*a)),
                       _o(lambda a: (a[2] - day_mean(a)) + met_cdd(*a)), None),
    "cdd_met_office": (_o(lambda a: met_cdd(*a)),
                       _o(lambda a: met_hdd(*a) - (a[2] - day_mean(a))), None),
    "hdd_single_sine": (_o(lambda a: sine_dd(*a, **H)), _o(lambda a: sine_quad(*a, **H)),
                        plain(lambda *a: sine_x(list(a), **H))),
    "cdd_single_sine": (_o(lambda a: sine_dd(*a, **C)), _o(lambda a: sine_quad(*a, **C)),
                        plain(lambda *a: sine_x(list(a), **C))),
    "hdd_double_sine": (_o(lambda a: sine_double(a, sine_dd, **H)),
                        _o(lambda a: sine_double(a, sine_quad, **H)),
                        plain(lambda *a: sine_x(list(a), **H))),
    "cdd_double_sine": (_o(lambda a: sine_double(a, sine_dd, **C)),
                        _o(lambda a: sine_double(a, sine_quad, **C)),
                        plain(lambda *a: sine_x(list(a), **C))),
    "hdd_hourly": (lambda _v, a, lst: hourly("heating", a, lst),
                   lambda _v, a, lst: hourly_s("heating", a, lst), None),
    "cdd_hourly": (lambda _v, a, lst: hourly("cooling", a, lst),
                   lambda _v, a, lst: hourly_s("cooling", a, lst), None),
    "degree_day_sum": (lambda v, a, lst: series_sum(v, a, lst, _daily),
                       lambda v, a, lst: series_sum(v, a, lst, _daily_s), None),
    "hdd_monthly_erbs": (_o(lambda a: erbs(a, **H)), _o(lambda a: erbs_cosh(a, **H)),
                         plain(lambda *a: erbs_np(a, **H))),
    "cdd_monthly_erbs": (_o(lambda a: erbs(a, **C)), _o(lambda a: erbs_cosh(a, **C)),
                         plain(lambda *a: erbs_np(a, **C))),
    "balance_point": (_o(lambda a: a[0] - a[1] / a[2]), _o(lambda a: (a[0] * a[2] - a[1]) / a[2]),
                      plain(lambda ts, g, ua: ts - g / ua)),
    "degree_day_energy": (_o(lambda a: 24 * a[0] * a[1] / a[2]),
                          _o(lambda a: a[0] * (a[1] / a[2]) * 24),
                          plain(lambda ua, dd, eff: 24.0 * ua * dd / eff)),
    "ua_from_energy": (_o(lambda a: a[0] * a[2] / (24 * a[1])),
                       _o(lambda a: (a[0] / a[1]) * (a[2] / 24)),
                       plain(lambda en, dd, eff: en * eff / (24.0 * dd))),
    "sherman_grimsrud_flow": (
        _o(lambda a: a[0] * mp.sqrt(a[3] * abs(a[1]) + a[4] * a[2] ** 2)),
        _o(lambda a: mp.sqrt(a[0] ** 2 * a[3] * abs(a[1]) + a[0] ** 2 * a[4] * a[2] ** 2)),
        plain(lambda el, dt, u, cs, cw: el * math.sqrt(cs * abs(dt) + cw * u * u))),
    "enhanced_flow": (_o(enhanced), _o(enhanced_s), None),
    "air_changes_per_hour": (_o(lambda a: 3600 * a[0] / a[1]), _o(lambda a: a[0] / a[1] * 3600),
                             plain(lambda fl, vol: 3600.0 * fl / vol)),
    "stack_pressure": (_o(lambda a: a[0] * a[1] * a[2] * ((a[3] - a[4]) / a[3])),
                       _o(lambda a: a[0] * a[1] * a[2] * (1 - a[4] / a[3])),
                       plain(lambda r, g, h, ti, to: r * g * h * (1.0 - to / ti))),
    "wind_pressure": (_o(lambda a: a[0] * a[1] * a[2] ** 2 / 2),
                      _o(lambda a: (a[0] / 2) * a[1] * (a[2] * a[2])),
                      plain(lambda r, cp, u: 0.5 * r * cp * u * u)),
    "power_law_flow": (_o(lambda a: power_flow(*a)),
                       _o(lambda a: mp.mpf(0) if a[2] == 0
                          else mp.sign(a[2]) * a[0] * mp.exp(a[1] * mp.log(abs(a[2])))),
                       plain(lambda c, n, dp: math.copysign(c * abs(dp) ** n, dp))),
    "leakage_area": (_o(leakage), _o(leakage_s),
                     plain(lambda c, n, dpr, rho, cd:
                           c * dpr**n * math.sqrt(rho / (2 * dpr)) / cd)),
    "superpose_flows": (_o(superpose), _o(superpose_s), None),
    "power_law_fit": (lambda v, _a, lst: fit_o(v, *fit_split(lst)),
                      lambda v, _a, lst: fit_s(v, *fit_split(lst)),
                      lambda v, _a, lst: fit_x(v, *fit_split(lst))),
    "rc1_time_constant": (_o(lambda a: a[0] * a[1]), _o(lambda a: a[1] * a[0]),
                          plain(lambda r, c: r * c)),
    "rc1_steady": (_o(lambda a: a[1] + a[0] * a[2]), _o(lambda a: (a[1] / a[0] + a[2]) * a[0]),
                   plain(lambda r, to, q: to + r * q)),
    "rc1_step": (_o(rc1_step_o), _o(rc1_step_s), plain(lambda *a: rc1_step_x(a))),
    "rc1_heat_for_setpoint": (_o(rc1_set_o), _o(rc1_set_s), None),
    "two_node_steady": (lambda v, a, _l: two_node_steady_o(v, a),
                        lambda v, a, _l: two_node_steady_s(v, a),
                        lambda v, a, _l: two_node_x("two_node_steady", v, a)),
    "two_node_time_constants": (lambda v, a, _l: two_node_tau_o(v, a),
                                lambda v, a, _l: two_node_tau_s(v, a),
                                lambda v, a, _l: two_node_x("two_node_time_constants", v, a)),
    "two_node_step": (lambda v, a, _l: two_node_step_o(v, a),
                      lambda v, a, _l: two_node_step_s(v, a),
                      lambda v, a, _l: two_node_x("two_node_step", v, a)),
}
