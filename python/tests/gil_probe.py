"""Print the state of the GIL before and after the import of the package, as two JSON values.

Run it in a fresh process: `python gil_probe.py`. The import must not turn the lock on.
"""

import importlib
import json
import sys


def enabled() -> bool:
    """Return whether the GIL is on; a Python with no free-threaded build always has it."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def agree(pair: tuple[bool, bool], build: str) -> bool:
    """Return whether the pair is right: equal for build "locked", both off for build "free"."""
    if build == "free":
        return pair == (False, False)
    return pair[0] == pair[1]


def main() -> None:
    """Read the state, import the package, read the state again, print both."""
    before = enabled()
    importlib.import_module("pyrmathenergybasic")

    print(json.dumps([before, enabled()]))


if __name__ == "__main__":
    main()
