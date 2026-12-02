"""Generate bin fixtures independently using exact fractions, numpy X, and a float mirror."""

import argparse
import importlib.metadata
import math
import pathlib
import platform
from fractions import Fraction as Q

import numpy as np
from numpy.typing import NDArray

type Case = tuple[str, str, list[float], list[float], list[float], str]
type DType = type[np.float32 | np.float64]


def evaluate(
    fn: str, variant: str, arrays: list[NDArray[np.float32 | np.float64]], dtype: DType
) -> tuple[list[Q], list[float], list[float]] | None:
    """Compute exact O, public numpy X, and the stated arithmetic mirror independently."""
    a, t, h = arrays
    aq, tq, hq = [[Q(float(v)) for v in seq] for seq in (a, t, h)]
    if fn == "temperature_bins":
        edges = [a[0] + dtype(j) * a[1] for j in range(1, len(h))]
        if not all(np.isfinite(edges)):
            return None
        o = hq.copy()
        mirror = h.copy()
        for value, exact in zip(t, tq, strict=True):
            index = sum(exact >= aq[0] + j * aq[1] for j in range(1, len(h)))
            o[index] += 1
            mirror[sum(value >= edge for edge in edges)] += dtype(1)
        wide_edges = float(a[0]) + np.arange(1, len(h), dtype=np.float64) * float(a[1])
        x = np.histogram(np.asarray(t, dtype=np.float64), [-np.inf, *wide_edges, np.inf])[0] + h
    else:
        base = aq[0] if fn == "degree_days_from_bins" else aq[1]
        d = [max(v - base if variant == "cooling" else base - v, Q(0)) for v in tq]
        o = [sum((hours * delta for hours, delta in zip(hq, d, strict=True)), Q(0))]
        o[0] *= Q(1, 24) if fn == "degree_days_from_bins" else aq[0] / aq[2]
        base_t = a[0] if fn == "degree_days_from_bins" else a[1]
        raw = t - base_t if variant == "cooling" else base_t - t
        acc = dtype(0)
        for hours, delta in zip(h, raw, strict=True):
            if delta > 0:
                term = (
                    hours * delta if fn == "degree_days_from_bins" else hours * a[0] * delta / a[2]
                )
                acc += term
        mirror = [acc / dtype(24) if fn == "degree_days_from_bins" else acc]
        wide = np.asarray(t, dtype=np.float64)
        delta = np.maximum(
            wide - float(base_t) if variant == "cooling" else float(base_t) - wide, 0
        )
        factor = 1 / 24 if fn == "degree_days_from_bins" else float(a[0]) / float(a[2])
        x = [np.dot(np.asarray(h, dtype=np.float64), delta) * factor]
    return (o, [float(v) for v in mirror], [float(v) for v in x])


def write(date: str, dtype: DType, suffix: str, raw_rows: list[Case]) -> None:
    """Round inputs per type, measure power-of-two bounds, and write the fixture."""
    python_version = platform.python_version()
    header = [
        f"# generator: tools/oracle/gen_bins.py v1; date: {date}; Python {python_version}",
        "# versions: "
        + ", ".join(f"{p} {importlib.metadata.version(p)}" for p in ("numpy", "mpmath", "scipy")),
        "# O: exact fractions; X: numpy histogram/dot; mirror: left-to-right in T",
        "# bound: |y-o| <= k eps scale; k=2^j >= max(16, 4*mirror_error/(eps*scale))",
        "# scale=|o|_1 + sum |scalar and slice arguments|; X coarse: bound + 1e-6 scale",
        "# function\tvariant\targs\ttemps\thours\terror\to\tscale\tk\tx",
    ]
    rows = raw_rows.copy()
    maximum = float(np.finfo("float32" if dtype == np.float32 else "float64").max)
    edge = dtype(1)
    neighbours = [float(np.nextafter(edge, dtype(v))) for v in (0, 2)]
    rows += [
        ("temperature_bins", "-", [0.0, 1.0], [*neighbours, 0.0, 1.0, 2.0], [0.0] * 3, "-"),
        ("temperature_bins", "-", [-maximum, maximum], [0.0], [1.0] * 4, "NoValue"),
        ("degree_days_from_bins", "heating", [maximum], [-maximum], [1.0], "NoValue"),
        ("bin_energy", "-", [maximum, 18.0, 0.5], [0.0], [maximum], "NoValue"),
    ]
    for fn, variant, args, temps, hours, error in rows:
        a, t, h = [np.asarray(v, dtype=dtype) for v in (args, temps, hours)]
        out, scale, k, x = ("-", "0", 16, "-")
        if error == "NoValue":
            result = evaluate(fn, variant, [a, t, h], dtype)
            assert result is None or not all(np.isfinite(result[1]))
        if error == "-":
            result = evaluate(fn, variant, [a, t, h], dtype)
            assert result is not None
            o, mirror, reference = result
            assert all(np.isfinite(mirror))
            scale_q = sum(map(abs, o)) + sum(Q(abs(float(v))) for seq in (a, t, h) for v in seq)
            unit = Q(float(np.finfo("float32" if dtype == np.float32 else "float64").eps)) * scale_q
            measured = max((abs(Q(m) - exact) for m, exact in zip(mirror, o, strict=True)))
            while k * unit < 4 * measured:
                k *= 2
            out = ",".join(str(float(v)) for v in o)
            scale = str(float(scale_q))
            x = ",".join(str(v) for v in reference)
        lists = [",".join(str(float(v)) for v in seq) for seq in (a, t, h)]
        fields = [fn, variant, *lists, error, out, scale, str(k), x]
        header.append("\t".join(fields))
    path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / f"bins{suffix}.tsv"
    path.write_text("\n".join(header) + "\n", encoding="utf-8")


if __name__ == "__main__":
    rows: list[Case] = []
    rng = np.random.default_rng(731)
    for i in range(30):
        t = [round(rng.uniform(-20, 30), 3) for _ in range(1 + i % 48)]
        width = 1 + i % 2
        t += [-10.0, -10.0 + width, -10.0 + 8 * width]
        h = [float(i % 3)] * (1 + i % 8)
        rows.append(("temperature_bins", "-", [-10.0, width], t, h, "-"))
        h = [float(rng.integers(25)) for _ in t]
        rows.extend(
            (
                ("degree_days_from_bins", "cooling" if i % 2 else "heating", [18.3], t, h, "-"),
                ("bin_energy", "-", [0.0 if i == 0 else 2.7, 18.3, 0.85], t, h, "-"),
            )
        )
    for fn, a in (
        ("temperature_bins", [0.0, 1.0]),
        ("degree_days_from_bins", [18.0]),
        ("bin_energy", [2.0, 18.0, 0.8]),
    ):
        name = "temps" if fn == "temperature_bins" else "bin_temps"
        rows.extend(
            (fn, "-", a, t, [0.0], f"InvalidInput:{name}")
            for t in ([], [math.nan], [math.inf], [-math.inf], [0.0, math.nan])
        )
        rows.extend(
            (fn, "-", a, [0.0], h, "InvalidInput:hours")
            for h in ([], [-1.0], [math.nan], [math.inf], [0.0, -1.0])
        )
        names = (
            ["lowest", "width"]
            if fn == "temperature_bins"
            else ["base"]
            if fn == "degree_days_from_bins"
            else ["ua", "balance", "efficiency"]
        )
        for j, name in enumerate(names):
            for bad in (math.nan, math.inf):
                b = a.copy()
                b[j] = bad
                rows.append((fn, "-", b, [0.0], [0.0], f"InvalidInput:{name}"))
        rows.append(
            (
                fn,
                "-",
                [math.nan] * len(a),
                [0.0],
                [-1.0],
                "InvalidInput:lowest" if fn == "temperature_bins" else "InvalidInput:hours",
            )
        )
        if fn != "temperature_bins":
            rows.extend(
                (
                    (fn, "-", a, [0.0, 1.0], [0.0], "InvalidInput:hours"),
                    (fn, "-", [math.nan] * len(a), [math.nan], [-1.0], "InvalidInput:bin_temps"),
                )
            )
        else:
            rows.extend(
                (
                    (fn, "-", [math.nan, 0.0], [math.nan], [-1.0], "InvalidInput:temps"),
                    (fn, "-", [0.0, 0.0], [0.0], [0.0], "InvalidInput:width"),
                    (fn, "-", [0.0, -1.0], [0.0], [0.0], "InvalidInput:width"),
                )
            )
    rows.append(("bin_energy", "-", [-1.0, 18.0, 1.0], [0.0], [1.0], "InvalidInput:ua"))
    rows.extend(
        ("bin_energy", "-", [1.0, 18.0, bad], [0.0], [1.0], "InvalidInput:efficiency")
        for bad in (0.0, -1.0)
    )
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with np.errstate(over="ignore", invalid="ignore"):
        write(args.date, np.float64, "", rows)
        write(args.date, np.float32, "_f32", rows)
