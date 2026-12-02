"""Generate tracer gas air change rate references without calling the Rust implementation."""

import argparse
import datetime as dt
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

FUNCTIONS = ("ach_from_decay", "ach_from_decay_series", "ach_from_constant_injection")


def series_rows(rng: np.random.Generator) -> list[list[list[float]]]:
    """Return decay series: exact data, then seeded noise, 2 to 12 points."""
    rows = []
    for n, rate in [(2, 0.3), (3, 0.05), (4, 1.0), (5, 2.5), (6, 20.0), (8, 0.5)]:
        t = [round(i * 0.25 + 0.0625 * i, 6) for i in range(n)]
        rows.append([t, [400.0 + 1200.0 * math.exp(-rate * x / 4) for x in t], [400.0]])
    for n in [2, 3, 5, 7, 9, 12]:
        rate = float(rng.uniform(0.05, 20.0))
        t = sorted(float(x) for x in rng.uniform(0.0, 2.0 / rate, n))
        t[0] = 0.0
        t[-1] = max(t[-1], 1e-3 + t[-2])
        c = [
            420.0 + 900.0 * math.exp(-rate * x) * (1 + float(rng.normal(0, 0.01)))
            for x in t
        ]
        rows.append([t, c, [420.0]])
    rows.append([[0.0, 1.0, 2.0], [500.0, 650.0, 800.0], [400.0]])  # rising
    rows.append([[0.0, 1.0, 2.0], [400.001, 400.002, 400.0015], [400.0]])  # near c_out
    rows.append([[0.0, 1e-6, 2e-6], [1000.0, 999.999, 999.998], [400.0]])
    rows.append([[10.0, 10.5, 11.0, 11.5], [900.0, 700.0, 560.0, 450.0], [400.0]])
    return rows


def decay_rows() -> list[list[list[float]]]:
    """Return two-point rows: rates 0.05 to 20, close readings, readings near c_out."""
    rows = []
    for rate in [0.05, 0.1, 0.3, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0]:
        c1 = 400.0 + 1200.0 * math.exp(-rate * 0.5)
        rows.append([[1600.0], [c1], [400.0], [0.5]])
    for rel in [1e-6, -1e-6, 5e-7, 1e-9]:
        rows.append([[1000.0], [1000.0 * (1 - rel)], [400.0], [1.0]])
    for gap in [1e-3, 1e-6]:
        rows.append([[400.0 + 2 * gap], [400.0 + gap], [400.0], [0.25]])
    rows.append([[900.0], [500.0], [0.0], [1.0]])
    rows.append([[900.0], [500.0], [-50.0], [2.0]])
    rows.append([[900.0], [800.0], [420.0], [1e-3]])
    rows.append([[900.0], [1000.0], [420.0], [1.0]])  # rising: negative rate
    return rows


def injection_rows() -> list[list[list[float]]]:
    """Return injection rows."""
    rows = []
    for rate, conc, c_out, vol in [
        (2.0, 5.0, 1.0, 100.0),
        (0.001, 0.002, 0.0, 250.0),
        (5.0, 400.0, 400.0 * (1 - 1e-6), 300.0),
        (1e-4, 1e3, 4e2, 1e-2),
        (20.0, 3.0, 1.0, 1.0),
        (0.05, 8.0, 0.0, 12.5),
        (3.0, 1e3, 999.9999, 80.0),
        (1.0, 7.0, -3.0, 60.0),
    ]:
        rows.append([[rate], [conc], [c_out], [vol]])
    return rows


def errors() -> dict[str, list[list[list[float]]]]:
    """Return one-fault rows for each function."""
    nan, inf = math.nan, math.inf
    decay = [[900.0], [500.0], [400.0], [1.0]]
    series = [[0.0, 1.0, 2.0], [900.0, 700.0, 560.0], [400.0]]
    inj = [[2.0], [5.0], [1.0], [100.0]]
    out: dict[str, list[list[list[float]]]] = {f: [] for f in FUNCTIONS}
    for i in range(4):
        for bad in [nan, inf]:
            row = [list(x) for x in decay]
            row[i] = [bad]
            out["ach_from_decay"].append(row)
    out["ach_from_decay"] += [
        [[400.0], [500.0], [400.0], [1.0]],
        [[900.0], [300.0], [400.0], [1.0]],
        [[900.0], [500.0], [400.0], [0.0]],
        [[900.0], [500.0], [400.0], [-1.0]],
    ]
    out["ach_from_decay_series"] += [
        [[0.0], [900.0], [400.0]],
        [[0.0, 1.0], [900.0], [400.0]],
        [[0.0, nan, 2.0], series[1], [400.0]],
        [series[0], [900.0, inf, 560.0], [400.0]],
        [series[0], series[1], [nan]],
        [series[0], [900.0, 400.0, 560.0], [400.0]],
        [[1.0, 1.0, 1.0], series[1], [400.0]],
    ]
    out["ach_from_decay"].append([[1e308], [1e-308 + 400.0], [400.0], [1e-308]])
    for i in range(4):
        for bad in [nan, -inf]:
            row = [list(x) for x in inj]
            row[i] = [bad]
            out["ach_from_constant_injection"].append(row)
    out["ach_from_constant_injection"] += [
        [[2.0], [1.0], [1.0], [100.0]],
        [[0.0], [5.0], [1.0], [100.0]],
        [[1e308], [2.0], [1.0], [1e-300]],
    ]
    return out


NAMES = {
    "ach_from_decay": ["c0", "c1", "c_out", "dt"],
    "ach_from_decay_series": ["times", "conc", "c_out"],
    "ach_from_constant_injection": ["rate", "conc", "c_out", "volume"],
}


def invalid(function: str, a: list[list[float]]) -> str | None:
    """Return the first violated name, in the order of the public checks."""
    names = NAMES[function]
    if function == "ach_from_decay_series":
        t, c, co = a[0], a[1], a[2][0]
        if len(t) < 2:
            return "times"
        if len(c) != len(t):
            return "conc"
        if not all(math.isfinite(x) for x in t):
            return "times"
        if not all(math.isfinite(x) for x in c):
            return "conc"
        if not math.isfinite(co):
            return "c_out"
        if any(x <= co for x in c):
            return "conc"
        return "times" if len(set(t)) == 1 else None
    v = [x[0] for x in a]
    positive = {"dt", "rate", "volume"}
    for name, value in zip(names, v, strict=True):
        if not math.isfinite(value) or (name in positive and value <= 0):
            return name
    if function == "ach_from_decay":
        return "c0" if v[0] <= v[2] else "c1" if v[1] <= v[2] else None
    return "conc" if v[1] <= v[2] else None


def evaluate(function: str, a: list[list], cast) -> float:
    """Evaluate in mpmath (cast is mp.mpf) or in a NumPy type with the Rust operation order."""
    v = [[cast(x) for x in part] for part in a]
    if function == "ach_from_decay":
        c0, c1, co, d = (x[0] for x in v)
        ratio = (c0 - c1) / (c1 - co)
        log1p = mp.log1p if cast is mp.mpf else np.log1p
        return float(log1p(ratio) / d)
    if function == "ach_from_constant_injection":
        r, c, co, vol = (x[0] for x in v)
        return float(r / ((c - co) * vol))
    t, c, co = v[0], v[1], v[2][0]
    log = mp.log if cast is mp.mpf else np.log
    y = [log(x - co) for x in c]
    n = len(t)
    mt = sum(t[1:], t[0]) / n
    my = sum(y[1:], y[0]) / n
    stt = sum(((x - mt) * (x - mt) for x in t[1:]), (t[0] - mt) * (t[0] - mt))
    sty = sum(
        ((t[i] - mt) * (y[i] - my) for i in range(1, n)), (t[0] - mt) * (y[0] - my)
    )
    return float(-(sty / stt))


def x_route(function: str, a: list[list[float]]) -> float:
    """Return the independent float64 value: polyfit for the series, plain forms otherwise."""
    if function == "ach_from_decay_series":
        t, c, co = np.array(a[0]), np.array(a[1]), a[2][0]
        return float(-np.polyfit(t, np.log(c - co), 1)[0])
    v = [x[0] for x in a]
    if function == "ach_from_decay":
        return math.log((v[0] - v[:3][2]) / (v[1] - v[2])) / v[3]
    return v[0] / ((v[1] - v[2]) * v[3])


def scale_of(function: str, a: list[list[float]], o: mp.mpf) -> mp.mpf:
    """Return |o| + sum |arg d o / d arg| by central differences at working precision."""
    total = abs(o)
    for i, part in enumerate(a):
        for j, x in enumerate(part):
            h = mp.mpf(10) ** -25 * (abs(mp.mpf(x)) if x else 1)
            hi = [[mp.mpf(q) for q in p] for p in a]
            lo = [[mp.mpf(q) for q in p] for p in a]
            hi[i][j] += h
            lo[i][j] -= h
            slope = (evaluate_mp(function, hi) - evaluate_mp(function, lo)) / (2 * h)
            total += abs(mp.mpf(x) * slope)
    return total


def evaluate_mp(function: str, a: list[list]) -> mp.mpf:
    """Evaluate in mpmath and keep the full precision."""
    if function == "ach_from_decay":
        c0, c1, co, d = (x[0] for x in a)
        return mp.log1p((c0 - c1) / (c1 - co)) / d
    if function == "ach_from_constant_injection":
        r, c, co, vol = (x[0] for x in a)
        return r / ((c - co) * vol)
    t, c, co = a[0], a[1], a[2][0]
    y = [mp.log(x - co) for x in c]
    n = len(t)
    mt = mp.fsum(t) / n
    my = mp.fsum(y) / n
    return -mp.fsum((t[i] - mt) * (y[i] - my) for i in range(n)) / mp.fsum(
        (x - mt) ** 2 for x in t
    )


def encode(a: list[list[float]]) -> str:
    """Encode arguments: parts joined by ';', list items by ','."""
    return ";".join(",".join(repr(float(x)) for x in part) for part in a)


def generate(dtype: type[np.float32] | type[np.float64], date: str) -> None:
    """Write O and X route values with measured power-of-two error bounds."""
    suffix = "_f32" if dtype is np.float32 else ""
    lines = [
        f"# generator: tools/oracle/gen_tracer_gas.py version 1; date: {date}",
        (
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        "# Route O: mpmath 70 digits; route X: numpy.polyfit (series), float64 forms otherwise",
        "# bound: |y-o| <= k eps scale; scale = |o| + sum |a do/da| over every argument",
        "# k: power of two >= 16 and >= 4 * float mirror error / (eps scale)",
        "# args: parts joined by ';', list items by ','",
        "# function\targs\terror\to\tk\tscale\tx",
    ]
    eps = float(np.finfo(dtype).eps)
    rng = np.random.default_rng(20261201)
    groups = {
        "ach_from_decay": decay_rows(),
        "ach_from_decay_series": series_rows(rng),
        "ach_from_constant_injection": injection_rows(),
    }
    bad = errors()
    for function in FUNCTIONS:
        for raw in groups[function] + bad[function]:
            args = [[float(dtype(x)) for x in part] for part in raw]
            enc = encode(args)
            issue = invalid(function, args)
            if issue:
                lines.append(f"{function}\t{enc}\tInvalidInput:{issue}\t0\t16\t0\t0")
                continue
            with np.errstate(all="ignore"):
                mirror = evaluate(function, args, dtype)
                oracle_args = [[mp.mpf(x) for x in p] for p in args]
                oracle = evaluate_mp(function, oracle_args)
            if not math.isfinite(mirror) or not math.isfinite(float(oracle)):
                lines.append(f"{function}\t{enc}\tNoValue\t0\t16\t0\t0")
                continue
            scale = max(scale_of(function, args, oracle), mp.mpf("1e-300"))
            ratio = 4 * abs(mp.mpf(mirror) - oracle) / (eps * scale)
            k = 16
            while k < ratio:
                k *= 2
            x = x_route(function, args)
            lines.append(
                f"{function}\t{enc}\tok\t{mp.nstr(oracle, 65)}\t{k}\t{mp.nstr(scale, 65)}\t{x!r}"
            )
    assert len(lines) - 7 <= 60 * 1 + 3, "too many rows"
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(exist_ok=True)
    (target / f"tracer_gas{suffix}.tsv").write_text(
        "\n".join(lines) + "\n", encoding="utf-8"
    )


def main() -> None:
    """Generate both supported types for an explicit date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    options = parser.parse_args()
    mp.mp.dps = 70
    for dtype in [np.float64, np.float32]:
        generate(dtype, options.date.isoformat())


if __name__ == "__main__":
    main()
