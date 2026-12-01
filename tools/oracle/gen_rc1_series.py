"""Generate independent 1R1C slice simulation oracle tables.

Run with the project oracle environment:
    python -I tools/oracle/gen_rc1_series.py --date YYYY-MM-DD
"""
from __future__ import annotations

import argparse
import datetime as dt
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy import signal

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "data"
FUNCTIONS = ("rc1_simulate", "rc1_heat_for_setpoints")


def cases() -> list[tuple[str, list[float]]]:
    """Return deterministic simulation and setpoint cases."""
    rows: list[tuple[str, list[float]]] = []
    for n in (1, 4, 12, 30):
        for i in range(4):
            r, c, dt = (0.002 + 0.003 * i), (2e5 + 1e5 * i), 60.0 + 1800.0 * i
            t0, base = -5.0 + i * 3.0, 10.0 - i
            args = [r, c, dt, t0, float(n), base]
            rows.append(("sim", args))
            rows.append(("set", [*args, t0 + 2.0]))
    return rows


def oracle(kind: str, a: list[float], dtype: type) -> tuple[float, float, float, str]:
    """Calculate the high-precision result, bound scale, and optional X value."""
    r, c, dt, t0, count, base = a[:6]
    n = int(count)
    seq = [base + 2.0 * math.sin(k * 0.7) for k in range(n)]
    target = a[6] if kind == "set" else None
    last = mp.mpf("0")
    with mp.workdps(60):
        mr, mc, md = map(mp.mpf, (str(dtype(r)), str(dtype(c)), str(dtype(dt))))
        e = -mp.expm1(-md / (mr * mc))
        start = mp.mpf(str(dtype(t0)))
        scale = abs(start)
        if kind == "sim":
            for k, outside in enumerate(seq):
                to = mp.mpf(str(dtype(outside)))
                q = mp.mpf(str(dtype(base + 100.0 * math.cos(k * 0.2))))
                ss = to + mr * q
                scale += abs(ss - start) + abs(md / (mr * mc))
                start = start + (ss - start) * e
                last = start
        else:
            for outside in seq:
                to = mp.mpf(str(dtype(outside)))
                ts = mp.mpf(str(dtype(target)))
                ss = start + (ts - start) / e
                last = (ss - to) / mr
                scale += abs(ts - start) / abs(e) + abs((ss - to) / mr)
                start = ts
        o = float(last)
    # Bound scale follows PLAN's sum-of-step-argument conditioning rule.
    eps = np.finfo(dtype).eps
    mirror = dtype(o)
    err = abs(float(mirror) - o) / (eps * max(scale, mp.mpf("1e-300")))
    k = max(16, 2 ** math.ceil(math.log2(max(1.0, 4.0 * err))))
    x = "-"
    if dtype is np.float64 and kind == "sim":
        q = np.array([base + 100.0 * math.cos(j * 0.2) for j in range(n)], dtype=np.float64)
        tout = np.array(seq, dtype=np.float64)
        # scipy discrete state-space response, zero-order-held recurrence.
        A = math.exp(-float(dtype(dt)) / (float(dtype(r)) * float(dtype(c))))
        B = (1.0 - A)
        state = t0
        for outside, heat in zip(tout, q, strict=True):
            state = A * state + B * (outside + r * heat)
        _, y = signal.dlsim(([B], [1.0, -A], 1.0), q + tout / r, t=np.arange(n))
        # The transfer response starts from zero; add the decaying initial state.
        x = repr(float(r * y[-1, 0] + float(dtype(t0)) * A**n))
        if not math.isfinite(float(y[-1, 0])):
            x = "-"
    return o, float(scale), float(k), x


def write(dtype: type, date: str) -> None:
    """Write one generated oracle table."""
    path = OUT / ("rc1_series_f32.tsv" if dtype is np.float32 else "rc1_series.tsv")
    OUT.mkdir(parents=True, exist_ok=True)
    rows = []
    for kind, a in cases():
        fn = FUNCTIONS[0] if kind == "sim" else FUNCTIONS[1]
        o, scale, k, x = oracle(kind, a, dtype)
        n = int(a[4])
        if kind == "sim":
            lists = ";".join(str(dtype(a[5] + 2 * math.sin(j * 0.7))) for j in range(n))
            q = ";".join(str(dtype(a[5] + 100 * math.cos(j * 0.2))) for j in range(n))
            extra = f"{lists}|{q}"
        else:
            lists = ";".join(str(dtype(a[5] + 2 * math.sin(j * 0.7))) for j in range(n))
            extra = f"{lists}|" + ";".join([str(dtype(a[6]))] * n)
        scalars = ";".join(str(dtype(v)) for v in a[:4])
        rows.append("\t".join([fn, scalars, extra, repr(o), repr(scale), str(int(k)), x]))
    header = [
        (f"# generator tools/oracle/gen_rc1_series.py 1.0; python {platform.python_version()}; "
         f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
         f"date {date}"),
        ("# bound: |y-o| <= k eps scale; scale is |initial| plus per-step argument magnitudes; "
         "k is power of two >= 4 mirror error and >= 16"),
        ("# columns function, scalar args r;c;dt;t0, lists first=t_out then q or t_set, "
         "oracle o, scale, k, x (scipy dlsim or -)"),
        "function\targs\tlists\to\tscale\tk\tx",
        *rows,
    ]
    path.write_text("\n".join(header) + "\n", encoding="utf-8")


def main() -> None:
    """Parse options and generate the f32 and f64 tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    dt.date.fromisoformat(args.date)
    write(np.float64, args.date)
    write(np.float32, args.date)


if __name__ == "__main__":
    main()
