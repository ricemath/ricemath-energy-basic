"""Add the measured overload after each plain signature of wasm/js/energy-basic.d.ts.

Run once; it refuses to run when the overloads exist. The names come from
SCALAR_NAMES in wasm/js/energy-basic.js, plus the gain split.
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
JS = (ROOT / "wasm/js/energy-basic.js").read_text()
DTS = ROOT / "wasm/js/energy-basic.d.ts"
start = JS.index("const SCALAR_NAMES")
block = JS[start : JS.index("];", start)]
names = set(re.findall(r"\"(\w+)\"", block)) | {"iso13790GainSplit"}
text = DTS.read_text()
if "interface Measure " in text:
    EXISTS = "overloads exist"
    raise SystemExit(EXISTS)
out = []
for line in text.split("\n"):
    out.append(line)
    m = re.match(r"^  (\w+)\((.*)\): (.*);$", line)
    if m and m.group(1) in names and "number[]" not in m.group(2):
        params = re.sub(r": number\b", ": number | Measure", m.group(2))
        ret = "MeasuredList" if m.group(1) == "iso13790GainSplit" else "Measured"
        out.append(f"  {m.group(1)}({params}): {ret};")
head = """/** A nominal value with its standard deviation, for the measured call. */
export interface Measure { value: number; stdDev: number; }
/** Result of the measured call: independent inputs, with the gradient in argument order. */
export interface Measured { value: number; stdDev: number; gradient: number[]; warnings: string[]; }
/** Results of a measured call with several outputs; an output with no uncertainty is null. */
export type MeasuredList = (Measured | null)[] & {
  warnings: string[]; unavailable: { index: number; reason: string }[] };
export interface Functions {"""
DTS.write_text("\n".join(out).replace("export interface Functions {", head, 1))
