"""Write fresh oracle points that are not in tests/fixtures/ (SVERIF-2, D2 and D3).

Fixture points of tools/oracle/gen_fixtures.py are moved by a seeded relative step, rounded to
f32 (one input row serves both types) and dropped when they equal a fixture row. Values come
from the oracle (mpmath), never typed by hand:
    python3 -I tools/sverif/fresh_points.py --date 2026-12-06 [--upstream-src PATH]
"""
from __future__ import annotations

import argparse
import importlib
import importlib.util
import pathlib
import sys
from itertools import chain
from typing import TYPE_CHECKING, Any

import mpmath as mp
import numpy as np

PREC_ATTR = "dps"

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
spec = importlib.util.spec_from_file_location("gen_fixtures", ROOT / "tools/oracle/gen_fixtures.py")
if spec is None or spec.loader is None:
    sys.exit("cannot load tools/oracle/gen_fixtures.py")
G: Any = importlib.util.module_from_spec(spec)
sys.modules["gen_fixtures"] = G
spec.loader.exec_module(G)

if TYPE_CHECKING:
    import types

PER_FUNCTION = 5
Mpf = Any  # mpmath has no type stubs; mp.mpf is a factory, not a type


def key(fn: str, variant: str, args: str, lst: str) -> tuple:
    """Return the comparison key of a row, inputs rounded to f32."""
    def r(text: str) -> tuple:
        return tuple(float(np.float32(float(v))) for v in text.split(";") if v not in ("-", "()"))
    return (fn, variant, r(args), tuple(r(s) for s in lst.split("|")))


def fixture_keys() -> set[tuple]:
    """Return the keys of both fixture files."""
    keys = set()
    for name in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests/fixtures" / name).read_text().splitlines():
            if not line.startswith(("#", "function\t")):
                f = line.split("\t")
                keys.add(key(f[0], f[1], f[2], f[3]))
    return keys


def fmt(a: list[float], lst: list[list[float]]) -> tuple[str, str]:
    """Return the args and list columns of a row."""
    return (";".join(map(repr, a)) or "-",
            "|".join(";".join(map(repr, x)) or "()" for x in lst) or "-")


def move(rng: np.random.Generator, v: float) -> float:
    """Return v moved by a seeded relative step of at most 4 percent, rounded to f32."""
    return float(np.float32(v * (1.0 + rng.uniform(-0.04, 0.04)))) if v != 0.0 else v


def in_range(names: list[str], a: list[float]) -> bool:
    """Return False when a moved point leaves the range of the function."""
    named = dict(zip(names, a, strict=False))
    if "n" in named and not 0.0 < named["n"] <= 1.0:
        return False
    if "t_max" in named and named["t_max"] < named["t_min"]:
        return False
    return not ("t_min_next" in named and named["t_min_next"] > named["t_max"])


def data_rows(name: str) -> list[list[str]]:
    """Return the data rows of tests/data/<name>.tsv and tests/data/<name>_f32.tsv, split by tab."""
    rows = []
    for suffix in ("", "_f32"):
        text = (ROOT / "tests/data" / f"{name}{suffix}.tsv").read_text().splitlines()
        rows += [ln.split("\t") for ln in text if not ln.startswith("#")]
    return rows


def max_k(rows: list[list[str]], name_col: int, st_col: int, k_col: int) -> dict[str, int]:
    """Return the largest tolerance factor k of each function in the rows."""
    kmax: dict[str, int] = {}
    for r in rows:
        if len(r) > k_col and r[st_col] in ("ok", "-") and r[k_col].isdigit():
            kmax[r[name_col]] = max(kmax.get(r[name_col], 16), int(r[k_col]))
    return kmax


def family_rows(fam: str, seen: set[tuple], rng: np.random.Generator) -> list[str]:
    """Return fresh rows of one family made with the oracle formulas of its tools/oracle module.

    Starting points are the ok rows of the family file in tests/data; each is moved by a seeded
    step and rounded to f32. The value is made by the oracle code (mpmath), the tolerance factor
    k is the largest k of the function in the f64 and f32 family files.
    """
    setattr(mp.mp, PREC_ATTR, 60)
    mod = importlib.import_module(f"gen_{fam}")
    sep, name_col = {"triangle": (",", 0), "sine_cutoff": (",", 0), "hitchin": (";", 0),
                     "wind_profile": (";", 0)}[fam]
    arg_col, st_col = {"triangle": (1, 2), "sine_cutoff": (1, 2), "hitchin": (1, 2),
                       "wind_profile": (1, 2)}[fam]
    k_col = 4
    rows = data_rows(fam)
    kmax = max_k(rows, name_col, st_col, k_col)
    out = []
    for fn in sorted({r[name_col] for r in rows if r[st_col] == "ok"}):
        src = "hdd_monthly_hitchin" if fn == "degree_days_hitchin_months" else fn
        pool = [r for r in rows if r[name_col] == src and r[2] in ("ok", "-") and r[0] == fn
                and r in rows[:len(rows) // 2]]
        made = 0
        pool = [r for r in pool if max(abs(float(v)) for v in r[arg_col].split(sep)) < 1e6]
        rng.shuffle(pool)
        pool = pool * 4
        for r in pool:
            if made == PER_FUNCTION:
                break
            a0 = [float(v) for v in r[arg_col].split(sep)]
            a = [move(rng, v) for v in a0]
            if fam == "hitchin" and not (a[2] > 0 and a[3] > 0):
                continue
            with np.errstate(all="ignore"):
                val = fam_oracle(mod, fam, fn, a)
            if val is None:
                continue
            o, scale = val
            col = ";".join(map(repr, a))
            k = key(fn, "-", col, "-")
            if k in seen:
                continue
            seen.add(k)
            made += 1
            out.append("\t".join([fn, "-", col, "-", str(mp.nstr(o, 17, min_fixed=-400,
                                                                  max_fixed=400)),
                                   repr(float(scale)), "-", str(kmax.get(fn, 16))]))
    return out


def fam_oracle(mod: types.ModuleType, fam: str, fn: str,
               a: list[float]) -> tuple[Mpf, Mpf] | None:
    """Return (value, scale) of one point from the oracle code of a family, or None."""
    ex = [mp.mpf(v) for v in a]
    if fam == "hitchin":
        t, b, k, d = ex
        x = (t - b) if fn.startswith("cdd") else (b - t)
        if x == 0:
            return None
        o = d * x / (1 - mp.exp(-k * x))
        return o, abs(o) + d * (abs(t) + abs(b))
    if fam == "wind_profile":
        o = mp.mpf(mod.evaluate(fn, ex))
        return o, abs(o) if o else mp.mpf(1)
    o = day_oracle(mod, fam, fn, a)
    return None if o is None else (o, abs(o) + sum(abs(v) for v in map(mp.mpf, a)))


def day_oracle(mod: types.ModuleType, fam: str, fn: str, a: list[float]) -> Mpf | None:
    """Return the oracle value of a triangle or cutoff sine day, or None for a bad point."""
    ex = [mp.mpf(v) for v in a]
    if ex[1] <= ex[0]:
        return None
    if fam == "sine_cutoff":
        if mod.error([np.float64(v) for v in a]) is not None:
            return None
        return mod.evaluate(ex, vertical=fn.endswith("vertical"))
    if len(ex) == 4 and ex[2] > ex[1]:
        return None
    heating = fn.startswith("hdd")
    o = mod.area(ex[0], ex[1], ex[-1], heating=heating)
    if len(ex) == 4:
        o = (o + mod.area(ex[2], ex[1], ex[-1], heating=heating)) / 2
    return o


def all_families(seen: set[tuple]) -> list[str]:
    """Return the fresh rows of the families that have their own oracle module."""
    frng = np.random.default_rng(20261209)
    out: list[str] = []
    for fam in ("triangle", "sine_cutoff", "hitchin", "wind_profile"):
        out += family_rows(fam, seen, frng)
    return out


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--upstream-src", type=pathlib.Path)
    args = ap.parse_args()
    if args.upstream_src is not None:
        sys.path.insert(0, str(args.upstream_src))
    scipy = importlib.import_module("scipy")
    upstream = f"scipy {scipy.__version__} numpy {np.__version__}" if args.upstream_src else "none"
    seen = fixture_keys()
    gen = G.Gen(np.float32)
    rng = np.random.default_rng(20261206)
    out = []
    for fn in G.functions(1):
        names = [n for n, _ in fn.args]
        for variant in fn.variants:
            pts = list(fn.points)
            rng.shuffle(pts)
            made = 0
            for a, lst in pts:
                if made == PER_FUNCTION:
                    break
                ra = [move(rng, v) for v in a]
                rl = [[move(rng, v) for v in s] for s in lst]
                flat = [*ra, *chain.from_iterable(rl)]
                if not all(np.isfinite(flat)) or not in_range(names, ra):
                    continue
                cols = fmt(ra, rl)
                k = key(fn.name, variant, *cols)
                gen.rows.clear()
                if k in seen:
                    continue
                try:
                    gen.value_row(fn, variant, ra, rl)
                except G.GenError:
                    continue
                row = gen.rows[-1] if gen.rows else None
                gen.rows.clear()
                if row is None or row.error != "-" or row.o is None:
                    continue
                seen.add(k)
                made += 1
                x = row.x if args.upstream_src else None
                fields: list[str] = [str(fn.name), str(variant), *map(str, cols)]
                fields.extend((
                    str(mp.nstr(row.o, 17, min_fixed=-400, max_fixed=400)),
                    repr(row.scale),
                    "-" if x is None else repr(x),
                ))
                out.append("\t".join(fields))
    out += all_families(seen)
    head = (f"# generator: tools/sverif/fresh_points.py {args.date} mpmath {mp.__version__} "
            f"upstream {upstream}")
    cols = "function\tvariant\targs\tlist\toracle\tscale\tupstream\tk"
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    path.write_text("\n".join([head, cols, *out]) + "\n")
    print(f"{len(out)} rows")


if __name__ == "__main__":
    main()
