"""Write the fixtures of ricemath-energy-basic and their MANIFEST.

Run from the repository root with a Python that has mpmath, numpy and scipy (a few minutes):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
--density K (default 1) leaves that output unchanged when K is 1. When K is greater than 1,
--out DIR is required and the denser files are written only to DIR.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
value where the oracle has one (or a value where the oracle has none), when the mirror error
is above MIRROR_LIMIT, or when a row cannot be computed.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import itertools
import math
import pathlib
import platform
import sys
from dataclasses import dataclass, field
from typing import TYPE_CHECKING

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np  # pyright: ignore[reportMissingImports]
import scipy  # pyright: ignore[reportMissingImports]

if TYPE_CHECKING:
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent


def load(name: str) -> ModuleType:
    """Import a sibling module of this script by its path (python3 -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise ImportError(msg)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("mirror")

VERSION = "1.0"
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
S_TOL = mp.mpf(10) ** -35  # largest difference of routes O and S, in units of scale
X_TOL = 1e-6  # a route X value farther than X_TOL * scale from o is dropped
MIRROR_LIMIT = 1e5  # a mirror error above this many units of eps * scale stops the generator
K_FLOOR = 16
COLUMNS = ["function", "variant", "args", "list", "error", "o", "scale", "k", "x"]
NAN, INF = math.nan, math.inf
BAD = {
    "f": [NAN, INF, -INF],
    "p": [0.0, -1.0, NAN, INF],
    "n": [-1.0, NAN, INF],
    "e": [0.0, 1.5, NAN],
}


class GenError(Exception):
    """A check of the generator failed."""


@dataclass
class Fn:
    """One function of the plan: its arguments, variants, grid and extra error rows."""

    name: str
    args: list[tuple[str, str]]
    variants: list[str]
    points: list[tuple[list[float], list[list[float]]]]
    scale: str = "cond"
    lists: list[tuple[str, str]] = field(default_factory=list)
    errors: list[tuple[str, list[float], list[list[float]], str]] = field(default_factory=list)


# ---------------------------------------------------------------------------------------
# Grids.

DAYS = [(-10.0, -2.0), (0.0, 10.0), (5.0, 20.0), (10.0, 18.0), (14.0, 30.0), (19.0, 25.0),
        (15.5, 15.5), (-40.0, -30.0), (25.0, 40.0), (12.25, 19.75)]
BASES = [0.0, 10.0, 15.5, 18.0, 65.0]


def day_points(density: int = 1) -> list[tuple[list[float], list[list[float]]]]:
    """Return the grid of the one-day functions, with the hard cases."""
    pts = densify(
        [([tn, tx, b], []) for (tn, tx), b in itertools.product(DAYS, BASES)],
        density,
    )
    for tn, tx in [(5.0, 20.0), (-3.5, 11.0)]:
        m = 0.5 * (tn + tx)
        bases = [tn, tx, m, math.nextafter(tx, -INF), math.nextafter(tx, INF),
                 math.nextafter(tn, INF), tx - 1e-7 * (tx - tn), tn + 1e-9 * (tx - tn)]
        pts.extend(([tn, tx, b], []) for b in bases)
    pts.append(([-3e38, -3e38, 3e38], []))  # f32: the result overflows (NoValue)
    pts.append(([1e30, 3e30, -1e30], []))
    return pts


def double_points(density: int = 1) -> list[tuple[list[float], list[list[float]]]]:
    """Return the grid of the double sine functions."""
    pts = []
    for (tn, tx), tn2, b in itertools.product(
        [(0.0, 10.0), (5.0, 20.0), (14.0, 30.0)], [-2.0, 3.0, 9.0], [5.0, 15.5, 18.0]
    ):
        if tn2 <= tx:
            pts.append(([tn, tx, tn2, b], []))
    pts = densify(pts, density)
    pts.append(([5.0, 20.0, 20.0, 19.999999], []))
    return pts


def positions(n: int, density: int) -> list[int] | list[float]:
    """Return sample positions 0 .. n - 1. Density above 1 fills between the integers."""
    if density == 1 or n <= 1:
        return list(range(n))
    steps = (n - 1) * density
    return [(n - 1) * j / steps for j in range(steps + 1)]


def hourly_series(n: int, mean: float, amp: float, density: int = 1) -> list[float]:
    """Return hourly temperatures of a daily sine with a weekly drift, two decimals."""
    return [round(mean + amp * math.sin(2 * math.pi * i / 24) + 0.3 * math.sin(i / 23.0), 2)
            for i in positions(n, density)]


def hourly_points(density: int = 1) -> list[tuple[list[float], list[list[float]]]]:
    """Return the grid of the hourly functions."""
    pts: list[tuple[list[float], list[list[float]]]] = []
    series = [hourly_series(24, 10.0, 8.0, density), hourly_series(168, 16.0, 6.0, density),
              [12.5], hourly_series(24, 30.0, 4.0, density), hourly_series(744, -5.0, 9.0, density)]
    for lst in series:
        pts.extend(([b], [lst]) for b in [0.0, 15.5, 18.0, 24.0])
    return densify(pts, density)


def day_series(n: int, shift: float, density: int = 1) -> list[float]:
    """Return (t_min, t_max) pairs, flattened. Density above 1 samples between the days."""
    out = []
    for i in positions(n, density):
        m = shift + 9.0 * math.sin(2 * math.pi * i / 365) + 2.0 * math.sin(i * 0.7)
        amp = 5.0 + 2.0 * math.cos(i * 0.3)
        out += [round(m - amp, 2), round(m + amp, 2)]
    return out


def sum_points(density: int = 1) -> list[tuple[list[float], list[list[float]]]]:
    """Return the grid of degree_day_sum."""
    pts: list[tuple[list[float], list[list[float]]]] = []
    series = [day_series(31, 8.0, density), day_series(1, 15.0, density),
              day_series(60, 12.0, density)]
    for lst in series:
        pts.extend(([b], [lst]) for b in [10.0, 15.5, 18.0])
    return densify(pts, density)


def erbs_points(density: int = 1) -> list[tuple[list[float], list[list[float]]]]:
    """Return the grid of the monthly functions, with large |h| (the stable form)."""
    pts = densify(
        [([tm, sg, b, n], []) for tm, sg, b, n in itertools.product(
            [-10.0, 0.0, 5.0, 10.0, 15.0, 18.0, 25.0], [1.0, 2.5, 5.0], [15.5, 18.0],
            [28.0, 31.0])],
        density,
    )
    pts += [([40.0, 0.3, 10.0, 30.0], []), ([-20.0, 0.3, 18.0, 30.0], []),
            ([18.0, 2.0, 18.0, 30.0], []), ([17.9999, 2.0, 18.0, 1.0], [])]
    return pts


def fit_data(density: int = 1) -> list[list[list[float]]]:
    """Return the (dp, q) data sets of the fit."""
    noise = [0.013, -0.021, 0.008, 0.017, -0.011, -0.004, 0.009, -0.015, 0.002, 0.012]
    dp = [10.0, 15.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 60.0]
    sets = [[dp, [round(0.08 * d**0.65 * (1 + e), 6) for d, e in zip(dp, noise, strict=True)]]]
    sets.append([[4.0, 50.0], [0.02, 0.1]])
    sets.append([[10.0, 20.0, 40.0], [1.0 * d**0.5 for d in [10.0, 20.0, 40.0]]])
    sets.append([[50.0 + 0.001 * i for i in range(6)],
                 [round(0.5 * (50.0 + 0.001 * i) ** 0.6 * (1 + noise[i] * 1e-5), 9)
                  for i in range(6)]])
    sets.append([[1e-3, 1e-2, 1e-1], [5e3, 4e3, 3e3]])
    if density == 1:
        return sets
    return [densify_curve(xs, ys, density) for xs, ys in sets]


TN = [(0.01, 1e6), (0.005, 1e7)]
NETS = [[1e6, 1e7, 100.0, 500.0, 0.0], [1e6, 1e7, 100.0, 500.0, 20.0],
        [1e6, 1e6, 100.0, 0.0, 100.0], [1e6, 1e6, 100.0, 1e-6, 100.0],
        [1e3, 1e9, 50.0, 1000.0, 5.0], [2e5, 3e5, 40.0, 60.0, 80.0]]
NO_PATH = [[1e6, 1e7, 0.0, 500.0, 0.0], [1e6, 1e7, 100.0, 0.0, 0.0]]


def p(*a: float) -> tuple[list[float], list[list[float]]]:
    """Return a grid point of scalar arguments only."""
    return (list(a), [])


def densify(
    points: list[tuple[list[float], list[list[float]]]],
    density: int,
) -> list[tuple[list[float], list[list[float]]]]:
    """Return the grid with density times finer spacing along its stored order.

    Today's points stay, in order, so they are a subset. density 1 returns the same
    list. A segment whose list arguments differ in length stays two rows.
    """
    if density == 1 or len(points) < 2:
        return points
    out: list[tuple[list[float], list[list[float]]]] = []
    for i, (cur_a, cur_l) in enumerate(points):
        if i > 0:
            prev_a, prev_l = points[i - 1]
            same = len(cur_a) == len(prev_a) and len(cur_l) == len(prev_l)
            same = same and all(len(u) == len(v) for u, v in zip(prev_l, cur_l, strict=True))
            if same:
                for step in range(1, density):
                    t = step / density
                    args = [x + (y - x) * t for x, y in zip(prev_a, cur_a, strict=True)]
                    lists = [
                        [x + (y - x) * t for x, y in zip(u, v, strict=True)]
                        for u, v in zip(prev_l, cur_l, strict=True)
                    ]
                    out.append((args, lists))
        out.append((cur_a, cur_l))
    return out


def densify_curve(xs: list[float], ys: list[float], density: int) -> list[list[float]]:
    """Return the curve with density times finer spacing. Today's points stay in order."""
    if density == 1 or len(xs) < 2:
        return [xs, ys]
    ox: list[float] = []
    oy: list[float] = []
    for i in range(1, len(xs)):
        x0, x1 = xs[i - 1], xs[i]
        y0, y1 = ys[i - 1], ys[i]
        ox.append(x0)
        oy.append(y0)
        for step in range(1, density):
            t = step / density
            ox.append(x0 + (x1 - x0) * t)
            oy.append(y0 + (y1 - y0) * t)
    ox.append(xs[-1])
    oy.append(ys[-1])
    return [ox, oy]


def grid(
    *axes: list[float], density: int = 1,
) -> list[tuple[list[float], list[list[float]]]]:
    """Return the product of the axes as grid points."""
    return densify([p(*c) for c in itertools.product(*axes)], density)


DAY_ARGS = [("t_min", "f"), ("t_max", "f"), ("base", "f")]
NET_ARGS = [("c_air", "p"), ("c_mass", "p"), ("g_air_out", "n"), ("g_air_mass", "n"),
            ("g_mass_out", "n")]
DAY_ERR = [("-", [5.0, 4.0, 18.0], [], "InvalidInput:t_max")]
DD_VARIANTS = [f"{k}/{m}" for k in ["heating", "cooling"]
               for m in ["mean", "met_office", "single_sine"]]


def functions(density: int = 1) -> list[Fn]:
    """Return every function of the plan, in the order of the fixture file."""
    dbl_args = [("t_min", "f"), ("t_max", "f"), ("t_min_next", "f"), ("base", "f")]
    dbl_err = [("-", [5.0, 20.0, 21.0, 18.0], [], "InvalidInput:t_min_next"),
               ("-", [5.0, 4.0, 3.0, 18.0], [], "InvalidInput:t_max")]
    hourly_err = [("-", [18.0], [[]], "InvalidInput:temps"),
                  ("-", [18.0], [[1.0, NAN]], "InvalidInput:temps"),
                  ("-", [NAN], [[1.0, 2.0]], "InvalidInput:base")]
    def gd(*axes: list[float]) -> list[tuple[list[float], list[list[float]]]]:
        return grid(*axes, density=density)

    out = [Fn(n, DAY_ARGS, ["-"], day_points(density), "abs", errors=DAY_ERR)
           for n in ["hdd_mean", "cdd_mean", "hdd_met_office", "cdd_met_office"]]
    out += [Fn(n, DAY_ARGS, ["-"], day_points(density), "abs", errors=DAY_ERR)
            for n in ["hdd_single_sine", "cdd_single_sine"]]
    out += [Fn(n, dbl_args, ["-"], double_points(density), "abs", errors=dbl_err)
            for n in ["hdd_double_sine", "cdd_double_sine"]]
    out += [Fn(n, [("base", "f")], ["-"], hourly_points(density), "abs", [("temps", "f")],
               hourly_err)
            for n in ["hdd_hourly", "cdd_hourly"]]
    out.append(Fn("degree_day_sum", [("base", "f")], DD_VARIANTS, sum_points(density), "abs", [],
                  [("heating/mean", [18.0], [[]], "InvalidInput:days"),
                   ("cooling/met_office", [18.0], [[5.0, 4.0]], "InvalidInput:t_max"),
                   ("heating/single_sine", [18.0], [[NAN, 4.0]], "InvalidInput:t_min"),
                   ("heating/mean", [INF], [[1.0, 4.0]], "InvalidInput:base")]))
    erbs_args = [("t_mean", "f"), ("sigma", "p"), ("base", "f"), ("days", "p")]
    out += [Fn(n, erbs_args, ["-"], erbs_points(density)) for n in ["hdd_monthly_erbs",
                                                              "cdd_monthly_erbs"]]
    out.append(Fn("balance_point", [("t_set", "f"), ("gains", "f"), ("ua", "p")], ["-"],
                  gd([18.0, 20.0, 21.0], [-100.0, 0.0, 500.0, 5000.0], [50.0, 250.0, 1000.0])))
    out.append(Fn("degree_day_energy", [("ua", "n"), ("degree_days", "n"), ("efficiency", "p")],
                  ["-"], gd([0.0, 100.0, 250.0], [0.0, 1500.0, 3000.0], [0.8, 0.95, 3.5])))
    out.append(Fn("ua_from_energy", [("energy", "n"), ("degree_days", "p"), ("efficiency", "p")],
                  ["-"], gd([0.0, 1e6, 5e7], [150.0, 1500.0, 3000.0], [0.8, 1.0])))
    out.append(Fn("sherman_grimsrud_flow",
                  [("ela", "n"), ("dt", "f"), ("wind", "n"), ("c_stack", "n"), ("c_wind", "n")],
                  ["-"], gd([0.01, 0.0, 0.05, 500.0], [10.0, -20.0, 0.0, 30.0], [3.0, 0.0, 10.0],
                              [2e-4, 0.0], [1e-4, 3e-4])))
    out.append(Fn("enhanced_flow",
                  [("c", "n"), ("n", "e"), ("dt", "f"), ("wind", "n"), ("c_stack", "n"),
                   ("c_wind", "n"), ("shelter", "n")],
                  ["-"], gd([0.05, 0.2], [0.65, 0.5, 1.0], [25.0, -10.0, 0.0], [4.0, 0.0],
                              [0.07, 0.1], [0.1], [0.5, 1.0])))
    out.append(Fn("air_changes_per_hour", [("flow", "n"), ("volume", "p")], ["-"],
                  gd([0.0, 0.01, 0.1, 3.0], [100.0, 500.0])))
    out.append(Fn("stack_pressure",
                  [("rho_out", "p"), ("g", "p"), ("height", "f"), ("t_in", "p"), ("t_out", "p")],
                  ["-"], gd([1.2, 1.3], [9.81], [5.0, -3.0, 0.0], [293.15],
                              [263.15, 293.15, 303.15, 293.149])))
    out.append(Fn("wind_pressure", [("rho", "p"), ("cp", "f"), ("speed", "n")], ["-"],
                  gd([1.2, 1.25], [0.7, -0.5, 0.0], [5.0, 0.0, 20.0])))
    out.append(Fn("power_law_flow", [("c", "n"), ("n", "e"), ("dp", "f")], ["-"],
                  gd([0.1, 0.01], [0.65, 0.5, 1.0], [4.0, -50.0, -4.0, 0.0, 1e-6, 50.0])))
    out.append(Fn("leakage_area",
                  [("c", "n"), ("n", "e"), ("dp_ref", "p"), ("rho", "p"), ("cd", "p")], ["-"],
                  gd([0.1, 0.01], [0.65, 0.5, 1.0], [4.0, 10.0, 50.0], [1.2], [1.0, 0.611])))
    out.append(Fn("superpose_flows",
                  [("q_stack", "n"), ("q_wind", "n"), ("n", "e"), ("b", "f")], ["-"],
                  gd([0.05, 0.0, 0.01], [0.02, 0.0], [0.67, 0.5, 1.0], [-0.33, 0.0, 0.5]),
                  errors=[("-", [0.01, 0.01, 1.0, -3.0], [], "NoValue")]))
    out.append(Fn("power_law_fit", [], ["c", "n", "r2"], [([], s) for s in fit_data(density)],
                  "cond", [("dp", "p"), ("q", "p")],
                  [("c", [], [[], []], "InvalidInput:dp"),
                   ("c", [], [[10.0], [1.0]], "InvalidInput:dp"),
                   ("n", [], [[10.0, 20.0], [1.0]], "InvalidInput:q"),
                   ("n", [], [[10.0, 10.0, 10.0], [1.0, 2.0, 3.0]], "NoValue")]))
    out.append(Fn("rc1_time_constant", [("r", "p"), ("c", "p")], ["-"],
                  [*gd([0.01, 0.001, 1.0], [1e6, 1e5, 1.0]), p(1e30, 1e30)]))
    out.append(Fn("rc1_steady", [("r", "p"), ("t_out", "f"), ("q", "f")], ["-"],
                  gd([0.005, 0.05], [-10.0, 0.0, 20.0], [-1000.0, 0.0, 2000.0])))
    step_args = [("r", "p"), ("c", "p"), ("dt", "n"), ("t0", "f"), ("t_out", "f"), ("q", "f")]
    out.append(Fn("rc1_step", step_args, ["-"],
                  densify([p(r, c, dt, t0, to, q) for (r, c), dt, t0, to, q in itertools.product(
                      TN, [60.0, 0.0, 1e-6, 1.0, 3600.0, 1e7], [20.0, -5.0], [-10.0, 10.0],
                      [0.0, 1500.0])], density)))
    set_args = [("r", "p"), ("c", "p"), ("dt", "p"), ("t0", "f"), ("t_out", "f"), ("t_set", "f")]
    out.append(Fn("rc1_heat_for_setpoint", set_args, ["-"],
                  [*densify([p(r, c, dt, t0, to, ts)
                             for (r, c), dt, t0, to, ts in itertools.product(
                      TN, [600.0, 1.0, 3600.0, 1e6], [15.0, 22.0], [-10.0, 5.0], [21.0])], density),
                   p(1.0, 1.0, 1e-30, 0.0, 0.0, 1e10)]))
    net_err = [("air", [*n, 10.0, 0.0, 0.0], [], "NoValue") for n in NO_PATH]
    out.append(Fn("two_node_steady", [*NET_ARGS, ("t_out", "f"), ("q_air", "f"),
                                      ("q_mass", "f")], ["air", "mass"],
                  densify([p(*n, to, qa, qm) for n, to, qa, qm in itertools.product(
                      NETS, [-5.0, 10.0], [0.0, 1000.0], [0.0, 300.0])], density), errors=net_err))
    out.append(Fn("two_node_time_constants", NET_ARGS, ["long", "short"],
                  densify([p(*n) for n in NETS], density),
                  errors=[("long", n, [], "NoValue") for n in NO_PATH]))
    out.append(Fn("two_node_step", [*NET_ARGS, ("dt", "n"), ("state", "f"), ("state", "f"),
                                    ("t_out", "f"), ("q_air", "f"), ("q_mass", "f")],
                  ["air", "mass"],
                  densify([p(*n, dt, s0, s1, to, qa, 0.0)
                           for n, dt, (s0, s1), to, qa in itertools.product(
                      NETS, [600.0, 0.0, 1e-3, 3600.0, 1e6], [(20.0, 15.0), (-5.0, 30.0)],
                      [-5.0], [0.0, 1000.0])], density),
                  errors=[("air", [*n, 60.0, 20.0, 15.0, 0.0, 0.0, 0.0], [], "NoValue")
                          for n in NO_PATH]))
    return out


# ---------------------------------------------------------------------------------------
# Rows.


@dataclass
class Row:
    """One fixture row."""

    function: str
    variant: str
    a: list[float]
    lst: list[list[float]]
    error: str = "-"
    o: mp.mpf | None = None
    scale: float = 0.0
    err_units: float = 0.0
    x: float | None = None
    k: int = 0


@dataclass
class Stats:
    """Counters of one file."""

    s_diff: mp.mpf = field(default_factory=lambda: mp.mpf(0))
    s_rows: int = 0
    dropped: int = 0
    x_kept: dict[str, int] = field(default_factory=dict)
    x_dropped: dict[str, int] = field(default_factory=dict)
    mirror_err: dict[tuple[str, str], float] = field(default_factory=dict)


def text(v: float) -> str:
    """Return the shortest round-trip text of a float."""
    return repr(float(v))


def to_mp(a: list[float]) -> list[mp.mpf]:
    """Return exact mpf values."""
    return [mp.mpf(v) for v in a]


class Gen:
    """The rows of one fixture file (one float type)."""

    def __init__(self, dtype: type, density: int = 1) -> None:
        """Set the type of the file and the grid density."""
        self.t = dtype
        self.density = density
        self.eps = float(np.finfo(dtype).eps)
        self.max = float(np.finfo(dtype).max)
        self.tiny = float(np.finfo(dtype).tiny)
        self.rows: list[Row] = []
        self.st = Stats()

    def rnd(self, v: float) -> float:
        """Return v rounded to the type of the file, as a float."""
        with np.errstate(all="ignore"):
            return float(self.t(v))

    def oracle(self, fn: Fn, variant: str, a: list[float], lst: list[list[float]]) -> mp.mpf:
        """Return route O (raises formulas.NoValueError)."""
        with mp.workdps(70):
            return mp.mpf(F.ROUTES[fn.name][0](variant, to_mp(a), [to_mp(s) for s in lst]))

    def scale(self, fn: Fn, variant: str, row: Row) -> float:
        """Return the scale of a value row."""
        o = row.o
        assert o is not None
        if fn.scale == "abs":
            if fn.name in {"hdd_hourly", "cdd_hourly"}:
                n = len(row.lst[0])
                return float(abs(o) + (mp.fsum(abs(mp.mpf(v)) for v in row.lst[0])
                                       + n * abs(mp.mpf(row.a[0]))) / 24)
            if fn.name == "degree_day_sum":
                n = len(row.lst[0]) // 2
                return float(abs(o) + mp.fsum(abs(mp.mpf(v)) for v in row.lst[0])
                             + n * abs(mp.mpf(row.a[0])))
            return float(abs(o) + mp.fsum(abs(mp.mpf(v)) for v in row.a))
        total = abs(o)
        with mp.workdps(70):
            for i, v in enumerate(row.a):
                total += self.term(fn, variant, row, ("a", i, 0), v)
            for j, seg in enumerate(row.lst):
                for i, v in enumerate(seg):
                    total += self.term(fn, variant, row, ("l", j, i), v)
        return float(total)

    def term(self, fn: Fn, variant: str, row: Row, where: tuple, v: float) -> mp.mpf:
        """Return |v d o / d v| by a central difference at 70 digits."""
        if v == 0:
            return mp.mpf(0)
        h = abs(mp.mpf(v)) * mp.mpf(10) ** -30

        def at(dv: mp.mpf) -> mp.mpf:
            a = to_mp(row.a)
            lst = [to_mp(s) for s in row.lst]
            kind, j, i = where
            if kind == "a":
                a[j] += dv
            else:
                lst[j][i] += dv
            return mp.mpf(F.ROUTES[fn.name][0](variant, a, lst))

        try:
            d = (at(h) - at(-h)) / (2 * h)
        except F.NoValueError:
            return mp.mpf(0)
        return abs(mp.mpf(v) * d)

    def value_row(self, fn: Fn, variant: str, a: list[float], lst: list[list[float]]) -> None:
        """Compute one valid point: routes O, S, X, the mirror and the scale."""
        row = Row(fn.name, variant, a, lst)
        typed = [self.t(v) for v in a]
        typed_l = [[self.t(v) for v in s] for s in lst]
        try:
            o = self.oracle(fn, variant, a, lst)
        except F.NoValueError:
            o = None
        if o is not None and abs(o) > self.max:
            o = None
        try:
            mv = M.run(fn.name, variant, typed, typed_l)
        except M.MirrorNoValueError:
            mv = None
        if (o is None) != (mv is None):
            msg = f"{fn.name} {variant} {a} {lst}: oracle {o} mirror {mv}"
            raise GenError(msg)
        if o is None:
            row.error = "NoValue"
            self.rows.append(row)
            return
        if o != 0 and abs(o) < self.tiny:
            self.st.dropped += 1
            return
        row.o = o
        row.scale = self.scale(fn, variant, row)
        self.check_s(fn, variant, row)
        unit = self.eps * row.scale
        assert mv is not None
        diff = abs(float(mp.mpf(float(mv)) - o))
        if unit == 0:
            if diff != 0:
                msg = f"{fn.name} {a}: zero scale and a mirror error"
                raise GenError(msg)
        else:
            row.err_units = diff / unit
        if row.err_units > MIRROR_LIMIT:
            msg = f"{fn.name} {variant} {a}: mirror error {row.err_units:.3g} units"
            raise GenError(msg)
        self.route_x(fn, variant, row)
        self.rows.append(row)

    def check_s(self, fn: Fn, variant: str, row: Row) -> None:
        """Stop when routes O and S differ by more than S_TOL * scale."""
        with mp.workdps(F.S_DIGITS):
            s = mp.mpf(F.ROUTES[fn.name][1](variant, to_mp(row.a), [to_mp(x) for x in row.lst]))
        d = abs(s - row.o) / row.scale if row.scale > 0 else abs(s - row.o)
        self.st.s_rows += 1
        self.st.s_diff = max(self.st.s_diff, d)
        if d > S_TOL:
            msg = f"{fn.name} {variant} {row.a}: routes O and S differ by {mp.nstr(d, 5)}"
            raise GenError(msg)

    def route_x(self, fn: Fn, variant: str, row: Row) -> None:
        """Set route X when it exists and is within X_TOL * scale of o."""
        xf = F.ROUTES[fn.name][2]
        if xf is None:
            return
        x = xf(variant, list(row.a), [list(s) for s in row.lst])
        if x is None or row.o is None:
            return
        if abs(x - float(row.o)) <= X_TOL * row.scale:
            row.x = x
            self.st.x_kept[fn.name] = self.st.x_kept.get(fn.name, 0) + 1
        else:
            self.st.x_dropped[fn.name] = self.st.x_dropped.get(fn.name, 0) + 1

    def error_rows(self, fn: Fn) -> None:
        """Add the input error rows: each bad value of each argument, and the extra rows."""
        base_a, base_l = fn.points[0]
        v0 = fn.variants[0]
        for i, (name, rule) in enumerate(fn.args):
            for bad in BAD[rule]:
                a = list(base_a)
                a[i] = bad
                self.rows.append(Row(fn.name, v0, a, base_l, f"InvalidInput:{name}"))
        for j, (name, rule) in enumerate(fn.lists):
            for bad in BAD[rule]:
                lst = [list(s) for s in base_l]
                lst[j][0] = bad
                self.rows.append(Row(fn.name, v0, list(base_a), lst, f"InvalidInput:{name}"))
        for variant, a, lst, error in fn.errors:
            self.rows.append(Row(fn.name, variant, a, lst, error))

    def run(self) -> None:
        """Compute every row of the file and set the tolerance factors."""
        for fn in functions(self.density):
            start = len(self.rows)
            for variant in fn.variants:
                for a, lst in fn.points:
                    ra = [self.rnd(v) for v in a]
                    rl = [[self.rnd(v) for v in s] for s in lst]
                    if not all(map(math.isfinite, ra + [v for s in rl for v in s])):
                        continue
                    self.value_row(fn, variant, ra, rl)
            self.error_rows(fn)
            self.set_k(fn, self.rows[start:])

    def set_k(self, fn: Fn, rows: list[Row]) -> None:
        """Set k per variant: the smallest power of two >= 4 * mirror error, at least 16."""
        for variant in fn.variants:
            vals = [r for r in rows if r.variant == variant and r.error == "-"]
            worst = max((r.err_units for r in vals), default=0.0)
            self.st.mirror_err[(fn.name, variant)] = worst
            k = K_FLOOR
            while k < 4 * worst:
                k *= 2
            for r in vals:
                r.k = k


# ---------------------------------------------------------------------------------------
# Output.

HEADER_TEXT = [
    ("# eps = 2^-52 (f64 file) or 2^-23 (f32 file); the inputs of the f32 file are rounded to "
    "f32 and the oracle is computed at the rounded inputs; an oracle value is the nearest "
    "binary64 value; route O: mpmath at 70 digits"),
    ("# columns: function; variant ('-', a selector of the output or of the method, see the "
    "test files); args: the scalar arguments in the order of the signature, ';'-separated "
    "('-': none); list: the slice arguments, '|'-separated, each ';'-separated ('()': an "
    "empty slice; '-': none)"),
    ("# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name> "
    "(Error::InvalidInput with that name); o: the oracle value ('-' for an error row)"),
    ("# route O check: |y - o| <= k * eps * scale. scale: for the degree-day functions of one "
    "day |o| + sum of |argument|; for hdd_hourly and cdd_hourly |o| + (sum of |temps| + n "
    "|base|) / 24; for degree_day_sum |o| + sum of |t_min| + |t_max| + |base| over the days; "
    "for the other functions |o| + sum of |a * d o / d a| over the arguments and the slice "
    "elements a (the condition of the value)"),
    ("# k: the smallest power of two >= 4 * (largest error of the float mirror of the stated "
    "method in this type, tools/oracle/mirror.py, in units of eps * scale) per function and "
    "variant, at least 16"),
    ("# x (route X): scipy or numpy in float64 (PLAN.md: independent for the sine, fit, rc1 "
    "step and two-node functions, a coarse check elsewhere); '-': none, or dropped (farther "
    "than 1e-6 * scale from o); check |y - x| <= k * eps * scale + |x - o|"),
]


def lst_text(lst: list[list[float]]) -> str:
    """Return the text of the list column."""
    if not lst:
        return "-"
    return "|".join(";".join(text(v) for v in s) if s else "()" for s in lst)


def header(gen: Gen, n_rows: int, date: str) -> list[str]:
    """Return the header lines of one fixture file."""
    st = gen.st
    gen_line = (
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
        f"python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; date {date}"
    )
    kind = "f32" if gen.t is np.float32 else "f64"
    worst = ", ".join(f"{n}/{v} {e:.2f}" for (n, v), e in st.mirror_err.items())
    xs = ", ".join(f"{n} {st.x_kept.get(n, 0)}/{st.x_kept.get(n, 0) + st.x_dropped.get(n, 0)}"
                   for n in sorted(set(st.x_kept) | set(st.x_dropped)))
    return [
        gen_line,
        f"# file: {kind} values of every function of the plan; {n_rows} rows",
        *HEADER_TEXT,
        *([(f"# density: {gen.density} (grids and sampled row counts K times today's, today's "
            "points kept)")] if gen.density > 1 else []),
        (f"# largest difference of routes O and S in units of scale: {mp.nstr(st.s_diff, 3)} "
        f"over {st.s_rows} rows"),
        f"# largest mirror error per function/variant (units of eps * scale): {worst}",
        f"# route X values kept / computed: {xs}",
        f"# rows not written (a value below the smallest normal value of the type): {st.dropped}",
    ]


def write(dtype: type, date: str, density: int = 1,
          folder: pathlib.Path = FIX) -> tuple[str, int]:
    """Write one fixture file; return its name and its number of data rows."""
    gen = Gen(dtype, density)
    gen.run()
    out = []
    for r in gen.rows:
        val = r.error == "-"
        out.append("\t".join([
            r.function, r.variant, ";".join(text(v) for v in r.a) if r.a else "-",
            lst_text(r.lst), r.error, text(float(r.o)) if val and r.o is not None else "-",
            text(r.scale) if val else "-", str(r.k) if val else "-",
            text(r.x) if val and r.x is not None else "-",
        ]))
    name = "values_f32.tsv" if dtype is np.float32 else "values.tsv"
    lines = [*header(gen, len(out), date), "\t".join(COLUMNS), *out]
    (folder / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{name}: {len(out)} rows; O-S {mp.nstr(gen.st.s_diff, 3)}; dropped {gen.st.dropped}")
    return name, len(out)


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--density", type=int, default=1)
    ap.add_argument("--out", type=pathlib.Path)
    args = ap.parse_args()
    if args.density < 1:
        ap.error("--density must be at least 1")
    dense = args.density > 1
    if dense and args.out is None:
        ap.error("--out is required when --density is greater than 1")
    folder = args.out if dense else FIX
    if dense and folder.resolve() == FIX.resolve():
        ap.error("--out must not be tests/fixtures/")
    folder.mkdir(parents=True, exist_ok=True)
    try:
        files = [write(np.float64, args.date, args.density, folder),
                 write(np.float32, args.date, args.density, folder)]
    except GenError as e:
        print(f"gen_fixtures: {e}", file=sys.stderr)
        sys.exit(1)
    if dense:
        return
    sources = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
    m = [("# sha256 of each fixture file and of the generator sources; rows = data rows (0 for a"
         " source file). Written by tools/oracle/gen_fixtures.py; checked by"
         " tools/check_fixtures.py.")]
    m += [f"{hashlib.sha256((FIX / n).read_bytes()).hexdigest()}  {c}  tests/fixtures/{n}"
          for n, c in files]
    m += [f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}" for s in sources]
    (FIX / "MANIFEST").write_text("\n".join(m) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
