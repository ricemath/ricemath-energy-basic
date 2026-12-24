"""Add the uncertain overload after each plain scalar stub in the Python stub file.

Run from the repository root. It is idempotent: a stub that already has overloads is skipped.
"""

import ast
import re
from pathlib import Path

STUB = Path("python/pyrmathenergybasic/__init__.pyi")
SCALAR = Path("python/pyrmathenergybasic/_scalar.py")

HEADER = '''
class Measurement(Protocol):
    """An uncertain scalar: numeric nominal and std_dev attributes."""

    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

class NearLimitWarning(UserWarning): ...
'''


def main() -> None:
    """Rewrite the stub file in place."""
    src = STUB.read_text()
    if "class Measurement" in src:
        return
    names = set(re.findall(r'^    \("(\w+)", "[^"]*"\),?$', SCALAR.read_text(), re.M))
    lines = src.split("\n")
    edits = []
    for node in ast.parse(src).body:
        if (
            isinstance(node, ast.FunctionDef)
            and node.name.removesuffix("_f32") in names
        ):
            seg = "\n".join(lines[node.lineno - 1 : node.end_lineno])
            head = seg.rsplit(") -> float", 1)[0]
            wide = re.sub(r": float\b", ": float | Measurement", head) + ") -> Any: ..."
            edits.append(
                (
                    node.lineno - 1,
                    node.end_lineno,
                    f"@overload\n{seg}\n@overload\n{wide}",
                )
            )
    for start, end, new in reversed(edits):
        lines[start:end] = new.split("\n")
    out = "\n".join(lines)
    out = out.replace(
        "from enum import IntEnum\n",
        "from enum import IntEnum\nfrom typing import Any, Protocol, overload\n",
        1,
    )
    out = out.replace("__version__: str\n", "__version__: str\n" + HEADER, 1)
    out = out.replace(
        '    "NoValueError",\n', '    "NearLimitWarning",\n    "NoValueError",\n', 1
    )
    STUB.write_text(out)


if __name__ == "__main__":
    main()
