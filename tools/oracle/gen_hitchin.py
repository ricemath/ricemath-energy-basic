"""Generate independent Hitchin O/S references and target-type mirror bounds."""

import argparse
import datetime as dt
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy


def generate(dtype: type[np.float32] | type[np.float64], date: dt.date) -> None:
    """Write at most sixty rows with rounded target inputs and measured bounds."""
    rows = [
        [x, 0, k, 28 + i % 4]
        for i, x in enumerate([-60, -1e-9, 0, 1e-9, 20, 60])
        for k in [0.2, 0.71, 3]
    ]
    rows += [[0, 0, 0, 30], [0, 0, -1, 30], [0, 0, 1, 0], [0, 0, 1, -1]]
    rows += [[math.nan, 0, 1, 30], [0, math.inf, 1, 30], [0, 0, math.inf, 30], [0, 0, 1, math.nan]]
    rows += [[-1e38, 0, 1, 30]]
    lines = [
        (f"# gen_hitchin.py version 1; {date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}"),
        "# O: 70 digits; S: 100 digits with mpmath limit at zero; X: plain float64",
        ("# bound: k eps scale; scale=|o|+days*(|t|+|base|); "
        "k power of two >=4 and >=4*mirror error/(eps*scale)"),
    ]
    for raw in rows:
        a = [dtype(v) for v in raw]
        enc = ";".join(repr(float(v)) for v in a)
        issue = next(
            (
                n
                for i, (n, v) in enumerate(zip(["t_mean", "base", "k", "days"], a, strict=True))
                if not np.isfinite(v) or (i >= 2 and v <= 0)
            ),
            None,
        )
        for sign, name in [(1, "hdd_monthly_hitchin"), (-1, "cdd_monthly_hitchin")]:
            prefix = f"{name}\t{enc}\t"
            if issue:
                lines.append(prefix + f"{issue}\t0\t0\t0\tnan")
                continue
            with mp.workdps(70):
                t, b, k, days = [mp.mpf(float(v)) for v in a]
                x = sign * (b - t)
                o = days * x / (1 - mp.exp(-k * x)) if x else days / k
            with mp.workdps(100):
                s = (
                    days * x / (1 - mp.exp(-k * x))
                    if x
                    else mp.limit(lambda z, d=days, c=k: d * z / (1 - mp.exp(-c * z)), 0)
                )
                assert mp.almosteq(o, s, rel_eps=mp.mpf("1e-60"), abs_eps=mp.mpf("1e-60"))
            with np.errstate(all="ignore"):
                xx = dtype(sign) * (a[1] - a[0])
                z = a[2] * xx
                mirror = (
                    a[3] * xx / -np.expm1(-z)
                    if xx > 0
                    else a[3] * abs(xx) * np.exp(z) / -np.expm1(z)
                    if xx < 0
                    else a[3] / a[2]
                )
                xf = float(x)
                cross = float(days) * xf / (1 - np.exp(-float(k) * xf)) if xf else float(days / k)
            if not np.isfinite(mirror):
                lines.append(prefix + "NoValue\t0\t0\t0\tnan")
                continue
            scale = abs(o) + days * (abs(t) + abs(b))
            bound = 4
            while bound < 4 * abs(float(mirror) - o) / (float(np.finfo(dtype).eps) * scale):
                bound *= 2
            lines.append(
                prefix + f"ok\t{mp.nstr(o, 72)}\t{bound}\t{mp.nstr(scale, 72)}\t{float(cross)!r}"
            )
    lines.append(
        next(r for r in lines if r.startswith("hdd_monthly_hitchin")).replace(
            "hdd_monthly_hitchin", "degree_days_hitchin_months", 1
        )
    )
    suffix = "_f32" if dtype is np.float32 else ""
    (
        pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / f"hitchin{suffix}.tsv"
    ).write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    for target in [np.float64, np.float32]:
        generate(target, parser.parse_args().date)
