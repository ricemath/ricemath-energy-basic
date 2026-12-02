"""Generate independent variable-base regression references; no library under test is called."""

import argparse
import datetime as dt
import math
import pathlib
import platform
from collections.abc import Callable, Iterator, Sequence
from typing import Any

import mpmath as mp  # pyright: ignore[reportMissingImports]
import numpy as np  # pyright: ignore[reportMissingImports]
import scipy  # pyright: ignore[reportMissingImports]
import scipy.stats  # pyright: ignore[reportMissingImports]

Ctor = Callable[[Any], Any]
Case = tuple[str, str, list[float], list[float], list[float], str]
GOLDEN_STEPS = 60


def regress(
    t: list[float], e: list[float], base: float, ctor: Ctor, *, heating: bool
) -> list[Any] | None:
    """Centred two-pass sums in type ctor: intercept, slope, r squared; None if no spread."""
    zero = ctor(0)
    b = ctor(base)
    x = [max((b - ctor(v)) if heating else (ctor(v) - b), zero) for v in t]
    y = [ctor(v) for v in e]
    n = ctor(len(x))
    mx, my = sum(x, zero) / n, sum(y, zero) / n
    sxx = sum([(a - mx) * (a - mx) for a in x], zero)
    sxy = sum([(a - mx) * (c - my) for a, c in zip(x, y, strict=True)], zero)
    syy = sum([(c - my) * (c - my) for c in y], zero)
    if sxx == 0:
        return None
    slope = sxy / sxx
    r2 = ctor(1) if syy == 0 else min(sxy * sxy / (sxx * syy), ctor(1))
    return [my - slope * mx, slope, r2]


def search(
    t: list[float],
    e: list[float],
    span: tuple[float, float, int],
    ctor: Ctor,
    *,
    heating: bool,
) -> tuple[list[Any], bool] | None:
    """Grid then golden-section search in type ctor; the flag is True when best grid values tie."""
    lo, hi, steps = ctor(span[0]), ctor(span[1]), span[2]
    width = (hi - lo) / ctor(steps)
    grid = []
    for j in range(steps + 1):
        base = hi if j == steps else lo + ctor(j) * width
        fit = regress(t, e, base, ctor, heating=heating)
        if fit is not None:
            grid.append((base, fit[2]))
    if not grid:
        return None
    best = grid[0]
    for item in grid[1:]:
        if item[1] > best[1]:
            best = item
    others = sorted((r for b, r in grid if b != best[0]), reverse=True)
    tie = bool(others) and abs(best[1] - others[0]) <= ctor(1e-6) * abs(best[1])
    a, b = max(best[0] - width, lo), min(best[0] + width, hi)
    ratio = (ctor(5) ** ctor(0.5) - ctor(1)) * ctor(0.5)
    for _ in range(GOLDEN_STEPS):
        c, d = b - (b - a) * ratio, a + (b - a) * ratio
        fits = [regress(t, e, v, ctor, heating=heating) for v in (c, d)]
        sc, sd = [ctor(-1) if f is None else f[2] for f in fits]
        a, b = (a, d) if sc > sd else (c, b)
    base = (a + b) * ctor(0.5)
    fit = regress(t, e, base, ctor, heating=heating)
    return None if fit is None else ([base, *fit], tie)


def series(
    rng: Any, n: int, base: float, *, heating: bool, dtype: Any
) -> tuple[list[float], list[float]]:
    """Seasonal mean temperatures and energy from a known base plus seeded noise."""
    phase = rng.uniform(0, 2 * math.pi)
    idx = np.arange(n)
    t = 12 + 12 * np.sin(2 * math.pi * idx / n + phase) + rng.normal(0, 1.5, n)
    gap = np.maximum(base - t, 0) if heating else np.maximum(t - base, 0)
    e = rng.uniform(2, 8) + rng.uniform(0.5, 3) * gap + rng.normal(0, 1.0, n)
    return [float(dtype(v)) for v in t], [float(dtype(v)) for v in e]


def cases(dtype: Any) -> Iterator[Case]:
    """Deterministic ok rows (status ok) and error rows for one type."""
    rng = np.random.default_rng(20261201)
    sizes = [12, 12, 24, 36, 52, 60, 90, 120, 12, 24, 52, 365]
    for kind in ("heating", "cooling"):
        for i, n in enumerate(sizes):
            base = float(rng.uniform(9, 20))
            t, e = series(rng, n, base, heating=kind == "heating", dtype=dtype)
            yield "degree_day_regression", kind, [float(dtype(base))], t, e, "ok"
            lo, hi, steps = (
                float(dtype(base - 6)),
                float(dtype(base + 6)),
                12 + 2 * (i % 5),
            )
            yield "variable_base_fit", kind, [lo, hi, float(steps)], t, e, "ok"
        for n in (12, 24):
            base = float(rng.uniform(9, 20))
            t, e = series(rng, n, base, heating=kind == "heating", dtype=dtype)
            yield "variable_base_fit", kind, [4.0, 26.0, 10.0], t, e, "ok"
        t, e = series(rng, 12, 14.0, heating=kind == "heating", dtype=dtype)
        far = -50.0 if kind == "heating" else 90.0
        yield "degree_day_regression", kind, [far], t, e, "NoValue"
        far_hi = -30.0 if kind == "heating" else 100.0
        far_lo = -40.0 if kind == "heating" else 80.0
        yield "variable_base_fit", kind, [far_lo, far_hi, 5.0], t, e, "NoValue"
        yield "degree_day_regression", kind, [14.0], t[:2], e[:2], "t_mean"
        yield "degree_day_regression", kind, [14.0], t, e[:-1], "energy"
        yield "degree_day_regression", kind, [14.0], [math.nan, *t[1:]], e, "t_mean"
        yield "degree_day_regression", kind, [14.0], t, [*e[:-1], math.inf], "energy"
        yield "degree_day_regression", kind, [math.nan], t, e, "base"
        yield "variable_base_fit", kind, [10.0, 10.0, 10.0], t, e, "base_hi"
        yield "variable_base_fit", kind, [10.0, 20.0, 1.0], t, e, "steps"
        yield "variable_base_fit", kind, [math.nan, 20.0, 10.0], t, e, "base_lo"
        yield "variable_base_fit", kind, [10.0, math.inf, 10.0], t, e, "base_hi"


def fmt(values: Sequence[Any]) -> str:
    """Comma separated shortest repr of floats."""
    return ",".join(str(float(v)) for v in values)


def row(case: Case, dtype: Any) -> str | None:
    """One TSV line, or None when the case must be left out."""
    name, kind, params, t, e, status = case
    heating = kind == "heating"
    shown = fmt(params) if len(params) == 1 else f"{fmt(params[:2])},{int(params[2])}"
    head = f"{name}\t{kind}\t{shown}\t{fmt(t)}\t{fmt(e)}\t"
    if status != "ok":
        return head + f"{status}\t-\t-\t-\t-"
    mpf = mp.mpf
    if name == "degree_day_regression":
        o, y = (regress(t, e, params[0], c, heating=heating) for c in (mpf, dtype))
        base_x = mpf(params[0])
    else:
        spans = (params[0], params[1], int(params[2]))
        a = search(t, e, spans, mpf, heating=heating)
        b = search(t, e, spans, dtype, heating=heating)
        if a is None or b is None or a[1] or b[1]:
            return None
        o, y = a[0], b[0]
        base_x = o[0]
    if o is None or y is None:
        return None
    mean_in = mp.fsum(abs(mpf(v)) for v in t + e) / (len(t) + len(e))
    eps = mpf(float(np.finfo(dtype).eps))
    scales = [abs(v) + mean_in for v in o]
    units = max(
        abs(mpf(float(a)) - b) / (eps * s) for a, b, s in zip(y, o, scales, strict=True)
    )
    k = 2 ** max(4, math.ceil(mp.log(max(1, 16 * units), 2)))
    if k > 2 ** (np.finfo(dtype).nmant - 8):
        return None
    lin = scipy.stats.linregress(
        [float(max((base_x - v) if heating else (v - base_x), 0)) for v in t], e
    )
    xs = [float(lin.intercept), float(lin.slope), float(lin.rvalue) ** 2]
    if name == "variable_base_fit":
        xs = [float(base_x), *xs]
    return head + f"ok\t{fmt(o)}\t{k}\t{fmt(scales)}\t{fmt(xs)}"


def main() -> None:
    """Write deterministic reference files for the supplied generation date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    date = parser.parse_args().date
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(parents=True, exist_ok=True)
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        header = (
            f"# gen_variable_base.py v1; Python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; "
            f"scipy {scipy.__version__}; {date}; 60 digits"
        )
        lines = [
            header,
            (
                "# |y-o| <= k eps scale per value; scale=|o|+sum|inputs|/n; k=2^n >=16, "
                ">=4x float mirror error; X is scipy linregress at the oracle base"
            ),
            "# function\tkind\tparams\tt_mean\tenergy\tstatus/name\to\tk\tscale\tx",
        ]
        for case in cases(dtype):
            with np.errstate(over="ignore", invalid="ignore"):
                with mp.workdps(60):
                    line = row(case, dtype)
            if line is not None:
                lines.append(line)
        (target / f"variable_base{suffix}.tsv").write_text(
            "\n".join(lines) + "\n", encoding="utf-8"
        )


if __name__ == "__main__":
    main()
