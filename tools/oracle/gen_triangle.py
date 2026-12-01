"""Generate independent triangle references; no library under test is called."""

import argparse
import datetime as dt
import math
import pathlib
import platform
from collections.abc import Iterator

import mpmath as mp
import numpy as np
import scipy

Scalar = np.float32 | np.float64


def area(lo: mp.mpf, hi: mp.mpf, base: mp.mpf, *, heating: bool) -> mp.mpf:
    """Integrate a linear half day, with arithmetic supplied by the caller."""
    mean = lo / 2 + hi / 2
    if heating:
        if base >= hi:
            return base - mean
        if base <= lo:
            return lo * 0
        return (base - lo) * (base - lo) / (2 * (hi - lo))
    if base <= lo:
        return mean - base
    if base >= hi:
        return lo * 0
    return (hi - base) * (hi - base) / (2 * (hi - lo))


def mirror(a: list[Scalar], dtype: type[Scalar], *, heating: bool) -> Scalar:
    """Mirror each floating operation, including intermediate rounding."""
    lo, hi, *rest = a
    base = rest[-1]

    def single(low: Scalar) -> Scalar:
        mean = dtype(0.5) * low + dtype(0.5) * hi
        outside = base >= hi if heating else base <= low
        zero = base <= low if heating else base >= hi
        if outside:
            return base - mean if heating else mean - base
        if zero:
            return dtype(0)
        height = base - low if heating else hi - base
        return height * height / (dtype(2) * (hi - low))

    if len(a) == 3:
        return single(lo)
    return dtype(0.5) * single(lo) + dtype(0.5) * single(rest[0])


def cases(dtype: type[Scalar], *, double: bool) -> Iterator[tuple[list[Scalar], str]]:
    """Cover flat, narrow, wide, negative and asymmetric days and invalid inputs."""
    for low, high, next_low in [
        (0, 20, 5),
        (-30, -5, -40),
        (10, 10, 10),
        (1, 1.00001, 0.99999),
        (-1e10, 1e10, -2e10),
        (20, 40, 40),
    ]:
        lo, hi = dtype(low), dtype(high)
        for base in [
            lo - dtype(1),
            lo,
            np.nextafter(lo, hi),
            dtype(0.5) * lo + dtype(0.5) * hi,
            np.nextafter(hi, lo),
            hi,
            hi + dtype(1),
        ]:
            yield [lo, hi, dtype(next_low), base] if double else [lo, hi, base], "ok"
    normal = [dtype(v) for v in ([0, 20, 5, 10] if double else [0, 20, 10])]
    names = ["t_min", "t_max", "t_min_next", "base"] if double else ["t_min", "t_max", "base"]
    for index, name in enumerate(names):
        for bad in [np.nan, np.inf, -np.inf]:
            args = normal.copy()
            args[index] = dtype(bad)
            yield args, name
    for index, value in [(1, -1), (2, 21)] if double else [(1, -1)]:
        args = normal.copy()
        args[index] = dtype(value)
        yield args, names[index]
    yield [dtype(np.nan)] * len(normal), "t_min"
    args = normal.copy()
    args[1], args[-1] = dtype(-1), dtype(np.nan)
    yield args, "t_max"
    large = dtype(np.finfo(dtype).max * dtype(0.75))
    for sign in [-1, 1]:
        yield [dtype(sign) * large] * (len(normal) - 1) + [-dtype(sign) * large], "ok"


def numeric(name: str, args: list[Scalar], dtype: type[Scalar]) -> str:
    """Return O, measured bound and independent coarse X quadrature."""
    heating = name.startswith("hdd")
    exact = [mp.mpf(float(v)) for v in args]
    lo, hi, *rest = exact
    o = area(lo, hi, rest[-1], heating=heating)
    if len(args) == 4:
        o = (o + area(rest[0], hi, rest[-1], heating=heating)) / 2
    y = mirror(args, dtype, heating=heating)
    if not np.isfinite(y):
        return "NoValue\t-\t-\t-\t-"
    scale = abs(o) + sum(abs(v) for v in exact)
    units = abs(mp.mpf(float(y)) - o) / (mp.mpf(float(np.finfo(dtype).eps)) * scale) if scale else 0
    k = 2 ** max(4, math.ceil(mp.log(max(1, 4 * units), 2)))
    u = np.linspace(0, 1, 4097)
    profile = float(args[0]) * (1 - u) + float(args[1]) * u
    if len(args) == 4:
        profile = np.stack((profile, float(args[2]) * (1 - u) + float(args[1]) * u))
    gap = float(args[-1]) - profile if heating else profile - float(args[-1])
    x = float(np.mean(np.trapezoid(np.maximum(gap, 0), u)))
    return f"ok\t{mp.nstr(o, 65)}\t{k}\t{mp.nstr(scale, 65)}\t{x:.17g}"


def main() -> None:
    """Write deterministic reference files for the supplied generation date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    date = parser.parse_args().date
    mp.mp.dps = 60
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(parents=True, exist_ok=True)
    for dtype, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        lines = [
            (
                f"# gen_triangle.py v1; Python {platform.python_version()}; "
                f"mpmath {mp.__version__}; numpy {np.__version__}; "
                f"scipy {scipy.__version__}; {date}; 60 digits"
            ),
            "# |y-o| <= k eps scale; scale=|o|+sum|args|; k power of two >=16, >=4x mirror error",
            "# function\targuments (comma separated)\tstatus/name\to\tk\tscale\tx",
        ]
        for name in [
            "hdd_single_triangle",
            "cdd_single_triangle",
            "hdd_double_triangle",
            "cdd_double_triangle",
        ]:
            for args, status in cases(dtype, double="double" in name):
                with np.errstate(over="ignore", invalid="ignore"):
                    result = (
                        numeric(name, args, dtype) if status == "ok" else f"{status}\t-\t-\t-\t-"
                    )
                lines.append(f"{name}\t{','.join(str(float(v)) for v in args)}\t{result}")
        (target / f"triangle{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
