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
from typing import TYPE_CHECKING, Any, cast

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


def f32(v: float) -> float:
    """Return v rounded to f32 (one input row serves both types)."""
    return float(np.float32(v))


def line(fn: str, variant: str, *rest: object) -> str:
    """Return one tsv row from (scalar arguments, lists, oracle, scale, k) given after the name."""
    a, lists, o, scale, k = cast("tuple[list[float], list[list[float]], Mpf, Mpf, int]", rest)
    cols = fmt(a, lists)
    return "\t".join([fn, variant, *cols, str(mp.nstr(o, 17, min_fixed=-400, max_fixed=400)),
                      repr(float(scale)), "-", str(k)])


def mpl(xs: list[float]) -> list[Mpf]:
    """Return the values as exact mpmath numbers."""
    return [mp.mpf(v) for v in xs]


def bins_rows(rng: np.random.Generator) -> list[str]:
    """Fresh rows of temperature_bins (weighted count), degree_days_from_bins and bin_energy."""
    out = []
    for i in range(PER_FUNCTION):
        n = 6 + 3 * i
        t = [f32(rng.uniform(-20, 30)) for _ in range(n)]
        h = [float(rng.integers(1, 25)) for _ in range(n)]
        low, width = f32(rng.uniform(-12, -8)), f32(rng.uniform(1.5, 3.5))
        nb = 4 + i
        edges = [mp.mpf(low) + j * mp.mpf(width) for j in range(1, nb)]
        if any(abs(mp.mpf(v) - e) < 1e-3 for v in t for e in edges):
            continue
        hb = [float(rng.integers(0, 5)) for _ in range(nb)]
        o = mp.mpf(0)
        for j, c in enumerate(hb):
            o += (j + 1) * c
        for v in t:
            o += 1 + sum(mp.mpf(v) >= e for e in edges)
        out.append(line("temperature_bins", "weighted", [low, width], [t, hb], o,
                        abs(o) + sum(map(abs, hb)) + abs(low) + width, 16))
        base = f32(rng.uniform(15, 20))
        for kind in ("heating", "cooling"):
            d = [(mp.mpf(base) - mp.mpf(v)) if kind == "heating" else (mp.mpf(v) - mp.mpf(base))
                 for v in t]
            terms = [mp.mpf(x) * max(y, 0) for x, y in zip(h, d, strict=True)]
            o = sum(terms) / 24
            out.append(line("degree_days_from_bins", kind, [base], [t, h], o,
                            abs(o) + sum(terms) / 24 + abs(base), 64))
        ua, bal, eff = f32(rng.uniform(0.5, 4)), f32(rng.uniform(12, 20)), f32(rng.uniform(.5, 1))
        terms = [mp.mpf(x) * mp.mpf(ua) * (mp.mpf(bal) - mp.mpf(v)) / mp.mpf(eff)
                 for x, v in zip(h, t, strict=True) if bal > v]
        o = sum(terms)
        out.append(line("bin_energy", "-", [ua, bal, eff], [t, h], o, abs(o) + sum(terms), 64))
    return out


def tracer_rows(rng: np.random.Generator) -> list[str]:
    """Fresh rows of the tracer gas functions, values from evaluate_mp of gen_tracer_gas."""
    mod = importlib.import_module("gen_tracer_gas")
    out = []
    for i in range(PER_FUNCTION):
        co = f32(rng.uniform(380, 440))
        c0 = f32(co + rng.uniform(400, 1500))
        c1 = f32(co + (c0 - co) * rng.uniform(0.2, 0.8))
        dt = f32(rng.uniform(0.2, 2.0))
        rate, vol = f32(rng.uniform(1, 9)), f32(rng.uniform(60, 400))
        conc = f32(co + rng.uniform(5, 50))
        times = [f32(0.3 * j + rng.uniform(0, 0.05)) for j in range(3 + i)]
        ach = rng.uniform(0.3, 2)
        conc_s = [f32(co + (c0 - co) * np.exp(-ach * v) * (1 + rng.uniform(-.02, .02)))
                  for v in times]
        for fn, a, lists in (("ach_from_decay", [c0, c1, co, dt], []),
                             ("ach_from_constant_injection", [rate, conc, co, vol], []),
                             ("ach_from_decay_series", [co], [times, conc_s])):
            parts = [[v] for v in a] if not lists else [lists[0], lists[1], [co]]
            o = mod.evaluate_mp(fn, [mpl(p) for p in parts])
            out.append(line(fn, "-", a, lists, o, mod.scale_of(fn, parts, o), 256))
    return out


def stack_rows(rng: np.random.Generator) -> list[str]:
    """Fresh rows of neutral_level (level) and stack_flows (inflow); bisection in mpmath."""
    out = []
    for count in range(2, 2 + PER_FUNCTION):
        ti, to = (300.0, 280.0) if count % 2 == 0 else (280.0, 300.0)
        leaks = []
        for j in range(count):
            leaks += [f32(j * 2 - 3 + rng.uniform(-.3, .3)),
                      f32(0.01 * (j + 1) * rng.uniform(.9, 1.1)),
                      f32(0.5 + j / 10 * rng.uniform(.9, 1.0))]
        a = [f32(1.2 * rng.uniform(.95, 1.05)), 9.81, f32(ti * rng.uniform(.99, 1.01)),
             f32(to * rng.uniform(.99, 1.01))]
        mrho, mg, mti, mto = mpl(a)
        zs, cs, ns = (mpl(leaks[x::3]) for x in range(3))

        def flows(h: Mpf, p: tuple = (mrho, mg, mti, mto, zs, cs, ns)) -> list[Mpf]:
            ps = [p[0] * p[1] * (z - h) * ((p[2] - p[3]) / p[2]) for z in p[4]]
            return [c * abs(x) ** n * (1 if x > 0 else -1)
                    for c, n, x in zip(p[5], p[6], ps, strict=True)]

        lo, hi = min(zs), max(zs)
        low_positive = sum(flows(lo)) > 0
        for _ in range(250):
            mid = (lo + hi) / 2
            if (sum(flows(mid)) > 0) == low_positive:
                lo = mid
            else:
                hi = mid
        h = (lo + hi) / 2
        q = flows(h)
        inflow = -sum(v for v in q if v < 0)
        out.extend((line("neutral_level", "-", a, [leaks], h, abs(h) + 2 * max(map(abs, zs)), 4096),
                    line("stack_flows", "-", a, [leaks], inflow, abs(inflow) + sum(map(abs, q)),
                         4096)))
    return out


def fit_rows(rng: np.random.Generator) -> list[str]:
    """Fresh rows of degree_day_regression and variable_base_fit (gen_variable_base code)."""
    mod = importlib.import_module("gen_variable_base")
    out = []
    for i in range(PER_FUNCTION):
        for kind in ("heating", "cooling"):
            heating = kind == "heating"
            t, e = mod.series(rng, 12 + 2 * i, f32(rng.uniform(14, 18)), heating=heating,
                              dtype=np.float32)
            base = f32(rng.uniform(12, 20))
            sc = sum(map(abs, t)) / len(t) + sum(map(abs, e)) / len(e)
            fit = mod.regress(mpl(t), mpl(e), mp.mpf(base), mp.mpf, heating=heating)
            if fit is not None:
                out += [line("degree_day_regression", f"{kind}/{j}", [base], [t, e], o,
                             abs(o) + sc, 256) for j, o in enumerate(fit)]
            lo, hi, steps = f32(base - 4), f32(base + 6), 12
            res = mod.search(t, e, (lo, hi, steps), mp.mpf, heating=heating)
            if res is None or res[1]:
                continue
            out += [line("variable_base_fit", f"{kind}/{j}", [lo, hi, float(steps)], [t, e], o,
                         abs(o) + sc + hi, 2**32) for j, o in enumerate(res[0])]
    return out


def series_rows(rng: np.random.Generator) -> list[str]:
    """Fresh rows of rc1_simulate, rc1_heat_for_setpoints and two_node_simulate (last step)."""
    out = []
    for i in range(PER_FUNCTION):
        n = 3 + 3 * i
        r, c = f32(rng.uniform(.002, .01)), f32(rng.uniform(2e5, 5e5))
        dt, t0 = f32(rng.uniform(60, 3600)), f32(rng.uniform(-5, 5))
        to = [f32(rng.uniform(-8, 8)) for _ in range(n)]
        q = [f32(rng.uniform(0, 300)) for _ in range(n)]
        ts = [f32(rng.uniform(15, 22)) for _ in range(n)]
        mr, mc, md = mpl([r, c, dt])
        e = -mp.expm1(-md / (mr * mc))
        s, scale = mp.mpf(t0), abs(mp.mpf(t0))
        for x, y in zip(to, q, strict=True):
            ss = mp.mpf(x) + mr * mp.mpf(y)
            scale += abs(ss - s) + md / (mr * mc)
            s = s + (ss - s) * e
        out.append(line("rc1_simulate", "-", [r, c, dt, t0], [to, q], s, scale, 256))
        s, scale, last = mp.mpf(t0), abs(mp.mpf(t0)), mp.mpf(0)
        for x, y in zip(to, ts, strict=True):
            ss = s + (mp.mpf(y) - s) / e
            last = (ss - mp.mpf(x)) / mr
            scale += abs(mp.mpf(y) - s) / e + abs(last)
            s = mp.mpf(y)
        out.append(line("rc1_heat_for_setpoints", "-", [r, c, dt, t0], [to, ts], last, scale, 256))
        net = [f32(rng.uniform(3, 6)), f32(rng.uniform(7, 12)), f32(rng.uniform(.8, 1.2)),
               f32(rng.uniform(.4, .6)), f32(rng.uniform(.2, .3))]
        d2, st = f32(rng.uniform(.2, 1.5)), [f32(rng.uniform(15, 22)), f32(rng.uniform(10, 20))]
        qa = [f32(rng.uniform(-2, 2)) for _ in range(n)]
        qm = [f32(rng.uniform(-2, 2)) for _ in range(n)]
        mca, mcm, mgao, mgam, mgmo = mpl(net)
        mat = mp.matrix([[-(mgao + mgam) / mca, mgam / mca], [mgam / mcm, -(mgam + mgmo) / mcm]])
        prop = mp.expm(mat * mp.mpf(d2))
        x = mp.matrix(mpl(st))
        scale = abs(x[0]) + abs(x[1])
        for k in range(n):
            b = mp.matrix([(mgao * mp.mpf(to[k]) + mp.mpf(qa[k])) / mca,
                           (mgmo * mp.mpf(to[k]) + mp.mpf(qm[k])) / mcm])
            ss = -(mp.inverse(mat) * b)
            x = ss + prop * (x - ss)
            scale += abs(ss[0]) + abs(ss[1]) + abs(x[0]) + abs(x[1])
        out += [line("two_node_simulate", v, [*net, d2, *st], [to, qa, qm], x[j], scale, 1024)
                for j, v in enumerate(("air", "mass"))]
    return out


def all_families(seen: set[tuple]) -> list[str]:
    """Return the fresh rows of the families that have their own oracle module."""
    frng = np.random.default_rng(20261209)
    out: list[str] = []
    for fam in ("triangle", "sine_cutoff", "hitchin", "wind_profile"):
        out += family_rows(fam, seen, frng)
    setattr(mp.mp, PREC_ATTR, 60)
    for maker in (bins_rows, tracer_rows, stack_rows, fit_rows, series_rows):
        out += maker(frng)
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
