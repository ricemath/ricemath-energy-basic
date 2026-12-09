"""The pyo3 exception classes match the ctypes classes of python/pyrmathenergybasic/_native.py.

The ctypes module loads the C library when imported, so this test reads its source with `ast`
for the class names, bases, fields and the status table, and runs the pyo3 module in a child
interpreter.
"""

import ast
import json
from pathlib import Path

from conftest import run_python

NATIVE = Path(__file__).resolve().parents[2] / "pyrmathenergybasic" / "_native.py"
ERROR_NAMES = ("EnergyBasicError", "InvalidInputError", "NoValueError")


def ctypes_layer() -> dict:
    """Return the classes (bases, fields), the status table and the fallback of the ctypes layer."""
    tree = ast.parse(NATIVE.read_text(encoding="utf-8"))
    classes = {}
    for node in tree.body:
        if isinstance(node, ast.ClassDef) and node.name in ERROR_NAMES:
            fields = sorted(
                {
                    target.attr
                    for item in ast.walk(node)
                    if isinstance(item, ast.Assign)
                    for target in item.targets
                    if isinstance(target, ast.Attribute)
                    and isinstance(target.value, ast.Name)
                    and target.value.id == "self"
                }
            )
            classes[node.name] = {"bases": [ast.unparse(base) for base in node.bases], "fields": fields}
    check = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == "check")
    call = next(
        n
        for n in ast.walk(check)
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr == "get"
    )
    table = {ast.literal_eval(k): v.id for k, v in zip(call.func.value.keys, call.func.value.values, strict=True)}
    return {"classes": classes, "table": table, "fallback": call.args[1].id}


PROBE = """
import json, pyrmathenergybasic._native_pyo3 as n
out = {"classes": {}, "raised": {}}
for name in ("EnergyBasicError", "InvalidInputError", "NoValueError"):
    cls = getattr(n, name)
    out["classes"][name] = [b.__name__ for b in cls.__bases__]
for code in CODES:
    try:
        n.raise_for_status(code, "x", "why")
    except Exception as e:
        out["raised"][str(code)] = {
            "cls": type(e).__name__, "fields": sorted(vars(e)), "status": e.status,
            "position": e.position, "name": e.name, "reason": e.reason,
        }
for kind in ("invalid_input", "no_value"):
    try:
        n.raise_core_error(kind, "t", "r")
    except Exception as e:
        out["raised"][kind] = {"cls": type(e).__name__}
print(json.dumps(out))
"""


def probe(site: Path, codes: list[int]) -> dict:
    """Run the probe in the child interpreter and return its JSON."""
    result = run_python(site, f"CODES = {codes!r}\n{PROBE}")
    assert result.returncode == 0, result.stderr
    return json.loads(result.stdout)


def test_error_classes_match_ctypes(built: dict) -> None:
    """Each pyo3 class has the name, base chain, fields and status number of the ctypes class."""
    layer = ctypes_layer()
    seen = probe(built["site"], [1, 2, 0x201])
    for name in ERROR_NAMES:
        assert seen["classes"][name] == [b.rsplit(".", 1)[-1] for b in layer["classes"][name]] or (
            name != "EnergyBasicError" and seen["classes"][name][0] == "EnergyBasicError"
        )
    # InvalidInputError(EnergyBasicError, ValueError), NoValueError(EnergyBasicError, ArithmeticError)
    assert seen["classes"]["InvalidInputError"] == layer_bases(layer, "InvalidInputError")
    assert seen["classes"]["NoValueError"] == layer_bases(layer, "NoValueError")
    assert seen["classes"]["EnergyBasicError"] == layer_bases(layer, "EnergyBasicError")
    ctypes_fields = layer["classes"]["EnergyBasicError"]["fields"]
    for code in ("1", "2"):
        assert seen["raised"][code]["fields"] == ctypes_fields
    assert {1: "InvalidInputError", 2: "NoValueError"} == layer["table"]
    assert seen["raised"]["1"]["status"] == 1
    assert seen["raised"]["2"]["status"] == 2


def layer_bases(layer: dict, name: str) -> list[str]:
    """Return the base class names of a ctypes class."""
    return layer["classes"][name]["bases"]


def test_each_status_maps_to_same_class(built: dict) -> None:
    """Each status gives the ctypes class, an unknown status gives the fallback, and detail fills."""
    layer = ctypes_layer()
    codes = [1, 2, 3, 4, 5, 99, 255, 256 + 1, 512 + 2, 768 + 5]
    seen = probe(built["site"], codes)
    for code in codes:
        expected = layer["table"].get(code & 255, layer["fallback"])
        assert seen["raised"][str(code)]["cls"] == expected, code
    assert seen["raised"]["513"]["position"] == 1
    assert seen["raised"]["1"]["position"] is None
    assert seen["raised"]["1"]["name"] == "x"
    assert seen["raised"]["1"]["reason"] == "why"
    assert seen["raised"]["invalid_input"]["cls"] == "InvalidInputError"
    assert seen["raised"]["no_value"]["cls"] == "NoValueError"
