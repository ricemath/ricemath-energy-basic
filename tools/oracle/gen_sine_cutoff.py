"""Generate upper-cutoff references without calling the Rust implementation."""

import argparse
import math
import pathlib
import platform
from collections.abc import Iterator

import mpmath as mp
import numpy as np
import scipy

Scalar = mp.mpf | np.float32 | np.float64
DType = type[np.float32] | type[np.float64]


def single(
    day: list[Scalar],
    base: Scalar,
    upper: Scalar,
    *,
    vertical: bool,
    dtype: DType | None = None,
) -> Scalar:
    """Evaluate the closed form in mpmath or a per-type numpy float mirror."""
    lo, hi = day
    cast = mp.mpf if dtype is None else dtype
    half, one = cast(0.5), cast(1)
    pi = mp.pi if dtype is None else cast(np.pi)
    asin = mp.asin if dtype is None else np.arcsin
    sqrt = mp.sqrt if dtype is None else np.sqrt
    mean, amp = half * lo + half * hi, half * hi - half * lo

    def cooling(b: Scalar) -> Scalar:
        if b <= lo:
            return mean - b
        if b >= hi:
            return cast(0)
        s = (b - mean) / amp
        return ((mean - b) * (half * pi - asin(s)) + amp * sqrt((one - s) * (one + s))) / pi

    horizontal = cooling(base) - cooling(upper)
    if not vertical or upper >= hi:
        return horizontal
    fraction = one if upper < lo else (half * pi - asin((upper - mean) / amp)) / pi
    return horizontal - (upper - base) * fraction


def evaluate(args: list[Scalar], *, vertical: bool, dtype: DType | None = None) -> Scalar:
    """Average the two independent sine halves for the double method."""
    lo, hi, *rest = args
    base, upper = rest[-2:]
    y = single([lo, hi], base, upper, vertical=vertical, dtype=dtype)
    if len(args) == 5:
        half = mp.mpf(0.5) if dtype is None else dtype(0.5)
        return half * y + half * single([rest[0], hi], base, upper, vertical=vertical, dtype=dtype)
    return y


def error(args: list[Scalar]) -> str | None:
    """Check arguments in signature order, independently of the implementation."""
    names = ["t_min", "t_max", "base", "upper"]
    if len(args) == 5:
        names.insert(2, "t_min_next")
    for name, value in zip(names, args, strict=True):
        if not np.isfinite(value):
            return name
        if name == "t_max" and value < args[0]:
            return name
        if name == "t_min_next" and value > args[1]:
            return name
        if name == "upper" and value <= args[-2]:
            return name
    return None


def cases(*, double: bool) -> Iterator[list[float]]:
    """Cover endpoints, adjacent floats, flat days, both halves, and invalid inputs."""
    for lo, hi, base in [
        (-10, 20, -15),
        (5, 25, 10),
        (10, 20, 0),
        (-30, -10, -25),
        (8, 8, 0),
        (0, 30, 15),
        (0, 1, -1),
    ]:
        for upper in [
            base + 0.5,
            max(base + 1, lo),
            max(base + 1, (lo + hi) / 2),
            max(base + 1, hi),
            max(base + 1, hi + 5),
            max(base + 1, hi - (hi - lo) * 1e-7),
        ]:
            yield [lo, hi, *([lo + (hi - lo) / 3] if double else []), base, upper]
    normal = [0, 20, *([5] if double else []), 10, 15]
    for index in range(len(normal)):
        for invalid in [math.nan, math.inf, -math.inf]:
            row = normal.copy()
            row[index] = invalid
            yield row
    for upper in [9, 10]:
        yield [0, 20, *([5] if double else []), 10, upper]
    yield [20, 0, *([5] if double else []), 10, 15]
    if double:
        yield [0, 20, 21, 10, 15]
    yield [3e38, 3e38, *([3e38] if double else []), -3e38, 3.1e38]


def integration(args: list[Scalar], *, vertical: bool) -> float:
    """Route X: numpy trapezoid on 100,000 intervals, independent of the closed form."""
    lo, hi, *rest = map(float, args)
    base, upper = rest[-2:]
    theta = np.linspace(-np.pi / 2, 3 * np.pi / 2, 100001)

    def day(low: float) -> float:
        temps = 0.5 * low + 0.5 * hi + (0.5 * hi - 0.5 * low) * np.sin(theta)
        values = (
            np.maximum(temps - base, 0)
            if vertical
            else np.maximum(np.minimum(temps, upper) - base, 0)
        )
        if vertical:
            values = np.where(temps > upper, 0, values)
        return np.trapezoid(values, theta) / (2 * np.pi)

    return day(lo) if len(args) == 4 else 0.5 * day(lo) + 0.5 * day(rest[0])


def generate(dtype: DType, date: str) -> None:
    """Write generated rows with measured power-of-two bounds and provenance."""
    lines = [
        f"# generator: tools/oracle/gen_sine_cutoff.py version 1; date: {date}",
        (
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        "# Route O: mpmath 60 digits; route X: numpy trapezoid, 100000 intervals",
        "# bound: |y-o| <= k eps scale; scale = |o| + sum |argument|",
        "# k: power of two >= 16 and >= 4 * numpy float mirror error / (eps scale)",
        "# function\targuments\tstatus\to\tk\tscale\tx",
    ]
    eps = mp.mpf(float(np.finfo(dtype).eps))
    for double in [False, True]:
        for vertical in [False, True]:
            kind = "double" if double else "single"
            method = "vertical" if vertical else "horizontal"
            name = f"cdd_{kind}_sine_{method}"
            for raw in cases(double=double):
                args = list(map(dtype, raw))
                encoded = ",".join(repr(float(v)) for v in args)
                status = error(args)
                if status:
                    lines.append(f"{name}\t{encoded}\t{status}\t0\t16\t0\t0")
                    continue
                exact = [mp.mpf(float(v)) for v in args]
                oracle = evaluate(exact, vertical=vertical)
                with np.errstate(all="ignore"):
                    mirror = evaluate(args, vertical=vertical, dtype=dtype)
                if not np.isfinite(mirror):
                    lines.append(f"{name}\t{encoded}\tNoValue\t0\t16\t0\t0")
                    continue
                scale = abs(oracle) + sum(map(abs, exact))
                ratio = 4 * abs(mp.mpf(float(mirror)) - oracle) / (eps * scale)
                k = 16
                while k < ratio:
                    k *= 2
                x = float(integration(args, vertical=vertical))
                lines.append(
                    f"{name}\t{encoded}\tok\t{mp.nstr(oracle, 65)}\t{k}\t"
                    f"{mp.nstr(scale, 65)}\t{x!r}"
                )
    suffix = "_f32" if dtype == np.float32 else ""
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(exist_ok=True)
    (target / f"sine_cutoff{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Generate both supported types with an explicit reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    mp.mp.dps = 60
    for dtype in [np.float64, np.float32]:
        generate(dtype, options.date)


if __name__ == "__main__":
    main()
