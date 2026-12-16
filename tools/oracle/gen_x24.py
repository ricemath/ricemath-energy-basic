"""Generate reference values of the 5R1C and N-node RC network tests with mpmath.

Run: python3 tools/oracle/gen_x24.py. Each value solves the unreduced node balances of the
network (lu_solve, expm, eigsy, quad), so it shares no code and no elimination step with the crate.
The inputs are written to the same file, so the tests type no value.
"""

from __future__ import annotations

import pathlib

import mpmath as mp

mp.mp.dps = 60
OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"

# h_ve, h_is, h_w, h_ms, h_em, c_m
BUILDINGS = [
    [60, 1500, 25, 1100, 90, 16.5e6],
    [0, 700, 40, 450, 55, 8e6],
    [200, 3000, 0, 2400, 0, 40e6],
    [35, 300, 12, 280, 30, 3e5],
]
# dt, mass0, t_sup, t_ext, phi_air, phi_surface, phi_mass, set point of the air
STEPS = [
    [3600, 20, -5, -5, 200, 300, 250, 21],
    [3600, 16.5, 8, 2, 0, 1200, 900, 20],
    [60, 24, 30, 31, 500, 100, 100, 26],
    [864000, 10, 0, 0, 100, 50, 50, 19],
    [1e-3, 18, -10, -10, 0, 0, 0, 20],
]


def nodes(b: list, s: list, mass: mp.mpf, power: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Solve the air and surface balances for a mass temperature."""
    h_ve, h_is, h_w, h_ms = b[:4]
    _, _, t_sup, t_ext, q_air, q_surface = s[:6]
    matrix = mp.matrix([[h_ve + h_is, -h_is], [-h_is, h_is + h_w + h_ms]])
    rhs = mp.matrix(
        [h_ve * t_sup + q_air + power, h_w * t_ext + q_surface + h_ms * mass]
    )
    x = mp.lu_solve(matrix, rhs)
    return x[0], x[1]


def cn(b: list, s: list, power: mp.mpf) -> list:
    """Solve the three Crank-Nicolson balances; return end, mean, surface, air."""
    h_ve, h_is, h_w, h_ms, h_em, c_m = b
    dt, mass0, t_sup, t_ext, q_air, q_surface, q_mass = s[:7]
    rate = c_m / dt
    # Unknowns: mean mass, surface, air; end = 2 mean - mass0.
    matrix = mp.matrix(
        [
            [0, -h_is, h_ve + h_is],
            [-h_ms, h_is + h_w + h_ms, -h_is],
            [2 * rate + h_ms + h_em, -h_ms, 0],
        ]
    )
    rhs = mp.matrix(
        [
            h_ve * t_sup + q_air + power,
            h_w * t_ext + q_surface,
            2 * rate * mass0 + h_em * t_ext + q_mass,
        ]
    )
    mean, surface, air = mp.lu_solve(matrix, rhs)
    return [2 * mean - mass0, mean, surface, air]


def exact(b: list, s: list) -> list:
    """Solve the mass ODE with algebraic air and surface nodes; return end, mean, surface, air."""
    h_ms, h_em, c_m = b[3], b[4], b[5]
    dt, mass0, t_ext, q_mass = s[0], s[1], s[3], s[6]

    def rate(mass: mp.mpf) -> mp.mpf:
        surface = nodes(b, s, mass, 0)[1]
        return (h_ms * (surface - mass) + h_em * (t_ext - mass) + q_mass) / c_m

    offset = rate(0)
    slope = rate(1) - offset

    def mass_at(t: mp.mpf) -> mp.mpf:
        return (
            mp.expm(mp.matrix([[slope * t, offset * t], [0, 0]]))[0, 0] * mass0
            + mp.expm(mp.matrix([[slope * t, offset * t], [0, 0]]))[0, 1]
        )

    mean = mp.quad(mass_at, [0, dt]) / dt
    air, surface = nodes(b, s, mean, 0)
    return [mass_at(dt), mean, surface, air]


def text(values: list) -> str:
    """Join values with 25 digits."""
    return ";".join(mp.nstr(mp.mpf(v), 25) for v in values)


def iso_rows() -> list[str]:
    """Make the rows of the 5R1C model."""
    rows = []
    for raw_b in BUILDINGS:
        for raw_s in STEPS:
            b = [mp.mpf(v) for v in raw_b]
            s = [mp.mpf(v) for v in raw_s]
            key = f"{text(b)}\t{text(s)}"
            rows.append(f"cn\t{key}\t{text(cn(b, s, 0))}")
            rows.append(f"exact\t{key}\t{text(exact(b, s))}")
            base = cn(b, s, 0)[3]
            power = (s[7] - base) * 1000 / (cn(b, s, 1000)[3] - base)
            rows.append(f"demand\t{key}\t{text([power])}")
    # phi_int, phi_sol, air fraction, a_m, a_t, h_w, surface coefficient
    for raw in ([400, 900, 0.5, 250, 450, 30, 9.1], [1000, 0, 0.25, 100, 500, 0, 8]):
        v = [mp.mpf(x) for x in raw]
        phi_int, phi_sol, frac, a_m, a_t, h_w, coef = v
        rest = (1 - frac) * phi_int + phi_sol
        split = [
            frac * phi_int,
            (1 - a_m / a_t - h_w / (coef * a_t)) * rest,
            a_m / a_t * rest,
        ]
        rows.append(f"split\t-\t{text(v)}\t{text(split)}")
    return rows


# capacitances; conductances to outside; links (i, j, g); heat inputs; t_out; initial state; dt
NETWORKS = [
    (
        [2e5, 4e6, 9e6],
        [50, 0, 12],
        [(0, 1, 300), (1, 2, 80)],
        [500, 0, 100],
        -5,
        [20, 15, 10],
        3600,
    ),
    (
        [1, 2, 3, 4],
        [1, 0, 0, 0.5],
        [(0, 1, 2), (1, 2, 1), (2, 3, 3), (0, 3, 0.25)],
        [1, -2, 0, 3],
        2,
        [5, -1, 8, 0],
        0.7,
    ),
    (
        [1e3, 1e8, 5e5, 2e6, 3e4],
        [200, 1, 0, 0, 0],
        [(0, 2, 500), (2, 3, 40), (3, 4, 9), (1, 3, 25)],
        [0, 0, 1000, 0, 50],
        10,
        [21, 8, 19, 17, 30],
        86400,
    ),
    # Nodes 2 and 3 have no path to the outside: step only.
    (
        [3, 5, 7, 11],
        [2, 0, 0, 0],
        [(0, 1, 1), (2, 3, 4)],
        [1, 1, 2, 0],
        -3,
        [0, 1, 9, 4],
        5,
    ),
]


def network_rows() -> list[str]:
    """Make the rows of the N-node network."""
    rows = []
    for index, (caps, outs, links, heat, t_out, state, dt) in enumerate(NETWORKS):
        n = len(caps)
        k = mp.zeros(n, n)
        g = mp.zeros(n, n)
        for i, out in enumerate(outs):
            k[i, i] += mp.mpf(out)
        for i, j, value in links:
            for a, b in ((i, j), (j, i)):
                g[a, b] = value
                k[a, a] += value
                k[a, b] -= value
        u0 = mp.matrix([mp.mpf(x) - t_out for x in state])
        augmented = mp.zeros(n + 1, n + 1)
        for i in range(n):
            for j in range(n):
                augmented[i, j] = -k[i, j] * dt / caps[i]
            augmented[i, n] = mp.mpf(heat[i]) * dt / caps[i]
        u1 = mp.expm(augmented) * mp.matrix([*u0, 1])
        step = [u1[i] + t_out for i in range(n)]
        left = k * (mp.mpf(dt) / 2)
        for i in range(n):
            left[i, i] += caps[i]
        delta = mp.lu_solve(left, (mp.matrix(heat) - k * u0) * dt)
        trapezoid = [u0[i] + delta[i] + t_out for i in range(n)]
        inputs = [
            text(caps),
            text(outs),
            text([g[i, j] for i in range(n) for j in range(n)]),
            text(heat),
            text([t_out]),
            text(state),
            text([dt]),
        ]
        key = "|".join(inputs)
        rows.append(f"exact\t{index}\t{key}\t{text(step)}")
        rows.append(f"cn\t{index}\t{key}\t{text(trapezoid)}")
        if index < 3:
            steady = mp.lu_solve(k, mp.matrix(heat))
            rows.append(f"steady\t{index}\t{key}\t{text([x + t_out for x in steady])}")
            root = [mp.sqrt(c) for c in caps]
            scaled = mp.matrix(
                [[k[i, j] / root[i] / root[j] for j in range(n)] for i in range(n)]
            )
            values = mp.eigsy(scaled, eigvals_only=True)
            taus = sorted((1 / values[i] for i in range(n)), reverse=True)
            rows.append(f"tau\t{index}\t{key}\t{text(taus)}")
    return rows


def main() -> None:
    """Write both reference files."""
    head = f"# generator: tools/oracle/gen_x24.py, mpmath {mp.__version__}, {mp.mp.dps} digits\n"
    (OUT / "iso13790.tsv").write_text(
        head + "\n".join(iso_rows()) + "\n", encoding="utf-8"
    )
    (OUT / "rc_network.tsv").write_text(
        head + "\n".join(network_rows()) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
