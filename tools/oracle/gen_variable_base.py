"""Generate independent variable-base regression references; no library under test is called."""

import argparse
import datetime as dt
import math
import pathlib
import platform
from collections.abc import Iterator

import mpmath as mp
import numpy as np
import scipy
import scipy.stats

Scalar = np.float32 | np.float64
Case = tuple[str, str, list[float], list[float], list[float], str]
GOLDEN_STEPS = 60


def degree(t: mp.mpf, base: mp.mpf, *, heating: bool) -> mp.mpf:
    """Degrees on the counted side of the base, never negative."""
    return max((base - t) if heating else (t - base), mp.mpf(0))


def regress(t: list[mp.mpf], e: list[mp.mpf], base: mp.mpf,
            *, heating: bool) -> list[mp.mpf] | None:
    """Centred two-pass regression in mpmath: intercept, slope, r squared; None if no spread."""
    x = [degree(v, base, heating=heating) for v in t]
    n = len(x)
    mx = mp.fsum(x) / n
    my = mp.fsum(e) / n
    sxx = mp.fsum((a - mx) ** 2 for a in x)
    sxy = mp.fsum((a - mx) * (b - my) for a, b in zip(x, e, strict=True))
    syy = mp.fsum((b - my) ** 2 for b in e)
    if sxx == 0:
        return None
    slope = sxy / sxx
    r2 = mp.mpf(1) if syy == 0 else min(sxy * sxy / (sxx * syy), mp.mpf(1))
    return [my - slope * mx, slope, r2]


def search_oracle(t: list[mp.mpf], e: list[mp.mpf], span: tuple[mp.mpf, mp.mpf],
                  steps: int, *, heating: bool) -> tuple[list[mp.mpf], bool] | None:
    """Grid then golden-section search in mpmath. The flag is True when the best grid values tie."""
    lo, hi = span
    width = (hi - lo) / steps
    grid = []
    for j in range(steps + 1):
        base = hi if j == steps else lo + j * width
        fit = regress(t, e, base, heating=heating)
        if fit is not None:
            grid.append((base, fit[2]))
    if not grid:
        return None
    best = grid[0]
    for item in grid[1:]:
        if item[1] > best[1]:
            best = item
    others = sorted((r for b, r in grid if b != best[0]), reverse=True)
    tie = bool(others) and abs(best[1] - others[0]) <= mp.mpf("1e-6") * abs(best[1])
    a, b = max(best[0] - width, lo), min(best[0] + width, hi)
    ratio = (mp.sqrt(5) - 1) / 2

    def score(base: mp.mpf) -> mp.mpf:
        fit = regress(t, e, base, heating=heating)
        return mp.mpf(-1) if fit is None else fit[2]

    for _ in range(GOLDEN_STEPS):
        c, d = b - (b - a) * ratio, a + (b - a) * ratio
        if score(c) > score(d):
            b = d
        else:
            a = c
    base = (a + b) / 2
    fit = regress(t, e, base, heating=heating)
    return None if fit is None else [base, *fit], tie


def regress_float(t: list[Scalar], e: list[Scalar], base: Scalar,
                  *, heating: bool) -> list[Scalar] | None:
    """Run the same method in the float type of the base, step by step."""
    dtype = type(base)
    zero = dtype(0)
    x = [max((base - v) if heating else (v - base), zero) for v in t]
    n = zero
    sx = zero
    sy = zero
    for a, b in zip(x, e, strict=True):
        n = dtype(n + dtype(1))
        sx = dtype(sx + a)
        sy = dtype(sy + b)
    mx, my = dtype(sx / n), dtype(sy / n)
    sxx = sxy = syy = zero
    for a, b in zip(x, e, strict=True):
        da, db = dtype(a - mx), dtype(b - my)
        sxx = dtype(sxx + dtype(da * da))
        sxy = dtype(sxy + dtype(da * db))
        syy = dtype(syy + dtype(db * db))
    if sxx == 0:
        return None
    slope = dtype(sxy / sxx)
    r2 = dtype(1) if syy == 0 else min(dtype(dtype(sxy * sxy) / dtype(sxx * syy)), dtype(1))
    return [dtype(my - dtype(slope * mx)), slope, r2]


def search_float(t: list[Scalar], e: list[Scalar], span: tuple[Scalar, Scalar],
                 steps: int, *, heating: bool) -> list[Scalar] | None:
    """Run the same search in the float type of the span."""
    lo, hi = span
    dtype = type(lo)
    one = dtype(1)
    steps_t = dtype(0)
    for _ in range(steps):
        steps_t = dtype(steps_t + one)
    width = dtype(dtype(hi - lo) / steps_t)
    best: tuple[Scalar, Scalar] | None = None
    index = dtype(0)
    for j in range(steps + 1):
        base = hi if j == steps else dtype(lo + dtype(index * width))
        index = dtype(index + one)
        fit = regress_float(t, e, base, heating=heating)
        if fit is not None and (best is None or fit[2] > best[1]):
            best = (base, fit[2])
    if best is None:
        return None
    a = max(lo, dtype(best[0] - width))
    b = min(hi, dtype(best[0] + width))
    ratio = dtype(dtype(np.sqrt(dtype(5))) - one) * dtype(0.5)

    def score(base: Scalar) -> Scalar:
        fit = regress_float(t, e, base, heating=heating)
        return dtype(-1) if fit is None else fit[2]

    for _ in range(GOLDEN_STEPS):
        c = dtype(b - dtype(dtype(b - a) * ratio))
        d = dtype(a + dtype(dtype(b - a) * ratio))
        if score(c) > score(d):
            b = d
        else:
            a = c
    base = dtype(dtype(a + b) * dtype(0.5))
    fit = regress_float(t, e, base, heating=heating)
    return None if fit is None else [base, *fit]


def series(rng: np.random.Generator, n: int, base: float, *, heating: bool,
           dtype: type[Scalar]) -> tuple[list[float], list[float]]:
    """Seasonal mean temperatures and energy from a known base plus seeded noise."""
    phase = rng.uniform(0, 2 * math.pi)
    idx = np.arange(n)
    t = 12 + 12 * np.sin(2 * math.pi * idx / n + phase) + rng.normal(0, 1.5, n)
    gap = np.maximum(base - t, 0) if heating else np.maximum(t - base, 0)
    e = rng.uniform(2, 8) + rng.uniform(0.5, 3) * gap + rng.normal(0, 1.0, n)
    return [float(dtype(v)) for v in t], [float(dtype(v)) for v in e]


def cases(dtype: type[Scalar]) -> Iterator[Case]:
    """Deterministic ok rows (status ok) and error rows for one type."""
    rng = np.random.default_rng(20261201)
    sizes = [12, 12, 24, 36, 52, 60, 90, 120, 12, 24, 52, 365]
    for kind in ("heating", "cooling"):
        for i, n in enumerate(sizes):
            base = float(rng.uniform(9, 20))
            t, e = series(rng, n, base, heating=kind == "heating", dtype=dtype)
            yield "degree_day_regression", kind, [float(dtype(base))], t, e, "ok"
            lo, hi, steps = float(dtype(base - 6)), float(dtype(base + 6)), 12 + 2 * (i % 5)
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


def fmt(values: list[float]) -> str:
    """Comma separated shortest repr of floats."""
    return ",".join(str(float(v)) for v in values)


def row(case: Case, dtype: type[Scalar]) -> str | None:
    """One TSV line, or None when the case must be left out."""
    name, kind, params, t, e, status = case
    heating = kind == "heating"
    shown = fmt(params) if len(params) == 1 else f"{fmt(params[:2])},{int(params[2])}"
    head = f"{name}\t{kind}\t{shown}\t{fmt(t)}\t{fmt(e)}\t"
    if status != "ok":
        return head + f"{status}\t-\t-\t-\t-"
    mt, me = [mp.mpf(v) for v in t], [mp.mpf(v) for v in e]
    inputs = [abs(v) for v in t + e]
    mean_in = mp.fsum(mp.mpf(v) for v in inputs) / len(inputs)
    eps = mp.mpf(float(np.finfo(dtype).eps))
    if name == "degree_day_regression":
        o = regress(mt, me, mp.mpf(params[0]), heating=heating)
        y = regress_float([dtype(v) for v in t], [dtype(v) for v in e], dtype(params[0]),
                          heating=heating)
        base_x = mp.mpf(params[0])
    else:
        steps = int(params[2])
        span = (mp.mpf(params[0]), mp.mpf(params[1]))
        found = search_oracle(mt, me, span, steps, heating=heating)
        if found is None or found[1]:
            return None
        o = found[0]
        y = search_float([dtype(v) for v in t], [dtype(v) for v in e],
                         (dtype(params[0]), dtype(params[1])), steps, heating=heating)
        base_x = o[0]
    if o is None or y is None:
        return None
    scales = [abs(v) + mean_in for v in o]
    units = max(abs(mp.mpf(float(a)) - b) / (eps * s) for a, b, s in zip(y, o, scales, strict=True))
    k = 2 ** max(4, math.ceil(mp.log(max(1, 16 * units), 2)))
    if k > 2 ** (np.finfo(dtype).nmant - 8):
        return None
    x_values = np.array([float(v) for v in t])
    lin = scipy.stats.linregress(
        [float(degree(mp.mpf(v), base_x, heating=heating)) for v in x_values],
        [float(v) for v in e])
    xs = [float(lin.intercept), float(lin.slope), float(lin.rvalue) ** 2]
    if name == "variable_base_fit":
        xs = [float(base_x), *xs]
    return (head + f"ok\t{fmt([float(v) for v in o])}\t{k}\t"
            f"{fmt([float(s) for s in scales])}\t{fmt(xs)}")


def main() -> None:
    """Write deterministic reference files for the supplied generation date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(parents=True, exist_ok=True)
    for dtype, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        header = (f"# gen_variable_base.py v1; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  f"scipy {scipy.__version__}; {date}; 60 digits")
        lines = [header,
                 ("# |y-o| <= k eps scale per value; scale=|o|+sum|inputs|/n; k=2^n >=16, "
                  ">=4x float mirror error; X is scipy linregress at the oracle base"),
                 "# function\tkind\tparams\tt_mean\tenergy\tstatus/name\to\tk\tscale\tx"]
        for case in cases(dtype):
            with np.errstate(over="ignore", invalid="ignore"):
                line = row(case, dtype)
            if line is not None:
                lines.append(line)
        (target / f"variable_base{suffix}.tsv").write_text("\n".join(lines) + "\n",
                                                           encoding="utf-8")


if __name__ == "__main__":
    main()
