"""Generate independent Hitchin O/S values and target-type mirror bounds."""
import argparse
import datetime as dt
import importlib
import pathlib
import platform
from importlib.metadata import version

import numpy as np

mp = importlib.import_module("mpmath")


def generate(dtype: type[np.float32] | type[np.float64], date: dt.date) -> None:
    """Round inputs first, compare O/S, then measure the stable float mirror."""
    eps = float(np.finfo("f4" if dtype is np.float32 else "f8").eps)
    rows = [[x, 0, [0.2, 0.71, 3][i % 3], 28 + i % 4]
            for i, x in enumerate([-60, -1e-9, 0, 1e-9, 60])]
    rows += [[np.nan, 0, 1, 30], [0, np.inf, 1, 30], [0, 0, 0, 30], [0, 0, 1, 0]]
    rows += [[-1e38, 0, 1, 30]]
    lines = [(f"# gen_hitchin.py v1; {date}; Python {platform.python_version()}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {version('scipy')}"),
             ("# O 70 digits; S 100 digits (mpmath limit at zero); X plain float64; "
             "bound k*eps*scale; scale=|o|+days*(|t|+|base|); k power of 2 >=4*mirror error")]
    for i, raw in enumerate(rows):
        a = [dtype(v) for v in raw]
        enc = ";".join(repr(float(v)) for v in a)
        name = "cdd_monthly_hitchin" if i % 2 else "hdd_monthly_hitchin"
        issue = next((n for j, (n, v) in enumerate(
            zip(["t_mean", "base", "k", "days"], a, strict=True))
            if not np.isfinite(v) or (j >= 2 and v <= 0)), None)
        prefix = f"{name}\t{enc}\t"
        if issue:
            lines.append(prefix + f"{issue}\t0\t0\t0\tnan")
            continue
        with mp.workdps(70):
            t, b, k, d = [mp.mpf(float(v)) for v in a]
            x = (t - b) if i % 2 else (b - t)
            o = d * x / (1 - mp.exp(-k * x)) if x else d / k
        with mp.workdps(100):
            s = (d * x / (1 - mp.exp(-k * x)) if x else
                 mp.limit(lambda z, d=d, k=k: d * z / (1 - mp.exp(-k * z)), 0))
            assert mp.almosteq(o, s, rel_eps=mp.mpf("1e-60"), abs_eps=mp.mpf("1e-60"))
        with np.errstate(all="ignore"):
            xx = (a[0] - a[1]) if i % 2 else (a[1] - a[0])
            z = a[2] * xx
            mirror = (a[3] * xx / -np.expm1(-z) if xx > 0 else
                      a[3] * abs(xx) * np.exp(z) / -np.expm1(z) if xx < 0 else a[3] / a[2])
            cross = float(d) * float(x) / (1 - np.exp(-float(k * x))) if x else float(d / k)
        if not np.isfinite(mirror):
            lines.append(prefix + "NoValue\t0\t0\t0\tnan")
            continue
        scale = abs(o) + d * (abs(t) + abs(b))
        bound = 4
        while bound < 4 * abs(float(mirror) - o) / (eps * scale):
            bound *= 2
        lines.append(
            prefix + f"ok\t{mp.nstr(o, 70)}\t{bound}\t{mp.nstr(scale, 70)}\t{float(cross)!r}"
        )
    lines.append(lines[2].replace("hdd_monthly_hitchin", "degree_days_hitchin_months"))
    suffix = "_f32" if dtype is np.float32 else ""
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    (target / f"hitchin{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    for target in (np.float64, np.float32):
        generate(target, parser.parse_args().date)
