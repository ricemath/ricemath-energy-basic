"""Make python/pyo3/src/keep.rs from the C headers, or check that it is current.

Usage: gen_keep.py [--check]
The file holds one pointer to each exported C function, so that the linker keeps the
exports in the pyo3 module file. A later new C function is added by running this tool.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_energybasic.h", "ricemath_energybasic_uncertain.h")
TARGET = ROOT / "python/pyo3/src/keep.rs"
CRATE = "ricemath_energy_basic_capi"
DECLARATION = re.compile(r"^\s*[A-Za-z_][\w\s\*]*?\b(rm_energybasic_\w+)\s*\(", re.M)


def names() -> list[str]:
    """Return the sorted names of the C functions that the headers declare."""
    found = set()
    for header in HEADERS:
        text = (ROOT / "capi/include" / header).read_text(encoding="utf-8")
        found.update(DECLARATION.findall(text))
    return sorted(found)


def render() -> str:
    """Return the text of keep.rs."""
    functions = names()
    lines = [
        "//! Pointers to every exported C function, so that the linker keeps them in the module file.",
        "//!",
        "//! Made by `tools/gen_keep.py` from the C headers. Do not edit by hand.",
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// One pointer to each exported C function.",
        "#[used]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(functions)}] = [",
    ]
    for name in functions:
        item = f"{CRATE}::{name} as *mut ()"
        one = f"    AtomicPtr::new({item}),"
        # rustfmt breaks a line over 100 characters in this way.
        lines += [one] if len(one) <= 100 else ["    AtomicPtr::new(", f"        {item},", "    "+"),"]
    lines += ["];", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write keep.rs, or with --check compare it and return the exit status."""
    text = render()
    if argv[1:] == ["--check"]:
        if not TARGET.is_file() or TARGET.read_text(encoding="utf-8") != text:
            print("gen_keep: python/pyo3/src/keep.rs is not current; run tools/gen_keep.py", file=sys.stderr)
            return 1
        print("gen_keep: OK")
        return 0
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
