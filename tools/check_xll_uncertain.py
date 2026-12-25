"""Coverage test: a function with an uncertainty form in the C header has a _U form in excel-xll/.

A function that cannot have one goes into EXCLUDED with its reason. The test reads
capi/include/ricemath_energybasic_uncertain.h (f32 forms count with their f64 form) and
excel-xll/src/udf_u_list.h. `--selftest` removes one entry and requires a failure.

    python3 -I tools/check_xll_uncertain.py [--selftest]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXCLUDED: dict[str, str] = {}


def header_functions(text: str) -> set[str]:
    """Return the functions with a _u or _propagate form in the header."""
    found = re.findall(r"rm_energybasic_(\w+?)(?:_f32)?_(?:u|propagate)\(", text)
    return set(found)


def missing(header: str, xll: str) -> list[str]:
    """Return the header functions with no _U form and no reason to be excluded."""
    have = set(re.findall(r"^UDFU\((\w+),", xll, re.MULTILINE))
    return sorted(header_functions(header) - have - set(EXCLUDED))


def main() -> None:
    """Run the check, or the self-test."""
    header = (ROOT / "capi/include/ricemath_energybasic_uncertain.h").read_text()
    xll = (ROOT / "excel-xll/src/udf_u_list.h").read_text()
    for name, reason in EXCLUDED.items():
        if not reason.strip():
            msg = f"{name}: empty reason"
            raise SystemExit(msg)
    if len(header_functions(header)) < 40:
        msg = "header scan found too few functions"
        raise SystemExit(msg)
    if "--selftest" in sys.argv:
        lines = xll.splitlines(keepends=True)
        cut = next(i for i, line in enumerate(lines) if line.startswith("UDFU("))
        if not missing(header, "".join(lines[:cut] + lines[cut + 1 :])):
            msg = "selftest: removing a form did not fail the check"
            raise SystemExit(msg)
        return
    gaps = missing(header, xll)
    if gaps:
        raise SystemExit("no _U form in excel-xll/ for: " + ", ".join(gaps))


main()
