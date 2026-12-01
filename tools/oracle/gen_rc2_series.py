"""Generate two-node simulation reference data from independent mpmath and scipy routes."""
from __future__ import annotations

import argparse
import importlib.util
import pathlib
import platform
import sys
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy
from scipy.signal import cont2discrete, dlsim

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
DType = type[np.float32] | type[np.float64]
Case = tuple[list[float], float, list[float], list[float], list[float], list[float]]

if TYPE_CHECKING:
    from collections.abc import Iterator, Sequence
    from types import ModuleType


def load(name: str) -> ModuleType:
    """Load an allowed oracle sibling by path."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        message = "could not load oracle module"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = load("formulas")


def float_step(variant: str, a: Sequence[float], dtype: DType) -> np.float32 | np.float64:
    """Mirror the crate's two-node step using the requested NumPy scalar type."""
    P = dtype
    ca, cm, gao, gam, gmo = map(P, a[:5])
    dt, s0, s1, tout, qa, qm = map(P, a[5:])
    det = gao * gam + gao * gmo + gam * gmo
    a11 = -(gao + gam) / ca
    a12 = gam / ca
    a21 = gam / cm
    a22 = -(gam + gmo) / cm
    gap = np.sqrt((a11 - a22) * (a11 - a22) + P(4) * (a12 * a21))
    fast = (a11 + a22 - gap) * P(0.5)
    slow = (det / (ca * cm)) / fast
    mu_slow = slow * dt
    mu_fast = fast * dt
    delta = gap * dt
    e1 = np.expm1(mu_slow)
    if delta < P(1):
        dd = np.exp(mu_fast) * (np.expm1(delta) / delta) if delta > P(0) else np.exp(mu_fast)
    else:
        dd = (np.exp(mu_slow) - np.exp(mu_fast)) / delta
    x_air = tout + ((gam + gmo) * qa + gam * qm) / det
    x_mass = tout + (gam * qa + (gao + gam) * qm) / det
    y_air = s0 - x_air
    y_mass = s1 - x_mass
    z_air = dt * (a11 * y_air + a12 * y_mass)
    z_mass = dt * (a21 * y_air + a22 * y_mass)
    out = [s0 + (e1 * y_air + dd * (z_air - mu_slow * y_air)),
           s1 + (e1 * y_mass + dd * (z_mass - mu_slow * y_mass))]
    return out[0 if variant == "air" else 1]


def cases() -> Iterator[Case]:
    """Yield network, step size, state, and deterministic input slices."""
    nets = [
        [4.0, 9.0, 1.0, 0.5, 0.25],
        [1e6, 1e7, 100.0, 500.0, 0.0],
        [1e3, 1e9, 50.0, 1000.0, 5.0],
    ]
    for index, net in enumerate(nets):
        for count in [1, 4, 16, 64, 500]:
            dt = [0.0, 0.1, 600.0][index]
            ts = [float(i % 13 - 4) for i in range(count)]
            qa = [float((i % 7) * 3) for i in range(count)]
            qm = [float((i % 5) - 2) for i in range(count)]
            yield net, dt, [20.0, -5.0], ts, qa, qm


def error_cases() -> list[tuple[list[float], tuple[list[float], ...], str]]:
    """Return deterministic invalid-input and no-value rows for replay tests."""
    normal = ([0.0], [0.0], [0.0])
    return [
        ([4.0, 9.0, 1.0, 0.5, 0.25, -0.5, 10.0, -4.0], normal, "InvalidInput:dt"),
        (
            [4.0, 9.0, 1.0, 0.5, 0.25, 0.5, 10.0, -4.0],
            ([float("nan")], [0.0], [0.0]),
            "InvalidInput:t_out",
        ),
        ([2.0, 2.0, 0.0, 1.0, 0.0, 0.5, 10.0, -4.0], normal, "NoValue"),
    ]


def scaled_step(
    net: list[float],
    dt: float,
    state: list[float],
    values: tuple[list[float], list[float], list[float]],
    dtype: DType,
) -> list[tuple[int, int, list[float], tuple[list[float], ...], float, float, int, float]]:
    """Return exact-oracle and float-mirror trajectories."""
    mirror_state = [dtype(value) for value in state]
    oracle_state = list(map(mp.mpf, state))
    eps = np.finfo(dtype).eps
    rows = []
    A = np.array(
        [
            [-(net[2] + net[3]) / net[0], net[3] / net[0]],
            [net[3] / net[1], -(net[3] + net[4]) / net[1]],
        ]
    )
    B = np.array(
        [[net[2] / net[0], 1 / net[0], 0], [net[4] / net[1], 0, 1 / net[1]]]
    )
    ad, bd, _, _, _ = cont2discrete((A, B, np.eye(2), np.zeros((2, 3))), dt, method="zoh")
    us = np.vstack((np.column_stack(values), np.zeros((1, 3))))
    _, y_out, _ = dlsim(
        (ad, bd, np.eye(2), np.zeros((2, 3)), 1.0), us, x0=np.asarray(state)
    )
    for index, inputs in enumerate(zip(*values, strict=True)):
        outside, air_heat, mass_heat = inputs
        args = [*net, dt, *mirror_state, outside, air_heat, mass_heat]
        initial_args = [*net, dt, *state, outside, air_heat, mass_heat]
        with mp.workdps(60):
            exact_args = list(map(mp.mpf, [*net, dt, *oracle_state, *inputs]))
            oracle = [F.two_node_step_o(node, exact_args) for node in ("air", "mass")]
            mirror = [
                dtype(float(float_step(node, args, dtype))) for node in ("air", "mass")
            ]
        scale_args = [
            *net,
            dt,
            *state,
            *values[0][: index + 1],
            *values[1][: index + 1],
            *values[2][: index + 1],
        ]
        for node in range(2):
            exact = float(oracle[node])
            got = float(mirror[node])
            scale = abs(exact) + sum(abs(float(value)) for value in scale_args)
            units = abs(got - exact) / (eps * scale) if scale else 0.0
            k = max(16, 2 ** int(np.ceil(np.log2(max(1.0, 4.0 * units)))))
            if abs(got - exact) > k * eps * scale:
                message = "float mirror exceeded oracle bound"
                raise RuntimeError(message)
            prefix = tuple(part[: index + 1] for part in values)
            rows.append(
                (node, index, initial_args, prefix, exact, scale, k, float(y_out[index + 1, node]))
            )
        oracle_state = list(map(mp.mpf, [float(value) for value in mirror]))
        mirror_state = mirror
    return rows


def main() -> None:
    """Write f64 and f32 oracle tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for suffix, dtype in [("", np.float64), ("_f32", np.float32)]:
        path = ROOT / "tests" / "data" / f"rc2_series{suffix}.tsv"
        rows = []
        for net, dt, state, ts, qa, qm in cases():
            rows.extend(scaled_step(net, dt, state, (ts, qa, qm), dtype))
        with path.open("w", encoding="utf-8") as table:
            table.write(
                f"# generator=gen_rc2_series.py mpmath={mp.__version__} "
                f"numpy={np.__version__} scipy={scipy.__version__} "
                f"python={platform.python_version()} date={date} precision=60\n"
            )
            table.write("# bound: |y-o| <= k eps scale; scale=|o|+sum_step |argument|\n")
            table.write("function\tvariant\targs\tlist\terror\to\tscale\tk\tx\n")
            for node, _, args, values, exact, scale, k, x in rows:
                args_text = ";".join(map(str, args[:8]))
                lists_text = "|".join(";".join(map(str, part)) for part in values)
                variant = "air" if node == 0 else "mass"
                table.write(
                    f"two_node_simulate\t{variant}\t{args_text}\t{lists_text}\t-\t"
                    f"{exact:.17g}\t{scale:.17g}\t{k}\t{x:.17g}\n"
                )
            for args, values, error in error_cases():
                args_text = ";".join(map(str, args))
                lists_text = "|".join(";".join(map(str, part)) for part in values)
                table.write(f"two_node_simulate\terror\t{args_text}\t{lists_text}\t{error}\t-\t-\t-\t-\n")


if __name__ == "__main__":
    main()
