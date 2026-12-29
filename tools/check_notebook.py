"""Replay notebook cells with the gate package and compare all stored text.

No Jupyter or optional dependency is needed. Numeric tokens use a relative tolerance
of 1e-12, with zero absolute tolerance. All other text must match exactly.
"""

import argparse
import csv
import importlib.util
import json
import math
import re
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
NUMBER = re.compile(r"(?<![\w.])[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?(?![\w.])")


def generator() -> ModuleType:
    """Load the local runner even when Python uses isolated mode."""
    spec = importlib.util.spec_from_file_location("notebook_runner", ROOT / "tools/gen_notebook.py")
    if spec is None or spec.loader is None:
        message = "cannot load the local notebook runner"
        raise ValueError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def text_agrees(actual: str, expected: str) -> bool:
    """Compare text structure exactly and each finite number relatively."""
    if NUMBER.sub("#", actual) != NUMBER.sub("#", expected):
        return False
    left, right = NUMBER.findall(actual), NUMBER.findall(expected)
    return len(left) == len(right) and all(
        math.isfinite(float(a)) and math.isclose(float(a), float(b), rel_tol=1e-12, abs_tol=0.0)
        for a, b in zip(left, right, strict=True)
    )


def compare_outputs(actual: list[dict], expected: list[dict], cell_id: str) -> None:
    """Reject changed text, missing outputs, or non-text output, naming the cell."""
    if len(actual) != len(expected):
        message = f"cell {cell_id}: output count differs"
        raise ValueError(message)
    for new, stored in zip(actual, expected, strict=True):
        kind = new["output_type"]
        if kind == "stream":
            left, right = new["text"], stored.get("text", [])
            same = stored.get("name") == "stdout"
        else:
            left = new["data"]["text/plain"]
            data = stored.get("data", {})
            right = data.get("text/plain", [])
            same = set(data) == {"text/plain"}
        if (
            stored.get("output_type") != kind
            or not same
            or not text_agrees("".join(left), "".join(right))
        ):
            message = f"cell {cell_id}: stored text differs from replay"
            raise ValueError(message)


def check_references(namespace: dict) -> int:
    """Compare eight notebook results with matching rows of the generated f64 fixture."""
    daily = (5.0, 20.0, 15.5)
    values = {}
    for prefix, results in (("hdd", namespace["heating"]), ("cdd", namespace["cooling"])):
        for method, result in zip(("mean", "met_office", "single_sine"), results[:3], strict=True):
            values[(f"{prefix}_{method}", daily)] = result
    values[("hdd_mean", (5.0, 20.0, 18.0))] = namespace["answer"]
    values[("rc1_time_constant", (0.01, 1e6))] = namespace["tau"]
    found = set()
    with (ROOT / "tests/fixtures/values.tsv").open(encoding="utf-8") as stream:
        rows = csv.DictReader((line for line in stream if not line.startswith("#")), delimiter="\t")
        for row in rows:
            if row["error"] != "-" or row["args"] == "-":
                continue
            key = (row["function"], tuple(float(x) for x in row["args"].split(";")))
            if key in values:
                if not math.isclose(values[key], float(row["o"]), rel_tol=1e-12, abs_tol=0.0):
                    message = f"fixture reference differs: {key}"
                    raise ValueError(message)
                found.add(key)
    if found != set(values):
        message = f"missing fixture references: {set(values) - found}"
        raise ValueError(message)
    return len(found)


def check(path: Path) -> int:
    """Check source cells, replay in one namespace, and validate independent references."""
    runner = generator()
    notebook = json.loads(path.read_text(encoding="utf-8"))
    expected = runner.cells_from_markdown(runner.MARKDOWN.read_text(encoding="utf-8"))
    if notebook.get("nbformat") != 4 or notebook.get("nbformat_minor") != 5:
        message = "expected nbformat 4.5"
        raise ValueError(message)
    cells = notebook["cells"]
    if len(cells) != len(expected):
        message = "notebook cell count differs from Markdown"
        raise ValueError(message)
    namespace = {"__name__": "__main__"}
    count = 0
    for cell, original in zip(cells, expected, strict=True):
        cell_id = cell.get("id", "missing")
        if any(cell.get(key) != original[key] for key in ("id", "cell_type", "source")):
            message = f"cell {cell_id}: source differs from Markdown"
            raise ValueError(message)
        if cell["cell_type"] == "code":
            count += 1
            actual = runner.run_cell(cell, namespace, count)
            compare_outputs(actual, cell["outputs"], cell_id)
    return check_references(namespace)


def main() -> None:
    """Exit nonzero on a stale output and identify its cell."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--notebook", type=Path, default=ROOT / "notebooks/first_steps.ipynb")
    args = parser.parse_args()
    try:
        references = check(args.notebook)
    except (OSError, ValueError, KeyError, TypeError) as error:
        parser.exit(1, f"notebook check: {error}\n")
    print(f"notebook check: all stored outputs agree; {references} fixture results agree")


if __name__ == "__main__":
    main()
