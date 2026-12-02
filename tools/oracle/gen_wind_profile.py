"""Generate wind speed profile references without calling the Rust implementation."""

import argparse
import datetime as dt
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

FUNCTIONS = (
    "wind_speed_power_law",
    "wind_speed_log_law",
    "wind_speed_site",
    "wind_pressure_at_height",
)


def cases(function: str) -> list[list[float]]:
    """Return deterministic profile arguments, including domain and overflow cases."""
    rows: list[list[float]] = []
    for z in [0.5, 2.0, 10.0, 50.0, 120.0, 500.0]:
        for alpha in [0.0, 0.14, 0.2, 0.4]:
            if function == "wind_speed_power_law":
                rows.append([4.25, 10.0, z, alpha])
            elif function == "wind_speed_log_law":
                z0 = min(1.0, z / 2)
                rows.append([4.25, 10.0, max(z, z0 * (1 + 1e-6)), z0])
            elif function == "wind_speed_site":
                rows.append([4.25, 10.0, alpha, 2.0, z, alpha, 2.0])
            else:
                rows.append([1.2, 0.5, 4.25, 10.0, z, alpha])
    normal = {
        "wind_speed_power_law": [4.0, 10.0, 15.0, 0.2],
        "wind_speed_log_law": [4.0, 10.0, 15.0, 0.1],
        "wind_speed_site": [4.0, 10.0, 0.2, 2.0, 15.0, 0.25, 3.0],
        "wind_pressure_at_height": [1.2, 0.5, 4.0, 10.0, 15.0, 0.2],
    }[function]
    for index in range(len(normal)):
        for value in [math.nan, math.inf, -math.inf]:
            bad = normal.copy()
            bad[index] = value
            rows.append(bad)
    if function == "wind_speed_log_law":
        rows.extend([[4, 10, 10, 10], [4, 10, 2, 3]])
    if function == "wind_speed_power_law":
        rows.append([1e308, 1e-308, 1e308, 0.4])
    return rows


def evaluate(
    function: str,
    a: list[float],
    dtype: type[np.float32] | type[np.float64] | None = None,
) -> float:
    """Evaluate a profile in high precision or the target NumPy type."""
    cast = mp.mpf if dtype is None else dtype
    v = [cast(x) for x in a]
    if function == "wind_speed_power_law":
        speed, ref, z, alpha = v
        return float(speed * (z / ref) ** alpha)
    if function == "wind_speed_log_law":
        speed, ref, z, z0 = v
        return float(
            speed * np.log(z / z0) / np.log(ref / z0)
            if dtype
            else speed * mp.log(z / z0) / mp.log(ref / z0)
        )
    if function == "wind_speed_site":
        speed, zmet, amet, dmet, z, alpha, delta = v
        return float(speed * (dmet / zmet) ** amet * (z / delta) ** alpha)
    rho, cp, speed, ref, z, alpha = v
    wind = speed * (z / ref) ** alpha
    return float(cast(0.5) * rho * cp * wind * wind)


def invalid(function: str, a: list[float]) -> str | None:
    """Return the first input violation using the public signature order."""
    names = {
        "wind_speed_power_law": ["speed_ref", "z_ref", "z", "alpha"],
        "wind_speed_log_law": ["speed_ref", "z_ref", "z", "z0"],
        "wind_speed_site": [
            "speed_met",
            "z_met",
            "alpha_met",
            "delta_met",
            "z",
            "alpha",
            "delta",
        ],
        "wind_pressure_at_height": ["rho", "cp", "speed_ref", "z_ref", "z", "alpha"],
    }[function]
    for name, value in zip(names, a, strict=True):
        if not math.isfinite(value):
            return name
        if name in {"speed_ref", "speed_met", "alpha", "alpha_met"} and value < 0:
            return name
        if (
            name in {"rho", "z_ref", "z", "z_met", "delta", "delta_met", "z0"}
            and value <= 0
        ):
            return name
    if function == "wind_speed_log_law" and (a[3] >= a[1] or a[3] >= a[2]):
        return "z0"
    return None


def generate(dtype: type[np.float32] | type[np.float64], date: str) -> None:
    """Write O and X route values with measured power-of-two error bounds."""
    suffix = "_f32" if dtype is np.float32 else ""
    lines = [
        f"# generator: tools/oracle/gen_wind_profile.py version 1; date: {date}",
        (
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        "# Route O: mpmath 60 digits; route X: NumPy float64 direct power/log forms",
        "# bound: |y-o| <= k eps scale; scale = |o| (1 + sum |ln(ratio)| * exponent)",
        "# k: power of two >= 16 and >= 4 * float mirror error / (eps scale)",
        "# function\targs\terror\to\tk\tscale\tx",
    ]
    eps = float(np.finfo(dtype).eps)
    for function in FUNCTIONS:
        for raw in cases(function):
            args = [dtype(x) for x in raw]
            enc = ";".join(repr(float(x)) for x in args)
            issue = invalid(function, [float(x) for x in args])
            if issue:
                lines.append(f"{function}\t{enc}\tInvalidInput:{issue}\t0\t16\t0\t0")
                continue
            oracle = evaluate(function, [mp.mpf(float(x)) for x in args])
            with np.errstate(all="ignore"):
                mirror = evaluate(function, args, dtype)
            if not math.isfinite(oracle) or not math.isfinite(mirror):
                lines.append(f"{function}\t{enc}\tNoValue\t0\t16\t0\t0")
                continue
            scale = abs(oracle) * (
                1
                + sum(
                    abs(math.log(float(args[i]) / float(args[j]))) * abs(float(args[k]))
                    for i, j, k in []
                )
            )
            scale = max(scale, abs(oracle), 1e-300)
            ratio = 4 * abs(mirror - oracle) / (eps * scale)
            k = 16
            while k < ratio:
                k *= 2
            x = evaluate(function, [float(q) for q in args], np.float64)
            lines.append(
                f"{function}\t{enc}\tok\t{mp.nstr(oracle, 65)}\t{k}\t{mp.nstr(scale, 65)}\t{x!r}"
            )
    target = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    target.mkdir(exist_ok=True)
    (target / f"wind_profile{suffix}.tsv").write_text(
        "\n".join(lines) + "\n", encoding="utf-8"
    )


def main() -> None:
    """Generate both supported types for an explicit date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=dt.date.fromisoformat)
    options = parser.parse_args()
    mp.mp.dps = 60
    for dtype in [np.float64, np.float32]:
        generate(dtype, options.date.isoformat())


if __name__ == "__main__":
    main()
