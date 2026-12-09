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
from typing import Any

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
spec = importlib.util.spec_from_file_location("gen_fixtures", ROOT / "tools/oracle/gen_fixtures.py")
if spec is None or spec.loader is None:
    sys.exit("cannot load tools/oracle/gen_fixtures.py")
G: Any = importlib.util.module_from_spec(spec)
sys.modules["gen_fixtures"] = G
spec.loader.exec_module(G)

PER_FUNCTION = 5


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
    head = (f"# generator: tools/sverif/fresh_points.py {args.date} mpmath {mp.__version__} "
            f"upstream {upstream}")
    cols = "function\tvariant\targs\tlist\toracle\tscale\tupstream"
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    path.write_text("\n".join([head, cols, *out]) + "\n")
    print(f"{len(out)} rows")


if __name__ == "__main__":
    main()
