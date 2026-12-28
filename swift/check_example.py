"""Run the example of the Swift page and compare its output with the page."""

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SHAPE = re.compile(
    r"## Complete example\n.*?```swift\n(?P<code>.*?)```\n.*?```text\n(?P<out>.*?)```",
    re.DOTALL,
)


def main() -> int:
    """Return 0 when the example of the page runs and prints the output of the page."""
    page = (ROOT / "swift/README.md").read_text(encoding="utf-8")
    found = SHAPE.search(page)
    if found is None:
        sys.stderr.write("Swift: the page has no complete example with its output\n")
        return 1
    source = (ROOT / "swift/Sources/RiceMathEnergyBasicExample/main.swift").read_text("utf-8")
    if source != found.group("code"):
        sys.stderr.write("Swift: the example of the page differs from main.swift\n")
        return 1
    os.chdir(ROOT)
    env = os.environ | {"LD_LIBRARY_PATH": "target/release"}
    run = subprocess.run(  # noqa: S603 -- fixed path of the built example, no user input
        [str(ROOT / "target/swift/release/RiceMathEnergyBasicExample")],
        capture_output=True, text=True, env=env, check=False,
    )
    if run.stdout != found.group("out"):
        sys.stderr.write("Swift: the example output differs from the page:\n" + run.stdout)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
