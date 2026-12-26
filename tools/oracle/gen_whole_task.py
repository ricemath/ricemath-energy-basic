"""Write tests/data/whole_task.tsv: reference values of the whole-task functions.

The values are made with mpmath at 70 digits from the formulas, with no code of the crate.
Columns: function, case, field, value. Month arrays use the field names `degree_days_1` to
`degree_days_12` and `energy_kwh_months_1` to `energy_kwh_months_12`.

Run from the repository root: python3 -I tools/oracle/gen_whole_task.py
"""

from __future__ import annotations

import sys
from pathlib import Path
from typing import Any

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
A_TEXT = "1.698"  # the constant of the Erbs formula
DAYS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]


def erbs_heating(mean: Any, sigma: Any, base: Any, days: int) -> Any:
    """Monthly heating degree days: sigma N^(3/2) (h/2 + ln(2 cosh(a h)) / (2 a))."""
    a = mp.mpf(A_TEXT)
    n = mp.mpf(days)
    h = (base - mean) / (sigma * mp.sqrt(n))
    return sigma * n ** mp.mpf("1.5") * (h / 2 + mp.log(2 * mp.cosh(a * h)) / (2 * a))


def year(
    case: str, mean: list[str], sigma: list[str], *, leap: bool, args: tuple[str, ...]
) -> list[tuple[str, str, str, Any]]:
    """Give the rows of one case of heating_energy_year."""
    t_set, gains, ua, eff = (mp.mpf(a) for a in args)
    base = t_set - gains / ua
    days = DAYS.copy()
    if leap:
        days[1] = 29
    dd = [
        erbs_heating(mp.mpf(m), mp.mpf(s), base, d)
        for m, s, d in zip(mean, sigma, days, strict=True)
    ]
    dd_year = mp.fsum(dd)
    rows = [("base_temperature", base)]
    rows += [(f"degree_days_{i + 1}", v) for i, v in enumerate(dd)]
    rows.append(("degree_days_year", dd_year))
    rows += [(f"energy_kwh_months_{i + 1}", 24 * ua * v / eff / 1000) for i, v in enumerate(dd)]
    heat = 24 * ua * dd_year / 1000
    rows += [
        ("energy_kwh_year", 24 * ua * dd_year / eff / 1000),
        ("heat_kwh_year", heat),
        ("mean_power_w", heat * 1000 / (24 * sum(days))),
    ]
    return [("heating_energy_year", case, f, v) for f, v in rows]


def main() -> None:
    """Write the file."""
    with mp.workdps(70):
        write()


def write() -> None:
    """Make the rows at 70 digits and write them."""
    mean1 = ["0.5", "1.5", "5", "9", "14", "17", "19", "18.5", "14.5", "9.5", "4.5", "1.5"]
    rows = year("house_boiler", mean1, ["3"] * 12, leap=False, args=("20", "500", "200", "0.9"))
    rows += year("heat_pump_leap", ["5"] * 12, ["2"] * 12, leap=True, args=("20", "0", "150", "3"))
    dd, ua, eff = mp.mpf(2000), mp.mpf(200), mp.mpf("0.8")
    rows += [
        ("heating_energy_from_degree_days", "example", "heat_kwh", 24 * ua * dd / 1000),
        ("heating_energy_from_degree_days", "example", "energy_kwh", 24 * ua * dd / eff / 1000),
    ]
    rows += [("heating_energy_from_degree_days_u", c, f, v) for _fn, c, f, v in rows[-2:]]
    head = [
        f"# gen_whole_task.py v1; Python {sys.version.split()[0]}; mpmath {mp.__version__}",
        "# O 70 digits; no code of the crate; columns: function, case, field, value",
    ]
    body = [f"{fn}\t{case}\t{f}\t{mp.nstr(v, 40)}" for fn, case, f, v in rows]
    (ROOT / "tests" / "data" / "whole_task.tsv").write_text("\n".join(head + body) + "\n")


if __name__ == "__main__":
    main()
