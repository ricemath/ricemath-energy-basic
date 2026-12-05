"""Generate independent neutral-level and stack-flow references (version 1)."""

import argparse
import datetime as dt
import importlib
import math
import pathlib
import platform

import numpy as np

# These oracle-only packages are provided by the dedicated generator environment.
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
brentq = importlib.import_module("scipy.optimize").brentq

def invalid(a: list[float]) -> str | None:
    """Classify input errors before the independent root calculations."""
    if len(a) == 4:
        return "InvalidInput:leaks"
    for z, c, n in zip(a[4::3], a[5::3], a[6::3], strict=True):
        for name, value, ok in (("z", z, True), ("c", c, c >= 0), ("n", n, 0 < n <= 1)):
            if not math.isfinite(value) or not ok:
                return f"InvalidInput:{name}"
    for name, v in zip(["rho_out", "g", "t_in", "t_out"], a[:4], strict=True):
        if not math.isfinite(v) or v <= 0:
            return f"InvalidInput:{name}"
    return "NoValue" if a[2] == a[3] or min(a[4::3]) == max(a[4::3]) else None

def flows(a: list, h: object) -> list:
    """Evaluate the signed pressure power law without the code under test."""
    rho, g, ti, to = a[:4]
    pressures = [rho * g * (z - h) * ((ti - to) / ti) for z in a[4::3]]
    return [c * abs(p) ** n * (1 if p > 0 else -1)
            for c, n, p in zip(a[5::3], a[6::3], pressures, strict=True)]
def values(a: list, h: object) -> list:
    """Return level, total inflow and individual flows."""
    q = flows(a, h)
    return [h, -sum(v for v in q if v < 0), *q]

def generate(dtype: type[np.float32] | type[np.float64], date: str) -> None:
    """Measure per-component mirror bounds and write O and independent X values."""
    cases = []
    for count in range(2, 7):
        ti, to = (300, 280) if count % 2 == 0 else (280, 300)
        leaks = [v for i in range(count) for v in (i * 2 - 3, 0.01 * (i + 1), 0.5 + i / 10)]
        cases.append([1.2, 9.81, ti, to, *leaks])
    base = [1.2, 9.81, 300, 300.0001, 0, 0.02, 0.5, 4, 0.03, 1]
    cases.extend((base, base[:4]))
    for i, value in ((0, 0), (1, -1), (2, math.nan), (3, math.inf),
                     (4, math.nan), (5, -1), (6, 0), (6, 1.1)):
        bad = base.copy()
        bad[i] = value
        cases.append(bad)
    cases.extend(([1.2, 9.81, 300, 300, *base[4:]], [*base[:7], 0, 0.03, 1]))
    lines = [f"# tools/oracle/gen_neutral_level.py version 1; date {date}; precision 70 digits",
             f"# Python {platform.python_version()}; mpmath {mp.__version__};",
             f"# numpy {np.__version__}; scipy {scipy.__version__}",
             "# O: bracketed mpmath findroot; X: scipy brentq; inputs rounded to target type",
             "# |y-o| <= k eps scale; k = power of two >= 16 and >= 4 mirror error/(eps scale)",
             "# vector order: level;inflow;q...; scales: |h|+|zmin|+|zmax| and |o|+sum |q|",
             ]
    eps = float(np.finfo("float32" if dtype is np.float32 else "float64").eps)
    for index, raw in enumerate(cases):
        a = [dtype(v) for v in raw]
        xargs = [float(v) for v in a]
        encoded = ";".join(repr(v) for v in xargs)
        key = "neutral_level" if index % 2 == 0 else "stack_flows"
        issue = invalid(xargs)
        if issue:
            lines.append(f"{key}\t{encoded}\t{issue}\t0\t16\t0\t0")
            continue
        lo, hi = min(a[4::3]), max(a[4::3])
        exact = [mp.mpf(float(v)) for v in a]
        root = mp.findroot(lambda h, a=exact: sum(flows(a, h)), (float(lo), float(hi)),
                           solver="bisect", maxsteps=300)
        oracle = values(exact, root)
        x = values(xargs, brentq(lambda h, a=xargs: sum(flows(a, h)), float(lo), float(hi),
                                xtol=5e-324, rtol=4 * np.finfo(float).eps))
        tolerance = dtype(4) * dtype(eps) * abs(lo) + dtype(4) * dtype(eps) * abs(hi)
        for _ in range(200):
            if hi - lo <= tolerance:
                break
            mid = dtype(0.5) * lo + dtype(0.5) * hi
            if (sum(flows(a, mid), dtype(0)) > 0) == (a[2] > a[3]):
                lo = mid
            else:
                hi = mid
        mirror = values(a, dtype(0.5) * lo + dtype(0.5) * hi)
        scales = [abs(oracle[0]) + abs(min(exact[4::3])) + abs(max(exact[4::3]))]
        scales += [abs(v) + sum(abs(q) for q in oracle[2:]) for v in oracle[1:]]
        ks = [2 ** max(4, math.ceil(math.log2(max(1, float(4 * abs(m - o) / (eps * s))))))
              for m, o, s in zip(mirror, oracle, scales, strict=True)]
        columns = [";".join(mp.nstr(v, 72) for v in vs) for vs in (oracle, ks, scales, x)]
        lines.append(f"{key}\t{encoded}\tok\t" + "\t".join(columns))
    suffix = "_f32" if dtype is np.float32 else ""
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    (target / f"neutral_level{suffix}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    with mp.workdps(70):
        for kind in (np.float64, np.float32):
            generate(kind, parser.parse_args().date.isoformat())
