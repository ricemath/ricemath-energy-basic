"""Generate uncertainty references from the spec formulas at 50 decimal digits.

No Rust derivative is imported or evaluated. mpmath differentiates the scalar equations.
Run from the repository root with python3 tools/oracle/uncertain_reference.py.
"""

from collections.abc import Iterator, Sequence
from pathlib import Path

import mpmath as mp

mp.mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]


def daily(lo: mp.mpf, hi: mp.mpf, base: mp.mpf, method: str, *, heating: bool) -> mp.mpf:
    """Daily equations in spec/daily, daily_triangle and daily_double_triangle."""
    mean = (lo + hi) / 2
    if method == "mean":
        cool = max(mean - base, mp.mpf(0))
    elif method == "met_office":
        if base <= lo:
            cool = mean - base
        elif base <= mean:
            cool = (hi - base) / 2 - (base - lo) / 4
        elif base < hi:
            cool = (hi - base) / 4
        else:
            cool = mp.mpf(0)
    elif base <= lo:
        cool = mean - base
    elif base >= hi:
        cool = mp.mpf(0)
    else:
        cool = (hi - base) ** 2 / (2 * (hi - lo))
    return cool + base - mean if heating else cool


def formula(name: str, x: Sequence[mp.mpf]) -> mp.mpf:
    """Evaluate the scalar equation, independently of the crate implementation."""
    if name in PART2:
        return PART2[name](*x)
    if name.startswith(("hdd_", "cdd_")):
        heating = name.startswith("hdd_")
        method = "triangle" if "triangle" in name else name[4:]
        if "double" in name:
            lo, hi, nxt, base = x
            return (
                daily(lo, hi, base, method, heating=heating)
                + daily(nxt, hi, base, method, heating=heating)
            ) / 2
        return daily(*x, method, heating=heating)
    return scalar_formula(name, x)


def scalar_formula(name: str, x: Sequence[mp.mpf]) -> mp.mpf:
    """Balance and infiltration equations from their specs."""
    if name == "balance_point":
        a, b, c = x
        return a - b / c
    if name == "degree_day_energy":
        a, b, c = x
        return 24 * a * b / c
    if name == "ua_from_energy":
        a, b, c = x
        return a * c / (24 * b)
    if name == "sherman_grimsrud_flow":
        a, b, c, d, e = x
        return a * mp.sqrt(d * abs(b) + e * c**2)
    if name == "enhanced_flow":
        a, b, c, d, e, f, h = x
        return mp.sqrt((a * e * abs(c) ** b) ** 2 + (a * f * (h * d) ** (2 * b)) ** 2)
    return tracer_formula(name, x)


def tracer_formula(name: str, x: Sequence[mp.mpf]) -> mp.mpf:
    """Volume and tracer-gas equations from spec/infiltration."""
    if name == "air_changes_per_hour":
        a, b = x
        return 3600 * a / b
    if name == "ach_from_decay":
        a, b, c, d = x
        return mp.log((a - c) / (b - c)) / d
    a, b, c, d = x
    return a / ((b - c) * d)


def erbs(t: mp.mpf, sigma: mp.mpf, base: mp.mpf, days: mp.mpf, sign: int) -> mp.mpf:
    """Erbs monthly degree days: the softplus form of the branches in spec/monthly.yaml."""
    h = sign * (base - t) / (sigma * mp.sqrt(days))
    a = mp.mpf("3.396")
    return sigma * days * mp.sqrt(days) * mp.log(1 + mp.exp(a * h)) / a


def hitchin(t: mp.mpf, base: mp.mpf, k: mp.mpf, days: mp.mpf, sign: int) -> mp.mpf:
    """Hitchin monthly degree days: days * x / (1 - exp(-k x)), x = sign * (base - t)."""
    x = sign * (base - t)
    return days * x / (1 - mp.exp(-k * x))


def gain(index: int, *x: mp.mpf) -> mp.mpf:
    """ISO 13790 gain split: air, surface and mass parts."""
    pi, ps, af, am, at, hw, hs = x
    rest = (1 - af) * pi + ps
    mass = am / at
    surface = 1 - mass - hw / (hs * at)
    return [af * pi, surface * rest, mass * rest][index]


PART2 = {
    "hdd_monthly_erbs": lambda a, b, c, d: erbs(a, b, c, d, 1),
    "cdd_monthly_erbs": lambda a, b, c, d: erbs(a, b, c, d, -1),
    "hdd_monthly_hitchin": lambda a, b, c, d: hitchin(a, b, c, d, 1),
    "cdd_monthly_hitchin": lambda a, b, c, d: hitchin(a, b, c, d, -1),
    "stack_pressure": lambda r, g, h, ti, to: r * g * h * (ti - to) / ti,
    "wind_pressure": lambda r, cp, s: r * cp * s**2 / 2,
    "wind_speed_power_law": lambda s, zr, z, a: s * (z / zr) ** a,
    "wind_speed_log_law": lambda s, zr, z, z0: s * mp.log(z / z0) / mp.log(zr / z0),
    "wind_speed_site": lambda s, zm, am, dm, z, a, d: s * (dm / zm) ** am * (z / d) ** a,
    "wind_pressure_at_height": lambda r, cp, s, zr, z, a: r * cp * (s * (z / zr) ** a) ** 2 / 2,
    "power_law_flow": lambda c, n, dp: c * mp.sign(dp) * abs(dp) ** n,
    "leakage_area": lambda c, n, dp, r, cd: c * dp**n * mp.sqrt(r / (2 * dp)) / cd,
    "iso13790_gain_split_air": lambda *x: gain(0, *x),
    "iso13790_gain_split_surface": lambda *x: gain(1, *x),
    "iso13790_gain_split_mass": lambda *x: gain(2, *x),
}


def samples() -> Iterator[tuple[str, Sequence[int | str]]]:
    """Interior samples covering every daily regime and both signs of temperature difference."""
    yield "balance_point", [21, 600, 200]
    yield "degree_day_energy", [200, 2000, ".8"]
    yield "ua_from_energy", [12000000, 2000, ".8"]
    for method in ("single_triangle", "double_triangle", "mean", "met_office"):
        for side in ("hdd", "cdd"):
            for base in (-1, 4, 8, 15):
                yield f"{side}_{method}", [2, 12] + ([3] if "double" in method else []) + [base]
    for dt in (-16, 16):
        yield "sherman_grimsrud_flow", [100, dt, 3, 1, 1]
        yield "enhanced_flow", [".05", ".6", dt, 3, 1, 1, ".8"]
    yield "air_changes_per_hour", [".05", 360]
    yield "ach_from_decay", [1000, 500, 100, 2]
    yield "ach_from_constant_injection", [".01", ".002", ".0004", 360]
    for side in ("hdd", "cdd"):
        for t in (2, 14, 20):
            yield f"{side}_monthly_erbs", [t, 3, 15, 30]
            yield f"{side}_monthly_hitchin", [t, 15, ".4", 30]
    yield "stack_pressure", ["1.2", "9.81", 10, 293, 273]
    yield "stack_pressure", ["1.2", "9.81", -10, 273, 293]
    yield "wind_pressure", ["1.2", ".5", 5]
    yield "wind_speed_power_law", [5, 10, 20, ".2"]
    yield "wind_speed_log_law", [5, 10, 20, ".1"]
    yield "wind_speed_site", [5, 10, ".15", 270, 20, ".3", 460]
    yield "wind_pressure_at_height", ["1.2", ".5", 5, 10, 20, ".2"]
    for dp in (4, -4):
        yield "power_law_flow", [".01", ".65", dp]
    yield "power_law_flow", [".01", 1, 4]
    yield "leakage_area", [".01", ".65", 4, "1.2", ".6"]
    for part in ("air", "surface", "mass"):
        yield f"iso13790_gain_split_{part}", [100, 200, ".5", 80, 100, 10, "3.45"]


def main() -> None:
    """Write generated decimal inputs, standard deviations, gradient and output uncertainty."""
    lines = [
        f"# Generated by tools/oracle/uncertain_reference.py; mpmath {mp.__version__}; dps=50",
        (
            "# function\tvalues\tstd_dev\tgradient\toutput_std_dev; "
            "relative tolerance 1e-9, absolute 1e-12"
        ),
    ]
    for name, raw in samples():
        x = tuple(mp.mpf(v) for v in raw)
        u = tuple(max(abs(v), 1) / 10000 for v in x)
        gradient = []
        for i, value in enumerate(x):

            def at(
                t: mp.mpf,
                index: int = i,
                point: tuple[mp.mpf, ...] = x,
                function: str = name,
            ) -> mp.mpf:
                args = list(point)
                args[index] = t
                return formula(function, args)

            gradient.append(mp.diff(at, value))
        deviation = mp.sqrt(sum((g * s) ** 2 for g, s in zip(gradient, u, strict=True)))
        fields = (
            [name]
            + [",".join(mp.nstr(v, 40) for v in items) for items in (x, u, gradient)]
            + [mp.nstr(deviation, 40)]
        )
        lines.append("\t".join(fields))
    path = ROOT / "tests/data/uncertain_reference.tsv"
    path.parent.mkdir(exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
