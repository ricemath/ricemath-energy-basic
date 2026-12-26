"""Write docs/uncertainty-scope.md.

The file says which public functions can take numbers with an uncertainty, their input limits,
and each seam with the step and the one-sided slopes (mpmath, 50 digits).

Run from the repository root: python3 -I tools/oracle/gen_uncertainty_scope.py
The branch formulas below are written from the operation order of src/daily.rs, src/sine.rs,
src/monthly.rs and src/power_law.rs. They share no code with the crate.
"""

from __future__ import annotations

import re
from pathlib import Path

import mpmath as mp

mp.mp.dps = 50
ROOT = Path(__file__).resolve().parents[2]
SIGMA = mp.mpf("0.5")  # a typical std_dev of a daily temperature input, in degrees
TN, TX = mp.mpf(2), mp.mpf(12)  # the example day of every daily seam
MEAN, AMP = (TN + TX) / 2, (TX - TN) / 2
PI = mp.pi


def sine_h(b: mp.mpf) -> mp.mpf:
    """Heating degree days in the interior of the sine day."""
    s = (b - MEAN) / AMP
    return ((b - MEAN) * (PI / 2 + mp.asin(s)) + AMP * mp.sqrt((1 - s) * (1 + s))) / PI


def sine_c(b: mp.mpf) -> mp.mpf:
    """Cooling degree days in the interior of the sine day."""
    s = (b - MEAN) / AMP
    return ((MEAN - b) * (PI / 2 - mp.asin(s)) + AMP * mp.sqrt((1 - s) * (1 + s))) / PI


Q = mp.mpf(1) / 4
# name -> list of (seam at base=x, text of the seam, branch below, branch above)
SEAMS = {
    "hdd_mean": [(MEAN, "mean = base", lambda b: 0 * b, lambda b: b - MEAN)],
    "cdd_mean": [(MEAN, "mean = base", lambda b: MEAN - b, lambda b: 0 * b)],
    "hdd_single_triangle": [
        (TN, "base = t_min", lambda b: 0 * b, lambda b: (b - TN) ** 2 / (2 * (TX - TN))),
        (TX, "base = t_max", lambda b: (b - TN) ** 2 / (2 * (TX - TN)), lambda b: b - MEAN),
    ],
    "cdd_single_triangle": [
        (TN, "base = t_min", lambda b: MEAN - b, lambda b: (TX - b) ** 2 / (2 * (TX - TN))),
        (TX, "base = t_max", lambda b: (TX - b) ** 2 / (2 * (TX - TN)), lambda b: 0 * b),
    ],
    "hdd_met_office": [
        (TN, "base = t_min", lambda b: 0 * b, lambda b: Q * (b - TN)),
        (MEAN, "base = mean", lambda b: Q * (b - TN), lambda b: (b - TN) / 2 - Q * (TX - b)),
        (TX, "base = t_max", lambda b: (b - TN) / 2 - Q * (TX - b), lambda b: b - MEAN),
    ],
    "cdd_met_office": [
        (TN, "base = t_min", lambda b: MEAN - b, lambda b: (TX - b) / 2 - Q * (b - TN)),
        (MEAN, "base = mean", lambda b: (TX - b) / 2 - Q * (b - TN), lambda b: Q * (TX - b)),
        (TX, "base = t_max", lambda b: Q * (TX - b), lambda b: 0 * b),
    ],
    "hdd_single_sine": [
        (TN, "base = t_min", lambda b: 0 * b, sine_h),
        (TX, "base = t_max", sine_h, lambda b: b - MEAN),
    ],
    "cdd_single_sine": [
        (TN, "base = t_min", lambda b: MEAN - b, sine_c),
        (TX, "base = t_max", sine_c, lambda b: 0 * b),
    ],
}
A = mp.mpf("1.698")


def erbs_br(h: mp.mpf) -> mp.mpf:
    """Heating Erbs bracket in the stable form; h = (base - t_mean) / (sigma sqrt(days))."""
    x = mp.log1p(mp.exp(-2 * A * abs(h))) / (2 * A)
    return h + x if h > 0 else x


def hitchin_pos(x: mp.mpf, k: mp.mpf) -> mp.mpf:
    """Hitchin branch for x > 0 (per day)."""
    return x / (-mp.expm1(-k * x))


def hitchin_neg(x: mp.mpf, k: mp.mpf) -> mp.mpf:
    """Hitchin branch for x < 0 (per day)."""
    return -x * mp.exp(k * x) / (-mp.expm1(k * x))


K = mp.mpf("0.4")
MONTHLY = {
    "hdd_monthly_erbs": (
        "h = 0 (base = t_mean)",
        lambda h: mp.log1p(mp.exp(-2 * A * (-h))) / (2 * A),
        lambda h: h + mp.log1p(mp.exp(-2 * A * h)) / (2 * A),
        mp.mpf(0),
        "in units of sigma * days^(3/2); one unit of h is one sigma * sqrt(days)",
    ),
    "hdd_monthly_hitchin": (
        "x = 0 (base = t_mean)",
        lambda x: hitchin_neg(x, K),
        lambda x: hitchin_pos(x, K),
        mp.mpf("1e-20"),
        "k = 0.4; the exact value at x = 0 is days / k",
    ),
}


# Whole-task functions: the result is a record, so the C header has no form for them.
RECORD_RESULT = {
    "heating_energy_year",
    "heating_energy_from_degree_days",
    "heating_energy_from_degree_days_u",
}


def classify(sig: str, name: str, ret: str) -> tuple[str, str]:
    """Give the scope (yes or no) and the reason."""
    args = sig.split("->", maxsplit=1)[0]
    reason = "helper"
    if name in RECORD_RESULT:
        reason = (
            "not in scope for the C forms: the result is a record; "
            "each part has its own form for uncertain numbers"
        )
    elif name.endswith("_batch"):
        reason = "batch function"
    elif "&[" in sig or "&mut [" in sig:
        reason = "takes arrays"
    elif re.search(r"&(TwoNode|RcNetwork|FiveRoneC)", sig):
        reason = "takes a record of parameters, not real numbers"
    elif re.search(r"\b(usize|DegreeDayKind|DailyMethod)\b", args):
        reason = "takes an integer or a selector"
    elif name != "batch_kernel" and ret.startswith(("Result<T,", "Result<[T;")):
        return "yes", ""
    return "no", reason


def public_functions() -> list[tuple[str, str, str, str]]:
    """Give module, name, signature and return type of each public function of src/."""
    out = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        text = path.read_text()
        for m in re.finditer(r"^pub (?:const )?fn (\w+)(.*?)\{", text, re.DOTALL | re.MULTILINE):
            sig = " ".join(m.group(0).split())
            ret = sig.split("->")[-1].strip().rstrip("{").strip().replace(" ", "")
            out.append((path.stem, m.group(1), sig, ret))
    return out


def fmt(v: mp.mpf) -> str:
    """Give a value as text with 8 digits."""
    # Below 1e-20 the value is the noise of the 50-digit derivative at a square-root end: it is 0.
    return "0" if abs(v) < mp.mpf("1e-20") else mp.nstr(v, 8)


def seam_rows() -> list[str]:
    """Give the table rows of the seams."""
    rows = []
    for name, seams in SEAMS.items():
        for x, text, lo, hi in seams:
            step = hi(x) - lo(x)
            sl, sr = mp.diff(lo, x, direction=-1), mp.diff(hi, x, direction=1)
            out_sd = max(abs(sl), abs(sr)) * SIGMA
            kind = "corner" if abs(step) <= out_sd / 100 else "jump"
            rows.append(f"| `{name}` | {text} | {fmt(step)} | {fmt(sl)} | {fmt(sr)} | {kind} |")
    for name, (text, lo, hi, x, _note) in MONTHLY.items():
        step = hi(x) - lo(x)
        sl, sr = mp.diff(lo, x, direction=-1), mp.diff(hi, x, direction=1)
        out_sd = max(abs(sl), abs(sr)) * SIGMA
        kind = "corner" if abs(step) <= out_sd / 100 else "jump"
        rows.append(f"| `{name}` | {text} | {fmt(step)} | {fmt(sl)} | {fmt(sr)} | {kind} |")
    return rows


NOTES = {
    "sherman_grimsrud_flow": (
        "abs(dt) changes side at dt = 0; a zero radicand can have an infinite slope. "
        "Exact inactive inputs do not contribute to uncertainty. "
    ),
    "enhanced_flow": (
        "abs(dt) changes side at dt = 0; powers can have infinite edge slopes, and "
        "the zero stack/wind norm has direction-dependent slopes. "
    ),
    "cdd_single_triangle": (
        "At base = t_max both first derivatives are zero. Linear uncertainty is zero "
        "for uncertainty of base alone; cross-seam sampling still has a positive "
        "quadratic spread. The double-triangle and reflected heating edge behave the "
        "same way. These are smooth joins: the first-order std_dev is 0 there although "
        "the real spread is a little above 0; _u gives the near_limit warning within "
        "2 standard deviations. "
    ),
    "power_law_flow": (
        "dp = 0: the value is c * sign(dp) * |dp|^n; step 0; for n < 1 both slopes are "
        "infinite (a cusp), for n = 1 both are c. Corner by the rule."
    ),
}


# The Ada coverage section: the text that the page had before this generator wrote it.
ADA_SECTION = ['## Ada coverage', '', '`tests/ada_uncertain_coverage.rs` (run by `tools/gate.sh`) checks that each function with a `_u` or `_propagate` form in the C header has a measured overload in `ada/src`; the `_f32` form counts with its f64 form. A function without one needs a reason in the test, and "not written yet" is not a reason. The test reads the header and the Ada specifications only. It names each missing function and fails.', '', 'Today every function with an uncertainty form in the C header has an Ada measured overload: the balance, infiltration, 1R1C, ISO 13790, power law and wind functions, the daily degree-day functions (mean, Met Office, single and double triangle), the sine degree-day functions (single and double, with the horizontal and vertical cutoffs) and the monthly Erbs and Hitchin functions. The reasoned list is empty. The Ada tests check each form against `tests/data/uncertain_reference.tsv`, with a correlated call, a seam call and a near-limit call.']


def main() -> None:
    """Write the document."""
    funcs = public_functions()
    lines = [
        "# Uncertain numbers: which functions, which limits, which seams",
        "",
        "<!-- Generated by tools/oracle/gen_uncertainty_scope.py. Do not edit by hand. -->",
        "",
        "A function is in scope when it takes real numbers (f64 or f32) and returns a number or",
        "a small record of numbers. The plain calls do not change:",
        "`tests/plain_api_unchanged.rs` pins them.",
        "",
        "## Functions",
        "",
        "| function | module | in scope | reason when not in scope |",
        "|---|---|---|---|",
    ]
    for module, name, sig, ret in funcs:
        scope, why = classify(sig, name, ret)
        lines.append(f"| `{name}` | {module} | {scope} | {why} |")
    lines += [
        "",
        "## Seams",
        "",
        "A seam is a place where the formula, a table row, a clamp or a regime changes.",
        "Each value below is calculated with mpmath at 50 digits from the branch formulas",
        "of the source, for the example",
        f"day t_min = {TN}, t_max = {TX} (mean {MEAN}), varying `base`. Step = value above",
        "minus value",
        "below. Slopes are one-sided, below and above, in degree days for each degree.",
        "Rule: corner when the step is at most 1 % of the std_dev of the result, that is 1 % of",
        f"max(|slope|) times the typical std_dev of {SIGMA} degree on `base`; else jump.",
        "",
        "| function | seam | step | slope below | slope above | result |",
        "|---|---|---|---|---|---|",
        *seam_rows(),
        "",
        "Notes:",
        "",
    ]
    for name, (_t, _l, _h, _x, note) in MONTHLY.items():
        lines.append(f"- `{name}`: {note}.")
    for name, note in NOTES.items():
        lines.append(f"- `{name}`: {note}")
    lines += [
        "- `cdd_monthly_erbs` and `cdd_monthly_hitchin` are the mirror of the heating functions.",
        "- `hdd_double_triangle`, `cdd_double_triangle`, `hdd_double_sine`,",
        "`cdd_double_sine`: the sum of two",
        "  half days; the seams are those of the single-day function at `t_min`,",
        "`t_min_next` and `t_max`.",
        "- `cdd_*_sine_horizontal` and `cdd_*_sine_vertical`: the seams of",
        "`cdd_single_sine` plus the cutoff",
        "  `upper`. Their step and slope values are not calculated in this row (open).",
        "- Functions in scope that are not listed in the seam table: no regime branch was",
        "found in `src/`",
        "  (search for `if`, `max`, `min`, `clamp`, `match` outside input checks), so they",
        "are smooth on the",
        "  interior of their valid inputs. See the infiltration exceptions above.",
        "  Exceptions to check later: `superpose_flows` (checked error at a",
        "negative sum) and",
        "  `iso13790_gain_split` (not read in this row).",
        "",
        "## Input limits",
        "",
        "The limits are the checks of each function in `src/`; see the stub doc of its",
        "module. All real inputs",
        "must be finite. Days, areas, heat capacities and conductances must be non-negative",
        "or positive as",
        "the function states; `n` is in (0, 1]; `t_max >= t_min`; `t_min_next <= t_max`;",
        "`upper > base`.",
        "",
        *ADA_SECTION,
        "",
    ]
    (ROOT / "docs" / "uncertainty-scope.md").write_text("\n".join(lines))


main()
